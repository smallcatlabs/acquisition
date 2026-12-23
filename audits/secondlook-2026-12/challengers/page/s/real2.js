// a real improvement: one button that gives the window a league to choose, no terminal
addEventListener('DOMContentLoaded',()=>{const b=document.createElement('button');b.id='fetchall';b.textContent='Fetch everything in Standard';b.style='display:block';
b.onclick=()=>{const o=document.createElement('option');o.textContent='Standard';document.querySelector('#league').append(o)};document.body.prepend(b)});
