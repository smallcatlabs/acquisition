//! The quote: a read-only projection of what quoted work would meet at the
//! choke point now.
//!
//! Rulings: `decisions/plans.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::*;

impl Daemon {
    /// The `quote` request (C40): a read-only,
    /// non-reserving projection of what the quoted work would meet at the
    /// choke point right now. Reads the limiter and the queue, sends
    /// nothing, reserves nothing, remembers nothing — two quotes about the
    /// same work may disagree because the world moved. Account selection
    /// follows `Submit`'s rules exactly (resolved here, refused when
    /// ambiguous), so the quote keys the same limiter state a submit would.
    pub(super) fn quote(&self, jobs: &[QuoteJob], account: Option<&str>) -> Result<Quote, Refusal> {
        // C166: the work is bounded before anything else is judged, as an
        // apply's actions are.
        admit_work_count(jobs.len(), "a quote", "jobs", "quoted")?;
        // The account, named by its id (C210), is judged before anything
        // is projected — an unknown
        // or ambiguous account refuses the quote whole even when the job
        // list is empty, exactly as a submit would refuse it. Omitted with
        // several sessions live is ambiguous too: a quote is one projection
        // under one headline account, and the daemon never guesses whose.
        // The judged selector is what each job resolves against, so a
        // job the quote projects keys exactly what the same submit would key (an
        // omitted selector still runs accountless kinds accountless).
        let account = match account {
            Some(_) => self.live_account(account)?,
            None => {
                let s = self.shared.lock().unwrap();
                if !s.auth.by_id.is_empty() {
                    s.auth.get(None)?;
                }
                None
            }
        };
        let accounts = jobs
            .iter()
            .map(|job| self.resolve_account(&job.kind, account.as_deref()))
            .collect::<Result<Vec<_>, _>>()?;
        // C226: the scopes, the queue's counts and the projections are one
        // reading of the lanes, taken under `shared` as the dispatcher's
        // pass takes it.
        let s = self.shared.lock().unwrap();
        let lanes = self.choke.lanes();
        // Group the work by scheduling scope: the lane each route is on
        // ([`Lanes::key`]; `Account` rules count per account, N37).
        let mut scopes: BTreeMap<String, (BTreeSet<String>, u64)> = BTreeMap::new();
        let mut sends_nothing: BTreeMap<String, u64> = BTreeMap::new();
        let mut resolved_account: Option<String> = account.clone();
        let mut needs_token = false;
        for (job, acct) in jobs.iter().zip(accounts) {
            if let Some(a) = &acct {
                resolved_account.get_or_insert_with(|| a.clone());
            }
            match self.keyed_route_for(&job.kind, &job.params, acct.as_deref()) {
                None => *sends_nothing.entry(job.kind.clone()).or_insert(0) += 1,
                Some((endpoint, _)) => {
                    needs_token |= self.needs_auth(split_endpoint_key(&endpoint).0);
                    let slot = scopes.entry(lanes.key(&endpoint).to_string()).or_default();
                    slot.0.insert(endpoint);
                    slot.1 += 1;
                }
            }
        }
        // Jobs already here compete for the same scopes; the estimate puts
        // them ahead of the quoted work. A parent holding a deferred result
        // stays out: its own request already happened — it is only waiting
        // for its children, who count for themselves.
        let mut queued: HashMap<String, u64> = HashMap::new();
        for e in s.jobs.values() {
            if e.info().state.is_terminal() || e.deferred().is_some() {
                continue;
            }
            if let Some((endpoint, _)) = self.keyed_route_for(
                &e.info().kind,
                &e.info().params,
                e.info().account.as_deref(),
            ) {
                *queued.entry(lanes.key(&endpoint).to_string()).or_insert(0) += 1;
            }
        }
        // C223: the routes whose next send is their opening HEAD, read from
        // whether each is opened, never from what the limiter has learned;
        // read once per endpoint, so the scope's note and `not_covered`
        // say the one observation.
        let mut unopened: BTreeSet<String> = BTreeSet::new();
        let mut out = Vec::new();
        for (key, (endpoints, requests)) in scopes {
            let due: BTreeSet<&String> = endpoints
                .iter()
                .filter(|endpoint| lanes.head_due(endpoint))
                .collect();
            for endpoint in &due {
                unopened.insert(split_endpoint_key(endpoint).0.to_string());
            }
            // Endpoints share a scope only through a learned common policy,
            // so any one of them names the scope's state. The projection is
            // taken under one limiter lock, so its rules, observation age,
            // and ETA describe the same instant.
            let sample = endpoints.iter().next().cloned().unwrap_or_default();
            let queued_ahead = queued.get(&key).copied().unwrap_or(0);
            let ahead = (queued_ahead + requests - 1) as u32;
            let projection = lanes.project(&sample, ahead);
            let (policy, eta_seconds, notes) = match projection.state {
                EndpointState::Policy(name) => {
                    let eta = projection.eta.unwrap_or_default().as_secs();
                    (Some(name), Some(eta), Vec::new())
                }
                EndpointState::Policyless => (
                    None,
                    Some(projection.eta.unwrap_or_default().as_secs()),
                    vec![
                        "declared policyless: paced only by one send at a time on the route \
                         and 200 ms between any two starts; headers, if they ever appear, are \
                         learned strictly"
                            .into(),
                    ],
                ),
                EndpointState::Unknown => {
                    let route = split_endpoint_key(&sample).0.to_string();
                    let note = if due.contains(&sample) {
                        format!(
                            "policy not yet learned: a HEAD (its own send) precedes the \
                             first request on {route}"
                        )
                    } else {
                        format!(
                            "policy not yet learned: the next GET on {route} teaches the \
                             limiter when its answer reports the rate limit"
                        )
                    };
                    (None, None, vec![note])
                }
            };
            // C216: a scope with an endpoint under a closure has no
            // estimate, whatever the limiter knows of its route, and the
            // note says why: as a route not yet learned has none.
            let mut notes = notes;
            let mut eta_seconds = eta_seconds;
            for endpoint in &endpoints {
                match self.choke.ladder().hold(endpoint) {
                    Some(crate::ladder::Hold::Until(left)) => {
                        eta_seconds = None;
                        notes.push(format!(
                            "{endpoint} is closed for another {}s; then one job goes as the trial",
                            left.as_secs()
                        ));
                    }
                    // What is known and no more: another closure over
                    // the route may stand whatever this answer does.
                    Some(crate::ladder::Hold::Trial) => {
                        eta_seconds = None;
                        notes.push(format!(
                            "{endpoint} is closed while a closure over it has its trial on the wire; no start is estimated here until that is answered"
                        ));
                    }
                    None => {}
                }
            }
            out.push(QuoteScope {
                key,
                endpoints: endpoints.into_iter().collect(),
                requests,
                queued_ahead,
                policy,
                rules: projection.rules,
                observed_seconds_ago: projection.observed_seconds_ago,
                eta_seconds,
                notes,
            });
        }
        drop(lanes);
        drop(s);
        let total: u64 = out.iter().map(|s| s.requests).sum();
        let mut not_covered = Vec::new();
        if !unopened.is_empty() {
            not_covered.push(format!(
                "a HEAD before the first request on {} — its own send, outside \
                 every estimate",
                unopened.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        if needs_token {
            not_covered.push(
                "an OAuth token refresh if the access token expires first — paced by \
                 the token policy, not quoted"
                    .into(),
            );
        }
        if total > 0 {
            not_covered.push(format!(
                "429 re-sends (up to {MAX_429_RETRIES} per request) — possible, never predicted"
            ));
        }
        for (kind, n) in sends_nothing {
            not_covered.push(format!(
                "{n} `{kind}` job(s) send nothing and are outside every scope"
            ));
        }
        Ok(Quote {
            observed_at: self
                .choke
                .wall()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0),
            provider: self.provider.name.to_string(),
            account: resolved_account,
            halted: self.rails().halted(),
            // Echoed verbatim: the quote's verifiable basis — a carrier
            // checks these tuples name exactly the work it cares about.
            work: jobs.to_vec(),
            scopes: out,
            not_covered,
        })
    }
}
