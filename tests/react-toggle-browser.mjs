import {chromium} from 'playwright-core';
import assert from 'node:assert/strict';
import Color from 'colorjs.io';
const base=process.argv[2]||'http://localhost:5173';
const browser=await chromium.launch({executablePath:'/usr/bin/google-chrome',headless:true,args:['--no-sandbox']});
const errors=[];
try{
 const page=await browser.newPage();
 page.on('pageerror',error=>errors.push(error.message));
 await page.goto(`${base}/#components`);
 await page.getByRole('textbox',{name:'Find components'}).fill('ToggleButton');
 const collection=page.locator('#component-toggle-buttons');
 assert.ok(await collection.isVisible());
 await collection.getByRole('button',{name:'Pin',exact:true}).click();
 assert.equal(await collection.getByRole('button',{name:'Pin',exact:true}).getAttribute('aria-pressed'),'true');
 await page.goto(`${base}/tests/fixtures/react-toggle.html`);
 const button=name=>page.getByRole('button',{name,exact:true});
 const appearance=b=>b.evaluate(e=>{
  const s=getComputedStyle(e),probe=document.createElement('span');
  probe.style.color='var(--accent-9)';e.append(probe);
  const primary=getComputedStyle(probe).color;probe.remove();
  return {fill:s.backgroundColor,color:s.color,shadow:s.boxShadow,primary};
 });
 for(const mode of ['dark','light']){
  if(mode==='light')await button('Change mode').click();
  for(const accent of ['teal','amber','orange']){
   await page.getByRole('combobox',{name:'Accent'}).selectOption(accent);
   const pin=button('Pin');const off=await appearance(pin);
   await pin.hover();await page.mouse.down();await page.mouse.up();await page.mouse.move(0,0);
   assert.equal(await pin.getAttribute('data-state'),'on');
   assert.equal(await pin.getAttribute('aria-pressed'),'true');
   const on=await appearance(pin);
   assert.equal(on.fill,on.primary);assert.notEqual(on.fill,off.fill);assert.notEqual(on.shadow,off.shadow);
   assert.ok(Color.contrast(new Color(on.color),new Color(on.fill),'WCAG21')>=4.5);
   await button('Focus pin').click();assert.ok(await pin.evaluate(e=>document.activeElement===e));
   await page.keyboard.press('Space');assert.equal(await pin.getAttribute('data-state'),'off');
   await page.keyboard.press('Enter');assert.equal(await pin.getAttribute('data-state'),'on');
   await pin.blur();assert.equal((await appearance(pin)).fill,on.fill);
   const disclosure=button('Properties');await disclosure.click();
   assert.equal(await disclosure.getAttribute('aria-expanded'),'true');
   assert.equal(await disclosure.getAttribute('aria-pressed'),null);
   assert.equal((await appearance(disclosure)).fill,on.fill);
   assert.ok(await page.locator('#properties').isVisible());
   await disclosure.focus();await page.keyboard.press('Space');assert.equal(await page.locator('#properties').isVisible(),false);
   await button('Favorite').click();assert.equal(await pin.getAttribute('data-state'),'off');
   for(const name of ['Disabled off','Disabled on','Loading']){
    const disabled=button(name);assert.ok(await disabled.isDisabled());
    await disabled.evaluate(e=>e.click());
   }
   assert.equal((await appearance(button('Disabled on'))).fill,on.fill);
   for(const size of ['1','2','3','4'])assert.equal((await appearance(button(`Size ${size}`))).fill,on.fill);
  }
 }
 await button('Controlled').click();assert.equal(await button('Controlled').getAttribute('data-state'),'off');
 assert.equal(await page.getByRole('status',{name:'Requests'}).textContent(),'1');
 await button('Cancelled').click();assert.equal(await page.getByRole('status',{name:'Requests'}).textContent(),'1');
 assert.deepEqual(errors,[]);
 console.log('React toggle: discoverability, package exports, six palette/mode contexts, keyboard, ref, controlled state, cancellation, disabled/loading and disclosure checks passed.');
}finally{await browser.close();}
