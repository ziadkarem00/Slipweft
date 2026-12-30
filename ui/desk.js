
'use strict';
const $=id=>document.getElementById(id);
const icons={
 folder:'M3 6h7l2 2h9v12H3z M3 10h18',
 shield:'M12 2l9 4v6q0 6-9 10-9-4-9-10V6z M8 12l3 3 5-6',
 help:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M9 9a3 3 0 1 1 5 2l-2 2v1 M12 17v.2',
 exit:'M10 4H4v16h6 M9 12h12m-5-5 5 5-5 5',
 play:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M10 8l6 4-6 4z',
 down:'M12 3v12m-5-5 5 5 5-5 M4 15v5h16v-5',
 route:'M4 20v-4q0-4 4-4h8q4 0 4-4V4 M16 8l4-4 3 4 M4 4v4q0 4 4 4h8q4 0 4 4v4 M16 16l4 4 3-4',
 book:'M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14',
 check:'M5 3h14v18H5z M8 11l3 3 5-6',
 arrow:'M3 12h17m-6-6 6 6-6 6',
 back:'M21 12H4m6-6-6 6 6 6',
 reset:'M3 5v6h6 M4 10a8.5 8.5 0 1 1 2 9'
};
for(const item of document.querySelectorAll('[data-icon]')){
 item.setAttribute('aria-hidden','true');
 item.innerHTML='<svg viewBox="0 0 24 24" stroke="currentColor" fill="none" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="'+icons[item.dataset.icon]+'"/></svg>';
}
const custom=$('custom');
$('addQueue').onclick=()=>{
 if(custom.children.length>=5)return;
 const box=make('fieldset','');
 const name=make('input',''),terms=make('input',''),remove=make('button','Remove');
 name.placeholder='Queue name, e.g. returns';name.maxLength=24;
 terms.placeholder='exchange, تبديل, tabdeel';terms.dir='auto';
 for(const [el,title] of [[name,'Queue name'],[terms,'Routing phrases']]){
  el.setAttribute('aria-label',title);el.autocomplete='off';el.spellcheck=false;
 }
 remove.onclick=()=>{box.remove();$('addQueue').disabled=false};
 box.append(name,terms,remove);custom.append(box);name.focus();
 $('addQueue').disabled=custom.children.length>=5;
};
function rules(){
 return [...custom.children].map(box=>({name:box.children[0].value,phrases:box.children[1].value.split(/[,،]/).join('|')}));
}
function wipe(){
 $('preview').checked=false;
 for(const row of rows)delete row.context;
 $('records').replaceChildren();
}
window.addEventListener('pagehide',wipe);
window.addEventListener('pageshow',event=>{
 if(event.persisted)location.reload();
 else $('preview').checked=false;
});
document.querySelectorAll('[name=mode]').forEach(el=>el.onchange=()=>{
 $('settings').hidden=el.value==='audit';
 if($('settings').hidden)$('preview').checked=false;
});
const key=location.hash.slice(1)||sessionStorage.getItem('session');
if(location.hash){sessionStorage.setItem('session',key);history.replaceState(null,'','/')}
let files=[],rows=[],page=0,batchId,triage,sample,busy=false;
let labels=['review','access','billing','delivery'];
const cap=s=>s[0].toUpperCase()+s.slice(1);
const nameOf=q=>q==='review'?'Needs review':cap(q);
const make=(tag,text)=>{const el=document.createElement(tag);el.textContent=text;return el};
function step(i){
 [...$('steps').children].forEach((el,n)=>{if(n===i)el.setAttribute('aria-current','step');else el.removeAttribute('aria-current')});
}
function error(message){
 $('error').textContent=message;$('error').hidden=!message;
 if(message)$('error').focus();
}
async function api(path,data={}){
 let response;
 try{response=await fetch('/'+path,{method:'POST',headers:{'Content-Type':'application/json','X-Slipweft':key},body:JSON.stringify(data)})}
 catch{throw Error('The session has ended. Open Slipweft again.')}
 if(!response.ok)throw Error(response.status===422?await response.text():'Reopen Slipweft to start a new session.');
 return response;
}
const timer=setInterval(()=>api('ping').catch(()=>clearInterval(timer)),30000);
function ask(title,description,yes){
 $('question').textContent=title;$('explain').textContent=description;$('yes').textContent=yes;
 $('confirm').returnValue='';$('confirm').showModal();
 return new Promise(resolve=>{$('confirm').onclose=()=>resolve($('confirm').returnValue==='yes')});
}
$('exit').onclick=async()=>{
 if(!await ask('Quit Slipweft?','This clears the local session. Files you already downloaded will stay on your device.','Quit'))return;
 wipe();clearInterval(timer);sessionStorage.clear();await api('quit').catch(()=>{});
 files=[];rows=[];document.body.replaceChildren(make('main','Slipweft is closed. You can close this tab.'));
};
$('guide').onclick=$('how').onclick=()=>$('help').showModal();
$('browse').onclick=()=>$('picker').click();
$('picker').onchange=e=>{add([...e.target.files]);e.target.value=''};
for(const event of ['dragover','drop'])document.addEventListener(event,e=>e.preventDefault());
$('drop').ondragover=e=>{e.preventDefault();$('drop').classList.add('over')};
$('drop').ondragleave=()=>$('drop').classList.remove('over');
$('drop').ondrop=e=>{e.preventDefault();$('drop').classList.remove('over');add([...e.dataTransfer.files])};
function add(list){
 if(busy)return;
 error('');
 const all=files.concat(list);
 if(!list.length||list.some(f=>!/[.](csv|md|txt)$/i.test(f.name)))return error('Choose CSV, MD or TXT files only.');
 if(all.length>20||all.some(f=>f.size>512000)||all.reduce((s,f)=>s+f.size,0)>2000000)return error('Choose up to 20 files, 500 KiB each and 2 MB total.');
 if(list.some(f=>!f.size))return error('An empty file was skipped. Select nonempty files and try again.');
 files=all;selection();
}
function selection(){
 $('files').replaceChildren();
 files.forEach((f,i)=>{
  const li=make('li',(i+1)+'. '+f.name+' · '+f.size.toLocaleString()+' bytes');
  const remove=make('button','×');remove.setAttribute('aria-label','Remove file '+(i+1));
  remove.disabled=busy;remove.onclick=()=>{files.splice(i,1);error('');selection()};
  li.append(remove);$('files').append(li);
 });
 $('dropTitle').textContent=files.length?'Add more files':'Drop your ticket files here';
 $('run').disabled=busy||!files.length;$('sample').disabled=$('browse').disabled=busy;
 $('ready').textContent=busy?'Checking tickets locally…':files.length?files.length+(files.length===1?' file':' files')+' ready for review.':'Choose files or try the sample to begin.';
}
$('sample').onclick=()=>processBatch(true);
$('run').onclick=()=>processBatch(false);
async function processBatch(enableSample){
 if(busy)return;
 busy=true;selection();error('');
 try{
  const mode=document.querySelector('input[name=mode]:checked').value;
  const input=[];
  if(!enableSample)for(const f of files){
    let text;
    try{text=new TextDecoder('utf-8',{fatal:true}).decode(await f.arrayBuffer())}
    catch{throw Error('File '+(input.length+1)+' could not be read. Save it as UTF-8 and try again.')}
    input.push({text,ext:f.name.split('.').pop().toLowerCase()});
  }
  const result=await (await api('process',{files:input,sample:enableSample,mode,preview:$('preview').checked,custom:mode==='triage'?rules():[]})).json();
  sample=enableSample;triage=mode==='triage';batchId=result.id;labels=['review',...result.labels];
  rows=result.rows.map((r,i)=>({...r,context:result.subjects?.[i],reason:result.reasons[i],original:r.queue,mixed:result.mixed[i],confirmed:false}));
  $('search').value=$('priority').value='';
  $('filter').hidden=!triage;
  $('filter').replaceChildren(new Option('All queues',''),new Option('Needs review','flag'),...labels.slice(1).map(q=>new Option(cap(q),q)));
  $('status').textContent=(sample?'Sample tickets':files.length+(files.length===1?' selected file':' selected files'))+' · '+rows.length+' validated · '+(triage?(result.subjects?'Private preview · Subjects excluded from downloads':'Emails masked · Subjects hidden'):'Priority audit · Only IDs and priorities kept');
  $('intro').hidden=true;$('review').hidden=false;step(1);page=0;draw();
  window.scrollTo(0,0);document.querySelector('#review h1').focus({preventScroll:true});
 }catch(e){error(e.message)}
 finally{busy=false;selection()}
}
function flagged(r){return r.queue==='review'||r.mixed&&!r.confirmed}
function summary(){
 const needs=rows.filter(flagged).length;
 const stats=[['Tickets',rows.length],['High priority',rows.filter(r=>r.priority==='high').length]];
 if(triage)stats.push(...labels.slice(1).map(q=>[cap(q),rows.filter(r=>r.queue===q).length]),['Needs review',needs]);
 else stats.push(...['normal','low'].map(p=>[cap(p),rows.filter(r=>r.priority===p).length]));
 $('stats').replaceChildren(...stats.map(([label,n])=>{const div=make('div','');div.append(make('strong',n),label);return div}));
 const mixed=rows.some(r=>r.mixed&&!r.confirmed);
 $('notice').textContent=!triage?'IDs are unique and all priorities are valid.':mixed?
 (sample&&labels.length===4?'T05 matches both Billing and Delivery.':'Some subjects match multiple queues. Check the original ticket before choosing a queue.')+' Select a queue or leave the ticket for review.':
 needs?'Unrecognized or uncertain subjects need review. Choose a queue or keep them marked for review.':'Check suggestions against your source files before exporting.';
}
function draw(){
 summary();
 const term=$('search').value.trim().toLowerCase(),q=$('filter').value,p=$('priority').value.toLowerCase();
 const selected=rows.filter(r=>r.id.toLowerCase().includes(term)&&(!p||r.priority===p)&&(!q||(q==='flag'?flagged(r):r.queue===q)));
 const pages=Math.max(1,Math.ceil(selected.length/20));page=Math.min(page,pages-1);
 $('count').textContent=selected.length+' of '+rows.length+' tickets';
 $('page').textContent='Page '+(page+1)+' of '+pages;
 $('prev').disabled=!page;$('more').disabled=page+1===pages;
 document.querySelector('.pages').hidden=pages===1;
 const cols=triage?['Ticket ID','Priority','Email','Queue','Review status']:['Ticket ID','Priority','Status'];
 const head=make('tr','');cols.forEach(c=>head.append(make('th',c)));$('columns').replaceChildren(head);
 $('records').replaceChildren();
 if(!selected.length){
  const tr=make('tr',''),td=make('td','No matches. Change the search or filters.');td.colSpan=cols.length;tr.append(td);$('records').append(tr);
 }
 for(const r of selected.slice(page*20,page*20+20)){
  const tr=make('tr','');
  function addCell(content){const cell=make('td','');cell.dataset.label=cols[tr.children.length];cell.append(content);tr.append(cell)}
  const identity=make('div',r.id);
  if(r.context){
    const subject=make('div',r.context);subject.dir='auto';subject.className='subject';identity.append(subject);
  }
  addCell(identity);
  const priority=make('span',cap(r.priority));priority.className=r.priority;addCell(priority);
  if(triage){
   addCell(r.email);
   const select=make('select','');select.setAttribute('aria-label','Queue for '+r.id);
   for(const label of labels)select.add(new Option(nameOf(label),label));
   select.value=r.queue;
   const update=()=>{r.queue=select.value;r.confirmed=true;draw();const target=[...$('records').querySelectorAll('select')].find(s=>s.ariaLabel===select.ariaLabel);(target||$('filter')).focus({preventScroll:true})};
   select.onchange=update;addCell(select);
   if(r.mixed&&!r.confirmed){const badge=make('span','Mixed intents');badge.className='flag';addCell(badge)}
   else if(r.queue==='review'){const badge=make('span',r.confirmed?'Needs review':cap(r.reason));badge.className='flag';addCell(badge)}
   else addCell(r.confirmed?(r.queue===r.original?'Confirmed':'Corrected'):'Suggested');
  }else addCell('Validated');
  $('records').append(tr);
 }
}
for(const id of ['search','priority','filter'])$(id).oninput=()=>{page=0;draw()};
$('prev').onclick=()=>{page--;draw()};$('more').onclick=()=>{page++;draw()};
async function reset(clear){
 if((clear||rows.some(r=>r.confirmed))&&!await ask(clear?'Start over?':'Return to import?','This discards this review and its corrections. Downloaded files are unchanged.','Continue'))return;
 wipe();try{await api('clear')}catch(e){draw();error(e.message);return}
 error('');rows=[];$('records').replaceChildren();if(clear){files=[];custom.replaceChildren();$('settings').hidden=false;$('settings').open=false;$('addQueue').disabled=false;document.querySelector('[value=triage]').checked=true}
 selection();$('review').hidden=true;$('intro').hidden=false;step(0);document.querySelector('#intro h1').focus();
}
$('reset').onclick=()=>reset(true);$('back').onclick=()=>reset(false);
$('next').onclick=()=>{
 $('scope').textContent='All '+rows.length+' tickets will be included, regardless of filters. '+(triage?'Corrections are applied. Emails stay masked and subjects are excluded.':'Includes only ticket IDs and priorities.');
 const n=rows.filter(flagged).length;
 $('pending').textContent=n?n+(n===1?' ticket needs':' tickets need')+' review. Unresolved tickets will be exported as “review”.':'';
 $('feedback').textContent='';step(2);$('exports').showModal();
};
$('return').onclick=()=>$('exports').close();$('exports').onclose=()=>step(1);
for(const [fmt,label,mime] of [['csv','CSV · Spreadsheet','text/csv'],['json','JSON · Structured data','application/json'],['md','Markdown · Readable table','text/markdown']]){
 const btn=make('button',label);btn.append(make('span','Download ↓'));$('formats').append(btn);
 btn.onclick=async()=>{
  btn.disabled=true;
  try{
   const response=await api('export',{id:batchId,format:fmt,queues:triage?rows.map(r=>flagged(r)?'review':r.queue):[]});
   const url=URL.createObjectURL(new Blob([await response.arrayBuffer()],{type:mime}));
   const a=make('a','');a.href=url;a.download='slipweft-'+(triage?'triage':'audit')+'.'+fmt;a.click();
   setTimeout(()=>URL.revokeObjectURL(url),30000);$('feedback').textContent='Download requested. Check your browser downloads for '+a.download+'.';
  }catch(e){$('feedback').textContent=e.message}
  finally{btn.disabled=false}
 };
}

