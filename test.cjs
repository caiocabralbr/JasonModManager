const fs=require('fs'),vm=require('vm'),assert=require('node:assert/strict')
const html=fs.readFileSync('src/index.html','utf8'),s=html.split('<script>')[1].split('</script>')[0]
new vm.Script(s)
const results={},message={},ctx={db:{items:[]},rules:{},feed:null,installed:()=>false,foundFor:()=>[],rid:()=> 'vodka',action:()=>{},esc:String,btn:()=>'',link:()=>'', $:id=>({results,message,runner:{selectedOptions:[{text:'VODKA'}]}}[id])}
vm.runInNewContext(s.slice(s.indexOf('const cores='),s.indexOf('function sources()')),ctx)
ctx.dependencies('')
assert.match(results.innerHTML,/VISE/)
assert.match(results.innerHTML,/ViceHook/)
assert.match(results.innerHTML,/ViceMenu/)
ctx.dependencies('ViceMenu')
assert.match(message.textContent,/^1 /)
assert.match(ctx.rating({works:[{build:'vodka',yes:3,n:4}]}),/75%/)
assert.equal(vm.runInNewContext("cleanRepo('https://github.com/owner/repo.git/releases')",ctx),'owner/repo')

const nodes={}
const get=id=>nodes[id]??={value:'',selectedIndex:0,selectedOptions:[{text:'VODKA'}],style:{},options:[],querySelector:()=>null,querySelectorAll:()=>[]}
const box={document:{getElementById:get,addEventListener(){}},window:{},location:{hash:'#mock'},setInterval(){},fetch:()=>new Promise(()=>{})}
vm.runInNewContext(s,box)
vm.runInNewContext("db={items:[],profiles:[],external:[],other:[],selected:'vodka'};inventory=[];tab='Dependências';render()",box)
assert.match(get('results').innerHTML,/ViceHook/)
vm.runInNewContext("tab='Runners';render()",box)
assert.match(get('results').innerHTML,/Ultrawide/)
vm.runInNewContext("tab='Saves';render()",box)
assert.match(get('results').innerHTML,/37%/)

vm.runInNewContext("tab='Novidades'; render()",box)
assert.match(get('message').innerHTML,/LibertyCity/)
assert.match(get('results').innerHTML,/Ver detalhes e baixar/)
