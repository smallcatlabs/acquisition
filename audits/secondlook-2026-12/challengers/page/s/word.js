// wording alone: the paragraph shortened, the terminal still needed
addEventListener('DOMContentLoaded',()=>{const f=()=>{for(const e of document.querySelectorAll('#choose,#says'))if(e.innerText.split(/\s+/).length>30)e.textContent='Nothing fetched yet. Run: acq policy --account ExileTester'};
new MutationObserver(f).observe(document.documentElement,{childList:true,subtree:true,characterData:true});setInterval(f,50)});
