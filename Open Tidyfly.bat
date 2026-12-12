@echo off
cd /d "%~dp0"
where py >nul 2>nul && (py -3 sorter.py) || (python sorter.py)
pause
