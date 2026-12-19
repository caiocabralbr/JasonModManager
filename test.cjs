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
