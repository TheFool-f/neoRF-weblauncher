
## Development Log
- 2026.12.5 
    - 编写了服务器的启动、输出捕获 管道配置
    - 编写了result<t,e>格式限制
    - 学习到json等库的使用
    - 学习到函数生存周期与管道take后进入spawn独立计算生存时间（异步）
    - 学习到“异步概念”，构思了后续此项目开发的大体技术脉络（异步定时任务与缓存更新）
    - 学习到从exe可执行文件路径倒推到项目中的jar文件地址，用于保证项目可移植性
    - 学到关于结构体的提前声明（全局？局部？为什么穿透了函数）
- 2026.12.6
    - 配置了服务器activate，状态获取，stop三个接口
    - 处理好了stdin的数据共享问题
    - 写好了sendcommand，等待功能扩展
    - 【done】现有bug：result格式中不识别当前error的格式，需要全部调整
- 2026.12.8
    - 解决了路由需要的http-error格式问题，将result格式中的box添加外层封装，保证前端和后端都能拿到合适报错。
    - 三个管道添加到了共享的serverstat中
    - 补充注释：stdtx用于接收命令队列，然后依次发送到stdin中

## NOTE
1. async fn异步函数：

过程中通过自主添加await来主动让出当前线程主动权
谁先完成任务，就先进入就绪队列来完成后续任务






python
后端：flask django fastapi websocket restfulapi规范

页面与前端：tkinter 
web : css/js/html django-template  简易php-webserver开发 面包屑导航

爬虫： requests bs4 selenium  

数据库与数据结构化：mysql sqlite json csv  docx2pdf base编码

ai: agent workflow langchain rag prompt tool-calling mcp skill ollama tts-api语音合成 各厂api调用配置 deepseek-harness

自动化： 影刀 selenium pyautogui   pydirectinput pynput win32api win32con ctypes keyboard库 

开发技术：threading 多线程 async异步 

git协作开发

github个人主页


嵌入式：stm32/esp32 所有类型传感器与执行器 mqtt Bluetooth wifi mixio物联网 



linux系统：ubuntu/arch 常态化使用

rust 
后端：axum 




