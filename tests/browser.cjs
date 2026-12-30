// Optional browser test. Run from a scratch folder with playwright-core and Edge.
const {chromium}=require('playwright-core'),assert=require('node:assert/strict'),fs=require('fs'),cp=require('child_process'),path=require('path'),{once}=require('events');
(async()=>{
 const app=cp.spawn(path.resolve(process.argv[2]),['--serve'],{windowsHide:true});
 const done=once(app,'exit');
 const url=String((await once(app.stdout,'data'))[0]).trim();
 assert.match(url,/^http:\/\/127\.0\.0\.1:\d+\/#/);
 const origin=new URL(url).origin;
 const browser=await chromium.launch({channel:'msedge',headless:true,args:['--disable-background-networking','--no-first-run']});
 try{
 const p=await browser.newPage({viewport:{width:1366,height:850},acceptDownloads:true});
 const errors=[];p.on('pageerror',e=>errors.push(e.message));
 p.setDefaultTimeout(4500);
 const click=id=>p.locator('#'+id).click();
 const shot=name=>p.screenshot({path:name+'.png',fullPage:!['export','correct','filtered'].includes(name)});
 const download=async(selector)=>{
 const d=p.waitForEvent('download');await p.locator(selector).click();return fs.readFileSync(await (await d).path(),'utf8')};
 await p.goto(url);
 await shot('import');await p.setViewportSize({width:1366,height:850});
 await click('sample');await p.waitForSelector('#records tr');
 assert.equal(await p.locator('#records tr').count(),8);
 assert.equal(await p.locator('#records .flag').count(),2);
 assert.equal(await p.locator('.subject').count(),0);
 await shot('review');
 await p.selectOption('#filter','flag');assert.equal(await p.locator('#records tr').count(),2);
 await shot('filtered');await p.selectOption('[aria-label="Queue for T05"]','billing');await p.selectOption('#filter','');
 await p.fill('#search','T05');assert.equal(await p.locator('#records tr').count(),1);
 await p.fill('#search',''); await shot('correct');
 await click('next');await shot('export');
 for(let i=1;i<4;i++){
 const text=await download('#formats button:nth-child('+i+')');
 assert(text.includes('billing')&&!text.includes('@')&&!text.includes('Refund'));
 if(i===2){const data=JSON.parse(text);assert.equal(data.length,8);assert.equal(data[4].queue,'billing');assert.equal(data[4].email,'[redacted]')}
 }
 console.log('sample, review, corrections, downloads passed');
 await click('return');await click('reset');await click('yes');
 await click('how');assert(await p.isVisible('#help'));await p.keyboard.press('Escape');
 assert((await download('.hint a')).includes('id,priority,email,subject'));
 await p.setViewportSize({width:390,height:844});await shot('mobile');
 const check=async()=>assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
 await check();
 const upload=async(name,text)=>p.setInputFiles('#picker',{name,mimeType:'text/plain',buffer:Buffer.from(text)});
 await upload('empty.csv','');await p.waitForSelector('#error');
 await upload('broken.csv','id,priority\n1,"missing');await click('run');await p.waitForSelector('#error');assert((await p.innerText('#error')).includes('quoted'));
 await p.locator('#files button').click();
 await upload('ticket.csv','id,priority,email,subject\nX01,low,private@example.invalid,"reset <script>bad()</script>"');
 await p.setInputFiles('#picker',['01.csv','02.md','03.txt'].map(n=>path.resolve(process.argv[3],n)));
 await click('run');await p.waitForSelector('#records tr');assert.equal(await p.locator('#records tr').count(),9);
 await check();await shot('mobile-review');
 await click('next');const text=await download('#formats button:nth-child(2)');assert(!text.includes('private')&&!text.includes('script'));assert.equal(JSON.parse(text)[0].queue,'access');
 assert.equal(JSON.parse(text)[5].queue,'review');
 await click('return');await click('reset');await click('yes');
 await p.check('[value=audit]');
 const transfer=await p.evaluateHandle(()=>{const dt=new DataTransfer();dt.items.add(new File(['id: A1\npriority: high'],'audit.txt'));return dt});
 await p.dispatchEvent('#drop','drop',{dataTransfer:transfer});await click('run');await p.waitForSelector('#records tr');await click('next');
 assert.deepEqual(JSON.parse(await download('#formats button:nth-child(2)')),[{id:'A1',priority:'high'}]);await click('return');
 console.log('example, real imports, invalid/empty, responsive, audit passed');
 await click('reset');await click('yes');
 await p.locator('#settings summary').click();await click('addQueue');
 const queue=p.getByLabel('Queue name'), phrases=p.getByLabel('Routing phrases');
 await queue.fill('billing');await phrases.fill('exchange, تبديل, tabdeel');
 await upload('local.csv','id,priority,email,subject\nU1,high,x@example.invalid,تبديل PRIVATE-11 <script>test</script>\nU2,normal,b@example.invalid,refund مع الشحنة\nU3,low,c@example.invalid,7esaby ma2fool');
 await click('run');await p.waitForSelector('#error');assert((await p.innerText('#error')).includes('unique'));
 await queue.fill('returns');await phrases.fill('invoice');await click('run');await p.waitForFunction(()=>document.querySelector('#error').textContent.includes('Duplicate routing'));
 await phrases.fill('exchange, تبديل, tabdeel');
 const first=p.waitForResponse(r=>r.url().endsWith('/process')&&r.ok());
 await click('run');assert(!(await (await first).text()).includes('PRIVATE-11'));
 await p.waitForSelector('#records tr');
 assert.equal(await p.inputValue('[aria-label="Queue for U1"]'),'returns');
 assert.equal(await p.inputValue('[aria-label="Queue for U2"]'),'review');
 assert.equal(await p.inputValue('[aria-label="Queue for U3"]'),'access');
 await click('back');await p.check('#preview');await click('run');
 await p.waitForSelector('.subject');await shot('preview-mobile');assert((await p.innerText('#records')).includes('PRIVATE-11'));await check();
 assert.equal(await p.locator('#records script').count(),0);
 await click('next');
 for(let i=1;i<=3;i++){
  const out=await download('#formats button:nth-child('+i+')');
  assert(out.includes('returns')&&!out.includes('PRIVATE-11')&&!out.includes('example.invalid')&&!out.includes('تبديل'));
 }
 await click('return');await click('back');await p.waitForSelector('#intro');
 const wiped=async()=>{assert(!await p.isChecked('#preview'));assert(!await p.locator('.subject').count());assert(!(await p.content()).includes('PRIVATE-11'))};
 await wiped();await p.check('#preview');await click('run');await p.waitForSelector('.subject');
 await click('reset');await click('yes');await p.waitForSelector('#intro');await wiped();
 assert.equal(await p.locator('#custom fieldset').count(),0);
 if(!await p.isVisible('#preview'))await p.locator('#settings summary').click();
 await p.check('#preview');await click('sample');await p.waitForSelector('.subject');
 await p.reload();await p.waitForSelector('#intro');await wiped();
 if(!await p.isVisible('#preview'))await p.locator('#settings summary').click();
 await p.check('#preview');await click('sample');await p.waitForSelector('.subject');
 console.log('custom queues, multilingual, opt-in, redaction, back/reset/reload passed');
 const headers={'Content-Type':'application/json','X-Slipweft':new URL(url).hash.slice(1),Origin:origin};
 for(const override of [{Origin:'https://example.org'},{'X-Slipweft':'wrong'}])assert.equal((await fetch(origin+'/quit',{method:'POST',headers:{...headers,...override,Connection:'close'},body:'{}'})).status,403);
 assert.equal((await fetch(origin+'/arbitrary')).status,403);
 await click('exit');await click('yes');await p.waitForSelector('text=Slipweft is closed');
 assert.equal(await p.locator('.subject').count(),0);assert.equal((await done)[0],0);assert.deepEqual(errors,[]);console.log('origin, key, route and graceful quit passed');
 }finally{await browser.close();if(app.exitCode===null)app.kill()}
})().catch(e=>{console.error(e.message);process.exit(1)})
