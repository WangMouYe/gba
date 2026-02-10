@echo off
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat" x64 >nul 2>&1
set PATH=C:\Users\57653\.cargo\bin;%PATH%
cd /d "D:\PycharmProjects\python-p\agent-demo\gba"
cargo clean
cargo check 2>&1
