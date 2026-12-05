import {createRoot} from "react-dom/client";
import {useState} from "react";
import {CodeEditor} from "./CodeEditor";
function App(){const [mode,setMode]=useState<"home"|"learning"|"project">("home");const [code,setCode]=useState("# Write your Python code here\n");return <main><h1>AI Software Education</h1>{mode==="home"?<><button onClick={()=>setMode("learning")}>Start / continue learning</button><button onClick={()=>setMode("project")}>New project</button></>:<><button onClick={()=>setMode("home")}>Back</button><h2>{mode==="learning"?"Learning":"Project"} workspace</h2><p>Prototype — AI and execution not connected.</p><section style={{display:"grid",gridTemplateColumns:"minmax(0,1fr) minmax(0,1fr)",gap:16}}><div><h3>Student</h3><CodeEditor value={code} onChange={setCode}/></div><div><h3>AI demonstration (sample)</h3><CodeEditor readOnly value={'print("Hello, world!")'}/></div></section></>}</main>}
createRoot(document.getElementById("root")!).render(<App/>);
