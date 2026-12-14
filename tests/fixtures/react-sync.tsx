import {useState} from 'react';
import {createRoot} from 'react-dom/client';
import {Theme,SyncButton} from '../../packages/react/dist/index.js';
import '../../packages/react/dist/styles.css';

function Fixture(){
 const [loading,setLoading]=useState(false);
 return <Theme appearance="light">
  <button onClick={()=>setLoading(!loading)}>Toggle work</button>
  <SyncButton loading={loading} aria-label="Sync"/>
 </Theme>;
}
createRoot(document.getElementById('root')!).render(<Fixture/>);
