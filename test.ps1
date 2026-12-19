$ErrorActionPreference='Stop'
. "$PSScriptRoot\src\platform.ps1"
$root=Join-Path $env:TEMP ([guid]::NewGuid().ToString())
$src=Join-Path $root 'SARC0015~f3ad35e1a05a7da0'
$dest=Join-Path $root 'test'
$vault=Join-Path $root 'backup'
[void][IO.Directory]::CreateDirectory("$src\v1")
[void][IO.Directory]::CreateDirectory($dest)
[IO.File]::WriteAllBytes("$src\v1\1",[byte[]]::new(296))
[IO.File]::WriteAllText("$src\v1\0",'ASAVa')
[IO.File]::WriteAllText("$src\v1\manifest",'test')
$a=TransferSlot $src $dest $vault|ConvertFrom-Json
[IO.File]::WriteAllText("$src\v1\0",'ASAVb')
$b=TransferSlot $src $dest $vault|ConvertFrom-Json
if([IO.File]::ReadAllText("$($b.backup)\v1\0") -ne 'ASAVa'){throw 'backup'}
$c=TransferSlot $b.backup $dest $vault|ConvertFrom-Json
if([IO.File]::ReadAllText("$($c.destination)\v1\0") -ne 'ASAVa'){throw 'restore'}
$id='vodka'
$value='1'
$p=Join-Path $root 'options.json'
[IO.File]::WriteAllText($p,'{"runners":{"vodka":{"env":{"X":"keep"},"extraArgs":"-test"}}}')
if((SetWide $p) -ne 'true'){throw 'wide'}
$value='0'
if((SetWide $p) -ne 'false' -or !(Get-Content $p -Raw).Contains('keep')){throw 'reset'}
