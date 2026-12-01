import {useRef,useState} from 'react';
import {createRoot} from 'react-dom/client';
import {Theme,ToggleButton} from '../../packages/react/dist/index.js';
import '../../packages/react/dist/styles.css';

function Fixture(){
 const [pressed,setPressed]=useState(false);
 const [expanded,setExpanded]=useState(false);
 const [requests,setRequests]=useState(0);
 const [mode,setMode]=useState<'light'|'dark'>('dark');
 const [accent,setAccent]=useState<'teal'|'amber'|'orange'>('teal');
 const ref=useRef<HTMLButtonElement>(null);
 return <Theme appearance={mode} accentColor={accent} style={{padding:24}}>
  <button onClick={()=>setMode(mode==='dark'?'light':'dark')}>Change mode</button>
  <select aria-label="Accent" value={accent} onChange={e=>setAccent(e.target.value as typeof accent)}><option>teal</option><option>amber</option><option>orange</option></select>
  <ToggleButton ref={ref} pressed={pressed} onPressedChange={setPressed}>Pin</ToggleButton>
  <button onClick={()=>ref.current?.focus()}>Focus pin</button>
  <ToggleButton expanded={expanded} onExpandedChange={setExpanded} aria-controls="properties">Properties</ToggleButton>
  <div id="properties" hidden={!expanded}>Training properties</div>
  <ToggleButton pressed={pressed} onPressedChange={setPressed} aria-label="Favorite"><span aria-hidden="true">★</span></ToggleButton>
  <ToggleButton pressed={false} onPressedChange={()=>setRequests(n=>n+1)}>Controlled</ToggleButton>
  <ToggleButton pressed={false} onPressedChange={()=>setRequests(n=>n+1)} onClick={e=>e.preventDefault()}>Cancelled</ToggleButton>
  <ToggleButton pressed={false} onPressedChange={()=>setRequests(n=>n+1)} disabled>Disabled off</ToggleButton>
  <ToggleButton pressed onPressedChange={()=>setRequests(n=>n+1)} disabled>Disabled on</ToggleButton>
  <ToggleButton pressed onPressedChange={()=>setRequests(n=>n+1)} loading>Loading</ToggleButton>
  <output aria-label="Requests">{requests}</output>
  {(['1','2','3','4'] as const).map(size=><ToggleButton key={size} size={size} variant="ghost" pressed onPressedChange={()=>{}}>Size {size}</ToggleButton>)}
 </Theme>;
}
createRoot(document.getElementById('root')!).render(<Fixture/>);
