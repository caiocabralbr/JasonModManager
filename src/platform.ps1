$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.Encoding]::UTF8
$local=Join-Path $env:USERPROFILE 'AppData\Local'
$app=Join-Path $local 'AmericasLauncher'
$id=$env:JMM_ID
$value=$env:JMM_VALUE
$action=$env:JMM_ACTION
function Result($obj){ConvertTo-Json -InputObject $obj -Depth 8 -Compress}
function EnsureClosed {
 if(Get-Process vodka,larp,victory,minixs,darner,foxhound,revictory -ErrorAction SilentlyContinue){throw 'Feche o jogo primeiro.'}
}
function IsPlain($dir){
 $p=Get-Item -LiteralPath $dir -Force
 while($null -ne $p){
 if($p.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Link de arquivos recusado.'}
 $p=$p.Parent
 }
}
function ReadSlot($slot){
 IsPlain $slot
 if((Split-Path $slot -Leaf) -notmatch '^SARC\d{4}~[a-f0-9]{16}$'){throw 'Selecione a pasta SARC completa.'}
 $versions=@(Get-ChildItem -LiteralPath $slot -Force)
 if(!$versions.Count -or $versions.Count -gt 64){throw 'Versões inválidas.'}
 $latest=-1
 foreach($v in $versions){
 if(!$v.PSIsContainer -or $v.Name -notmatch '^v(\d+)$'){throw 'Versão inválida.'}
 $number=[int]$Matches[1]
 IsPlain $v.FullName
 foreach($f in Get-ChildItem -LiteralPath $v.FullName -Force){
 if($f.PSIsContainer -or $f.Name -notin @('0','1','blobs','manifest') -or $f.Length -gt 8388608 -or ($f.Attributes -band 1024)){throw 'Arquivo inesperado no save.'}
 }
 if(!(Test-Path -LiteralPath (Join-Path $v.FullName 'manifest') -PathType Leaf)){throw 'Manifesto ausente.'}
 $data=[IO.File]::ReadAllBytes((Join-Path $v.FullName '0'))
 $meta=[IO.File]::ReadAllBytes((Join-Path $v.FullName '1'))
 if([Text.Encoding]::ASCII.GetString($data,0,4) -ne 'ASAV' -or $meta.Length -lt 38){throw 'Formato de save incompatível.'}
 if($number -gt $latest){
 $latest=$number
 $title=[Text.Encoding]::Unicode.GetString($meta,36,[Math]::Min(200,$meta.Length-36)).Split([char]0)[0]
 $date=$v.LastWriteTime.ToString('yyyy-MM-dd HH:mm')
 }
 }
 return @{path=$slot;slot=(Split-Path $slot -Leaf);title=$title;date=$date}
}
function TransferSlot($source,$root,$vault){
 if($source -notmatch '^[a-zA-Z]:\\' -or $source.Contains('..')){throw 'Selecione uma pasta SARC local.'}
 $source=(Get-Item -LiteralPath $source).FullName
 $root=(Get-Item -LiteralPath $root).FullName
 $s=ReadSlot $source
 IsPlain $root
 $dest=Join-Path $root $s.slot
 if([IO.Path]::GetFullPath($source).TrimEnd('\') -eq [IO.Path]::GetFullPath($dest)){throw 'Origem igual ao destino.'}
 $uid=[guid]::NewGuid().ToString()
 $temp=Join-Path $root ('.jmm-'+$uid)
 [void][IO.Directory]::CreateDirectory($temp)
 $stage=Join-Path $temp $s.slot
 Copy-Item -LiteralPath $source -Destination $stage -Recurse -Force
 $null=ReadSlot $stage
 foreach($f in Get-ChildItem -LiteralPath $stage -Recurse -File -Force){
 $orig=Join-Path (Join-Path $source $f.Directory.Name) $f.Name
 if((Get-FileHash -LiteralPath $orig).Hash -ne (Get-FileHash -LiteralPath $f.FullName).Hash){throw 'Falha de verificação.'}
 }
 $backup=$null
 if(Test-Path -LiteralPath $dest){
 $null=ReadSlot $dest
 $dir=Join-Path $vault $uid
 [void][IO.Directory]::CreateDirectory($dir)
 IsPlain $dir
 $backup=Join-Path $dir $s.slot
 [IO.Directory]::Move($dest,$backup)
 }
 try{[IO.Directory]::Move($stage,$dest)}catch{if($backup){[IO.Directory]::Move($backup,$dest)};throw}
 [IO.Directory]::Delete($temp)
 Result @{backup=$backup;destination=$dest}
}
function SetWide($p){
 if($id -notin @('vodka','vodka-rdna') -or $value -notin @('','0','1',$null)){throw 'Opção inválida.'}
 $j=if(Test-Path -LiteralPath $p){Get-Content -LiteralPath $p -Raw -Encoding UTF8|ConvertFrom-Json}else{[pscustomobject]@{}}
 if(!$j.runners){$j|Add-Member runners ([pscustomobject]@{}) -Force}
 if(!$j.runners.$id){$j.runners|Add-Member $id ([pscustomobject]@{extraArgs=''}) -Force}
 $r=$j.runners.$id
 if(!$r.env){$r|Add-Member env ([pscustomobject]@{}) -Force}
 if($value){
 $r.env|Add-Member LARP_ULTRAWIDE $value -Force
 $tmp=$p+'.'+[guid]::NewGuid().ToString()
 [IO.File]::WriteAllText($tmp,($j|ConvertTo-Json -Depth 80))
 if(Test-Path -LiteralPath $p){[IO.File]::Replace($tmp,$p,$tmp+'.bak')}else{[IO.File]::Move($tmp,$p)}
 }
 Result ($r.env.LARP_ULTRAWIDE -eq '1')
}
switch($action){
 'wide'{SetWide (Join-Path $app 'launch-options.json')}
 'launcher'{
 $exe=$value
 if((Split-Path $exe -Leaf) -ne 'AmericasLauncher.exe' -or !(Test-Path -LiteralPath $exe -PathType Leaf)){throw 'Localize AmericasLauncher.exe'}
 $p=Get-Process AmericasLauncher -ErrorAction SilentlyContinue|Where-Object Path -eq $exe|Select-Object -First 1
 if($p -and $p.MainWindowHandle){[void](New-Object -ComObject WScript.Shell).AppActivate($p.Id)}else{Start-Process -FilePath $exe -WorkingDirectory (Split-Path $exe -Parent)}
 Result $true
 }
 {$_ -in @('saves','transfer')}{
 $roots=@{};$slots=@()
 $vault=Join-Path $local 'JasonModManager\Backups'
 foreach($base in @($local,(Join-Path $env:USERPROFILE 'AppData\Roaming'))){
 foreach($d in Get-ChildItem -LiteralPath $base -Directory|Where-Object Name -Match 'larp|vodka|victory|foxhound|darner|minixs'){
 foreach($profile in Get-ChildItem -Path (Join-Path $d.FullName 'data\7952987A\saves\*\*7952987a') -Directory -ErrorAction SilentlyContinue){
 $label=$d.Name+' · '+(Split-Path $base -Leaf)+' · '+$profile.Parent.Name
 $roots[$label]=$profile.FullName
 }}}
 if($action -eq 'transfer'){
 EnsureClosed
 if(!$roots.ContainsKey($value)){throw 'Destino não encontrado.'}
 TransferSlot $id $roots[$value] $vault
 }else{
 foreach($key in $roots.Keys){
 foreach($folder in Get-ChildItem -LiteralPath $roots[$key] -Directory -Filter 'SARC*'){
 try{$s=ReadSlot $folder.FullName;$s.runner=$key;$slots+=$s}catch{}
 }}
 foreach($folder in Get-ChildItem -Path (Join-Path $vault '*\SARC*') -Directory -ErrorAction SilentlyContinue){
 try{$s=ReadSlot $folder.FullName;$s.runner='Backup';$slots+=$s}catch{}
 }
 Result @{roots=@($roots.Keys|Sort-Object);slots=@($slots|Sort-Object date -Descending)}
 }
 }
}