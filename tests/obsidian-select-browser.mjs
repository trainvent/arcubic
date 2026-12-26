import {chromium} from 'playwright-core';
import {readFileSync} from 'node:fs';
import {parseArgs} from 'node:util';
import assert from 'node:assert/strict';
import Color from 'colorjs.io';
const {values}=parseArgs({options:{'native-css':{type:'string'},'plugin-css':{type:'string'}}});
if(!values['native-css'])throw Error('Pass --native-css /path/to/Obsidian/app.css.');
const native=readFileSync(values['native-css'],'utf8');
const plugin=values['plugin-css']?readFileSync(values['plugin-css'],'utf8'):'';
const theme=readFileSync(new URL('../theme.css',import.meta.url),'utf8');
const fixture=readFileSync(new URL('fixtures/obsidian-selects.html',import.meta.url),'utf8');
const browser=await chromium.launch({executablePath:'/usr/bin/google-chrome',headless:true,args:['--no-sandbox']});
let contexts=0;
try{
 for(const mode of ['light','dark'])for(const order of ['before','after'])for(const width of [1100,390]){
  const page=await browser.newPage({viewport:{width,height:700},reducedMotion:'reduce'});
  await page.setContent(`<style>${native}</style>${order==='before'?`<style>${plugin}</style>`:''}<style>${theme}</style>${order==='after'?`<style>${plugin}</style>`:''}<style>body{padding:24px;overflow:auto}</style><body class="theme-${mode}">${fixture}</body>`);
  const select=page.getByRole('combobox',{name:'Date range'});
  for(const field of await page.getByRole('combobox').all()){
   const indicator=await field.evaluate(e=>({appearance:getComputedStyle(e).appearance,image:getComputedStyle(e).backgroundImage}));
   assert.equal(indicator.appearance,'base-select');
   assert.equal(indicator.image,'none','Enhanced selects must not also paint the Obsidian background arrow');
  }
  const themes=page.getByRole('combobox',{name:'Theme',exact:true});
  await page.evaluate(()=>document.fonts.ready);
  // Obsidian supplies whole-pixel widths even when a label needs a fraction more.
  for(const [name,fittedWidth] of [['Arcubic Dev',116],['Azulejo Brutalism',149]]){
   await themes.selectOption({label:name});
   const fits=await themes.evaluate((field,pixels)=>{
    field.style.setProperty('--dropdown-fitted-width',pixels+'px');
    return field.scrollHeight<=field.clientHeight && field.scrollWidth<=field.clientWidth+1;
   },fittedWidth);
   assert.ok(fits,`${name} must fit on one line at ${fittedWidth}px`);
  }
  await select.evaluate(e=>e.addEventListener('change',()=>e.dataset.changed=e.value));
  await select.click();
  const appearance=await select.evaluate(e=>({open:e.matches(':open'),appearance:getComputedStyle(e).appearance,rows:[...e.options].map(o=>{
   const s=getComputedStyle(o);return {value:o.value,fill:s.backgroundColor,color:s.color,check:getComputedStyle(o,'::checkmark').color,rect:o.getBoundingClientRect().toJSON()};
  })}));
  assert.ok(appearance.open);assert.equal(appearance.appearance,'base-select');
  for(const row of appearance.rows){
   assert.ok(row.rect.height>=34);assert.ok(row.rect.left>=0&&row.rect.right<=width);
   if(row.value!=='unavailable')assert.ok(Color.contrast(new Color(row.color),new Color(row.fill),'WCAG21')>=4.5);
  }
  await page.getByRole('option',{name:'Letzte 30 Tage',exact:true}).click();
  assert.equal(await select.inputValue(),'30');assert.equal(await select.getAttribute('data-changed'),'30');
  await select.focus();await page.keyboard.press('Space');await page.keyboard.press('End');await page.keyboard.press('Enter');
  assert.equal(await select.inputValue(),'all');
  await select.click();await page.keyboard.press('Home');await page.keyboard.press('Escape');
  assert.equal(await select.inputValue(),'all');assert.ok(await select.evaluate(e=>document.activeElement===e));
  assert.ok(await page.getByRole('combobox',{name:'Disabled',exact:true}).isDisabled());
  contexts++;await page.close();
 }
}finally{await browser.close();}
console.log(`Obsidian native dropdown: ${contexts} mode/cascade/viewport contexts passed, with pointer/keyboard events, disabled options, contrast and focus restoration.`);
