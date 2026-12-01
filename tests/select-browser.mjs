import {chromium} from 'playwright-core';
import assert from 'node:assert/strict';
const base=process.argv[2]||'http://localhost:5173';
const browser=await chromium.launch({executablePath:'/usr/bin/google-chrome',headless:true,args:['--no-sandbox']});
const errors=[];
try{
 const page=await browser.newPage({viewport:{width:1250,height:950},colorScheme:'dark'});
 page.on('pageerror',error=>errors.push(error.message));
 await page.goto(`${base}/#components`);
 await page.getByRole('textbox',{name:'Find components'}).fill('NativeSelect');
 const select=page.getByRole('combobox',{name:'Native appearance'});
 const appearance=()=>select.evaluate(e=>({value:e.value,light:e.closest('.radix-themes').classList.contains('light'),face:getComputedStyle(e).backgroundColor}));
 assert.equal((await appearance()).light,false);
 await select.click();
 assert.equal(await select.evaluate(e=>e.matches(':open')),true);
 assert.equal(await select.evaluate(e=>getComputedStyle(e).appearance),'base-select');
 await page.getByRole('option',{name:'Light',exact:true}).click();
 const light=await appearance();assert.equal(light.value,'light');assert.equal(light.light,true);
 await select.click();await page.getByRole('option',{name:'Dark',exact:true}).click();
 const dark=await appearance();assert.equal(dark.value,'dark');assert.equal(dark.light,false);assert.notEqual(dark.face,light.face);
 await select.focus();await page.keyboard.press('Space');await page.keyboard.press('Home');await page.keyboard.press('Enter');
 assert.equal((await appearance()).value,'system');assert.equal((await appearance()).light,false);
 await page.emulateMedia({colorScheme:'light'});
 await page.waitForFunction(()=>document.querySelector('.component-stage').classList.contains('light'));
 assert.equal((await appearance()).light,true);
 await select.click();await page.getByRole('option',{name:'Dark',exact:true}).click();
 assert.equal((await appearance()).light,false);
 await select.click();await page.keyboard.press('Home');await page.keyboard.press('Escape');
 assert.equal((await appearance()).value,'dark');
 assert.equal(await select.evaluate(e=>e.matches(':open')),false);
 assert.ok(await select.evaluate(e=>document.activeElement===e));
 await page.getByRole('button',{name:'Switch to light mode'}).click();assert.equal((await appearance()).value,'light');
 await page.getByRole('button',{name:'Switch to dark mode'}).click();assert.equal((await appearance()).value,'dark');
 const themed=page.getByRole('combobox',{name:'Export format'});
 await themed.click();await page.getByRole('option',{name:'Xresources',exact:true}).click();
 assert.ok((await themed.textContent()).includes('Xresources'));
 assert.ok((await page.locator('#component-selects .component-caption').textContent()).includes('xresources'));
 await themed.focus();await page.keyboard.press('Space');
 await page.waitForFunction(()=>document.activeElement?.getAttribute('role')==='option');
 await page.keyboard.press('Home');
 await page.waitForFunction(()=>document.activeElement?.textContent?.trim()==='CSS variables');
 await page.keyboard.press('Enter');
 assert.ok((await themed.textContent()).includes('CSS variables'));
 await themed.click();await page.waitForFunction(()=>document.activeElement?.getAttribute('role')==='option');await page.keyboard.press('End');
 await page.waitForFunction(()=>document.activeElement?.textContent?.trim()==='Xresources');
 assert.equal(await page.getByRole('option',{name:'Editor theme — later'}).getAttribute('aria-disabled'),'true');
 assert.equal(await page.getByRole('option',{name:'Editor theme — later'}).getAttribute('data-highlighted'),null);
 await page.keyboard.press('Escape');assert.ok(await themed.evaluate(e=>document.activeElement===e));
 assert.ok(await page.getByRole('combobox',{name:'Disabled selector',exact:true}).isDisabled());
 const disabled=page.getByRole('combobox',{name:'Disabled native dropdown',exact:true});
 assert.ok(await disabled.isDisabled());await disabled.evaluate(e=>e.click());
 assert.equal(await disabled.evaluate(e=>e.matches(':open')),false);
 for(const width of [1250,390]){
  await page.setViewportSize({width,height:950});
  for(const mode of ['light','dark']){
   await select.selectOption(mode);await select.click();
   const geometry=await select.evaluate(e=>{
    const picker=getComputedStyle(e,'::picker(select)');
    const rows=[...e.options].map(o=>({height:o.getBoundingClientRect().height,outline:getComputedStyle(o).outlineStyle,rect:o.getBoundingClientRect().toJSON()}));
    return {width:e.getBoundingClientRect().width,pickerWidth:parseFloat(picker.width),rows};
   });
   assert.ok(geometry.pickerWidth>=geometry.width-2);
   for(const row of geometry.rows){assert.ok(row.height>=34);assert.equal(row.outline,'none');assert.ok(row.rect.left>=0&&row.rect.right<=width);}
   await page.keyboard.press('Escape');
   await themed.click();
   await page.waitForFunction(()=>getComputedStyle(document.querySelector('[role=listbox]')).opacity==='1');
   const menu=await page.getByRole('listbox').evaluate(e=>({
    box:e.getBoundingClientRect().toJSON(),fill:getComputedStyle(e).backgroundColor,
    rows:[...e.querySelectorAll('[role=option]')].map(o=>({height:o.getBoundingClientRect().height,weight:getComputedStyle(o).fontWeight})),
   }));
   assert.ok(menu.box.left>=0&&menu.box.right<=width);
   assert.notEqual(menu.fill,'rgba(0, 0, 0, 0)');
   for(const row of menu.rows){assert.ok(row.height>=33.9);assert.equal(row.weight,'400');}
   await page.keyboard.press('Escape');
  }
 }
 assert.deepEqual(errors,[]);
 console.log('Native and themed dropdowns: appearance changes, system updates, pointer/keyboard selection, Escape/focus, disabled state and light/dark desktop/mobile picker geometry passed.');
}finally{await browser.close();}
