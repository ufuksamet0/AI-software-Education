import {useEffect,useRef} from "react";
import * as monaco from "monaco-editor";
import EditorWorker from "monaco-editor/esm/vs/editor/editor.worker?worker";
import "monaco-editor/min/vs/editor/editor.main.css";
self.MonacoEnvironment={getWorker:()=>new EditorWorker()};
export function CodeEditor({value,onChange,readOnly=false}:{value:string;onChange?:(value:string)=>void;readOnly?:boolean}){
 const host=useRef<HTMLDivElement>(null);
 const editor=useRef<monaco.editor.IStandaloneCodeEditor|null>(null);
 const callback=useRef(onChange); callback.current=onChange;
 useEffect(()=>{if(!host.current)return;const model=monaco.editor.createModel(value,"python");const instance=monaco.editor.create(host.current,{model,readOnly,theme:"vs-dark",automaticLayout:true,minimap:{enabled:false}});editor.current=instance;const subscription=model.onDidChangeContent(()=>{if(!readOnly)callback.current?.(model.getValue());});return()=>{subscription.dispose();instance.dispose();model.dispose();editor.current=null;};},[readOnly]);
 useEffect(()=>{const model=editor.current?.getModel();if(model&&model.getValue()!==value)model.setValue(value);},[value]);
 return <div ref={host} style={{height:440,width:"100%"}}/>;
}
