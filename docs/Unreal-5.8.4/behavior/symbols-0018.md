# Записи 17001–18000

[По модулям](README.md) · [Предыдущий том](symbols-0017.md) · [Следующий том](symbols-0019.md)

<a id="sym-17001"></a>

## AddClient

Source/Programs/Shared/EpicGames.UBA/IServer.cs, строка 40 · method

```
AddClient(string ip, int port, string crypto = "")
```

Явное объявление · строки 40–40

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17002"></a>

## SetClientsConfig

Source/Programs/Shared/EpicGames.UBA/IServer.cs, строка 46 · method

```
SetClientsConfig(IConfig config)
```

Явное объявление · строки 46–46

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17003"></a>

## CreateServer

Source/Programs/Shared/EpicGames.UBA/IServer.cs, строка 56 · method

```
CreateServer(int maxWorkers, int sendSize, ILogger logger, bool useQuic)
```

AST · строки 56–59

```
58 Возвращает new ServerImpl(maxWorkers, sendSize, logger, useQuic)
```

<a id="sym-17004"></a>

## CreateNullServer

Source/Programs/Shared/EpicGames.UBA/IServer.cs, строка 64 · method

```
CreateNullServer()
```

AST · строки 64–64

```
64 Результат выражения — new NullServer()
```

<a id="sym-17005"></a>

## SessionServerCreateInfo

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 21 · method

```
SessionServerCreateInfo(string rootDirectory, string traceOutputFile, bool disableCustomAllocator, bool launchVisualizer, bool resetCas, bool writeToDisk, bool detailedTrace, bool allowWaitOnMem, bool allowKillOnMem, bool storeObjFilesCompressed)
```

Комментарий исходника

```
<summary>
Information needed to create a session server
</summary>
<param name="rootDirectory">Root directory to store content addressable data</param>
<param name="traceOutputFile">Path to a trace file that records the build</param>
<param name="disableCustomAllocator">If the custom allocator should be disabled</param>
<param name="launchVisualizer">If the visualizer should be launched</param>
<param name="resetCas">If the content addressable storage should be reset</param>
<param name="writeToDisk">If intermediate/output files should be written to disk</param>
<param name="detailedTrace">More detailed trace information</param>
<param name="allowWaitOnMem">Wait for memory before starting new processes</param>
<param name="allowKillOnMem">Kill processes when close to run out of memory</param>
<param name="storeObjFilesCompressed">Store .obj files compressed on disk</param>
```

<a id="sym-17006"></a>

## CreateSessionServerCreateInfo

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 87 · method

```
CreateSessionServerCreateInfo(IStorageServer storage, IServer client, ILogger logger, SessionServerCreateInfo info)
```

AST · строки 87–90

```
89 Возвращает new SessionServerCreateInfoImpl(storage, client, logger, info)
```

<a id="sym-17007"></a>

## RemoteProcessSlotAvailableEventArgs

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 97 · method

```
RemoteProcessSlotAvailableEventArgs(bool isCrossArchitecture)
```

Комментарий исходника

```
<summary>
Event args for remote process slot available event
</summary>
<param name="isCrossArchitecture">Is true if the available remote process slot is on a cross architecture machine</param>
```

<a id="sym-17008"></a>

## RemoteProcessReturnedEventArgs

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 109 · method

```
RemoteProcessReturnedEventArgs(IProcess process)
```

Комментарий исходника

```
<summary>
Event args for remote process returned event
</summary>
<param name="process">The process being returned</param>
```

<a id="sym-17009"></a>

## RemoteProcessSlotAvailableEventHandler

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 128 · method

```
RemoteProcessSlotAvailableEventHandler(object sender, RemoteProcessSlotAvailableEventArgs e)
```

Явное объявление · строки 128–128

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17010"></a>

## RemoteProcessReturnedEventHandler

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 135 · method

```
RemoteProcessReturnedEventHandler(object sender, RemoteProcessReturnedEventArgs e)
```

Явное объявление · строки 135–135

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17011"></a>

## AddInfo

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 150 · method

```
AddInfo(string info)
```

Явное объявление · строки 150–150

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17012"></a>

## DisableRemoteExecution

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 156 · method

```
DisableRemoteExecution()
```

Явное объявление · строки 156–156

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17013"></a>

## DisableRemoteExecutionOnAgent

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 161 · method

```
DisableRemoteExecutionOnAgent(string agentName)
```

Явное объявление · строки 161–161

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17014"></a>

## SetMaxRemoteProcessCount

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 167 · method

```
SetMaxRemoteProcessCount(uint count)
```

Явное объявление · строки 167–167

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17015"></a>

## RunProcess

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 177 · method

```
RunProcess(ProcessStartInfo info, bool async, IProcess.ExitedEventHandler? exitedEventHandler, bool enableDetour)
```

Явное объявление · строки 177–177

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17016"></a>

## RunProcessRemote

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 189 · method

```
RunProcessRemote(ProcessStartInfo info, IProcess.ExitedEventHandler? exitedEventHandler, double weight = 1.0, byte[]? knownInputs = null, uint knownInputsCount = 0, bool canExecuteCrossArchitecture = false)
```

Явное объявление · строки 189–189

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17017"></a>

## RegisterRoots

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 197 · method

```
RegisterRoots(byte[] rootsData, uint rootsDataSize)
```

Явное объявление · строки 197–197

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17018"></a>

## RefreshDirectories

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 203 · method

```
RefreshDirectories(params string[] directories)
```

Явное объявление · строки 203–203

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17019"></a>

## RegisterNewFiles

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 209 · method

```
RegisterNewFiles(params string[] files)
```

Явное объявление · строки 209–209

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17020"></a>

## RegisterVirtualFile

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 218 · method

```
RegisterVirtualFile(string name, string sourceFile, ulong sourceOffset, ulong sourceSize)
```

Явное объявление · строки 218–218

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17021"></a>

## BeginExternalProcess

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 225 · method

```
BeginExternalProcess(string description)
```

Явное объявление · строки 225–225

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17022"></a>

## EndExternalProcess

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 232 · method

```
EndExternalProcess(uint id, uint exitCode)
```

Явное объявление · строки 232–232

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17023"></a>

## UpdateProgress

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 240 · method

```
UpdateProgress(uint processesTotal, uint processesDone, uint errorCount)
```

Явное объявление · строки 240–240

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17024"></a>

## SetCustomCasKeyFromTrackedInputs

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 248 · method

```
SetCustomCasKeyFromTrackedInputs(string file, string workingDirectory, IProcess process)
```

Явное объявление · строки 248–248

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17025"></a>

## CancelAll

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 253 · method

```
CancelAll()
```

Явное объявление · строки 253–253

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17026"></a>

## PrintSummary

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 258 · method

```
PrintSummary()
```

Явное объявление · строки 258–258

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17027"></a>

## GetTrace

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 263 · method

```
GetTrace()
```

Явное объявление · строки 263–263

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17028"></a>

## CreateSessionServer

Source/Programs/Shared/EpicGames.UBA/ISessionServer.cs, строка 270 · method

```
CreateSessionServer(ISessionServerCreateInfo info)
```

AST · строки 270–273

```
272 Возвращает new SessionServerImpl(info)
```

<a id="sym-17029"></a>

## StorageServerCreateInfo

Source/Programs/Shared/EpicGames.UBA/IStorageServer.cs, строка 14 · method

```
StorageServerCreateInfo(string rootDirectory, ulong capacityBytes, bool storeCompressed, string zone)
```

Комментарий исходника

```
<summary>
Information needed to create a storage server
</summary>
<param name="rootDirectory">The root directory for the storage</param>
<param name="capacityBytes">The capacity of the storage in bytes</param>
<param name="storeCompressed">If the storage should be stored as compressed</param>
<param name="zone">The geographical zone this machine belongs to. Can be empty</param>
```

<a id="sym-17030"></a>

## SaveCasTable

Source/Programs/Shared/EpicGames.UBA/IStorageServer.cs, строка 45 · method

```
SaveCasTable()
```

Явное объявление · строки 45–45

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17031"></a>

## RegisterDisallowedPath

Source/Programs/Shared/EpicGames.UBA/IStorageServer.cs, строка 50 · method

```
RegisterDisallowedPath(string path)
```

Явное объявление · строки 50–50

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17032"></a>

## PreloadCasTable

Source/Programs/Shared/EpicGames.UBA/IStorageServer.cs, строка 55 · method

```
PreloadCasTable()
```

Явное объявление · строки 55–55

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17033"></a>

## CreateStorageServer

Source/Programs/Shared/EpicGames.UBA/IStorageServer.cs, строка 64 · method

```
CreateStorageServer(IServer server, ILogger logger, StorageServerCreateInfo info)
```

AST · строки 64–67

```
66 Возвращает new StorageServerImpl(server, logger, info)
```

<a id="sym-17034"></a>

## TaskBegin

Source/Programs/Shared/EpicGames.UBA/ITrace.cs, строка 23 · method

```
TaskBegin(string description, string details)
```

Явное объявление · строки 23–23

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17035"></a>

## TaskHint

Source/Programs/Shared/EpicGames.UBA/ITrace.cs, строка 30 · method

```
TaskHint(uint taskId, string hint)
```

Явное объявление · строки 30–30

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17036"></a>

## TaskEnd

Source/Programs/Shared/EpicGames.UBA/ITrace.cs, строка 36 · method

```
TaskEnd(uint taskId)
```

Явное объявление · строки 36–36

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17037"></a>

## UpdateStatus

Source/Programs/Shared/EpicGames.UBA/ITrace.cs, строка 46 · method

```
UpdateStatus(uint statusRow, uint statusColumn, string statusText, LogEntryType statusType, string? statusLink = null)
```

Явное объявление · строки 46–46

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17038"></a>

## Create

Source/Programs/Shared/EpicGames.UBA/ITrace.cs, строка 55 · method

```
Create(string? name = null, string? traceFile = null, bool makeGlobal = false, string? channel = "Default")
```

AST · строки 55–69

```
57 Если name != null
59   Защищённый блок — try
61     Возвращает new TraceImpl(name, traceFile, makeGlobal, channel)
63     Обработчик исключения — catch
68 Возвращает new TraceNull()
```

<a id="sym-17039"></a>

## TraceTaskScope

Source/Programs/Shared/EpicGames.UBA/ITrace.cs, строка 91 · method

```
TraceTaskScope(ITrace trace, string description, string details)
```

Границы Ctags · строки 91–95

```
93 Записывает в _trace значение trace
94 Записывает в _taskId значение trace.TaskBegin(description, details)
```

<a id="sym-17040"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/ITrace.cs, строка 100 · method

```
Dispose()
```

AST · строки 100–103

```
102 Вызывает _trace.TaskEnd(_taskId)
```

<a id="sym-17041"></a>

## ExitCallback

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 16 · method

```
ExitCallback(nint userData, nint handle)
```

Явное объявление · строки 16–16

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17042"></a>

## ProcessStartInfo_Create2

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 20 · method

```
ProcessStartInfo_Create2(string application, string arguments, string workingDir, string description, uint priorityClass, ulong rootsHandle, byte trackInputs, string logFile, ExitCallback? exit)
```

Явное объявление · строки 20–20

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17043"></a>

## ProcessStartInfo_Destroy

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 23 · method

```
ProcessStartInfo_Destroy(nint server)
```

Явное объявление · строки 23–23

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17044"></a>

## CacheClient_Create

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 26 · method

```
CacheClient_Create(nint session, byte reportMissReason, string crypto, string hint)
```

Явное объявление · строки 26–26

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17045"></a>

## CacheClient_Connect

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 29 · method

```
CacheClient_Connect(nint cacheClient, string host, int port)
```

Явное объявление · строки 29–29

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17046"></a>

## CacheClient_Disconnect

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 32 · method

```
CacheClient_Disconnect(nint cacheClient)
```

Явное объявление · строки 32–32

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17047"></a>

## CacheClient_WriteToCache2

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 35 · method

```
CacheClient_WriteToCache2(nint cacheClient, uint bucket, nint info, byte[] inputs, uint inputsSize, byte[] outputs, uint outputsSize)
```

Явное объявление · строки 35–35

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17048"></a>

## CacheClient_FetchFromCache3

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 38 · method

```
CacheClient_FetchFromCache3(nint cacheClient, ulong rootsHandle, uint bucket, nint info)
```

Явное объявление · строки 38–38

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17049"></a>

## CacheResult_GetLogLine

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 41 · method

```
CacheResult_GetLogLine(nint result, uint index)
```

Явное объявление · строки 41–41

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17050"></a>

## CacheResult_GetLogLineType

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 44 · method

```
CacheResult_GetLogLineType(nint result, uint index)
```

Явное объявление · строки 44–44

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17051"></a>

## CacheResult_Delete

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 47 · method

```
CacheResult_Delete(nint result)
```

Явное объявление · строки 47–47

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17052"></a>

## CacheClient_RequestServerShutdown

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 50 · method

```
CacheClient_RequestServerShutdown(nint cacheClient, string reason)
```

Явное объявление · строки 50–50

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17053"></a>

## CacheClient_Destroy

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 53 · method

```
CacheClient_Destroy(nint cacheClient)
```

Явное объявление · строки 53–53

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17054"></a>

## CacheClient_RegisterPathHash

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 56 · method

```
CacheClient_RegisterPathHash(nint cacheClient, string path, string hashString)
```

Явное объявление · строки 56–56

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17055"></a>

## ~CacheClientImpl

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 61 · method

```
~CacheClientImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17055)

<a id="sym-17056"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 63 · method

```
Dispose()
```

AST · строки 63–67

```
65 Вызывает Dispose(true)
66 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17057"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 69 · method

```
Dispose(bool disposing)
```

AST · строки 69–84

```
71 Если disposing
75 Если _handle != IntPtr.Zero
77   Если _connectingTasks != null
79     Вызывает Task.WaitAll([.. _connectingTasks])
81   Вызывает CacheClient_Destroy(_handle)
82   Записывает в _handle значение IntPtr.Zero
```

<a id="sym-17058"></a>

## CacheClientImpl

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 87 · method

```
CacheClientImpl(ISessionServer server, bool reportMissReason, string crypto, string hint)
```

Границы Ctags · строки 87–91

```
89 Записывает в _sessionServer значение server
90 Записывает в _handle значение CacheClient_Create(_sessionServer.GetHandle(), (byte)(reportMissReason ? 1 : 0), crypto, hint)
```

<a id="sym-17059"></a>

## Connect

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 93 · method

```
Connect(string host, int port, int desiredConnectionCount)
```

AST · строки 93–113

```
95 Если CacheClient_Connect(_handle, host, port) == 0
97   Возвращает false
100 Если desiredConnectionCount > 1
102   Записывает в _connectingTasks значение []
103   Цикл — for (int i = 1; i < desiredConnectionCount; ++i)
105     Вызывает _connectingTasks.Add(Task.Run(() => { CacheClient_Connect(_handle, host, port); }))
112 Возвращает true
```

<a id="sym-17060"></a>

## Disconnect

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 115 · method

```
Disconnect()
```

AST · строки 115–123

```
117 Если _connectingTasks != null
119   Вызывает Task.WaitAll([.. _connectingTasks])
122 Вызывает CacheClient_Disconnect(_handle)
```

<a id="sym-17061"></a>

## PopulatePathHashes

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 125 · method

```
PopulatePathHashes()
```

AST · строки 125–131

```
127 Перебор — foreach (KeyValuePair<DirectoryReference, string> item in Utils.PathHashes)
129   Вызывает CacheClient_RegisterPathHash(_handle, item.Key.FullName, item.Value)
```

<a id="sym-17062"></a>

## WriteToCache

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 133 · method

```
WriteToCache(uint bucket, nint processHandle, byte[] inputs, uint inputsSize, byte[] outputs, uint outputsSize)
```

AST · строки 133–136

```
135 Возвращает CacheClient_WriteToCache2(_handle, bucket, processHandle, inputs, inputsSize, outputs, outputsSize) != 0
```

<a id="sym-17063"></a>

## FetchFromCache

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 138 · method

```
FetchFromCache(ulong rootsHandle, uint bucket, ProcessStartInfo info)
```

AST · строки 138–163

```
140 Объявляет — nint si = ProcessStartInfo_Create2(info.Application, info.Arguments, info.WorkingDirectory, info.Description, (uint)info.Priority, rootsHandle, (byte)(info.TrackInputs ? 1 : 0), info.LogFile ?? String.Empty, null);
141 Объявляет — nint result = CacheClient_FetchFromCache3(_handle, rootsHandle, bucket, si);
142 Вызывает ProcessStartInfo_Destroy(si)
144 Если result == IntPtr.Zero
146   Возвращает new FetchFromCacheResult(false, [])
149 Объявляет — string? line = Marshal.PtrToStringAuto(CacheResult_GetLogLine(result, 0));
150 Если line == null
152   Возвращает new FetchFromCacheResult(true, [])
155 Объявляет — List<string> logLines = [];
156 Цикл с условием — while (line != null)
158   Вызывает logLines.Add(line)
159   Записывает в line значение Marshal.PtrToStringAuto(CacheResult_GetLogLine(result, (uint)logLines.Count))
162 Возвращает new FetchFromCacheResult(true, logLines)
```

<a id="sym-17064"></a>

## RequestServerShutdown

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 165 · method

```
RequestServerShutdown(string reason)
```

AST · строки 165–168

```
167 Вызывает CacheClient_RequestServerShutdown(_handle, reason)
```

<a id="sym-17065"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/CacheClientImpl.cs, строка 170 · method

```
GetHandle()
```

AST · строки 170–170

```
170 Результат выражения — _handle
```

<a id="sym-17066"></a>

## Config_Load

Source/Programs/Shared/EpicGames.UBA/Impl/ConfigImpl.cs, строка 12 · method

```
Config_Load(string configFile)
```

Явное объявление · строки 12–12

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17067"></a>

## Config_AddTable

Source/Programs/Shared/EpicGames.UBA/Impl/ConfigImpl.cs, строка 14 · method

```
Config_AddTable(nint config, string name)
```

Явное объявление · строки 14–14

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17068"></a>

## ConfigTable_AddValueString

Source/Programs/Shared/EpicGames.UBA/Impl/ConfigImpl.cs, строка 16 · method

```
ConfigTable_AddValueString(nint table, string name, string value)
```

Явное объявление · строки 16–16

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17069"></a>

## ConfigImpl

Source/Programs/Shared/EpicGames.UBA/Impl/ConfigImpl.cs, строка 21 · method

```
ConfigImpl(string configFile)
```

Границы Ctags · строки 21–24

```
23 Записывает в _handle значение Config_Load(configFile)
```

<a id="sym-17070"></a>

## AddValue

Source/Programs/Shared/EpicGames.UBA/Impl/ConfigImpl.cs, строка 26 · method

```
AddValue(string table, string name, string value)
```

AST · строки 26–30

```
28 Объявляет — nint tablePtr = Config_AddTable(_handle, table);
29 Вызывает ConfigTable_AddValueString(tablePtr, name, value)
```

<a id="sym-17071"></a>

## ~ConfigImpl

Source/Programs/Shared/EpicGames.UBA/Impl/ConfigImpl.cs, строка 33 · method

```
~ConfigImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17071)

<a id="sym-17072"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ConfigImpl.cs, строка 35 · method

```
Dispose()
```

AST · строки 35–39

```
37 Вызывает Dispose(true)
38 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17073"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ConfigImpl.cs, строка 41 · method

```
Dispose(bool disposing)
```

AST · строки 41–48

```
43 Если _handle != IntPtr.Zero
```

<a id="sym-17074"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/ConfigImpl.cs, строка 51 · method

```
GetHandle()
```

AST · строки 51–51

```
51 Результат выражения — _handle
```

<a id="sym-17075"></a>

## BeginScopeCallback

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 16 · method

```
BeginScopeCallback()
```

Явное объявление · строки 16–16

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17076"></a>

## EndScopeCallback

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 17 · method

```
EndScopeCallback()
```

Явное объявление · строки 17–17

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17077"></a>

## LogCallback

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 18 · method

```
LogCallback(LogEntryType type, nint str, uint len)
```

Явное объявление · строки 18–18

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17078"></a>

## CreateCallbackLogWriter

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 29 · method

```
CreateCallbackLogWriter(BeginScopeCallback begin, EndScopeCallback end, LogCallback log)
```

Явное объявление · строки 29–29

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17079"></a>

## DestroyCallbackLogWriter

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 32 · method

```
DestroyCallbackLogWriter(nint logger)
```

Явное объявление · строки 32–32

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17080"></a>

## LoggerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 35 · method

```
LoggerImpl(Microsoft.Extensions.Logging.ILogger logger, bool makeGlobal)
```

Границы Ctags · строки 35–52

```
37 Записывает в _logger значение logger
38 Записывает в _beginScopeCallbackDelegate значение BeginScope
39 Записывает в _endScopeCallbackDelegate значение EndScope
40 Записывает в _logCallbackDelegate значение Log
41 Записывает в _handle значение CreateCallbackLogWriter(_beginScopeCallbackDelegate, _endScopeCallbackDelegate, _logCallbackDelegate)
42 Если makeGlobal
44   Защищённый блок — try
46     Записывает в GlobalLoggerImpl значение this
48     Обработчик исключения — catch (EntryPointNotFoundException)
```

<a id="sym-17081"></a>

## ~LoggerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 57 · method

```
~LoggerImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17081)

<a id="sym-17082"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 60 · method

```
Dispose()
```

AST · строки 60–64

```
62 Вызывает Dispose(true)
63 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17083"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 66 · method

```
Dispose(bool disposing)
```

AST · строки 66–77

```
68 Если disposing
72 Если _handle != IntPtr.Zero
74   Вызывает DestroyCallbackLogWriter(_handle)
75   Записывает в _handle значение IntPtr.Zero
```

<a id="sym-17084"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 82 · method

```
GetHandle()
```

AST · строки 82–82

```
82 Результат выражения — _handle
```

<a id="sym-17085"></a>

## BeginScope

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 85 · method

```
BeginScope()
```

AST · строки 85–85

```
85 Результат выражения — _lock.Enter()
```

<a id="sym-17086"></a>

## EndScope

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 88 · method

```
EndScope()
```

AST · строки 88–88

```
88 Результат выражения — _lock.Exit()
```

<a id="sym-17087"></a>

## Log

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 91 · method

```
Log(LogEntryType type, string message)
```

AST · строки 91–98

```
93 Объявляет — LogLevel logLevel = LogEntryTypeToLogLevel(type);
94 Под блокировкой — lock (_lock)
96   Вызывает _logger.Log(logLevel, KnownLogEvents.UBA, "{Message}", message)
```

<a id="sym-17088"></a>

## Log

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 101 · method

```
Log(LogEntryType type, nint ptr, uint len)
```

AST · строки 101–101

```
101 Результат выражения — Log(type, Marshal.PtrToStringAuto(ptr, (int)len) ?? String.Empty)
```

<a id="sym-17089"></a>

## LogEntryTypeToLogLevel

Source/Programs/Shared/EpicGames.UBA/Impl/LoggerImpl.cs, строка 103 · method

```
LogEntryTypeToLogLevel(LogEntryType type)
```

AST · строки 103–114

```
105 Выбор ветви — switch (type)
106   Операция — { case LogEntryType.Error: return LogLevel.Error; case LogEntryType.Warning: return LogLevel.Warning; case LogEntryType.Info: return LogLevel.Information; case LogEntryType.Detail: case LogEntryType.Debug: default: return LogLevel.Debug; }
```

<a id="sym-17090"></a>

## LogWriter_GetNull

Source/Programs/Shared/EpicGames.UBA/Impl/NullLogger.cs, строка 15 · method

```
LogWriter_GetNull()
```

Явное объявление · строки 15–15

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17091"></a>

## BeginScope

Source/Programs/Shared/EpicGames.UBA/Impl/NullLogger.cs, строка 19 · method

```
BeginScope()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-17092"></a>

## EndScope

Source/Programs/Shared/EpicGames.UBA/Impl/NullLogger.cs, строка 22 · method

```
EndScope()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-17093"></a>

## Log

Source/Programs/Shared/EpicGames.UBA/Impl/NullLogger.cs, строка 25 · method

```
Log(LogEntryType type, string message)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-17094"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/NullLogger.cs, строка 28 · method

```
GetHandle()
```

AST · строки 28–28

```
28 Результат выражения — LogWriter_GetNull()
```

<a id="sym-17095"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/NullLogger.cs, строка 31 · method

```
Dispose()
```

AST · строки 31–35

```
33 Вызывает Dispose(true)
34 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17096"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/NullLogger.cs, строка 38 · method

```
Dispose(bool disposing)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-17097"></a>

## ExitCallback

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 13 · method

```
ExitCallback(nint userData, nint handle)
```

Явное объявление · строки 13–13

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17098"></a>

## ProcessStartInfo_Create2

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 19 · method

```
ProcessStartInfo_Create2(string application, string arguments, string workingDir, string description, uint priorityClass, ulong rootsHandle, byte trackInputs, string logFile, ExitCallback? exit)
```

Явное объявление · строки 19–19

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17099"></a>

## ProcessStartInfo_Destroy

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 22 · method

```
ProcessStartInfo_Destroy(nint server)
```

Явное объявление · строки 22–22

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17100"></a>

## ProcessStartInfoImpl

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 25 · method

```
ProcessStartInfoImpl(ProcessStartInfo info, bool needCallback)
```

Границы Ctags · строки 25–33

```
27 Если needCallback
29   Записывает в ExitCallbackDelegate значение RaiseExited
32 Записывает в _handle значение ProcessStartInfo_Create2(info.Application, info.Arguments, info.WorkingDirectory, info.Description, (uint)info.Priority, info.RootsHandle, (byte)(info.TrackInputs ? 1 : 0), info.LogFile ?? String.Empty, ExitCallbackDelegate)
```

<a id="sym-17101"></a>

## RaiseExited

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 35 · method

```
RaiseExited(nint userData, nint handle)
```

AST · строки 35–43

```
37 Цикл с условием — while (Process == null)
39   Вызывает Thread.Sleep(1)
42 Вызывает Process.RaiseExited()
```

<a id="sym-17102"></a>

## ~ProcessStartInfoImpl

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 46 · method

```
~ProcessStartInfoImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17102)

<a id="sym-17103"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 48 · method

```
Dispose()
```

AST · строки 48–52

```
50 Вызывает Dispose(true)
51 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17104"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 54 · method

```
Dispose(bool disposing)
```

AST · строки 54–65

```
56 Если disposing
60 Если _handle != IntPtr.Zero
62   Вызывает ProcessStartInfo_Destroy(_handle)
63   Записывает в _handle значение IntPtr.Zero
```

<a id="sym-17105"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 69 · method

```
GetHandle()
```

AST · строки 69–69

```
69 Результат выражения — _handle
```

<a id="sym-17106"></a>

## ProcessHandle_GetExitCode

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 81 · method

```
ProcessHandle_GetExitCode(nint process)
```

Явное объявление · строки 81–81

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17107"></a>

## ProcessHandle_GetExecutingHost

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 84 · method

```
ProcessHandle_GetExecutingHost(nint process)
```

Явное объявление · строки 84–84

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17108"></a>

## ProcessHandle_GetLogLine

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 87 · method

```
ProcessHandle_GetLogLine(nint process, uint index)
```

Явное объявление · строки 87–87

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17109"></a>

## ProcessHandle_GetTotalProcessorTime

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 90 · method

```
ProcessHandle_GetTotalProcessorTime(nint process)
```

Явное объявление · строки 90–90

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17110"></a>

## ProcessHandle_GetTotalWallTime

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 93 · method

```
ProcessHandle_GetTotalWallTime(nint process)
```

Явное объявление · строки 93–93

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17111"></a>

## ProcessHandle_GetHash

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 96 · method

```
ProcessHandle_GetHash(nint process)
```

Явное объявление · строки 96–96

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17112"></a>

## ProcessHandle_Cancel

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 99 · method

```
ProcessHandle_Cancel(nint process, byte terminate)
```

Явное объявление · строки 99–99

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17113"></a>

## DestroyProcessHandle

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 102 · method

```
DestroyProcessHandle(nint process)
```

Явное объявление · строки 102–102

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17114"></a>

## ProcessImpl

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 105 · method

```
ProcessImpl(nint handle, IProcessStartInfo info, IProcess.ExitedEventHandler? exitedEventHandler, object? userData)
```

Границы Ctags · строки 105–115

```
107 Записывает в _handle значение handle
108 Записывает в _processStartInfo значение info
109 Записывает в UserData значение userData
110 Если exitedEventHandler != null
112   Обновляет Exited операцией += с exitedEventHandler
114 Записывает в ((ProcessStartInfoImpl)info).Process значение this
```

<a id="sym-17115"></a>

## ~ProcessImpl

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 118 · method

```
~ProcessImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17115)

<a id="sym-17116"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 120 · method

```
Dispose()
```

AST · строки 120–124

```
122 Вызывает Dispose(true)
123 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17117"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 126 · method

```
Dispose(bool disposing)
```

AST · строки 126–137

```
128 Если disposing
132 Если _handle != IntPtr.Zero
134   Вызывает DestroyProcessHandle(_handle)
135   Записывает в _handle значение IntPtr.Zero
```

<a id="sym-17118"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 141 · method

```
GetHandle()
```

AST · строки 141–141

```
141 Результат выражения — _handle
```

<a id="sym-17119"></a>

## RaiseExited

Source/Programs/Shared/EpicGames.UBA/Impl/ProcessImpl.cs, строка 174 · method

```
RaiseExited()
```

AST · строки 174–177

```
176 Вызывает Exited?.Invoke(this, new ExitedEventArgs(this))
```

<a id="sym-17120"></a>

## ProcessHandle_GetExitCode

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 15 · method

```
ProcessHandle_GetExitCode(nint process)
```

Явное объявление · строки 15–15

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17121"></a>

## ProcessHandle_GetExecutionType

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 18 · method

```
ProcessHandle_GetExecutionType(nint process)
```

Явное объявление · строки 18–18

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17122"></a>

## ProcessHandle_GetExecutingHost

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 21 · method

```
ProcessHandle_GetExecutingHost(nint process)
```

Явное объявление · строки 21–21

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17123"></a>

## ProcessHandle_GetLogLine

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 24 · method

```
ProcessHandle_GetLogLine(nint process, uint index)
```

Явное объявление · строки 24–24

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17124"></a>

## ProcessHandle_GetTotalProcessorTime

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 27 · method

```
ProcessHandle_GetTotalProcessorTime(nint process)
```

Явное объявление · строки 27–27

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17125"></a>

## ProcessHandle_GetTotalWallTime

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 30 · method

```
ProcessHandle_GetTotalWallTime(nint process)
```

Явное объявление · строки 30–30

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17126"></a>

## ProcessHandle_GetPeakMemory

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 33 · method

```
ProcessHandle_GetPeakMemory(nint process)
```

Явное объявление · строки 33–33

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17127"></a>

## ProcessFinishedInfoImpl

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 36 · method

```
ProcessFinishedInfoImpl(object userData, nint processHandle)
```

Границы Ctags · строки 36–40

```
38 Записывает в _userData значение userData
39 Записывает в _processHandle значение processHandle
```

<a id="sym-17128"></a>

## ProcessStartInfo_Create2

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 72 · method

```
ProcessStartInfo_Create2(string application, string arguments, string workingDir, string description, uint priorityClass, ulong rootsHandle, byte trackInputs, string logFile, ExitCallback? exit)
```

Явное объявление · строки 72–72

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17129"></a>

## SchedulerProcess

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 75 · method

```
SchedulerProcess(SchedulerImpl scheduler, ProcessStartInfo info, object userData)
```

Границы Ctags · строки 75–81

```
77 Записывает в _scheduler значение scheduler
78 Записывает в _userData значение userData
79 Записывает в ExitCallbackDelegate значение RaiseExited
80 Записывает в _startInfoHandle значение ProcessStartInfo_Create2(info.Application, info.Arguments, info.WorkingDirectory, info.Description, (uint)info.Priority, info.RootsHandle, (byte)(info.TrackInputs ? 1 : 0), info.LogFile ?? String.Empty, ExitCallbackDelegate)
```

<a id="sym-17130"></a>

## RaiseExited

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 83 · method

```
RaiseExited(nint userData, nint processHandle, ref byte exitedResponse)
```

AST · строки 83–95

```
86 Цикл с условием — while (_index == UInt32.MaxValue)
88   Вызывает Thread.Sleep(1)
92 Объявляет — ProcessFinishedInfoImpl info = new(_userData, processHandle);
94 Записывает в exitedResponse значение (byte)_scheduler._processFinishedCallback!.Invoke(info)
```

<a id="sym-17131"></a>

## ExitCallback

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 97 · method

```
ExitCallback(nint userData, nint processHandle, ref byte exitedResponse)
```

Явное объявление · строки 97–97

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17132"></a>

## Scheduler_Create3

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 109 · method

```
Scheduler_Create3(nint session, nint[] cacheClients, uint cacheClientCount, nint config)
```

Явное объявление · строки 109–109

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17133"></a>

## Scheduler_Destroy

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 112 · method

```
Scheduler_Destroy(nint scheduler)
```

Явное объявление · строки 112–112

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17134"></a>

## Scheduler_Start

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 115 · method

```
Scheduler_Start(nint scheduler)
```

Явное объявление · строки 115–115

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17135"></a>

## Scheduler_Cancel

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 118 · method

```
Scheduler_Cancel(nint scheduler)
```

Явное объявление · строки 118–118

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17136"></a>

## Scheduler_IsEmpty

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 121 · method

```
Scheduler_IsEmpty(nint scheduler)
```

Явное объявление · строки 121–121

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17137"></a>

## Scheduler_EnqueueProcess4

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 124 · method

```
Scheduler_EnqueueProcess4(nint scheduler, nint info, float weight, byte canDetour, byte canExecuteRemotely, byte canCrossArchitecture, byte canCrossPlatform, int[]? dependencies, int dependencyCount, byte[]? knownInputs, int knownInputsBytes, uint knownInputsCount, uint cacheBucket, uint memoryGroup, ulong predictedMemoryUsage)
```

Явное объявление · строки 124–124

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17138"></a>

## Scheduler_GetProcessWeightThatCanRunRemotelyNow2

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 127 · method

```
Scheduler_GetProcessWeightThatCanRunRemotelyNow2(nint scheduler, out float totalWeight, out float crossArchitecture, out float crossPlatform)
```

Явное объявление · строки 127–127

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17139"></a>

## Scheduler_SetAllowDisableRemoteExecution

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 130 · method

```
Scheduler_SetAllowDisableRemoteExecution(nint scheduler, byte allow)
```

Явное объявление · строки 130–130

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17140"></a>

## SchedulerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 137 · method

```
SchedulerImpl(ISessionServer server, IEnumerable<ICacheClient> cacheClients, IConfig config, int maxLocalProcessors, bool forceRemote)
```

Границы Ctags · строки 137–152

```
139 Объявляет — nint[] cc = new nint[cacheClients.Count()];
140 Объявляет — uint cacheClientCount = 0;
141 Перебор — foreach (ICacheClient client in cacheClients)
143   Записывает в cc[cacheClientCount++] значение client.GetHandle()
146 Вызывает config.AddValue("Scheduler", "MaxLocalProcessors", maxLocalProcessors.ToString())
147 Если forceRemote
149   Вызывает config.AddValue("Scheduler", "ForceRemote", "True")
151 Записывает в _schedulerHandle значение Scheduler_Create3(server.GetHandle(), cc, cacheClientCount, config.GetHandle())
```

<a id="sym-17141"></a>

## Start

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 154 · method

```
Start()
```

AST · строки 154–157

```
156 Вызывает Scheduler_Start(_schedulerHandle)
```

<a id="sym-17142"></a>

## EnqueueProcess

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 159 · method

```
EnqueueProcess(ProcessStartInfo info, double weight, bool canDetour, bool canExecuteRemotely, bool canCrossArchitecture, bool canCrossPlatform, int[]? dependencies, byte[]? knownInputs, uint knownInputsCount, uint cacheBucket, uint memoryGroup, ulong predictedMemoryUsage, object userData)
```

AST · строки 159–169

```
161 Объявляет — byte canExecuteRemotely_ = (byte)(canExecuteRemotely ? 1 : 0);
162 Объявляет — byte canCrossArchitecture_ = (byte)(canCrossArchitecture ? 1 : 0);
163 Объявляет — byte canCrossPlatform_ = (byte)(canCrossPlatform ? 1 : 0);
164 Объявляет — SchedulerProcess process = new(this, info, userData);
165 Объявляет — uint index = Scheduler_EnqueueProcess4(_schedulerHandle, process._startInfoHandle, (float)weight, (byte)(canDetour ? 1 : 0), canExecuteRemotely_, canCrossArchitecture_, canCrossPlatform_, dependencies, dependencies != null ? dependencies.Length : 0, knownInputs, knownInputs != null ? knownInputs.Length : 0, knownInputsCount, cacheBucket, memoryGroup, predictedMemoryUsage);
166 Записывает в process._index значение index
167 Вызывает _processes.Add(process)
168 Возвращает index
```

<a id="sym-17143"></a>

## Cancel

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 171 · method

```
Cancel()
```

AST · строки 171–174

```
173 Вызывает Scheduler_Cancel(_schedulerHandle)
```

<a id="sym-17144"></a>

## SetProcessFinishedCallback

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 176 · method

```
SetProcessFinishedCallback(Func<IProcessFinishedInfo, ProcessFinishedResponse> processFinished)
```

AST · строки 176–179

```
178 Записывает в _processFinishedCallback значение processFinished
```

<a id="sym-17145"></a>

## SetAllowDisableRemoteExecution

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 181 · method

```
SetAllowDisableRemoteExecution()
```

AST · строки 181–184

```
183 Вызывает Scheduler_SetAllowDisableRemoteExecution(_schedulerHandle, 1)
```

<a id="sym-17146"></a>

## GetProcessWeightThatCanRunRemotelyNow

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 188 · method

```
GetProcessWeightThatCanRunRemotelyNow(out double totalWeight, out double crossArchitecture, out double crossPlatform)
```

AST · строки 188–197

```
190 Объявляет — float totalWeight_;
191 Объявляет — float crossArchitecture_;
192 Объявляет — float crossPlatform_;
193 Вызывает Scheduler_GetProcessWeightThatCanRunRemotelyNow2(_schedulerHandle, out totalWeight_, out crossArchitecture_, out crossPlatform_)
194 Записывает в totalWeight значение totalWeight_
195 Записывает в crossArchitecture значение crossArchitecture_
196 Записывает в crossPlatform значение crossPlatform_
```

<a id="sym-17147"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 199 · method

```
GetHandle()
```

AST · строки 199–199

```
199 Результат выражения — _schedulerHandle
```

<a id="sym-17148"></a>

## ~SchedulerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 202 · method

```
~SchedulerImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17148)

<a id="sym-17149"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 204 · method

```
Dispose()
```

AST · строки 204–208

```
206 Вызывает Dispose(true)
207 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17150"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/SchedulerImpl.cs, строка 210 · method

```
Dispose(bool disposing)
```

AST · строки 210–221

```
212 Если disposing
216 Если _schedulerHandle != IntPtr.Zero
218   Вызывает Scheduler_Destroy(_schedulerHandle)
219   Записывает в _schedulerHandle значение IntPtr.Zero
```

<a id="sym-17151"></a>

## NetworkServer_Create

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 15 · method

```
NetworkServer_Create(nint logger, int workerCount, int sendSize, int receiveTimeoutSeconds, byte useQuic)
```

Явное объявление · строки 15–15

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17152"></a>

## NetworkServer_Destroy

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 18 · method

```
NetworkServer_Destroy(nint server)
```

Явное объявление · строки 18–18

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17153"></a>

## NetworkServer_StartListen

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 22 · method

```
NetworkServer_StartListen(nint server, int port, string ip, string crypto)
```

Явное объявление · строки 22–22

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17154"></a>

## NetworkServer_AddClient

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 25 · method

```
NetworkServer_AddClient(nint server, string ip, int port, string crypto)
```

Явное объявление · строки 25–25

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17155"></a>

## NetworkServer_AddNamedConnection

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 28 · method

```
NetworkServer_AddNamedConnection(nint server, string name)
```

Явное объявление · строки 28–28

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17156"></a>

## NetworkServer_SetClientsConfig

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 31 · method

```
NetworkServer_SetClientsConfig(nint server, nint config)
```

Явное объявление · строки 31–31

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17157"></a>

## NetworkServer_Stop

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 34 · method

```
NetworkServer_Stop(nint server)
```

Явное объявление · строки 34–34

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17158"></a>

## ServerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 39 · method

```
ServerImpl(int maxWorkers, int sendSize, ILogger logger, bool useQuic)
```

Границы Ctags · строки 39–44

```
41 Записывает в _logger значение logger
42 Объявляет — int receiveTimeoutSeconds = 10 * 60;
43 Записывает в _handle значение NetworkServer_Create(_logger.GetHandle(), maxWorkers, sendSize, receiveTimeoutSeconds, (byte)(useQuic ? 1 : 0))
```

<a id="sym-17159"></a>

## ~ServerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 47 · method

```
~ServerImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17159)

<a id="sym-17160"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 50 · method

```
Dispose()
```

AST · строки 50–54

```
52 Вызывает Dispose(true)
53 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17161"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 56 · method

```
Dispose(bool disposing)
```

AST · строки 56–67

```
58 Если disposing
62 Если _handle != IntPtr.Zero
64   Вызывает NetworkServer_Destroy(_handle)
65   Записывает в _handle значение IntPtr.Zero
```

<a id="sym-17162"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 72 · method

```
GetHandle()
```

AST · строки 72–72

```
72 Результат выражения — _handle
```

<a id="sym-17163"></a>

## StartServer

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 75 · method

```
StartServer(string ip = "", int port = -1, string crypto = "")
```

AST · строки 75–75

```
75 Результат выражения — NetworkServer_StartListen(_handle, port > 0 ? port : DEFAULT_PORT, ip, crypto) != 0
```

<a id="sym-17164"></a>

## StopServer

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 78 · method

```
StopServer()
```

AST · строки 78–78

```
78 Результат выражения — NetworkServer_Stop(_handle)
```

<a id="sym-17165"></a>

## AddClient

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 81 · method

```
AddClient(string ip, int port, string crypto = "")
```

AST · строки 81–81

```
81 Результат выражения — NetworkServer_AddClient(_handle, ip, port, crypto) != 0
```

<a id="sym-17166"></a>

## AddNamedConnection

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 84 · method

```
AddNamedConnection(string name)
```

AST · строки 84–84

```
84 Результат выражения — NetworkServer_AddNamedConnection(_handle, name) != 0
```

<a id="sym-17167"></a>

## SetClientsConfig

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 87 · method

```
SetClientsConfig(IConfig config)
```

AST · строки 87–90

```
89 Вызывает NetworkServer_SetClientsConfig(_handle, config.GetHandle())
```

<a id="sym-17168"></a>

## StartServer

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 101 · method

```
StartServer(string ip = "", int port = -1, string crypto = "")
```

AST · строки 101–101

```
101 Результат выражения — false
```

<a id="sym-17169"></a>

## StopServer

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 103 · method

```
StopServer()
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-17170"></a>

## AddNamedConnection

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 105 · method

```
AddNamedConnection(string name)
```

AST · строки 105–105

```
105 Результат выражения — false
```

<a id="sym-17171"></a>

## AddClient

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 107 · method

```
AddClient(string ip, int port, string crypto = "")
```

AST · строки 107–107

```
107 Результат выражения — false
```

<a id="sym-17172"></a>

## SetClientsConfig

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 109 · method

```
SetClientsConfig(IConfig config)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-17173"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 111 · method

```
GetHandle()
```

AST · строки 111–111

```
111 Результат выражения — 0
```

<a id="sym-17174"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 113 · method

```
Dispose()
```

AST · строки 113–117

```
115 Вызывает Dispose(true)
116 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17175"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/ServerImpl.cs, строка 119 · method

```
Dispose(bool disposing)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-17176"></a>

## SessionServerCreateInfo_Create

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 22 · method

```
SessionServerCreateInfo_Create(nint storage, nint client, nint logger, string rootDir, string traceOutputFile, byte disableCustomAllocator, byte launchVisualizer, byte resetCas, byte writeToDisk, byte detailedTrace, byte allowWaitOnMem, byte allowKillOnMem, byte storeObjFilesCompressed)
```

Явное объявление · строки 22–22

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17177"></a>

## SessionServerCreateInfo_Destroy

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 26 · method

```
SessionServerCreateInfo_Destroy(nint server)
```

Явное объявление · строки 26–26

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17178"></a>

## SessionServerCreateInfoImpl

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 29 · method

```
SessionServerCreateInfoImpl(IStorageServer storage, IServer client, ILogger logger, SessionServerCreateInfo info)
```

Границы Ctags · строки 29–35

```
31 Записывает в _storage значение storage
32 Записывает в _client значение client
33 Записывает в _logger значение logger
34 Записывает в _handle значение SessionServerCreateInfo_Create(_storage.GetHandle(), _client.GetHandle(), _logger.GetHandle(), info.RootDirectory, info.TraceOutputFile, (byte)(info.DisableCustomAllocator ? 1 : 0), (byte)(info.LaunchVisualizer ? 1 : 0), (byte)(info.ResetCas ? 1 : 0), (byte)(info.WriteToDisk ? 1 : 0), (byte)(info.DetailedTrace ? 1 : 0), (byte)(info.AllowWaitOnMem ? 1 : 0), (byte)(info.AllowKillOnMem ? 1 : 0), (byte)(info.StoreObjFilesCompressed ? 1 : 0))
```

<a id="sym-17179"></a>

## ~SessionServerCreateInfoImpl

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 38 · method

```
~SessionServerCreateInfoImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17179)

<a id="sym-17180"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 40 · method

```
Dispose()
```

AST · строки 40–44

```
42 Вызывает Dispose(true)
43 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17181"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 46 · method

```
Dispose(bool disposing)
```

AST · строки 46–57

```
48 Если disposing
52 Если _handle != IntPtr.Zero
54   Вызывает SessionServerCreateInfo_Destroy(_handle)
55   Записывает в _handle значение IntPtr.Zero
```

<a id="sym-17182"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 61 · method

```
GetHandle()
```

AST · строки 61–61

```
61 Результат выражения — _handle
```

<a id="sym-17183"></a>

## RemoteProcessSlotAvailableCallback

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 67 · method

```
RemoteProcessSlotAvailableCallback(nint userData, byte isCrossArchitecture)
```

Явное объявление · строки 67–67

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17184"></a>

## RemoteProcessReturnedCallback

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 68 · method

```
RemoteProcessReturnedCallback(nint handle)
```

Явное объявление · строки 68–68

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17185"></a>

## SessionServer_Create

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 79 · method

```
SessionServer_Create(nint info, byte[] environment, uint environmentSize)
```

Явное объявление · строки 79–79

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17186"></a>

## SessionServer_SetRemoteProcessAvailable

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 82 · method

```
SessionServer_SetRemoteProcessAvailable(nint server, RemoteProcessSlotAvailableCallback func, nint userData)
```

Явное объявление · строки 82–82

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17187"></a>

## SessionServer_SetRemoteProcessReturned

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 85 · method

```
SessionServer_SetRemoteProcessReturned(nint server, RemoteProcessReturnedCallback func)
```

Явное объявление · строки 85–85

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17188"></a>

## SessionServer_RefreshDirectory

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 88 · method

```
SessionServer_RefreshDirectory(nint server, string directory)
```

Явное объявление · строки 88–88

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17189"></a>

## SessionServer_RegisterNewFile

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 91 · method

```
SessionServer_RegisterNewFile(nint server, string filename)
```

Явное объявление · строки 91–91

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17190"></a>

## SessionServer_RegisterVirtualFile

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 94 · method

```
SessionServer_RegisterVirtualFile(nint server, string filename, string sourceFile, ulong sourceOffset, ulong sourceSize)
```

Явное объявление · строки 94–94

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17191"></a>

## SessionServer_BeginExternalProcess

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 97 · method

```
SessionServer_BeginExternalProcess(nint server, string description)
```

Явное объявление · строки 97–97

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17192"></a>

## SessionServer_EndExternalProcess

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 100 · method

```
SessionServer_EndExternalProcess(nint server, uint id, uint exitCode)
```

Явное объявление · строки 100–100

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17193"></a>

## SessionServer_UpdateProgress

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 103 · method

```
SessionServer_UpdateProgress(nint server, uint processesTotal, uint processesDone, uint errorCount)
```

Явное объявление · строки 103–103

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17194"></a>

## SessionServer_RunProcess

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 106 · method

```
SessionServer_RunProcess(nint server, nint info, bool async, bool enableDetour)
```

Явное объявление · строки 106–106

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17195"></a>

## SessionServer_RunProcessRemote

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 109 · method

```
SessionServer_RunProcessRemote(nint server, nint info, float weight, byte[]? knownInputs, uint knownInputsCount, bool allowCrossArchitecture)
```

Явное объявление · строки 109–109

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17196"></a>

## SessionServer_RegisterRoots

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 112 · method

```
SessionServer_RegisterRoots(nint server, byte[] rootsData, uint rootsDataSize)
```

Явное объявление · строки 112–112

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17197"></a>

## SessionServer_SetMaxRemoteProcessCount

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 115 · method

```
SessionServer_SetMaxRemoteProcessCount(nint server, uint count)
```

Явное объявление · строки 115–115

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17198"></a>

## SessionServer_AddInfo

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 118 · method

```
SessionServer_AddInfo(nint server, string info)
```

Явное объявление · строки 118–118

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17199"></a>

## SessionServer_DisableRemoteExecution

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 121 · method

```
SessionServer_DisableRemoteExecution(nint server)
```

Явное объявление · строки 121–121

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17200"></a>

## SessionServer_DisableRemoteExecutionOnAgent

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 124 · method

```
SessionServer_DisableRemoteExecutionOnAgent(nint server, string agentName)
```

Явное объявление · строки 124–124

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17201"></a>

## SessionServer_SetCustomCasKeyFromTrackedInputs

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 127 · method

```
SessionServer_SetCustomCasKeyFromTrackedInputs(nint server, nint process, string filename, string workingdir)
```

Явное объявление · строки 127–127

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17202"></a>

## SessionServer_RegisterCrossArchitectureMapping

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 130 · method

```
SessionServer_RegisterCrossArchitectureMapping(nint server, string from, string to)
```

Явное объявление · строки 130–130

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17203"></a>

## SessionServer_PrintSummary

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 133 · method

```
SessionServer_PrintSummary(nint server)
```

Явное объявление · строки 133–133

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17204"></a>

## SessionServer_CancelAll

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 136 · method

```
SessionServer_CancelAll(nint server)
```

Явное объявление · строки 136–136

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17205"></a>

## SessionServer_GetTrace

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 139 · method

```
SessionServer_GetTrace(nint server)
```

Явное объявление · строки 139–139

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17206"></a>

## SessionServer_Destroy

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 142 · method

```
SessionServer_Destroy(nint server)
```

Явное объявление · строки 142–142

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17207"></a>

## SessionServerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 145 · method

```
SessionServerImpl(ISessionServerCreateInfo info)
```

Границы Ctags · строки 145–183

```
147 Записывает в _info значение info
148 Записывает в _remoteProcessSlotAvailableCallbackDelegate значение RaiseRemoteProcessSlotAvailable
149 Записывает в _remoteProcessReturnedCallbackDelegate значение RaiseRemoteProcessReturned
152 Объявляет — using MemoryStream environmentMemory = new();
154 Если !RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
156   Область использования — using (BinaryWriter writer = new(environmentMemory, System.Text.Encoding.UTF8, true))
158     Перебор — foreach (DictionaryEntry de in Environment.GetEnvironmentVariables())
160       Вызывает writer.Write($"{de.Key}={de.Value}")
166 Записывает в _handle значение SessionServer_Create(_info.GetHandle(), environmentMemory.GetBuffer(), (uint)environmentMemory.Position)
167 Вызывает SessionServer_SetRemoteProcessAvailable(_handle, _remoteProcessSlotAvailableCallbackDelegate, 0)
168 Вызывает SessionServer_SetRemoteProcessReturned(_handle, _remoteProcessReturnedCallbackDelegate)
170 Если ITrace.GlobalTrace != null
172   Записывает в _trace значение ITrace.GlobalTrace
175 Иначе
176   Записывает в _trace значение new TraceImpl(SessionServer_GetTrace(_handle))
179 Перебор — foreach (KeyValuePair<DirectoryReference, DirectoryReference> kv in Utils.CrossArchitecturePaths)
181   Вызывает SessionServer_RegisterCrossArchitectureMapping(_handle, kv.Key.FullName, kv.Value.FullName)
```

<a id="sym-17208"></a>

## ~SessionServerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 186 · method

```
~SessionServerImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17208)

<a id="sym-17209"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 188 · method

```
Dispose()
```

AST · строки 188–192

```
190 Вызывает Dispose(true)
191 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17210"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 194 · method

```
Dispose(bool disposing)
```

AST · строки 194–210

```
196 Если disposing
200 Если ITrace.GlobalTrace == null
202   Вызывает _trace.Dispose()
205 Если _handle != IntPtr.Zero
207   Вызывает SessionServer_Destroy(_handle)
208   Записывает в _handle значение IntPtr.Zero
```

<a id="sym-17211"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 214 · method

```
GetHandle()
```

AST · строки 214–214

```
214 Результат выражения — _handle
```

<a id="sym-17212"></a>

## RunProcess

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 220 · method

```
RunProcess(ProcessStartInfo info, bool async, IProcess.ExitedEventHandler? exitedEventHandler, bool enableDetour)
```

AST с фрагментами · строки 220–226

```
222 Объявляет — IProcessStartInfo startInfo = IProcessStartInfo.CreateProcessStartInfo(info, exitedEventHandler != null);
223 Объявляет — nint processPtr = SessionServer_RunProcess(_handle, startInfo.GetHandle(), async, enableDetour);
224 Объявляет — IProcess process = IProcess.CreateProcess(processPtr, startInfo, exitedEventHandler, info.UserData);
225 Возвращает process
```

<a id="sym-17213"></a>

## RunProcessRemote

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 228 · method

```
RunProcessRemote(ProcessStartInfo info, IProcess.ExitedEventHandler? exitedEventHandler, double weight, byte[]? knownInputs, uint knownInputsCount, bool canExecuteCrossArchitecture)
```

AST · строки 228–235

```
230 Объявляет — IProcessStartInfo startInfo = IProcessStartInfo.CreateProcessStartInfo(info, exitedEventHandler != null);
231 Объявляет — nint processPtr = SessionServer_RunProcessRemote(_handle, startInfo.GetHandle(), (float)weight, knownInputs, knownInputsCount, canExecuteCrossArchitecture);
232 Объявляет — IProcess process = IProcess.CreateProcess(processPtr, startInfo, exitedEventHandler, info.UserData);
233 Вызывает _remoteProcesses.AddOrUpdate(process.Hash, process, (k, v) => process)
234 Возвращает process
```

<a id="sym-17214"></a>

## RegisterRoots

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 237 · method

```
RegisterRoots(byte[] rootsData, uint rootsDataSize)
```

AST · строки 237–237

```
237 Результат выражения — SessionServer_RegisterRoots(_handle, rootsData, rootsDataSize)
```

<a id="sym-17215"></a>

## DisableRemoteExecution

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 239 · method

```
DisableRemoteExecution()
```

AST · строки 239–239

```
239 Результат выражения — SessionServer_DisableRemoteExecution(_handle)
```

<a id="sym-17216"></a>

## DisableRemoteExecutionOnAgent

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 241 · method

```
DisableRemoteExecutionOnAgent(string agentName)
```

AST · строки 241–241

```
241 Результат выражения — SessionServer_DisableRemoteExecutionOnAgent(_handle, agentName) != 0
```

<a id="sym-17217"></a>

## AddInfo

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 243 · method

```
AddInfo(string info)
```

AST · строки 243–243

```
243 Результат выражения — SessionServer_AddInfo(_handle, info)
```

<a id="sym-17218"></a>

## SetMaxRemoteProcessCount

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 245 · method

```
SetMaxRemoteProcessCount(uint count)
```

AST · строки 245–245

```
245 Результат выражения — SessionServer_SetMaxRemoteProcessCount(_handle, count)
```

<a id="sym-17219"></a>

## RefreshDirectories

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 247 · method

```
RefreshDirectories(params string[] directories)
```

AST · строки 247–247

```
247 Результат выражения — Array.ForEach(directories, (directory) => SessionServer_RefreshDirectory(_handle, directory))
```

<a id="sym-17220"></a>

## RegisterNewFiles

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 249 · method

```
RegisterNewFiles(params string[] files)
```

AST · строки 249–249

```
249 Результат выражения — Array.ForEach(files, (file) => SessionServer_RegisterNewFile(_handle, file))
```

<a id="sym-17221"></a>

## RegisterVirtualFile

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 250 · method

```
RegisterVirtualFile(string name, string sourceFile, ulong sourceOffset, ulong sourceSize)
```

AST · строки 250–250

```
250 Результат выражения — SessionServer_RegisterVirtualFile(_handle, name, sourceFile, sourceOffset, sourceSize) != 0
```

<a id="sym-17222"></a>

## BeginExternalProcess

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 252 · method

```
BeginExternalProcess(string description)
```

AST · строки 252–252

```
252 Результат выражения — SessionServer_BeginExternalProcess(_handle, description)
```

<a id="sym-17223"></a>

## EndExternalProcess

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 254 · method

```
EndExternalProcess(uint id, uint exitCode)
```

AST · строки 254–254

```
254 Результат выражения — SessionServer_EndExternalProcess(_handle, id, exitCode)
```

<a id="sym-17224"></a>

## UpdateProgress

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 256 · method

```
UpdateProgress(uint processesTotal, uint processesDone, uint errorCount)
```

AST · строки 256–256

```
256 Результат выражения — SessionServer_UpdateProgress(_handle, processesTotal, processesDone, errorCount)
```

<a id="sym-17225"></a>

## SetCustomCasKeyFromTrackedInputs

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 258 · method

```
SetCustomCasKeyFromTrackedInputs(string file, string workingDirectory, IProcess process)
```

AST · строки 258–258

```
258 Результат выражения — SessionServer_SetCustomCasKeyFromTrackedInputs(_handle, process.GetHandle(), file, workingDirectory)
```

<a id="sym-17226"></a>

## PrintSummary

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 260 · method

```
PrintSummary()
```

AST · строки 260–260

```
260 Результат выражения — SessionServer_PrintSummary(_handle)
```

<a id="sym-17227"></a>

## CancelAll

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 262 · method

```
CancelAll()
```

AST · строки 262–262

```
262 Результат выражения — SessionServer_CancelAll(_handle)
```

<a id="sym-17228"></a>

## GetTrace

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 264 · method

```
GetTrace()
```

AST · строки 264–264

```
264 Результат выражения — _trace
```

<a id="sym-17229"></a>

## RaiseRemoteProcessSlotAvailable

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 268 · method

```
RaiseRemoteProcessSlotAvailable(nint userData, byte isCrossArchitecture)
```

AST · строки 268–271

```
270 Вызывает RemoteProcessSlotAvailable?.Invoke(this, new RemoteProcessSlotAvailableEventArgs(isCrossArchitecture != 0))
```

<a id="sym-17230"></a>

## RaiseRemoteProcessReturned

Source/Programs/Shared/EpicGames.UBA/Impl/SessionServerImpl.cs, строка 273 · method

```
RaiseRemoteProcessReturned(nint handle)
```

AST · строки 273–287

```
275 Объявляет — IProcess? process = null;
276 Защищённый блок — try
278   Если _remoteProcesses.Remove((ulong)handle.ToInt64(), out process)
280     Вызывает RemoteProcessReturned?.Invoke(this, new RemoteProcessReturnedEventArgs(process))
283 finally
285   Вызывает process?.Dispose()
```

<a id="sym-17231"></a>

## StorageServer_Create

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 17 · method

```
StorageServer_Create(nint server, string rootDir, ulong casCapacityBytes, byte storeCompressed, nint logger, string zone)
```

Явное объявление · строки 17–17

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17232"></a>

## StorageServer_Destroy

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 20 · method

```
StorageServer_Destroy(nint server)
```

Явное объявление · строки 20–20

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17233"></a>

## StorageServer_SaveCasTable

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 23 · method

```
StorageServer_SaveCasTable(nint server)
```

Явное объявление · строки 23–23

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17234"></a>

## StorageServer_RegisterDisallowedPath

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 26 · method

```
StorageServer_RegisterDisallowedPath(nint server, string path)
```

Явное объявление · строки 26–26

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17235"></a>

## StorageServer_PreloadCasTable

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 29 · method

```
StorageServer_PreloadCasTable(nint server)
```

Явное объявление · строки 29–29

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17236"></a>

## StorageServerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 32 · method

```
StorageServerImpl(IServer server, ILogger logger, StorageServerCreateInfo info)
```

Границы Ctags · строки 32–38

```
34 Записывает в _server значение server
35 Записывает в _logger значение logger
36 Записывает в _handle значение StorageServer_Create(_server.GetHandle(), info.RootDirectory, info.CapacityBytes, (byte)(info.StoreCompressed ? 1 : 0), _logger.GetHandle(), info.Zone)
37 Вызывает Utils.DisallowedPaths.ToList().ForEach(x => RegisterDisallowedPath(x.FullName))
```

<a id="sym-17237"></a>

## ~StorageServerImpl

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 41 · method

```
~StorageServerImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17237)

<a id="sym-17238"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 43 · method

```
Dispose()
```

AST · строки 43–47

```
45 Вызывает Dispose(true)
46 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17239"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 49 · method

```
Dispose(bool disposing)
```

AST · строки 49–60

```
51 Если disposing
55 Если _handle != IntPtr.Zero
57   Вызывает StorageServer_Destroy(_handle)
58   Записывает в _handle значение IntPtr.Zero
```

<a id="sym-17240"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 64 · method

```
GetHandle()
```

AST · строки 64–64

```
64 Результат выражения — _handle
```

<a id="sym-17241"></a>

## SaveCasTable

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 66 · method

```
SaveCasTable()
```

AST · строки 66–66

```
66 Результат выражения — StorageServer_SaveCasTable(_handle)
```

<a id="sym-17242"></a>

## RegisterDisallowedPath

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 68 · method

```
RegisterDisallowedPath(string path)
```

AST · строки 68–68

```
68 Результат выражения — StorageServer_RegisterDisallowedPath(_handle, path)
```

<a id="sym-17243"></a>

## PreloadCasTable

Source/Programs/Shared/EpicGames.UBA/Impl/StorageServerImpl.cs, строка 70 · method

```
PreloadCasTable()
```

AST · строки 70–70

```
70 Результат выражения — StorageServer_PreloadCasTable(_handle)
```

<a id="sym-17244"></a>

## Trace_TaskBegin

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 16 · method

```
Trace_TaskBegin(nint trace, string description, string details)
```

Явное объявление · строки 16–16

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17245"></a>

## Trace_TaskHint

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 19 · method

```
Trace_TaskHint(nint trace, uint taskId, string hint)
```

Явное объявление · строки 19–19

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17246"></a>

## Trace_TaskEnd

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 22 · method

```
Trace_TaskEnd(nint trace, uint taskId, bool success)
```

Явное объявление · строки 22–22

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17247"></a>

## Trace_UpdateStatus

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 25 · method

```
Trace_UpdateStatus(nint trace, uint statusRow, uint statusColumn, string statusText, byte statusType, string? statusLink)
```

Явное объявление · строки 25–25

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17248"></a>

## Trace_Create

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 28 · method

```
Trace_Create(string? name, string? channel)
```

Явное объявление · строки 28–28

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17249"></a>

## Trace_Destroy

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 31 · method

```
Trace_Destroy(nint trace, string? writeFile)
```

Явное объявление · строки 31–31

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17250"></a>

## Trace_SetGlobal

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 34 · method

```
Trace_SetGlobal(nint trace)
```

Явное объявление · строки 34–34

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-17251"></a>

## TraceImpl

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 37 · method

```
TraceImpl(nint handle)
```

Границы Ctags · строки 37–40

```
39 Записывает в _handle значение handle
```

<a id="sym-17252"></a>

## TraceImpl

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 42 · method

```
TraceImpl(string? name, string? traceFile, bool makeGlobal, string? channel)
```

Границы Ctags · строки 42–58

```
44 Записывает в _traceFile значение traceFile
45 Записывает в _handle значение Trace_Create(name, channel)
46 Записывает в _ownsHandle значение true
47 Если makeGlobal
49   Защищённый блок — try
51     Вызывает Trace_SetGlobal(_handle)
52     Записывает в GlobalTraceImpl значение this
54     Обработчик исключения — catch (EntryPointNotFoundException)
```

<a id="sym-17253"></a>

## ~TraceImpl

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 63 · method

```
~TraceImpl()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-17253)

<a id="sym-17254"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 65 · method

```
Dispose()
```

AST · строки 65–69

```
67 Вызывает Dispose(true)
68 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17255"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 71 · method

```
Dispose(bool disposing)
```

AST · строки 71–90

```
73 Если disposing
77 Если _handle != IntPtr.Zero
79   Если GlobalTraceImpl == this
81     Записывает в GlobalTraceImpl значение null
84   Если _ownsHandle
86     Вызывает Trace_Destroy(_handle, _traceFile)
88   Записывает в _handle значение IntPtr.Zero
```

<a id="sym-17256"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 95 · method

```
GetHandle()
```

AST · строки 95–95

```
95 Результат выражения — _handle
```

<a id="sym-17257"></a>

## TaskBegin

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 97 · method

```
TaskBegin(string description, string details)
```

AST · строки 97–97

```
97 Результат выражения — Trace_TaskBegin(_handle, description, details)
```

<a id="sym-17258"></a>

## TaskHint

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 99 · method

```
TaskHint(uint taskId, string hint)
```

AST · строки 99–99

```
99 Результат выражения — Trace_TaskHint(_handle, taskId, hint)
```

<a id="sym-17259"></a>

## TaskEnd

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 101 · method

```
TaskEnd(uint taskId)
```

AST · строки 101–101

```
101 Результат выражения — Trace_TaskEnd(_handle, taskId, true)
```

<a id="sym-17260"></a>

## UpdateStatus

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 103 · method

```
UpdateStatus(uint statusRow, uint statusColumn, string statusText, LogEntryType statusType, string? statusLink)
```

AST · строки 103–103

```
103 Результат выражения — Trace_UpdateStatus(_handle, statusRow, statusColumn, statusText, (byte)statusType, statusLink)
```

<a id="sym-17261"></a>

## GetHandle

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 108 · method

```
GetHandle()
```

AST · строки 108–108

```
108 Результат выражения — 0
```

<a id="sym-17262"></a>

## Dispose

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 109 · method

```
Dispose()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-17263"></a>

## TaskBegin

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 111 · method

```
TaskBegin(string description, string details)
```

AST · строки 111–111

```
111 Результат выражения — 0
```

<a id="sym-17264"></a>

## TaskHint

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 112 · method

```
TaskHint(uint taskId, string hint)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-17265"></a>

## TaskEnd

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 113 · method

```
TaskEnd(uint taskId)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-17266"></a>

## UpdateStatus

Source/Programs/Shared/EpicGames.UBA/Impl/TraceImpl.cs, строка 114 · method

```
UpdateStatus(uint statusRow, uint statusColumn, string statusText, LogEntryType statusType, string? statusLink = null)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-17267"></a>

## IsAvailable

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 22 · method

```
IsAvailable()
```

AST · строки 22–22

```
22 Результат выражения — s_available.Value
```

<a id="sym-17268"></a>

## RegisterDisallowedPaths

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 49 · method

```
RegisterDisallowedPaths(params DirectoryReference[] paths)
```

AST · строки 49–63

```
51 Объявляет — DirectoryReference[] canonicalPaths = new DirectoryReference[paths.Length];
52 Цикл — for (int i = 0; i < paths.Length; ++i)
54   Объявляет — DirectoryReference path = paths[i];
55   Объявляет — DirectoryReference canonicalPath = DirectoryReference.FindCorrectCase(path);
56   Записывает в canonicalPaths[i] значение canonicalPath
57   Если !s_disallowedPaths.Contains(canonicalPath)
59     Вызывает s_disallowedPaths.Add(canonicalPath)
62 Вызывает DisallowedPathRegistered?.Invoke(DisallowedPaths, new(canonicalPaths))
```

<a id="sym-17269"></a>

## RegisterCrossArchitecturePath

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 70 · method

```
RegisterCrossArchitecturePath(DirectoryReference path, DirectoryReference crossPath)
```

AST · строки 70–78

```
72 Объявляет — DirectoryReference canonicalPath = DirectoryReference.FindCorrectCase(path);
73 Объявляет — DirectoryReference canonicalCrossPath = DirectoryReference.FindCorrectCase(crossPath);
74 Если s_crossArchitecturePaths.TryAdd(canonicalPath, canonicalCrossPath)
76   Вызывает CrossArchitecturePathRegistered?.Invoke(CrossArchitecturePaths, new(canonicalPath, canonicalCrossPath))
```

<a id="sym-17270"></a>

## RegisterPathHash

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 85 · method

```
RegisterPathHash(DirectoryReference path, string hash)
```

AST · строки 85–92

```
87 Объявляет — DirectoryReference canonicalPath = DirectoryReference.FindCorrectCase(path);
88 Если s_pathHashes.TryAdd(canonicalPath, hash)
90   Вызывает PathHashRegistered?.Invoke(PathHashes, new(canonicalPath, hash))
```

<a id="sym-17271"></a>

## DisallowedPathRegisteredEventHandler

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 99 · method

```
DisallowedPathRegisteredEventHandler(IEnumerable<DirectoryReference> sender, DisallowedPathRegisteredEventArgs e)
```

Явное объявление · строки 99–99

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17272"></a>

## CrossArchitecturePathRegisteredEventHandler

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 106 · method

```
CrossArchitecturePathRegisteredEventHandler(IEnumerable<KeyValuePair<DirectoryReference, DirectoryReference>> sender, CrossArchitecturePathRegisteredEventArgs e)
```

Явное объявление · строки 106–106

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17273"></a>

## PathHashRegisteredEventHandler

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 113 · method

```
PathHashRegisteredEventHandler(IEnumerable<KeyValuePair<DirectoryReference, string>> sender, PathHashRegisteredEventArgs e)
```

Явное объявление · строки 113–113

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17274"></a>

## GetLibraryPath

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 136 · method

```
GetLibraryPath()
```

AST · строки 136–153

```
138 Объявляет — string arch = RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
139 Объявляет — string assemblyFolder = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location)!;
140 Если OperatingSystem.IsWindows()
142   Возвращает Path.Combine(assemblyFolder, "runtimes", $"win-{arch}", "native", "UbaHost.dll")
144 Иначе
144   Если OperatingSystem.IsLinux()
146     Возвращает Path.Combine(assemblyFolder, "runtimes", $"linux-{arch}", "native", "libUbaHost.so")
148   Иначе
148     Если OperatingSystem.IsMacOS()
150       Возвращает Path.Combine(assemblyFolder, "runtimes", $"osx-{arch}", "native", "libUbaHost.dylib")
152 Выбрасывает исключение — throw new PlatformNotSupportedException();
```

<a id="sym-17275"></a>

## DisallowedPathRegisteredEventArgs

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 159 · method

```
DisallowedPathRegisteredEventArgs(params DirectoryReference[] paths)
```

Комментарий исходника

```
<summary>
Event args for registering a remote disallowed path
</summary>
```

<a id="sym-17276"></a>

## CrossArchitecturePathRegisteredEventArgs

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 170 · method

```
CrossArchitecturePathRegisteredEventArgs(DirectoryReference path, DirectoryReference crossPath)
```

Комментарий исходника

```
<summary>
Event args for registering a cross architecture path
</summary>
```

<a id="sym-17277"></a>

## PathHashRegisteredEventArgs

Source/Programs/Shared/EpicGames.UBA/Utils.cs, строка 186 · method

```
PathHashRegisteredEventArgs(DirectoryReference path, string hash)
```

Комментарий исходника

```
<summary>
Event args for registering a path hash
</summary>
```

<a id="sym-17278"></a>

## InjectDynamicColumnTemplateStaticAttribute

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/EditorDataStorageUhtExtension.cs, строка 18 · method

```
InjectDynamicColumnTemplateStaticAttribute(StringBuilder builder, UhtType uhtType, int leadingTabs, string eolSequence)
```

AST · строки 18–24

```
20 Если uhtType.MetaData.ContainsKey(DynamicTemplateMetadata)
22   Вызывает builder.Append('\t', leadingTabs).Append("struct EditorDataStorage_DynamicColumnTemplate{};").Append(eolSequence)
```

<a id="sym-17279"></a>

## UhtCodeBlockComment

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeBlockComment.cs, строка 19 · method

```
UhtCodeBlockComment(StringBuilder builder, string text)
```

Границы Ctags · строки 19–24

```
21 Записывает в _builder значение builder
22 Записывает в _text значение text
23 Вызывает Begin()
```

<a id="sym-17280"></a>

## UhtCodeBlockComment

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeBlockComment.cs, строка 26 · method

```
UhtCodeBlockComment(StringBuilder builder, UhtType primaryType, string? text = null)
```

Границы Ctags · строки 26–32

```
28 Записывает в _builder значение builder
29 Записывает в _primaryType значение primaryType
30 Записывает в _text значение text
31 Вызывает Begin()
```

<a id="sym-17281"></a>

## UhtCodeBlockComment

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeBlockComment.cs, строка 34 · method

```
UhtCodeBlockComment(StringBuilder builder, UhtType primaryType, UhtType secondaryType, string? text = null)
```

Границы Ctags · строки 34–41

```
36 Записывает в _builder значение builder
37 Записывает в _primaryType значение primaryType
38 Записывает в _secondaryType значение secondaryType
39 Записывает в _text значение text
40 Вызывает Begin()
```

<a id="sym-17282"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeBlockComment.cs, строка 43 · method

```
Dispose()
```

AST · строки 43–46

```
45 Вызывает AppendText("End")
```

<a id="sym-17283"></a>

## Begin

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeBlockComment.cs, строка 48 · method

```
Begin()
```

AST · строки 48–52

```
50 Вызывает _builder.Append("\r\n")
51 Вызывает AppendText("Begin")
```

<a id="sym-17284"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeBlockComment.cs, строка 54 · method

```
AppendText(string startOrEnd)
```

AST · строки 54–78

```
56 Объявляет — int startLength = _builder.Length;
57 Вызывает _builder.Append("// ").Append(HighlightPrefix).Append(' ').Append(startOrEnd)
58 Если _primaryType != null
60   Вызывает _builder.Append(' ').Append(_primaryType.EngineType).Append(' ').Append(_primaryType.SourceName)
62 Если _secondaryType != null
64   Вызывает _builder.Append(' ').Append(_secondaryType.EngineType).Append(' ').Append(_secondaryType.SourceName)
66 Если !String.IsNullOrEmpty(_text)
68   Вызывает _builder.Append(' ').Append(_text)
70 Вызывает _builder.Append(' ')
71 Объявляет — int endLength = _builder.Length;
72 Объявляет — int lineLength = endLength - startLength;
73 Если lineLength < HighlightLength
75   Вызывает _builder.Append(HighlightChar, HighlightLength - lineLength)
77 Вызывает _builder.Append("\r\n")
```

<a id="sym-17285"></a>

## Tabs

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenExpressions.cs, строка 18 · method

```
Tabs(int count)
```

AST · строки 18–18

```
18 Результат выражения — new(count, s_tabs)
```

<a id="sym-17286"></a>

## SingletonRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenExpressions.cs, строка 20 · method

```
SingletonRef(IUhtObjectLinker provider, UhtObject? obj, UhtSingletonType type)
```

AST · строки 20–21

```
21 Результат выражения — new(provider, obj, type, false)
```

<a id="sym-17287"></a>

## ConstInitSingletonRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenExpressions.cs, строка 23 · method

```
ConstInitSingletonRef(IUhtObjectLinker provider, UhtObject? obj, bool explicitType = false)
```

AST · строки 23–24

```
24 Результат выражения — new(provider, obj, UhtSingletonType.ConstInit, explicitType)
```

<a id="sym-17288"></a>

## TabsExpression

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenExpressions.cs, строка 35 · method

```
TabsExpression(int Count, ReadOnlyMemory<char> Tabs)
```

Границы Ctags · строки 35–58

```
37 Вложенное определение — public string ToString(string? format, IFormatProvider? formatProvider) => $"{this}";
39 Вложенное определение — public bool TryFormat(Span<char> destination, out int charsWritten, ReadOnlySpan<char> format, IFormatProvider? provider)
```

<a id="sym-17289"></a>

## SimpleExpression

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenExpressions.cs, строка 67 · method

```
SimpleExpression(string? Prefix, string Unique, string? Suffix = null)
```

Границы Ctags · строки 67–73

```
69 Вложенное определение — public string ToString(string? format, IFormatProvider? formatProvider) => $"{this}";
71 Вложенное определение — public bool TryFormat(Span<char> destination, out int charsWritten, ReadOnlySpan<char> format, IFormatProvider? provider)
```

<a id="sym-17290"></a>

## SingletonRefExpression

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenExpressions.cs, строка 75 · method

```
SingletonRefExpression(IUhtObjectLinker Provider, UhtObject? Obj, UhtSingletonType Type, bool Explicit)
```

Границы Ctags · строки 75–87

```
77 Вложенное определение — public string ToString(string? format, IFormatProvider? formatProvider) => $"{this}";
79 Вложенное определение — public bool TryFormat(Span<char> destination, out int charsWritten, ReadOnlySpan<char> format, IFormatProvider? provider) => (Obj, Type, Obj?.IsCrossModuleRef(Provider)) switch
```

<a id="sym-17291"></a>

## IsCrossModuleRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 94 · method

```
IsCrossModuleRef(UhtObject obj)
```

Комментарий исходника

```
<summary>
Used by code generation to determine how a reference should be linked, i.e. by direct pointer or by encoded pointe requiring runtime fixup.
</summary>
<param name="obj"></param>
<returns>True if the object should be linked as a cross-module reference</returns>
```

<a id="sym-17292"></a>

## GetModuleIndex

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 101 · method

```
GetModuleIndex(UhtModule obj)
```

Комментарий исходника

```
<summary>

</summary>
<param name="obj"></param>
<returns></returns>
```

<a id="sym-17293"></a>

## GetObjectIndex

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 108 · method

```
GetObjectIndex(UhtObject obj)
```

Комментарий исходника

```
<summary>

</summary>
<param name="obj"></param>
<returns></returns>
```

<a id="sym-17294"></a>

## CodeGenerator

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 117 · method

```
CodeGenerator(IUhtExportFactory factory)
```

AST · строки 117–121

```
119 Объявляет — UhtCodeGenerator generator = new(factory);
120 Вызывает generator.Generate()
```

<a id="sym-17295"></a>

## UhtCodeGenerator

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 173 · method

```
UhtCodeGenerator(IUhtExportFactory factory)
```

Границы Ctags · строки 173–179

```
175 Записывает в Factory значение factory
176 Записывает в HeaderInfos значение new HeaderInfo[Factory.Session.HeaderFileTypeCount]
177 Записывает в ObjectInfos значение new ObjectInfo[Factory.Session.ObjectTypeCount]
178 Записывает в PackageInfos значение new PackageInfo[Factory.Session.PackageTypeCount]
```

<a id="sym-17296"></a>

## Generate

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 181 · method

```
Generate()
```

AST · строки 181–266

```
183 Объявляет — List<Task?> prereqs = [];
185 Записывает в FastArraySerializer значение Session.FindType(null, UhtFindOptions.SourceName | UhtFindOptions.ScriptStruct, "FFastArraySerializer") as UhtScriptStruct
189 Если Session.GoWide
191   Вызывает Parallel.ForEach(Factory.Session.Modules, module => { InitModuleInfo(module); })
197 Иначе
198   Перебор — foreach (UhtModule module in Factory.Session.Modules)
200     Вызывает InitModuleInfo(module)
205 Перебор — foreach (UhtHeaderFile headerFile in Session.SortedHeaderFiles)
207   Если headerFile.ShouldExport
209     Вызывает prereqs.Clear()
210     Перебор — foreach (UhtHeaderFile referenced in headerFile.ReferencedHeadersNoLock)
212       Если headerFile != referenced
214         Вызывает prereqs.Add(HeaderInfos[referenced.HeaderFileTypeIndex].Task)
218     Записывает в HeaderInfos[headerFile.HeaderFileTypeIndex].Task значение Factory.CreateTask(prereqs, factory => { new UhtHeaderCodeGeneratorHFile(this, headerFile).Generate(factory); new UhtHeaderCodeGeneratorCppFile(this, headerFile).Generate(factory); })
226   Иначе
228     Записывает в HeaderInfos[headerFile.HeaderFileTypeIndex].Task значение Factory.CreateTask(prereqs, factory => { new UhtHeaderCodeGeneratorHFile(this, headerFile).Generate(factory); new UhtHeaderCodeGeneratorCppFile(this, headerFile).Generate(factory); })
238 Объявляет — List<Task?> generatedModules = new(Session.Modules.Count);
239 Перебор — foreach (UhtModule module in Session.Modules)
241   Вызывает prereqs.Clear()
242   Перебор — foreach (UhtHeaderFile headerFile in module.Headers)
244     Вызывает prereqs.Add(HeaderInfos[headerFile.HeaderFileTypeIndex].Task)
247   Вызывает generatedModules.Add(Factory.CreateTask(prereqs, factory => { List<UhtHeaderFile> moduleSortedHeaders = GetSortedHeaderFiles(module); new UhtPackageCodeGeneratorHFile(this, module).Generate(factory, moduleSortedHeaders); new UhtPackageCodeGeneratorCppFile(this, module).Generate(factory, moduleSortedHeaders); }))
257 Объявляет — List<Task> moduleTasks = new(generatedModules.Count);
258 Перебор — foreach (Task? output in generatedModules)
260   Если output != null
262     Вызывает moduleTasks.Add(output)
265 Вызывает Task.WaitAll([.. moduleTasks])
```

<a id="sym-17297"></a>

## GetExternalDecl

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 300 · method

```
GetExternalDecl(UhtObject obj, UhtSingletonType type)
```

AST · строки 300–303

```
302 Возвращает GetExternalDecl(obj.ObjectTypeIndex, type)
```

<a id="sym-17298"></a>

## GetExternalDecl

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 311 · method

```
GetExternalDecl(int objectIndex, UhtSingletonType type)
```

AST · строки 311–324

```
313 Выбор ветви — switch (type)
314   Операция — { case UhtSingletonType.Registered: case UhtSingletonType.Unregistered: return ObjectInfos[objectIndex].RegisteredExternalDecl; case UhtSingletonType.ConstInit: return ObjectInfos[objectIndex].ConstInitExternalDecl; case UhtSingletonType.Statics: throw new UhtIceException($"Statics struct for {ObjectInfos[objectIndex].StaticsName} cannot be imported across translation units"); }
323 Выбрасывает исключение — throw new UhtIceException($"Invalid UhtSingletonType value {type}");
```

<a id="sym-17299"></a>

## InitModuleInfo

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 328 · method

```
InitModuleInfo(UhtModule module)
```

AST · строки 328–340

```
330 Объявляет — StringBuilder builder = new();
332 Перебор — foreach (UhtPackage package in module.Packages)
334   Вызывает InitPackageInfo(builder, package)
336 Перебор — foreach (UhtHeaderFile headerFile in module.Headers)
338   Вызывает InitHeaderInfo(builder, headerFile)
```

<a id="sym-17300"></a>

## InitPackageInfo

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 342 · method

```
InitPackageInfo(StringBuilder builder, UhtPackage package)
```

AST · строки 342–357

```
344 Объявляет — ref PackageInfo packageInfo = ref PackageInfos[package.PackageTypeIndex];
345 Записывает в packageInfo.StrippedName значение package.SourceName.Replace('/', '_')
348 Объявляет — ref ObjectInfo objectInfo = ref ObjectInfos[package.ObjectTypeIndex];
349 Вызывает builder.Clear()
350 Вызывает builder.Append("Z_Construct_UPackage_")
351 Вызывает builder.Append(packageInfo.StrippedName)
352 Записывает в objectInfo.RegisteredSingletonName значение builder.ToString()
353 Записывает в objectInfo.StaticsName значение $"{objectInfo.RegisteredSingletonName}_Statics"
354 Записывает в objectInfo.RegisteredExternalDecl значение $"\tUPackage* {objectInfo.RegisteredSingletonName}(ETypeConstructPhase);\r\n"
355 Записывает в objectInfo.ConstInitSingletonName значение $"Z_ConstInit_UPackage_{packageInfo.StrippedName}"
356 Записывает в objectInfo.ConstInitExternalDecl значение $"\textern UE_CONSTINIT_UOBJECT_DECL UPackage {objectInfo.ConstInitSingletonName};\r\n"
```

<a id="sym-17301"></a>

## InitHeaderInfo

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 359 · method

```
InitHeaderInfo(StringBuilder builder, UhtHeaderFile headerFile)
```

AST · строки 359–419

```
361 Объявляет — ref HeaderInfo headerInfo = ref HeaderInfos[headerFile.HeaderFileTypeIndex];
364 Записывает в headerInfo.IncludePath значение Factory.GetModuleShortestIncludePath(headerFile.Module, headerFile.FilePath)
367 Объявляет — string filePath = headerFile.FilePath;
368 Объявляет — bool isRelative = !Path.IsPathRooted(filePath);
369 Если !isRelative && Session.EngineDirectory != null
371   Объявляет — string? directory = Path.GetDirectoryName(Session.EngineDirectory);
372   Если !String.IsNullOrEmpty(directory)
374     Записывает в filePath значение Path.GetRelativePath(directory, filePath)
375     Записывает в isRelative значение !Path.IsPathRooted(filePath)
378 Если !isRelative && Session.ProjectDirectory != null
380   Объявляет — string? directory = Path.GetDirectoryName(Session.ProjectDirectory);
381   Если !String.IsNullOrEmpty(directory)
383     Записывает в filePath значение Path.GetRelativePath(directory, filePath)
384     Записывает в isRelative значение !Path.IsPathRooted(filePath)
387 Записывает в filePath значение filePath.Replace('\\', '/')
388 Если isRelative
390   Цикл с условием — while (filePath.StartsWith("../", StringComparison.Ordinal))
392     Записывает в filePath значение filePath[3..]
396 Объявляет — char[] outFilePath = new char[filePath.Length + 4];
397 Записывает в outFilePath[0] значение 'F'
398 Записывает в outFilePath[1] значение 'I'
399 Записывает в outFilePath[2] значение 'D'
400 Записывает в outFilePath[3] значение '_'
401 Цикл — for (int index = 0; index < filePath.Length; ++index)
403   Записывает в outFilePath[index + 4] значение UhtFCString.IsAlnum(filePath[index]) ? filePath[index] : '_'
405 Записывает в headerInfo.FileId значение new string(outFilePath)
407 Перебор — foreach (UhtType headerFileChild in headerFile.Children)
409   Если headerFileChild is UhtObject obj
411     Объявляет — UhtPackage? package = obj.Outer as UhtPackage;
412     Если package == null
414       Выбрасывает исключение — throw new UhtIceException("Expected type defined in a header to have a package outer");
416     Вызывает InitObjectInfo(builder, package, ref headerInfo, obj)
```

<a id="sym-17302"></a>

## InitObjectInfo

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 421 · method

```
InitObjectInfo(StringBuilder builder, UhtPackage package, ref HeaderInfo headerInfo, UhtObject obj)
```

AST · строки 421–512

```
423 Объявляет — ref ObjectInfo objectInfo = ref ObjectInfos[obj.ObjectTypeIndex];
425 Вызывает builder.Clear()
428 Вызывает builder.Append("Z_Construct_U").Append(obj.EngineClassName).AppendOuterNames(obj)
430 Объявляет — string api = obj.Module.Api;
431 Если obj is UhtClass classObj
433   Если classObj.ClassExportFlags.HasExactFlags(UhtClassExportFlags.HasReplciatedProperties, UhtClassExportFlags.SelfHasReplicatedProperties)
435     Записывает в headerInfo.NeedsPushModelHeaders значение true
437   Вызывает InitVerseInfo(ref headerInfo, classObj)
438   Если classObj.ClassType == UhtClassType.NativeInterface
440     Если classObj.AlternateObject != null
442       Записывает в ObjectInfos[classObj.AlternateObject.ObjectTypeIndex].NativeInterface значение classObj
446 Иначе
446   Если obj is UhtScriptStruct scriptStructObj
448     Вызывает InitVerseInfo(ref headerInfo, scriptStructObj)
452     Если scriptStructObj.IsChildOf(FastArraySerializer)
455       Если scriptStructObj.Super != null && ObjectInfos[scriptStructObj.Super.ObjectTypeIndex].FastArrayProperty != null
457         Записывает в objectInfo.FastArrayProperty значение ObjectInfos[scriptStructObj.Super.ObjectTypeIndex].FastArrayProperty
461       Перебор — foreach (UhtType child in scriptStructObj.Children)
463         Если child is UhtProperty property
465           Если !property.PropertyFlags.HasAnyFlags(EPropertyFlags.RepSkip) && property is UhtArrayProperty
467             Если objectInfo.FastArrayProperty != null
469               Записывает в objectInfo.FastArrayProperty значение null
470               Выходит из ближайшего цикла или switch — break;
472             Записывает в objectInfo.FastArrayProperty значение property
476       Если objectInfo.FastArrayProperty != null
478         Записывает в headerInfo.NeedsFastArrayHeaders значение true
482   Иначе
482     Если obj is UhtEnum enumObj
484       Если enumObj.IsVerseField
486         Записывает в headerInfo.NeedsVerseCodeGen значение true
490 Записывает в objectInfo.RegisteredSingletonName значение builder.ToString()
491 Записывает в objectInfo.StaticsName значение $"{objectInfo.RegisteredSingletonName}_Statics"
492 Записывает в objectInfo.RegisteredExternalDecl значение $"\t{api}U{obj.EngineLinkClassName}* {objectInfo.RegisteredSingletonName}(ETypeConstructPhase);\r\n"
493 Если obj is UhtPartial
495   Записывает в objectInfo.ConstInitSingletonName значение $"{objectInfo.RegisteredSingletonName}_PartialParams"
496   Записывает в objectInfo.ConstInitExternalDecl значение $"\textern UE_CONSTINIT_UOBJECT_DECL UE::CoreUObject::Private::FPartialClass {objectInfo.ConstInitSingletonName};\r\n"
499 Иначе
500   Записывает в objectInfo.ConstInitSingletonName значение objectInfo.RegisteredSingletonName.Replace("Z_Construct_", "Z_ConstInit_", StringComparison.InvariantCultureIgnoreCase)
501   Записывает в objectInfo.ConstInitExternalDecl значение $"\textern UE_CONSTINIT_UOBJECT_DECL TNoDestroy<U{obj.EngineClassName}> {objectInfo.ConstInitSingletonName};\r\n"
505 Перебор — foreach (UhtType child in obj.Children)
507   Если child is UhtObject childObject
509     Вызывает InitObjectInfo(builder, package, ref headerInfo, childObject)
```

<a id="sym-17303"></a>

## InitVerseInfo

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 519 · method

```
InitVerseInfo(ref HeaderInfo headerInfo, UhtStruct structObj)
```

AST · строки 519–555

```
521 Если structObj.IsVerseField
523   Записывает в headerInfo.NeedsVerseCodeGen значение true
525 Перебор — foreach (UhtType childType in structObj.Children)
527   Если childType is UhtProperty childProperty
529     Если childProperty.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TVal)
531       Записывает в headerInfo.NeedsVerseField значение true
533     Если childProperty.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TPtr)
535       Записывает в headerInfo.NeedsVersePointer значение true
537     Если childProperty.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TVerseTask)
539       Записывает в headerInfo.NeedsVerseTask значение true
541     Если childProperty.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TVerseCall)
543       Записывает в headerInfo.NeedsVerseCoroutine значение true
545     Если !headerInfo.NeedsVerseValue && childProperty is UhtVerseValueProperty
547       Записывает в headerInfo.NeedsVerseValue значение true
549     Если !headerInfo.NeedsVerseString && childProperty is UhtVerseStringProperty
551       Записывает в headerInfo.NeedsVerseString значение true
```

<a id="sym-17304"></a>

## GetSortedHeaderFiles

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 564 · method

```
GetSortedHeaderFiles(UhtModule module)
```

AST · строки 564–576

```
566 Объявляет — List<UhtHeaderFile> sortedHeaders = new(module.Headers.Count);
567 Перебор — foreach (UhtHeaderFile headerFile in module.Headers)
569   Если headerFile.ShouldExport
571     Вызывает sortedHeaders.Add(headerFile)
574 Вызывает sortedHeaders.Sort((lhs, rhs) => { return StringComparerUE.OrdinalIgnoreCase.Compare(lhs.FilePath, rhs.FilePath); })
575 Возвращает sortedHeaders
```

<a id="sym-17305"></a>

## IsCrossModuleRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtCodeGenerator.cs, строка 588 · method

```
IsCrossModuleRef(this UhtObject obj, IUhtObjectLinker linker)
```

AST · строки 588–588

```
588 Результат выражения — linker.IsCrossModuleRef(obj)
```

<a id="sym-17306"></a>

## UhtHeaderCodeGenerator

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 42 · method

```
UhtHeaderCodeGenerator(UhtCodeGenerator codeGenerator, UhtHeaderFile headerFile)
```

Границы Ctags · строки 42–46

```
45 Записывает в HeaderFile значение headerFile
```

<a id="sym-17307"></a>

## AppendEventParameter

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 49 · method

```
AppendEventParameter(StringBuilder builder, UhtFunction function, string strippedFunctionName, UhtPropertyTextType textType, bool outputConstructor, int tabs, string endl)
```

AST · строки 49–114

```
51 Если !WillExportEventParameters(function)
53   Возвращает builder
56 Объявляет — string eventParameterStructName = GetEventStructParametersName(function.Outer, strippedFunctionName);
58 Вызывает builder.AppendTabs(tabs).Append("struct ").Append(eventParameterStructName).Append(endl)
59 Вызывает builder.AppendTabs(tabs).Append('{').Append(endl)
61 Операция — ++tabs
62 Перебор — foreach (UhtType functionChild in function.Children)
64   Если functionChild is UhtProperty property
66     Объявляет — bool emitConst = property.PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm) && property is UhtObjectProperty;
72     Объявляет — bool isConstParam = property is UhtInterfaceProperty && !property.PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm);
73     Объявляет — bool isOnConstClass = false;
74     Если property is UhtObjectProperty objectProperty
76       Записывает в isOnConstClass значение objectProperty.Class.ClassFlags.HasAnyFlags(EClassFlags.Const)
79     Если isConstParam || isOnConstClass
81       Записывает в emitConst значение false
85     Вызывает builder.AppendTabs(tabs)
86     Если emitConst
88       Вызывает builder.Append("const ")
91     Вызывает builder.AppendFullDecl(property, textType, false)
92     Вызывает builder.Append(';').Append(endl)
96 Если outputConstructor
98   Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
99   Если returnProperty != null && returnProperty.PropertyCaps.HasAnyFlags(UhtPropertyCaps.RequiresNullConstructorArg)
101     Вызывает builder.Append(endl)
102     Вызывает builder.AppendTabs(tabs).Append("/** Constructor, initializes return property only **/").Append(endl)
103     Вызывает builder.AppendTabs(tabs).Append(eventParameterStructName).Append("()").Append(endl)
104     Вызывает builder.AppendTabs(tabs + 1).Append(": ").Append(returnProperty.SourceName).Append('(').AppendNullConstructorArg(returnProperty, true).Append(')').Append(endl)
105     Вызывает builder.AppendTabs(tabs).Append('{').Append(endl)
106     Вызывает builder.AppendTabs(tabs).Append('}').Append(endl)
109 Операция — --tabs
111 Вызывает builder.AppendTabs(tabs).Append("};").Append(endl)
113 Возвращает builder
```

<a id="sym-17308"></a>

## WillExportEventParameters

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 116 · method

```
WillExportEventParameters(UhtFunction function)
```

AST · строки 116–119

```
118 Возвращает function.Children.Count > 0
```

<a id="sym-17309"></a>

## AppendNativeFunctionHeader

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 153 · method

```
AppendNativeFunctionHeader(StringBuilder builder, UhtFunction function, UhtPropertyTextType textType, bool isDeclaration, string? alternateFunctionName, string? extraParam, UhtFunctionExportFlags extraExportFlags, int tabs, string endl)
```

AST · строки 153–298

```
156 Объявляет — UhtClass? outerClass = function.Outer as UhtClass;
157 Объявляет — UhtFunctionExportFlags exportFlags = function.FunctionExportFlags | extraExportFlags;
158 Объявляет — bool isDelegate = function.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate);
159 Объявляет — bool isInterface = !isDelegate && (outerClass != null && outerClass.ClassFlags.HasAnyFlags(EClassFlags.Interface));
160 Объявляет — bool isK2Override = function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent);
162 Вызывает builder.AppendTabs(tabs)
164 Если isDeclaration
168   Если textType != UhtPropertyTextType.EventFunctionArgOrRetVal && !(outerClass != null && outerClass.ClassFlags.HasAnyFlags(EClassFlags.RequiredAPI)) && exportFlags.HasAnyFlags(UhtFunctionExportFlags.RequiredAPI) && (!isInterface || textType == UhtPropertyTextType.InterfaceFunctionArgOrRetVal)
172     Вызывает builder.Append(Module.Api)
175   Если textType == UhtPropertyTextType.InterfaceFunctionArgOrRetVal
177     Вызывает builder.Append("static ")
180   Иначе
181     Объявляет — bool isVirtual = false;
182     Если outerClass != null && outerClass.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.Final)
186     Иначе
186       Если isK2Override
188         Записывает в isVirtual значение true
191       Иначе
191         Если isInterface
193           Записывает в isVirtual значение true
196         Иначе
196           Если textType != UhtPropertyTextType.EventFunctionArgOrRetVal && !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Static) && !exportFlags.HasAnyFlags(UhtFunctionExportFlags.Final)
200             Записывает в isVirtual значение true
203     Если isVirtual
205       Вызывает builder.Append("virtual ")
207     Иначе
207       Если exportFlags.HasAnyFlags(UhtFunctionExportFlags.Inline)
209         Вызывает builder.Append("inline ")
214 Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
215 Если returnProperty != null
217   Если returnProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm)
219     Вызывает builder.Append("const ")
221   Вызывает builder.AppendPropertyText(returnProperty, textType)
224 Иначе
225   Вызывает builder.Append("void")
228 Вызывает builder.Append(' ')
229 Если !isDeclaration && outerClass != null
231   Вызывает builder.AppendClassSourceNameOrInterfaceName(outerClass).Append("::")
234 Если alternateFunctionName != null
236   Вызывает builder.Append(alternateFunctionName)
239 Иначе
240   Выбор ветви — switch (textType)
241     Операция — { case UhtPropertyTextType.InterfaceFunctionArgOrRetVal: builder.Append("Execute_").Append(function.SourceName); break; case UhtPropertyTextType.EventFunctionArgOrRetVal: builder.Append(function.MarshalAndCallName); break; case UhtPropertyTextType.ClassFunctionArgOrRetVal: builder.Append(function.CppImplName); break; default: throw new UhtIceException("Unexpected type text"); }
256 Вызывает AppendParameters(builder, function, textType, extraParam, false)
258 Если textType != UhtPropertyTextType.InterfaceFunctionArgOrRetVal
260   Если !isDelegate && function.FunctionFlags.HasAnyFlags(EFunctionFlags.Const)
262     Вызывает builder.Append(" const")
265   Если isInterface && isDeclaration
268     Если isK2Override
271       Вызывает builder.Append(" {")
272       Если returnProperty != null
274         Если returnProperty is UhtByteProperty byteProperty && byteProperty.Enum != null
276           Вызывает builder.Append(" return TEnumAsByte<").Append(byteProperty.Enum.CppType).Append(">(").AppendNullConstructorArg(returnProperty, false).Append("); ")
278         Иначе
278           Если returnProperty is UhtEnumProperty enumProperty && enumProperty.Enum.CppForm != UhtEnumCppForm.EnumClass
280             Вызывает builder.Append(" return TEnumAsByte<").Append(enumProperty.Enum.CppType).Append(">(").AppendNullConstructorArg(returnProperty, false).Append("); ")
283           Иначе
284             Вызывает builder.Append(" return ").AppendNullConstructorArg(returnProperty, false).Append("; ")
287       Вызывает builder.Append('}')
290     Иначе
291       Вызывает builder.Append("=0")
295 Вызывает builder.Append(endl)
297 Возвращает builder
```

<a id="sym-17310"></a>

## AppendFindUFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 302 · method

```
AppendFindUFunction(StringBuilder builder, UhtClass classObj, UhtFunction function, int tabs, string endl = "\r\n")
```

AST · строки 302–315

```
304 Вызывает builder .AppendTabs(tabs) .Append("UFunction* Func = FindFunctionChecked(") .Append("NAME_") .Append(classObj.SourceName) .Append('_') .Append(function.EngineName) .Append(");") .Append(endl)
314 Возвращает builder
```

<a id="sym-17311"></a>

## AppendEventFunctionPrologue

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 317 · method

```
AppendEventFunctionPrologue(StringBuilder builder, UhtFunction function, string functionName, int tabs, string endl, bool addEventParameterStruct, bool bAddFunctionScopeBracket = true)
```

AST · строки 317–364

```
319 Если bAddFunctionScopeBracket
321   Вызывает builder.AppendTabs(tabs).Append('{').Append(endl)
324 Если function.Children.Count == 0
326   Возвращает builder
329 Операция — ++tabs
331 Если addEventParameterStruct
333   Вызывает AppendEventParameter(builder, function, functionName, UhtPropertyTextType.EventParameterMember, true, tabs, "\r\n")
336 Объявляет — string eventParameterStructName = GetEventStructParametersName(function.Outer, functionName);
338 Вызывает builder.AppendTabs(tabs).Append(eventParameterStructName).Append(" Parms;").Append(endl)
341 Перебор — foreach (UhtType parameter in function.ParameterProperties.Span)
343   Если parameter is UhtProperty property
345     Если property.IsStaticArray
347       Вызывает builder.AppendTabs(tabs).Append("FMemory::Memcpy(Parm.") .Append(property.SourceName).Append(',') .Append(property.SourceName).Append(",sizeof(Parms.") .Append(property.SourceName).Append(");").Append(endl)
353     Иначе
354       Вызывает builder.AppendTabs(tabs).Append("Parms.").Append(property.SourceName).Append('=').Append(property.SourceName)
355       Если property is UhtBoolProperty
357         Вызывает builder.Append(" ? true : false")
359       Вызывает builder.Append(';').Append(endl)
363 Возвращает builder
```

<a id="sym-17312"></a>

## AppendEventFunctionEpilogue

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 366 · method

```
AppendEventFunctionEpilogue(StringBuilder builder, UhtFunction function, int tabs, string endl, bool bAddFunctionScopeBracket = true)
```

AST · строки 366–433

```
368 Операция — ++tabs
371 Перебор — foreach (UhtType parameter in function.ParameterProperties.Span)
373   Если parameter is UhtProperty property
375     Если property.PropertyFlags.HasExactFlags(EPropertyFlags.ConstParm | EPropertyFlags.OutParm, EPropertyFlags.OutParm)
377       Если property.IsStaticArray
379         Вызывает builder .AppendTabs(tabs) .Append("FMemory::Memcpy(&") .Append(property.SourceName) .Append(",&Parms.") .Append(property.SourceName) .Append(",sizeof(") .Append(property.SourceName) .Append("));").Append(endl)
390       Иначе
391         Вызывает builder .AppendTabs(tabs) .Append(property.SourceName) .Append("=Parms.") .Append(property.SourceName) .Append(';').Append(endl)
403 Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
404 Если returnProperty != null
407   Если returnProperty is UhtBoolProperty
409     Вызывает builder .AppendTabs(tabs) .Append("return !!Parms.") .Append(returnProperty.SourceName) .Append(';').Append(endl)
416   Иначе
417     Вызывает builder .AppendTabs(tabs) .Append("return Parms.") .Append(returnProperty.SourceName) .Append(';').Append(endl)
425 Операция — --tabs
427 Если bAddFunctionScopeBracket
429   Вызывает builder.AppendTabs(tabs).Append('}').Append(endl)
432 Возвращает builder
```

<a id="sym-17313"></a>

## AppendParameters

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 435 · method

```
AppendParameters(StringBuilder builder, UhtFunction function, UhtPropertyTextType textType, string? extraParameter, bool skipParameterName)
```

AST · строки 435–465

```
437 Объявляет — bool needsSeparator = false;
439 Вызывает builder.Append('(')
441 Если extraParameter != null
443   Вызывает builder.Append(extraParameter)
444   Записывает в needsSeparator значение true
447 Перебор — foreach (UhtType parameter in function.ParameterProperties.Span)
449   Если parameter is UhtProperty property
451     Если needsSeparator
453       Вызывает builder.Append(", ")
456     Иначе
457       Записывает в needsSeparator значение true
459     Вызывает builder.AppendFullDecl(property, textType, skipParameterName)
463 Вызывает builder.Append(')')
464 Возвращает builder
```

<a id="sym-17314"></a>

## IsRpcFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 467 · method

```
IsRpcFunction(UhtFunction function)
```

AST · строки 467–472

```
469 Возвращает function.FunctionFlags.HasAnyFlags(EFunctionFlags.Native) && !function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.CustomThunk)
```

<a id="sym-17315"></a>

## IsCallbackFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 474 · method

```
IsCallbackFunction(UhtFunction function)
```

AST · строки 474–477

```
476 Возвращает function.FunctionFlags.HasAnyFlags(EFunctionFlags.Event) && function.SuperFunction == null
```

<a id="sym-17316"></a>

## ShouldExportFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 484 · method

```
ShouldExportFunction(UhtFunction function)
```

AST · строки 484–524

```
487 Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNativeCallable)
489   Возвращает true
493 Объявляет — bool isBlueprintNativeEvent = function.FunctionFlags.HasAllFlags(EFunctionFlags.BlueprintEvent | EFunctionFlags.Native);
494 Если !isBlueprintNativeEvent
496   Если function.Outer != null
498     Если function.Outer is UhtClass classObj
500       Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
502         Возвращает true
509 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Static)
511   Возвращает true
516 Цикл — for (UhtFunction? parentFunction = function.SuperFunction; parentFunction != null; parentFunction = parentFunction.SuperFunction)
518   Если parentFunction.FunctionFlags.HasAnyFlags(EFunctionFlags.Native)
520     Возвращает false
523 Возвращает true
```

<a id="sym-17317"></a>

## GetConstructorType

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 542 · method

```
GetConstructorType(UhtClass classObj)
```

AST · строки 542–583

```
544 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasConstructor)
549   Объявляет — bool superClassObjectInitializerConstructorDeclared = true;
550   Объявляет — UhtClass? superClass = classObj.SuperClass;
551   Если superClass != null
553     Если !superClass.HeaderFile.IsNoExportTypes
555       Записывает в superClassObjectInitializerConstructorDeclared значение GetConstructorType(superClass) == ConstructorType.ObjectInitializer
559   Если superClassObjectInitializerConstructorDeclared
561     Возвращает ConstructorType.ObjectInitializer
564   Иначе
565     Возвращает ConstructorType.Default
569 Иначе
570   Если classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasObjectInitializerConstructor)
572     Возвращает ConstructorType.ObjectInitializer
574   Иначе
574     Если classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasDefaultConstructor)
576       Возвращает ConstructorType.Default
579     Иначе
580       Возвращает ConstructorType.ForbiddenDefault
```

<a id="sym-17318"></a>

## GetSparseDataStructsToExport

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 591 · method

```
GetSparseDataStructsToExport(UhtClass classObj)
```

AST · строки 591–607

```
593 Объявляет — string[]? sparseDataTypes = classObj.MetaData.GetStringArray(UhtNames.SparseClassDataTypes);
594 Если sparseDataTypes != null
596   Объявляет — HashSet<string> baseSparseDataTypes = new(classObj.SuperClass?.MetaData.GetStringArray(UhtNames.SparseClassDataTypes) ?? [], StringComparer.OrdinalIgnoreCase);
597   Перебор — foreach (string sparseDataType in sparseDataTypes)
599     Объявляет — UhtScriptStruct? sparseScriptStruct = classObj.FindType(UhtFindOptions.EngineName | UhtFindOptions.ScriptStruct | UhtFindOptions.NoSelf, sparseDataType) as UhtScriptStruct;
600     Цикл с условием — while (sparseScriptStruct != null && !baseSparseDataTypes.Contains(sparseScriptStruct.EngineName))
602       Передаёт управление итератору — yield return sparseScriptStruct;
603       Записывает в sparseScriptStruct значение sparseScriptStruct.SuperScriptStruct
```

<a id="sym-17319"></a>

## NeedFieldNotifyCodeGen

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 611 · method

```
NeedFieldNotifyCodeGen(UhtClass classObj)
```

AST · строки 611–616

```
613 Возвращает !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasCustomFieldNotify) && classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasFieldNotify)
```

<a id="sym-17320"></a>

## GetNotifyTypeName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 618 · method

```
GetNotifyTypeName(UhtType notifyType)
```

AST · строки 618–632

```
620 Если notifyType is UhtProperty property
622   Возвращает property.SourceName
624 Иначе
624   Если notifyType is UhtFunction function
626     Возвращает function.CppImplName
629   Иначе
630     Выбрасывает исключение — throw new UhtIceException("Unexpected type in notification code generation");
```

<a id="sym-17321"></a>

## GetFieldNotifyTypes

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 634 · method

```
GetFieldNotifyTypes(UhtClass classObj)
```

AST · строки 634–655

```
636 Объявляет — UhtUsedDefineScopes<UhtType> notifyTypes = new(classObj.Children.Where(x => { if (x is UhtProperty property) { return property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.FieldNotify); } else if (x is UhtFunction function) { return function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.FieldNotify); } else { return false; } }));
653 Вызывает notifyTypes.Instances.SortBy(x => (x is UhtProperty ? 0 : 1) * (int)UhtDefineScope.ScopeCount + x.DefineScope)
654 Возвращает notifyTypes
```

<a id="sym-17322"></a>

## GetAutoGetterSetterProperties

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 659 · method

```
GetAutoGetterSetterProperties(UhtClass classObj)
```

AST · строки 659–665

```
661 Объявляет — UhtUsedDefineScopes<UhtProperty> properties = new(classObj.Properties.Where( x => x.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterSpecifiedAuto | UhtPropertyExportFlags.SetterSpecifiedAuto )));
664 Возвращает properties
```

<a id="sym-17323"></a>

## GetMacroLineNumber

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 671 · method

```
GetMacroLineNumber(this UhtType type)
```

AST · строки 671–681

```
673 Возвращает type switch { UhtClass classObj => classObj.GeneratedBodyLineNumber, UhtScriptStruct scriptStruct => scriptStruct.MacroDeclaredLineNumber, UhtPartial partial => partial.MacroDeclaredLineNumber, UhtFunction function => function.MacroLineNumber, _ => throw new UhtException(type, "Can not use given type to create a macro"), }
```

<a id="sym-17324"></a>

## GetScopeSuffix

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 683 · method

```
GetScopeSuffix(this UhtDefineScope definedScope)
```

AST · строки 683–695

```
685 Возвращает definedScope switch { UhtDefineScope.None => "", UhtDefineScope.EditorOnlyData => "_EOD", UhtDefineScope.Editor => "_EDITOR", UhtDefineScope.Tests => "_TESTS", UhtDefineScope.VerseVM => "_VM", UhtDefineScope.VerseBPVM => "_BPVM", _ => $"_{(int)definedScope}", }
```

<a id="sym-17325"></a>

## AppendMacroName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 697 · method

```
AppendMacroName(this StringBuilder builder, string fileId, int lineNumber, string macroSuffix)
```

AST · строки 697–701

```
699 Вызывает builder.Append(fileId).Append('_').Append(lineNumber).Append('_').Append(macroSuffix)
700 Возвращает builder
```

<a id="sym-17326"></a>

## AppendMacroName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 703 · method

```
AppendMacroName(this StringBuilder builder, UhtHeaderCodeGenerator generator, int lineNumber, string macroSuffix)
```

AST · строки 703–706

```
705 Возвращает builder.AppendMacroName(generator.FileId, lineNumber, macroSuffix)
```

<a id="sym-17327"></a>

## AppendMacroName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 708 · method

```
AppendMacroName(this StringBuilder builder, UhtHeaderCodeGenerator generator, UhtType type, string macroSuffix)
```

AST · строки 708–711

```
710 Возвращает builder.AppendMacroName(generator, type.GetMacroLineNumber(), macroSuffix)
```

<a id="sym-17328"></a>

## AppendMacroName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 723 · method

```
AppendMacroName(this StringBuilder builder, string fileId, int lineNumber, string macroSuffix, UhtDefineScope defineScope, bool includeSuffix)
```

AST · строки 723–731

```
725 Вызывает builder.AppendMacroName(fileId, lineNumber, macroSuffix)
726 Если includeSuffix && defineScope != UhtDefineScope.None
728   Вызывает builder.Append(defineScope.GetScopeSuffix())
730 Возвращает builder
```

<a id="sym-17329"></a>

## AppendVerseNativeCallableReturnType

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 739 · method

```
AppendVerseNativeCallableReturnType(this StringBuilder builder, UhtFunction function)
```

AST · строки 739–778

```
741 Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
742 Объявляет — bool isIncompleteReturn = function.Session.IsIncompleteReturn(returnProperty);
743 Объявляет — bool isSuspends = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends);
744 Объявляет — bool isIfNoRuntimeError = returnProperty != null && !isIncompleteReturn;
746 Если isSuspends
748   Вызывает builder.Append("TVerseTask<")
750 Иначе
750   Если isIfNoRuntimeError
752     Вызывает builder.Append("TIfNoRuntimeError<")
755 Если returnProperty == null
757   Вызывает builder.Append("void")
759 Иначе
759   Если isIncompleteReturn
761     Вызывает builder.Append("EVerseNativeCallResult")
764   Иначе
765     Вызывает builder.AppendTokens(returnProperty.TypeTokens.AllTokens)
768 Если isSuspends || isIfNoRuntimeError
770   Вызывает builder.Append("> ")
773 Иначе
774   Вызывает builder.Append(' ')
777 Возвращает builder
```

<a id="sym-17330"></a>

## AppendVerseNativeCallableSignature

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 788 · method

```
AppendVerseNativeCallableSignature(this StringBuilder builder, UhtClass? classObj, UhtFunction function, string classNameSuffix)
```

AST · строки 788–806

```
790 Вызывает builder.AppendVerseNativeCallableReturnType(function)
792 Если classObj != null
794   Вызывает builder.AppendClassSourceNameOrInterfaceName(classObj).Append(classNameSuffix).Append("::")
796 Вызывает builder.Append(function.SourceName).Append("(V_EXEC_CONTEXT_PARAM")
797 Перебор — foreach (UhtType type in function.ParameterProperties.Span)
799   Если type is UhtProperty property
801     Вызывает builder.Append(", ").AppendTokens(property.TypeTokens.AllTokens).Append(' ').Append(property.SourceName)
804 Вызывает builder.Append(')')
805 Возвращает builder
```

<a id="sym-17331"></a>

## AppendVerseNativeCallableTypeDef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 808 · method

```
AppendVerseNativeCallableTypeDef(this StringBuilder builder, UhtFunction function)
```

AST · строки 808–838

```
810 Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
811 Объявляет — bool isIncompleteReturn = function.Session.IsIncompleteReturn(returnProperty);
812 Объявляет — bool isSuspends = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends);
813 Если !isIncompleteReturn && function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseDecides) && returnProperty is UhtOptionalProperty optionalReturn
815   Записывает в returnProperty значение optionalReturn.ValueProperty
818 Вызывает builder.Append("TVerseFunction<")
819 Если isSuspends
821   Вызывает builder.Append("FVerseResult(TVerseCall<")
823 Если returnProperty == null
825   Вызывает builder.Append("void")
827 Иначе
827   Если isIncompleteReturn
829     Вызывает builder.Append("EVerseNativeCallResult")
832   Иначе
833     Вызывает builder.AppendTokens(returnProperty.TypeTokens.FullDeclarationTokens)
836 Вызывает builder.Append(isSuspends ? '>' : '(').AppendVerseFunctionArgs(function, false, true, property => builder.AppendTokens(property.TypeTokens.FullDeclarationTokens), () => builder.Append("FDecidesContext")).Append(")>")
837 Возвращает builder
```

<a id="sym-17332"></a>

## AppendVerseFunctionArgs

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGenerator.cs, строка 840 · method

```
AppendVerseFunctionArgs(this StringBuilder builder, UhtFunction function, bool startWithSeparator, bool decidesBeforeReturn, Action<UhtProperty> propertyAction, Action decidesAction)
```

AST · строки 840–913

```
842 Объявляет — bool insertSeparator = startWithSeparator;
843 Если function.Session.IsIncompleteReturn(function.ReturnProperty)
845   Если decidesBeforeReturn && function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseDecides)
847     Если insertSeparator
849       Вызывает builder.Append(", ")
851     Записывает в insertSeparator значение true
852     Вызывает decidesAction()
855   Если function.ParameterProperties.Span[^1] is UhtProperty property
857     Если insertSeparator
859       Вызывает builder.Append(", ")
861     Записывает в insertSeparator значение true
862     Вызывает propertyAction(property)
865   Если !decidesBeforeReturn && function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseDecides)
867     Если insertSeparator
869       Вызывает builder.Append(", ")
871     Записывает в insertSeparator значение true
872     Вызывает decidesAction()
874   Перебор — foreach (UhtType type in function.ParameterProperties.Span[..^1])
876     Если type is UhtProperty property
878       Если insertSeparator
880         Вызывает builder.Append(", ")
882       Записывает в insertSeparator значение true
883       Вызывает propertyAction(property)
888 Иначе
889   Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseDecides)
891     Если insertSeparator
893       Вызывает builder.Append(", ")
895     Записывает в insertSeparator значение true
896     Вызывает decidesAction()
899   Перебор — foreach (UhtType type in function.ParameterProperties.Span)
901     Если type is UhtProperty property
903       Если insertSeparator
905         Вызывает builder.Append(", ")
907       Записывает в insertSeparator значение true
908       Вызывает propertyAction(property)
912 Возвращает builder
```

<a id="sym-17333"></a>

## UhtHeaderCodeGeneratorCppFile

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 34 · method

```
UhtHeaderCodeGeneratorCppFile(UhtCodeGenerator codeGenerator, UhtHeaderFile headerFile)
```

Границы Ctags · строки 34–37

```
36 Пустое тело функции.
```

<a id="sym-17334"></a>

## Generate

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 45 · method

```
Generate(IUhtExportFactory factory)
```

AST · строки 45–557

```
47 Объявляет — ref UhtCodeGenerator.HeaderInfo headerInfo = ref HeaderInfos[HeaderFile.HeaderFileTypeIndex];
49 Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Big);
50 Объявляет — StringBuilder builder = borrower.StringBuilder;
52 Вызывает builder.Append(HeaderCopyright)
53 Вызывает builder.Append(RequiredCPPIncludes)
54 Вызывает builder.Append("#include \"").Append(headerInfo.IncludePath).Append("\"\r\n")
56 Объявляет — bool addedStructuredArchiveFromArchiveHeader = false;
57 Объявляет — bool addedArchiveUObjectFromStructuredArchiveHeader = false;
58 Объявляет — bool addedCoreNetHeader = false;
59 Объявляет — bool addedRigVMHeaders = false;
60 Объявляет — HashSet<UhtHeaderFile> addedIncludes = [];
61 Объявляет — List<string> includesToAdd = [];
62 Вызывает addedIncludes.Add(HeaderFile)
64 Если headerInfo.NeedsFastArrayHeaders
66   Вызывает includesToAdd.Add("Net/Serialization/FastArraySerializerImplementation.h")
68 Если headerInfo.NeedsVerseCodeGen
70   Вызывает includesToAdd.Add("VerseVM/VVMVerseNativeTypeDesc.h")
71   Вызывает includesToAdd.Add("VerseVM/VVMUECodeGen.h")
72   Вызывает includesToAdd.Add("VerseInteropUtils.h")
75 Если HeaderFile.Children.Any(x => x is UhtScriptStruct structObj && structObj.IsVerseField)
77   Вызывает includesToAdd.Add("VerseVM/VVMVerseStruct.h")
79 Если HeaderFile.Children.Any(x => x is UhtClass classObj && classObj.IsVerseField)
81   Вызывает includesToAdd.Add("VerseVM/VVMVerseClass.h")
82   Вызывает includesToAdd.Add("VerseVM/VVMVerseFunction.h")
84 Если HeaderFile.Children.Any(x => x is UhtEnum enumObj && enumObj.IsVerseField)
86   Вызывает includesToAdd.Add("VerseVM/VVMVerseEnum.h")
88 Если HeaderFile.Children.Any(x => x is UhtStruct structObj && x.Children.Any(y => y is UhtVerseValueProperty))
90   Вызывает includesToAdd.Add("VerseVM/VBPVMDynamicProperty.h")
91   Вызывает includesToAdd.Add("UObject/VerseValueProperty.h")
93 Если HeaderFile.Children.Any(x => x is UhtStruct structObj && x.Children.Any(y => y is UhtVerseClassProperty))
95   Вызывает includesToAdd.Add("UObject/VerseClassProperty.h")
99 Объявляет — Dictionary<string, UhtClass> partialClassNames = [];
101 Перебор — foreach (UhtType type in HeaderFile.Children)
103   Если type is UhtPartial partial
105     Если partialClassNames.Count == 0
107       Вызывает includesToAdd.Add("UObject/UObjectPartials.h")
109     Вызывает partialClassNames.TryAdd(partial.OwnerClassName, partial.OwnerClass!)
112   Если type is UhtStruct structObj
115     Перебор — foreach (UhtFunction function in structObj.Functions)
117       Если !function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.CppStatic) && function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetValidate)
119         Если !addedCoreNetHeader
121           Вызывает includesToAdd.Add("UObject/CoreNet.h")
122           Записывает в addedCoreNetHeader значение true
126       Объявляет — bool requireIncludeForClasses = IsRpcFunction(function) && ShouldExportFunction(function);
128       Перебор — foreach (UhtProperty property in function.Properties)
130         Вызывает AddIncludeForProperty(property, requireIncludeForClasses, addedIncludes, includesToAdd)
133       Перебор — foreach (UhtType parameter in function.ParameterProperties.Span)
135         Если parameter is UhtProperty property && property.NeedsGCBarrierWhenPassedToFunction(function) && property is UhtObjectProperty objectProperty
139           Объявляет — UhtClass uhtClass = objectProperty.Class;
140           Если !uhtClass.HeaderFile.IsNoExportTypes && addedIncludes.Add(uhtClass.HeaderFile)
142             Вызывает includesToAdd.Add(HeaderInfos[uhtClass.HeaderFile.HeaderFileTypeIndex].IncludePath)
149     Перебор — foreach (UhtProperty property in structObj.Properties)
151       Вызывает AddIncludeForProperty(property, false, addedIncludes, includesToAdd)
155   Если type is UhtScriptStruct scriptStruct
157     Если !addedRigVMHeaders && scriptStruct.RigVMStructInfo is not null
159       Вызывает includesToAdd.Add("RigVMCore/RigVMFunction.h")
160       Вызывает includesToAdd.Add("RigVMCore/RigVMRegistry.h")
161       Записывает в addedRigVMHeaders значение true
165   Если type is UhtClass classObj
167     Если classObj.ClassWithin != Session.UObject && !classObj.ClassWithin.HeaderFile.IsNoExportTypes
169       Если addedIncludes.Add(classObj.ClassWithin.HeaderFile)
171         Вызывает includesToAdd.Add(HeaderInfos[classObj.ClassWithin.HeaderFile.HeaderFileTypeIndex].IncludePath)
175     Выбор ветви — switch (classObj.SerializerArchiveType)
176       Операция — { case UhtSerializerArchiveType.None: break; case UhtSerializerArchiveType.Archive: if (!addedArchiveUObjectFromStructuredArchiveHeader) { includesToAdd.Add("Serialization/ArchiveUObjectFromStructuredArchive.h"); addedArchiveUObjectFromStructuredArchiveHeader = true; } break; case UhtSerializerArchiveType.StructuredArchiveRecord: if (!addedStructuredArchiveFromArchiveHeader) { includesToAdd.Add("Serialization/StructuredArchive.h"); addedStructuredArchiveFromArchiveHeader = true; } break; }
198   Иначе
199     Если !type.HeaderFile.IsNoExportTypes && addedIncludes.Add(type.HeaderFile)
201       Вызывает includesToAdd.Add(HeaderInfos[type.HeaderFile.HeaderFileTypeIndex].IncludePath)
206 Вызывает includesToAdd.Sort(StringComparerUE.OrdinalIgnoreCase)
207 Перебор — foreach (string include in includesToAdd)
209   Вызывает builder.Append("#include \"").Append(include).Append("\"\r\n")
212 Вызывает builder.Append("\r\n")
213 Вызывает builder.Append(DisableDeprecationWarnings).Append("\r\n")
215 Если !Session.IsUsingMultipleCompiledInObjectFormats
217   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
219     Вызывает builder.Append("static_assert(UE_WITH_CONSTINIT_UOBJECT, \"This generated code can only be compiled with UE_WITH_CONSTINIT_UOBJECT\");")
221   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
223     Вызывает builder.Append("static_assert(!UE_WITH_CONSTINIT_UOBJECT, \"This generated code can only be compiled with !UE_WITH_CONSTINIT_UOBJECT\");")
227 Вызывает builder.Append("\r\n")
228 Объявляет — string cleanFileName = HeaderFile.FileNameWithoutExtension.Replace('.', '_');
229 Вызывает builder.Append("void EmptyLinkFunctionForGeneratedCode").Append(cleanFileName).Append("() {}\r\n")
231 Если !HeaderFile.References.Declaration.IsEmpty
233   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
235     Объявляет — using UhtCodeBlockComment blockComment = new(builder, "Forward Declarations");
236     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
238     Перебор — foreach (UhtPackage package in HeaderFile.Module.Packages.OrderBy(x => x.SourceName))
240       Вызывает builder.Append(GetExternalDecl(package, UhtSingletonType.ConstInit).AsSpan().TrimStart())
242     Объявляет — IEnumerable<UhtObject> decls = HeaderFile.References.Declaration.SortReferences(UhtSingletonTypeFlag.Registered | UhtSingletonTypeFlag.Unregistered | UhtSingletonTypeFlag.ConstInit);
243     Перебор — foreach (UhtObject obj in decls)
245       Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.ConstInit).AsSpan().TrimStart())
250 Если !HeaderFile.References.ExternalObjects.IsEmpty
252   Объявляет — using UhtCodeBlockComment blockComment = new(builder, "Cross Module References");
253   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
255     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
256     Вызывает builder.AppendLine("// Cross-module objects can only be linked directly in monolithic builds")
257     Вызывает builder.AppendLine("#if IS_MONOLITHIC")
258     Объявляет — UhtSingletonTypeFlag filter = UhtSingletonTypeFlag.Registered | UhtSingletonTypeFlag.Unregistered | UhtSingletonTypeFlag.ConstInit;
259     Перебор — foreach (UhtObject obj in HeaderFile.References.ExternalObjects.SortReferences(filter))
261       Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.ConstInit).AsSpan().TrimStart())
263     Вызывает builder.AppendLine("#endif // IS_MONOLITHIC")
266   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
268     Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
270     Перебор — foreach (UhtObject obj in HeaderFile.References.ExternalObjects.SortReferences(UhtSingletonTypeFlag.Registered))
272       Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.Registered).AsSpan().TrimStart())
275     Перебор — foreach (UhtObject obj in HeaderFile.References.ExternalObjects.SortReferences(UhtSingletonTypeFlag.Unregistered))
277       Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.Unregistered).AsSpan().TrimStart())
282 Если !HeaderFile.References.InternalObjects.IsEmpty
284   Объявляет — using UhtCodeBlockComment blockComment = new(builder, "Same Module References");
285   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
287     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
288     Объявляет — UhtSingletonTypeFlag filter = UhtSingletonTypeFlag.Registered | UhtSingletonTypeFlag.Unregistered | UhtSingletonTypeFlag.ConstInit;
289     Перебор — foreach (UhtObject obj in HeaderFile.References.InternalObjects.SortReferences(filter))
291       Если obj is UhtPartial
293         Переходит к следующей итерации — continue;
295       Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.ConstInit).AsSpan().TrimStart())
298   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
300     Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
302     Перебор — foreach (UhtObject obj in HeaderFile.References.InternalObjects.SortReferences(UhtSingletonTypeFlag.Registered))
304       Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.Registered).AsSpan().TrimStart())
307     Перебор — foreach (UhtObject obj in HeaderFile.References.InternalObjects.SortReferences(UhtSingletonTypeFlag.Unregistered))
309       Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.Unregistered).AsSpan().TrimStart())
314 Если headerInfo.NeedsVerseCodeGen
317   Если Module.Module.HasVerse
319     Вызывает builder.AppendLine($$"""
							namespace {{VniModuleStatics(Module)}}
							{
								extern const FVniPackageDesc {{VniPackageDesc(Module)}};
							}
							""")
328 Объявляет — int generatedBodyStart = builder.Length;
330 Вызывает builder.AppendLinkingMacros(Session, HeaderFile.References.Modules)
331 Вызывает builder.AppendLine($$"""
					#define UHT_STRUCT_BASE(INIT) UE::CodeGen::ConstInit::TCompiledInObjectPtr<const FStructBaseChain>(UE::Private::AsStructBaseChain(INIT))
					""")
335 Объявляет — Dictionary<UhtPackage, UhtRegistrations> packageRegistrations = [];
336 Перебор — foreach (UhtField field in HeaderFile.References.ExportTypes)
338   Если field is UhtEnum enumObj
340     Объявляет — using UhtCodeBlockComment blockComment = new(builder, field);
341     Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, enumObj.DefineScope);
342     Вызывает AppendEnum(builder, enumObj)
343     Вызывает GetRegistrations(packageRegistrations, field).Enumerations.Add(enumObj)
345   Иначе
345     Если field is UhtScriptStruct scriptStruct
347       Объявляет — using UhtCodeBlockComment blockComment = new(builder, field);
348       Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, scriptStruct.DefineScope);
349       Вызывает AppendScriptStruct(builder, scriptStruct)
350       Если scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native)
352         Вызывает GetRegistrations(packageRegistrations, field).ScriptStructs.Add(scriptStruct)
353         Если scriptStruct.RigVMStructInfo != null && scriptStruct.RigVMStructInfo.Methods.Count > 0
355           Вызывает GetRegistrations(packageRegistrations, field).RigVMStructs.Add(scriptStruct)
359     Иначе
359       Если field is UhtPartial partial
361         Объявляет — using UhtCodeBlockComment blockComment = new(builder, field);
362         Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, partial.DefineScope);
363         Вызывает AppendPartial(builder, partial)
364         Вызывает GetRegistrations(packageRegistrations, field).Partials.Add(partial)
366       Иначе
366         Если field is UhtFunction function
368           Объявляет — using UhtCodeBlockComment blockComment = new(builder, field);
369           Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, function.DefineScope);
370           Вызывает AppendFunction(builder, function, false, false)
372         Иначе
372           Если field is UhtClass classObj
374             Если !classObj.ClassFlags.HasAnyFlags(EClassFlags.Intrinsic)
377               Объявляет — UhtUsedDefineScopes<UhtFunction> functions = new(classObj.Functions);
378               Вызывает functions.Instances.Sort((x, y) => StringComparerUE.OrdinalIgnoreCase.Compare(x.EngineName, y.EngineName))
381               Перебор — foreach (UhtFunction classFunction in functions.Instances)
383                 Вызывает AppendClassFunction(builder, classObj, classFunction)
386               Объявляет — using UhtCodeBlockComment blockComment = new(builder, field);
387               Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, classObj.DefineScope);
388               Вызывает AppendClass(builder, classObj, functions)
389               Вызывает GetRegistrations(packageRegistrations, field).Classes.Add(classObj)
391               Если classObj.ClassType == UhtClassType.Interface && classObj.IsVerseField
393                 Перебор — foreach (UhtClass baseClass in classObj.FlattenedVerseInterfaces)
395                   Вызывает AppendNativeInterfaceVerseProxyFunctions(builder, classObj, baseClass.AlternateObject as UhtClass)
402 Перебор — foreach (UhtPackage package in Module.Packages)
404   Если !packageRegistrations.TryGetValue(package, out UhtRegistrations? registrations)
406     Переходит к следующей итерации — continue;
409   Объявляет — string name = $"Z_CompiledInDeferFile_{headerInfo.FileId}_{PackageInfos[package.PackageTypeIndex].StrippedName}";
411   Объявляет — IoHash combinedHash = new(UInt64.MaxValue, UInt64.MaxValue, UInt32.MaxValue);
413   Объявляет — using UhtCodeBlockComment blockComment = new(builder, "Registration");
414   Объявляет — using UhtStaticsEmitter statics = new(builder, $"{name}_Statics");
415   Вызывает builder.Append($"struct UHT_STATICS\r\n")
416   Вызывает builder.Append("{\r\n")
418   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
420     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
423     Вызывает builder.AppendInstances(registrations.RigVMStructs, builder => builder.Append("\tstatic inline constinit FRigVMCompiledInStruct RigVMStructs[] = {\r\n"), (builder, scriptStruct) => builder.Append($"\t\t{{ .Struct = {ConstInitSingletonRef(this, scriptStruct)}, ") .Append(".Functions = MakeArrayView(").AppendSingletonName(this, scriptStruct, UhtSingletonType.Statics).Append("::RigVMFunctions), ") .Append(" },\r\n"), builder => builder.Append("\t};\r\n"))
431   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
433     Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
435     Вызывает builder.AppendInstances(registrations.Enumerations, builder => builder.Append("\tstatic constexpr FEnumRegisterCompiledInInfo EnumInfo[] = {\r\n"), (builder, enumObj) => { IoHash hash = ObjectInfos[enumObj.ObjectTypeIndex].Hash; builder .Append($"\t\t{{ {GetSingletonName(enumObj, UhtSingletonType.Registered)}, ") .Append($"TEXT(\"{enumObj.EngineName}\"), ") .Append($"&ZRIE_{enumObj.SourceName}, ") .Append($"CONSTRUCT_RELOAD_VERSION_INFO(FEnumReloadVersionInfo, {(uint)hash}U) }},\r\n"); combinedHash = IoHash.Combine(combinedHash, hash); }, builder => builder.Append("\t};\r\n"))
449     Вызывает builder.AppendInstances(registrations.ScriptStructs, builder => builder.Append("\tstatic constexpr FStructRegisterCompiledInInfo ScriptStructInfo[] = {\r\n"), (builder, scriptStruct) => { IoHash hash = ObjectInfos[scriptStruct.ObjectTypeIndex].Hash; builder .Append($"\t\t{{ {GetSingletonName(scriptStruct, UhtSingletonType.Registered)}, ") .Append($"{GetSingletonName(scriptStruct, UhtSingletonType.Statics)}::NewStructOps, ") .Append($"TEXT(\"{scriptStruct.EngineName}\"),") .Append($"&Z_Registration_Info_UScriptStruct_{scriptStruct.SourceName}, ") .Append($"CONSTRUCT_RELOAD_VERSION_INFO(FStructReloadVersionInfo, sizeof({scriptStruct.FullyQualifiedSourceName}), {(uint)hash}U) }},\r\n"); combinedHash = IoHash.Combine(combinedHash, hash); }, builder => builder.Append("\t};\r\n"))
464     Вызывает builder.AppendInstances(registrations.Classes, builder => builder.Append("\tstatic constexpr FClassRegisterCompiledInInfo ClassInfo[] = {\r\n"), (builder, classObj) => { IoHash hash = ObjectInfos[classObj.ObjectTypeIndex].Hash; builder .Append($"\t\t{{ {GetSingletonName(classObj, UhtSingletonType.Registered)}, ") .Append($"TEXT(\"{(classObj.IsVerseField ? classObj.EngineName : classObj.SourceName)}\"), ") .Append($"&Z_Registration_Info_UClass_{classObj.SourceName}, ") .Append($"CONSTRUCT_RELOAD_VERSION_INFO(FClassReloadVersionInfo, sizeof({classObj.FullyQualifiedSourceName}), {(uint)hash}U) }},\r\n"); combinedHash = IoHash.Combine(combinedHash, hash); }, builder => builder.Append("\t};\r\n"))
478     Вызывает builder.AppendInstances(registrations.Partials, builder => builder.Append("\tstatic constexpr FPartialRegisterCompiledInInfo PartialInfo[] = {\r\n"), (builder, partial) => { IoHash hash = ObjectInfos[partial.ObjectTypeIndex].Hash; builder.Append("\t\t{ ") .Append($"[](ETypeConstructPhase) -> UE::CoreUObject::Private::FPartialClass* {{ return &{GetSingletonName(partial, UhtSingletonType.Registered)}_PartialParams; }},") .Append($"TEXT(\"{partial.EngineName}\"), ") .Append($"&Z_Registration_Info_Partial_{partial.SourceName}, ") .Append($"CONSTRUCT_RELOAD_VERSION_INFO(FPartialReloadVersionInfo, sizeof({partial.FullyQualifiedSourceName}), {(uint)hash}U)") .Append(" },\r\n"); combinedHash = IoHash.Combine(combinedHash, hash); }, builder => builder.Append("\t};\r\n"))
494   Вызывает builder.Append($"}}; // UHT_STATICS \r\n")
496   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
498     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
499     Если !registrations.RigVMStructs.IsEmpty
501       Вызывает builder.Append($"static FRegisterRigVMStructs RigVM_{name}{{\r\n") .AppendArrayView(registrations.RigVMStructs, UhtNames.StaticsRigVMStructsId, 1, "\r\n") .Append("};\r\n")
506   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
508     Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
509     Вызывает builder.Append("static FRegisterCompiledInInfo ") .Append(name) .Append($"_{combinedHash}{{\r\n") .Append("\tTEXT(\"") .Append(package.EngineName) .Append("\"),\r\n") .AppendArrayPtrAndCountLine(registrations.Classes, UhtNames.StaticsClassInfoId, 1, ",\r\n") .AppendArrayPtrAndCountLine(registrations.ScriptStructs, UhtNames.StaticsScriptStructInfoId, 1, ",\r\n") .AppendArrayPtrAndCountLine(registrations.Enumerations, UhtNames.StaticsEnumInfoId, 1, ",\r\n") .AppendArrayPtrAndCountLine(registrations.Partials, UhtNames.StaticsPartialInfoId, 1, ",\r\n") .Append("};\r\n")
523 Вызывает builder.AppendLinkingMacrosUndef(Session, HeaderFile.References.Modules)
524 Вызывает builder.AppendLine($$"""
					#undef UHT_STRUCT_BASE
					""")
528 Если Session.IncludeDebugOutput
530   Вызывает builder.Append("#if 0\r\n")
531   Объявляет — IReadOnlyList<string> sorted = HeaderFile.References.Declaration.GetSortedReferences(GetExternalDecl);
532   Перебор — foreach (string declaration in sorted)
534     Вызывает builder.Append(declaration)
536   Вызывает builder.Append("#endif\r\n")
539 Объявляет — int generatedBodyEnd = builder.Length;
541 Вызывает builder.Append("\r\n")
542 Вызывает builder.Append(EnableDeprecationWarnings).Append("\r\n")
545 Объявляет — using UhtRentedPoolBuffer<char> borrowBuffer = builder.RentPoolBuffer();
546 Объявляет — string cppFilePath = factory.MakePath(HeaderFile, ".gen.cpp");
547 Объявляет — StringView generatedBody = new(borrowBuffer.Buffer.Memory);
548 Если SaveExportedHeaders
550   Вызывает factory.CommitOutput(cppFilePath, generatedBody)
554 Записывает в HeaderInfos[HeaderFile.HeaderFileTypeIndex].BodyHash значение IoHash.Compute(generatedBody.Span[generatedBodyStart..generatedBodyEnd])
```

<a id="sym-17335"></a>

## AddIncludeForType

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 560 · method

```
AddIncludeForType(UhtProperty uhtProperty, bool requireIncludeForClasses, HashSet<UhtHeaderFile> addedIncludes, IList<string> includesToAdd)
```

AST · строки 560–578

```
562 Если uhtProperty is UhtStructProperty structProperty
564   Объявляет — UhtScriptStruct scriptStruct = structProperty.ScriptStruct;
565   Если !scriptStruct.HeaderFile.IsNoExportTypes && addedIncludes.Add(scriptStruct.HeaderFile)
567     Вызывает includesToAdd.Add(HeaderInfos[scriptStruct.HeaderFile.HeaderFileTypeIndex].IncludePath)
570 Иначе
570   Если requireIncludeForClasses && uhtProperty is UhtClassProperty classProperty
572     Объявляет — UhtClass uhtClass = classProperty.Class;
573     Если !uhtClass.HeaderFile.IsNoExportTypes && addedIncludes.Add(uhtClass.HeaderFile)
575       Вызывает includesToAdd.Add(HeaderInfos[uhtClass.HeaderFile.HeaderFileTypeIndex].IncludePath)
```

<a id="sym-17336"></a>

## AddIncludeForProperty

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 580 · method

```
AddIncludeForProperty(UhtProperty property, bool requireIncludeForClasses, HashSet<UhtHeaderFile> addedIncludes, IList<string> includesToAdd)
```

AST · строки 580–593

```
582 Вызывает AddIncludeForType(property, requireIncludeForClasses, addedIncludes, includesToAdd)
584 Если property is UhtContainerBaseProperty containerProperty
586   Вызывает AddIncludeForType(containerProperty.ValueProperty, false, addedIncludes, includesToAdd)
589 Если property is UhtMapProperty mapProperty
591   Вызывает AddIncludeForType(mapProperty.KeyProperty, false, addedIncludes, includesToAdd)
```

<a id="sym-17337"></a>

## GetUEnumEnumUnderlyingType

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 595 · method

```
GetUEnumEnumUnderlyingType(UhtEnumUnderlyingType underlyingType)
```

AST · строки 595–620

```
597 Выбор ветви — switch (underlyingType)
598   Операция — { case UhtEnumUnderlyingType.Int8: return "UEnum::EUnderlyingType::int8"; case UhtEnumUnderlyingType.Int16: return "UEnum::EUnderlyingType::int16"; case UhtEnumUnderlyingType.Int32: case UhtEnumUnderlyingType.Int: case UhtEnumUnderlyingType.Unspecified: return "UEnum::EUnderlyingType::int32"; case UhtEnumUnderlyingType.Int64: return "UEnum::EUnderlyingType::int64"; case UhtEnumUnderlyingType.Uint8: return "UEnum::EUnderlyingType::uint8"; case UhtEnumUnderlyingType.Uint16: return "UEnum::EUnderlyingType::uint16"; case UhtEnumUnderlyingType.Uint32: return "UEnum::EUnderlyingType::uint32"; case UhtEnumUnderlyingType.Uint64: return "UEnum::EUnderlyingType::uint64"; default: throw new UhtIceException("1PH Unexpected underlying enum type: " + underlyingType.ToString()); }
```

<a id="sym-17338"></a>

## AppendEnum

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 622 · method

```
AppendEnum(StringBuilder builder, UhtEnum enumObj)
```

AST · строки 622–883

```
624 Объявляет — const string ObjectFlags = "RF_Public|RF_Transient|RF_MarkAsNative";
625 Объявляет — string singletonName = GetSingletonName(enumObj, UhtSingletonType.Registered);
626 Объявляет — string registrationName = $"ZRIE_{enumObj.SourceName}";
628 Объявляет — using UhtStaticsEmitter statics = new(builder, this, enumObj);
630 Объявляет — string enumDisplayNameFn = enumObj.MetaData.GetValueOrDefault(UhtNames.EnumDisplayNameFn);
631 Если enumDisplayNameFn.Length == 0
633   Записывает в enumDisplayNameFn значение "nullptr"
637 Если !enumObj.IsValidEnumValue(0) && enumObj.MetaData.ContainsKey(UhtNames.BlueprintType)
639   Объявляет — bool hasUnparsedValue = enumObj.EnumValues.Exists(x => x.Value == -1);
640   Если hasUnparsedValue
642     Вызывает builder.Append("static_assert(")
643     Объявляет — bool doneFirst = false;
644     Перебор — foreach (UhtEnumValue value in enumObj.EnumValues)
646       Если value.Value == -1
648         Если doneFirst
650           Вызывает builder.Append("||")
652         Записывает в doneFirst значение true
653         Вызывает builder.Append("!int64(").Append(value.Name).Append(')')
656     Вызывает builder.Append(", \"'").Append(enumObj.SourceName).Append("' does not have a 0 entry!(This is a problem when the enum is initialized by default)\");\r\n")
659 Если Module.Module.AlwaysExportEnums
661   Вызывает builder.Append("template<> ").Append(Module.NonAttributedApi).Append("UEnum* StaticEnum<").Append(enumObj.Namespace.FullSourceName).Append(enumObj.CppType).Append(">()\r\n")
664 Иначе
665   Вызывает builder.Append("template<> ").Append("UEnum* StaticEnum<").Append(enumObj.Namespace.FullSourceName).Append(enumObj.CppType).Append(">()\r\n")
667 Вызывает builder.Append("{\r\n")
668 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
670   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
671   Вызывает builder.Append("\treturn ").AppendConstInitSingletonRef(this, enumObj).Append(";\r\n")
673 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
675   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
676   Вызывает builder.Append("\treturn ").Append(singletonName).Append("(ETypeConstructPhase::Outer);\r\n")
678 Вызывает builder.Append("}\r\n")
680 Если enumObj.IsVerseField
682   Вызывает builder.Append("V_DEFINE_IMPORTED_ENUM(").Append(Module.Api.TrimEnd()).Append(", \"").AppendVerseUEPackageName(enumObj).Append("\", \"").Append(enumObj.GetVerseScopeAndName(UhtVerseNameMode.Default)).Append("\", ").Append(enumObj.SourceName).Append(");\r\n")
686 Объявляет — int hashCodeBlockStart = builder.Length;
689 Объявляет — string? enumeratorNamesArray = null;
690 Объявляет — string? enumeratorValuesArray = null;
691 Объявляет — string enumFlags = enumObj.EnumFlags.HasAnyFlags(EEnumFlags.Flags) ? "EEnumFlags::Flags" : "EEnumFlags::None";
692 Объявляет — bool hasEnumValues = enumObj.EnumValues.Count != 0 || enumObj.GeneratedMaxName is not null;
694 Вызывает builder.Append("struct UHT_STATICS\r\n")
695 Вызывает builder.Append("{\r\n")
696 Вызывает builder.AppendConditionalMetaData(enumObj, UhtNames.TypeId, null, null, 1)
699 Если hasEnumValues
701   Записывает в enumeratorNamesArray значение "EnumeratorNamesUTF8"
702   Записывает в enumeratorValuesArray значение "EnumeratorValues"
704   Если enumObj.GeneratedMaxValue is not null
706     Вызывает builder.Append("\tstatic inline constexpr int64 GeneratedMaxValue = ").Append(enumObj.GeneratedMaxValue).Append(";\r\n")
708   Иначе
708     Если enumObj.GeneratedMaxName is not null
711       Вызывает builder.Append("\tstatic inline constexpr int64 GeneratedMaxValue = UEnum::CalculateMaxEnumValue({\r\n") .AppendEach(enumObj.EnumValues, (builder, value) => builder.Append($"\t\t(int64){enumObj.Namespace.FullSourceName}{value.Name},\r\n")) .Append("\t\t(int64)0\r\n") // Emit 0 to handle empty enums and avoid skipping the last comma in the loop above .Append($"\t}}, {enumFlags});\r\n")
717   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
719     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
720     Вызывает builder.Append("\tstatic constexpr const UTF8CHAR* EnumeratorNamesUTF8[]= {\r\n")
721     Объявляет — int enumIndex = 0;
722     Перебор — foreach (UhtEnumValue value in enumObj.EnumValues)
724       Если !enumObj.MetaData.TryGetValue("OverrideName", enumIndex, out string? keyName)
726         Записывает в keyName значение value.Name.ToString()
728       Вызывает builder.Append("\t\tUTF8TEXT(").AppendUTF8LiteralString(keyName).Append("),\r\n")
729       Операция — ++enumIndex
731     Если enumObj.GeneratedMaxName is not null
733       Вызывает builder.Append("\t\tUTF8TEXT(").AppendUTF8LiteralString(enumObj.GeneratedMaxName).Append("),\r\n")
735     Вызывает builder.Append("\t};\r\n")
737     Вызывает builder.Append("\tstatic inline UE_CONSTINIT_UOBJECT_DECL int64 EnumeratorValues[]= {\r\n") .AppendEach(enumObj.EnumValues, (builder, value) => builder.Append($"\t\t(int64){enumObj.Namespace.FullSourceName}{value.Name},\r\n"))
739     Если enumObj.GeneratedMaxName is not null
741       Вызывает builder.Append("\t\tGeneratedMaxValue,\r\n")
743     Вызывает builder.Append("\t};\r\n")
745   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
747     Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
748     Вызывает builder.Append("\tstatic constexpr UECodeGen_Private::FEnumeratorParam Enumerators[] = {\r\n")
749     Объявляет — int enumIndex = 0;
750     Перебор — foreach (UhtEnumValue value in enumObj.EnumValues)
752       Если !enumObj.MetaData.TryGetValue("OverrideName", enumIndex, out string? keyName)
754         Записывает в keyName значение value.Name.ToString()
756       Вызывает builder.Append("\t\t{ ").AppendUTF8LiteralString(keyName).Append(", (int64)").Append(enumObj.Namespace.FullSourceName).Append(value.Name).Append(" },\r\n")
757       Операция — ++enumIndex
759     Если enumObj.GeneratedMaxName is not null
761       Вызывает builder.Append("\t\t{ ").AppendUTF8LiteralString(enumObj.GeneratedMaxName).Append(", GeneratedMaxValue").Append(" },\r\n")
763     Вызывает builder.Append("\t};\r\n")
767 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
769   Вызывает builder.Append("\tstatic const UECodeGen_Private::").AppendEnumParamsType(enumObj).Append(" EnumParams;\r\n")
772 Если enumObj.IsVerseField
774   Вызывает AppendVniTypeDesc(builder, enumObj)
777 Вызывает builder.Append($"}}; // struct UHT_STATICS \r\n")
782 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
784   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
785   Вызывает builder.Append($"UE_CONSTINIT_UOBJECT_DECL TNoDestroy<U{enumObj.EngineClassName}> {GetSingletonName(enumObj, UhtSingletonType.ConstInit)}{{NoDestroyConstEval,\r\n")
786   Вызывает builder.AppendConstInitObjectParams(enumObj, this, 1)
787   Вызывает builder.Append("\tUE::CodeGen::ConstInit::FUFieldParams{},\r\n")
788   Вызывает builder.Append("\tUE::CodeGen::ConstInit::FEnumParams{\r\n")
789   Вызывает builder.Append("\t\t.CppTypeStaticUTF8 = UTF8TEXT(").AppendUTF8LiteralString(enumObj.CppType).Append("),\r\n")
790   Вызывает builder.Append(enumeratorNamesArray is null ? null : $"\t\t.StaticNamesUTF8 = MakeArrayView(UHT_STATICS::{enumeratorNamesArray}),\r\n")
791   Вызывает builder.Append(enumeratorValuesArray is null ? null : $"\t\t.EnumValues = MakeArrayView(UHT_STATICS::{enumeratorValuesArray}),\r\n")
792   Вызывает builder.Append($"\t\t.CppForm = (uint8)UEnum::ECppForm::{enumObj.CppForm.ToString()},\r\n")
793   Вызывает builder.Append($"\t\t.UnderlyingType = (uint8){GetUEnumEnumUnderlyingType(enumObj.UnderlyingType)},\r\n")
794   Вызывает builder.Append($"\t\t.EnumFlags = {(enumObj.EnumFlags.HasAnyFlags(EEnumFlags.Flags) ? "EEnumFlags::Flags" : "EEnumFlags::None")},\r\n")
795   Вызывает builder.Append($"\t\t.DisplayNameFn = {enumDisplayNameFn},\r\n")
796   Вызывает builder.Append("\t\tIF_WITH_METADATA(.MetaData = ").AppendMetaDataArrayView(enumObj.MetaData, UhtNames.StaticsTypeId, 0, ",)\r\n")
797   Вызывает builder.Append("\t},")
798   Если enumObj.IsVerseField
800     Вызывает builder.Append("\tUE::CodeGen::ConstInit::FVerseEnumParams{\r\n") .Append("\t\t.QualifiedName = UTF8TEXT(\"").AppendVerseScopeAndName(enumObj, UhtVerseNameMode.Qualified).Append("\"),\r\n") .Append("\t\t.NativeTypeDesc = &UHT_STATICS::NativeTypeDesc,\r\n") .Append("\t},\r\n")
805   Вызывает builder.Append("};\r\n")
807 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
809   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
810   Вызывает builder.Append("const UECodeGen_Private::").AppendEnumParamsType(enumObj).Append(" UHT_STATICS::EnumParams = {\r\n")
811   Если enumObj.IsVerseField
813     Вызывает builder.Append("\t{\r\n")
815   Вызывает builder.Append("\t(FTypeConstructFunc*)").Append(GetSingletonName(enumObj.Package, UhtSingletonType.Registered)).Append(",\r\n")
816   Вызывает builder.Append('\t').Append(enumDisplayNameFn).Append(",\r\n")
817   Вызывает builder.Append('\t').AppendUTF8LiteralString(enumObj.SourceName).Append(",\r\n")
818   Вызывает builder.Append('\t').AppendUTF8LiteralString(enumObj.CppType).Append(",\r\n")
819   Если hasEnumValues
821     Вызывает builder.Append("\tUHT_STATICS::Enumerators,\r\n")
822     Вызывает builder.Append('\t').Append(ObjectFlags).Append(",\r\n")
823     Вызывает builder.Append("\tUE_ARRAY_COUNT(UHT_STATICS::Enumerators),\r\n")
826   Иначе
827     Вызывает builder.Append('\t').Append("nullptr,\r\n")
828     Вызывает builder.Append('\t').Append(ObjectFlags).Append(",\r\n")
829     Вызывает builder.Append("\t0,\r\n")
831   Вызывает builder.Append('\t').Append(enumObj.EnumFlags.HasAnyFlags(EEnumFlags.Flags) ? "EEnumFlags::Flags" : "EEnumFlags::None").Append(",\r\n")
832   Вызывает builder.Append("\t(uint8)UEnum::ECppForm::").Append(enumObj.CppForm.ToString()).Append(",\r\n")
833   Вызывает builder.Append("\t(uint8)").Append(GetUEnumEnumUnderlyingType(enumObj.UnderlyingType)).Append(",\r\n")
834   Вызывает builder.Append('\t').AppendMetaDataParams(enumObj, UhtNames.StaticsTypeId).Append("\r\n")
835   Если enumObj.IsVerseField
837     Вызывает builder.Append("\t},\r\n")
838     Вызывает builder.Append("\t\"").AppendVerseScopeAndName(enumObj, UhtVerseNameMode.Qualified).Append("\",\r\n")
839     Вызывает builder.Append("\t&UHT_STATICS::NativeTypeDesc,\r\n")
841   Вызывает builder.Append("};\r\n")
846 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
848   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
849   Вызывает builder.Append("static FEnumRegistrationInfo ").Append(registrationName).Append(";\r\n")
850   Вызывает builder.Append("UEnum* ").Append(singletonName).Append("(ETypeConstructPhase Phase)\r\n")
851   Вызывает builder.Append("{\r\n")
853   Вызывает builder.Append("\tif (Phase == ETypeConstructPhase::Outer)\r\n")
854   Вызывает builder.Append("\t{\r\n")
855   Вызывает builder.Append("\t\tif (!").Append(registrationName).Append(".OuterSingleton)\r\n")
856   Вызывает builder.Append("\t\t{\r\n")
857   Вызывает builder.Append("\t\t\t").Append(registrationName).Append(".OuterSingleton = GetStaticEnum(").Append(singletonName).Append(", (UObject*)") .Append(GetSingletonName(enumObj.Package, UhtSingletonType.Registered)).Append("(ETypeConstructPhase::Outer), TEXT(\"").Append(enumObj.SourceName).Append("\"));\r\n")
859   Вызывает builder.Append("\t\t}\r\n")
860   Вызывает builder.Append("\t\treturn ").Append(registrationName).Append(".OuterSingleton;\r\n")
861   Вызывает builder.Append("\t}\r\n")
863   Вызывает builder.Append("\tif (!").Append(registrationName).Append(".InnerSingleton)\r\n")
864   Вызывает builder.Append("\t{\r\n")
865   Если enumObj.IsVerseField
867     Вызывает builder.Append("\t\tVerse::CodeGen::Private::ConstructUVerseEnum(").Append(registrationName).Append(".InnerSingleton, UHT_STATICS::EnumParams);\r\n")
870   Иначе
871     Вызывает builder.Append("\t\tUECodeGen_Private::ConstructUEnum(").Append(registrationName).Append(".InnerSingleton, UHT_STATICS::EnumParams);\r\n")
873   Вызывает builder.Append("\t}\r\n")
874   Вызывает builder.Append("\treturn ").Append(registrationName).Append(".InnerSingleton;\r\n")
875   Вызывает builder.Append("}\r\n")
879 Объявляет — using UhtRentedPoolBuffer<char> borrowBuffer = builder.RentPoolBuffer(hashCodeBlockStart, builder.Length - hashCodeBlockStart);
880 Записывает в ObjectInfos[enumObj.ObjectTypeIndex].Hash значение IoHash.Compute<char>(borrowBuffer.Buffer.Memory.Span)
882 Возвращает builder
```

<a id="sym-17339"></a>

## AppendScriptStruct

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 885 · method

```
AppendScriptStruct(StringBuilder builder, UhtScriptStruct scriptStruct)
```

AST с фрагментами · строки 885–1338

```
887 Объявляет — string singletonName = GetSingletonName(scriptStruct, UhtSingletonType.Registered);
888 Объявляет — string constinitName = GetSingletonName(scriptStruct, UhtSingletonType.ConstInit);
889 Объявляет — string registrationName = $"Z_Registration_Info_UScriptStruct_{scriptStruct.SourceName}";
890 Объявляет — List<UhtScriptStruct> noExportStructs = FindNoExportStructs(scriptStruct);
892 Объявляет — using UhtStaticsEmitter statics = new(builder, this, scriptStruct);
895 Объявляет — int hashCodeBlockStart = builder.Length;
898 Объявляет — UhtPropertyMemberContextImpl context = new(this, scriptStruct);
899 Объявляет — UhtUsedDefineScopes<UhtProperty> properties = new(scriptStruct.Properties);
903 Вызывает builder.Append("struct UHT_STATICS\r\n")
904 Вызывает builder.Append("{\r\n")
906 Перебор — foreach (UhtScriptStruct noExportStruct in noExportStructs)
908   Вызывает AppendMirrorsForNoexportStruct(builder, noExportStruct, 1)
909   Вызывает builder.Append("\tstatic_assert(sizeof(").Append(noExportStruct.NamespaceExportName).Append(noExportStruct.SourceName).Append(") < MAX_uint16);\r\n")
910   Вызывает builder.Append("\tstatic_assert(alignof(").Append(noExportStruct.NamespaceExportName).Append(noExportStruct.SourceName).Append(") < MAX_uint8);\r\n")
914 Вызывает builder.Append("\tstatic inline consteval int32 GetStructSize() { return DataSizeOf<").Append(scriptStruct.NamespaceExportName).Append(scriptStruct.SourceName).Append(">(); }\r\n")
915 Вызывает builder.Append("\tstatic inline consteval int16 GetStructAlignment() { return alignof(").Append(scriptStruct.NamespaceExportName).Append(scriptStruct.SourceName).Append("); }\r\n")
918 Вызывает builder.AppendConditionalMetaData(scriptStruct, UhtNames.TypeId, context, properties, 1)
921 Вызывает AppendPropertiesDecl(builder, context, properties, 1)
923 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
925   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
926   Вызывает builder.Append("\tstatic UE_CONSTINIT_UOBJECT_DECL inline UE::CodeGen::ConstInit::TCompiledInObjectPtr<const FStructBaseChain> StructBases[] = {\r\n")
927   Если scriptStruct.SuperScriptStruct is not null
929     Объявляет — List<UhtScriptStruct> supers = [];
930     Цикл — for (UhtScriptStruct? super = scriptStruct.SuperScriptStruct; super is not null; super = super.SuperScriptStruct)
932       Вызывает supers.Add(super)
934     Перебор — foreach (UhtScriptStruct super in supers.AsEnumerable().Reverse())
936       Вызывает builder.AppendLine($"\t\tUHT_STRUCT_BASE({SingletonRef(this, super, UhtSingletonType.ConstInit)}), ")
939   Вызывает builder.AppendLine($"\t\tUHT_STRUCT_BASE({SingletonRef(this, scriptStruct, UhtSingletonType.ConstInit)}), ")
940   Вызывает builder.Append("\t};\r\n")
943 Если scriptStruct.RigVMStructInfo != null && scriptStruct.RigVMStructInfo.Methods.Count > 0
946   Перебор — foreach (UhtRigVMMethodInfo methodInfo in scriptStruct.RigVMStructInfo.Methods)
948     Если methodInfo.IsPredicate
950       Если methodInfo.Parameters.Count == 0
952         Переходит к следующей итерации — continue;
955       Вызывает builder.Append($"\tstatic inline constexpr FRigVMCompiledInFunctionArgument RigVMFunctionParameters_{methodInfo.Name}[] = {{\r\n")
956       Перебор — foreach (UhtRigVMParameter parameter in methodInfo.Parameters)
958         Вызывает builder.Append($"\t\t{{ .Name = TEXT(\"{parameter.NameOriginal()}\"), ") .Append($".Type = TEXT(\"{parameter.TypeOriginal()}\"), ") .Append($".Direction = ERigVMFunctionArgumentDirection::Input }},\r\n")
962       Вызывает builder.Append($"\t\t{{ .Name = TEXT(\"Return\"),") .Append($".Type = TEXT(\"{methodInfo.ReturnType}\"),") .Append($".Direction = ERigVMFunctionArgumentDirection::Output, }}\r\n")
965       Вызывает builder.Append("\t};\r\n")
968     Иначе
969       Если scriptStruct.RigVMStructInfo.Members.Count == 0
971         Переходит к следующей итерации — continue;
974       Вызывает builder.Append($"\tstatic inline constexpr FRigVMCompiledInFunctionArgument RigVMFunctionParameters_{methodInfo.Name}[] = {{\r\n")
975       Перебор — foreach (UhtRigVMParameter parameter in scriptStruct.RigVMStructInfo.Members)
977         Вызывает builder.Append($"\t\t{{ .Name = TEXT(\"{parameter.NameOriginal()}\"), ") .Append($".Type = TEXT(\"{parameter.TypeOriginal()}\"), ") .Append($".Direction = ERigVMFunctionArgumentDirection::Input }},\r\n")
981       Вызывает builder.Append("\t};\r\n")
985   Вызывает builder.Append("\tstatic inline constexpr FRigVMCompiledInFunction RigVMFunctions[] = {\r\n")
986   Перебор — foreach (UhtRigVMMethodInfo methodInfo in scriptStruct.RigVMStructInfo.Methods)
988     Если methodInfo.IsPredicate
990       Вызывает builder.Append($"\t\t{{ .MethodName = TEXT(\"{methodInfo.Name}\"), .Function = nullptr, \r\n")
993     Иначе
994       Вызывает builder.Append($"\t\t{{ .MethodName = TEXT(\"{scriptStruct::SourceName}::{methodInfo.Name}\"), \r\n") .Append($"\t\t\t.Function = &{scriptStruct.SourceName}::RigVM{methodInfo.Name}, \r\n")
998     Если (methodInfo.IsPredicate ? methodInfo.Parameters.Count : scriptStruct.RigVMStructInfo.Members.Count) > 0
1000       Вызывает builder.Append($"\t\t\t.Parameters = MakeArrayView(RigVMFunctionParameters_{methodInfo.Name}),\r\n")
1002     Вызывает builder.Append("\t\t},\r\n")
1004   Вызывает builder.Append("\t};\r\n")
1008 Если scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native)
1010   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
1012     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1013     Вызывает builder.Append($"\tstatic inline UE_CONSTINIT_UOBJECT_DECL UScriptStruct::TCppStructOps<{scriptStruct.Namespace.FullSourceName}{scriptStruct.SourceName}> StructOps").Append("{};\r\n")
1016   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1018     Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1019     Вызывает builder.Append("\tstatic void* NewStructOps()\r\n")
1020     Вызывает builder.Append("\t{\r\n")
1021     Вызывает builder.Append($"\t\treturn (UScriptStruct::ICppStructOps*)new UScriptStruct::TCppStructOps<{scriptStruct.Namespace.FullSourceName}{scriptStruct.SourceName}>();\r\n")
1022     Вызывает builder.Append("\t}\r\n")
1026 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1028   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1029   Вызывает builder.Append("\tstatic const UECodeGen_Private::").AppendStructParamsType(scriptStruct).Append(" StructParams;\r\n")
1032 Если scriptStruct.IsVerseField
1034   Вызывает AppendVniTypeDesc(builder, scriptStruct)
1036 Вызывает builder.Append($"}}; // struct UHT_STATICS\r\n")
1039 Если scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native)
1042   Если scriptStruct.SuperScriptStruct != null
1044     Вызывает builder.Append("static_assert(std::is_polymorphic<") .Append(scriptStruct.FullyQualifiedSourceName) .Append(">() == std::is_polymorphic<") .Append(scriptStruct.SuperScriptStruct.FullyQualifiedSourceName) .Append(">(), \"USTRUCT ") .Append(scriptStruct.FullyQualifiedSourceName) .Append(" cannot be polymorphic unless super ") .Append(scriptStruct.SuperScriptStruct.FullyQualifiedSourceName) .Append(" is polymorphic\");\r\n")
1056   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
1058     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1059     Вызывает builder.Append(Module.Api).Append("UScriptStruct* ").Append(GetSingletonName(scriptStruct, UhtSingletonType.Registered)).Append("(ETypeConstructPhase)\r\n")
1060     Вызывает builder.Append("{\r\n")
1061     Вызывает builder.Append("\treturn &").Append(constinitName).Append(";\r\n")
1062     Вызывает builder.Append("}\r\n")
1066   Если ObjectInfos[scriptStruct.ObjectTypeIndex].FastArrayProperty != null
1070     Вызывает builder.Append("#if defined(UE_NET_HAS_IRIS_FASTARRAY_BINDING) && UE_NET_HAS_IRIS_FASTARRAY_BINDING\r\n")
1071     Вызывает builder.Append("UE_NET_IMPLEMENT_FASTARRAY(").Append(scriptStruct.SourceName).Append(");\r\n")
1072     Вызывает builder.Append("#else\r\n")
1073     Вызывает builder.Append("UE_NET_IMPLEMENT_FASTARRAY_STUB(").Append(scriptStruct.SourceName).Append(");\r\n")
1074     Вызывает builder.Append("#endif\r\n")
1080 Вызывает AppendPropertiesDefs(builder, context, properties, 0)
1083 Объявляет — string? verseDefaultName = scriptStruct.IsVerseField ? scriptStruct.GetVerseScopeAndName(UhtVerseNameMode.Default) : null;
1084 Объявляет — string? verseQualifiedName = scriptStruct.IsVerseField ? scriptStruct.GetVerseScopeAndName(UhtVerseNameMode.Qualified) : null;
1085 Объявляет — uint verseClassFlags = 0;
1086 Если scriptStruct.ScriptStructExportFlags.HasAnyFlags(UhtScriptStructExportFlags.IsVersePersonaConstructible)
1088   Обновляет verseClassFlags операцией |= с (uint)EVerseClassFlags.PersonaConstructible
1091 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
1093   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1094   Вызывает builder.Append($"UE_CONSTINIT_UOBJECT_DECL TNoDestroy<U{scriptStruct.EngineClassName}> {constinitName}{{NoDestroyConstEval,\r\n")
1095   Вызывает builder.AppendConstInitObjectParams(scriptStruct, this, 1)
1096   Вызывает builder.Append("\tUE::CodeGen::ConstInit::FUFieldParams{},\r\n")
1097   Вызывает builder.Append("\tUE::CodeGen::ConstInit::FStructParams{\r\n") .AppendLine($"\t\t.Super = {ConstInitSingletonRef(this, scriptStruct.SuperScriptStruct)}, ") .Append("\t\t.BaseChain = MakeArrayView(UHT_STATICS::StructBases),\r\n") .Append("\t\t.ChildProperties =  UHT_STATICS::GetFirstProperty(),\r\n") .Append("\t\t.PropertiesSize = UHT_STATICS::GetStructSize(),\r\n") .Append("\t\t.MinAlignment = UHT_STATICS::GetStructAlignment(),\r\n") .Append("\t\tIF_WITH_METADATA(.MetaData = ").AppendMetaDataArrayView(scriptStruct.MetaData, UhtNames.StaticsTypeId, 0, ",)\r\n") .Append("\t},\r\n")
1105   Вызывает builder.Append("\tUE::CodeGen::ConstInit::FScriptStructParams{\r\n") .Append($"\t\t.StructFlags = EStructFlags(0x{(uint)(scriptStruct.ScriptStructFlags & ~EStructFlags.ComputedFlags):X8}),\r\n") .Append(scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native) ? "\t\t.StructOps = &UHT_STATICS::StructOps,\r\n" : null) .Append("\t},\r\n")
1111   Если scriptStruct.IsVerseField
1113     Объявляет — uint guidA = Crc.StriHash(scriptStruct.EngineName);
1114     Объявляет — uint guidB = Crc.StriHash(scriptStruct.Package.EngineName);
1115     Вызывает builder.Append("\tUE::CodeGen::ConstInit::FVerseStructParams{\r\n") .Append($"\t\t.GuidA = {guidA},\r\n") .Append($"\t\t.GuidB = {guidB},\r\n") .Append("\t\t.QualifiedName = ")
1119     Если verseDefaultName!.Equals(verseQualifiedName, StringComparison.Ordinal)
1121       Вызывает builder.Append($"UTF8TEXT(\"{verseQualifiedName}\"),\r\n")
1124     Иначе
1125       Вызывает builder.Append($"IF_WITH_VERSE_VM(UTF8TEXT(\"{verseDefaultName}\"), UTF8TEXT(\"{verseQualifiedName}\")),\r\n")
1127     Вызывает builder.Append("\t\t.NativeTypeDesc = &UHT_STATICS::NativeTypeDesc,\r\n")
1128     Вызывает builder.Append($"\t\t.VerseClassFlags = {verseClassFlags},\r\n")
1129     Вызывает builder.Append("},\r\n")
1131   Вызывает builder.Append("};\r\n")
1133 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1135   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1136   Вызывает builder.Append("const UECodeGen_Private::").AppendStructParamsType(scriptStruct).Append(" UHT_STATICS::StructParams = {\r\n")
1137   Если scriptStruct.IsVerseField
1139     Вызывает builder.Append("\t{\r\n")
1141   Вызывает builder.Append("\t(FTypeConstructFunc*)").Append(GetSingletonName(scriptStruct.Package, UhtSingletonType.Registered)).Append(",\r\n")
1142   Вызывает builder.Append('\t').Append(GetSingletonName(scriptStruct.SuperScriptStruct, UhtSingletonType.Registered)).Append(",\r\n")
1143   Если scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native)
1145     Вызывает builder.Append("\t&NewStructOps,\r\n")
1148   Иначе
1149     Вызывает builder.Append("\tnullptr,\r\n")
1151   Вызывает builder.Append('\t').AppendUTF8LiteralString(scriptStruct.EngineName).Append(",\r\n")
1152   Вызывает builder.AppendArrayPtrLine(properties, UhtNames.StaticsPropPointersId, 1, ",\r\n")
1153   Вызывает builder.AppendArrayCountLine(properties, UhtNames.StaticsPropPointersId, 1, ",\r\n")
1154   Вызывает builder.Append("\tDataSizeOf<").Append(scriptStruct.NamespaceExportName).Append(scriptStruct.SourceName).Append(">(),\r\n")
1155   Вызывает builder.Append("\talignof(").Append(scriptStruct.NamespaceExportName).Append(scriptStruct.SourceName).Append("),\r\n")
1156   Вызывает builder.Append("\tRF_Public|RF_Transient|RF_MarkAsNative,\r\n")
1157   Вызывает builder.Append($"\tEStructFlags(0x{(uint)(scriptStruct.ScriptStructFlags & ~EStructFlags.ComputedFlags):X8}),\r\n")
1158   Вызывает builder.Append('\t').AppendMetaDataParams(scriptStruct, UhtNames.StaticsTypeId).Append("\r\n")
1159   Если scriptStruct.IsVerseField
1161     Вызывает builder.Append("\t},\r\n")
1163     Если verseDefaultName!.Equals(verseQualifiedName, StringComparison.Ordinal)
1165       Вызывает builder.Append($"\t\"{verseQualifiedName}\",\r\n")
1168     Иначе
1169       Вызывает builder.Append("\t#if WITH_VERSE_VM\r\n")
1170       Вызывает builder.Append($"\t\"{verseDefaultName}\",\r\n")
1171       Вызывает builder.Append("\t#else\r\n")
1172       Вызывает builder.Append($"\t\"{verseQualifiedName}\",\r\n")
1173       Вызывает builder.Append("\t#endif\r\n")
1175     Вызывает builder.Append("\t&UHT_STATICS::NativeTypeDesc,\r\n")
1176     Вызывает builder.Append($"\t{verseClassFlags},\r\n")
1178   Вызывает builder.Append("};\r\n")
1183 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1185   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1186   Вызывает builder.Append("static FStructRegistrationInfo ").Append(registrationName).Append(";\r\n")
1187   Вызывает builder.Append($"U{scriptStruct.EngineLinkClassName}* {singletonName}(ETypeConstructPhase Phase)\r\n")
1188   Вызывает builder.Append("{\r\n")
1189   Объявляет — string innerSingletonName;
1190   Если scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native)
1192     Вызывает builder.Append("\tif (Phase == ETypeConstructPhase::Outer)\r\n")
1193     Вызывает builder.Append("\t{\r\n")
1194     Вызывает builder.Append("\t\tif (!").Append(registrationName).Append(".OuterSingleton)\r\n")
1195     Вызывает builder.Append("\t\t{\r\n")
1196     Вызывает builder.Append("\t\t\t") .Append(registrationName) .Append(".OuterSingleton = GetStaticStruct(") .Append(singletonName) .Append(", (UObject*)") .Append(GetSingletonName(scriptStruct.Package, UhtSingletonType.Registered)) .Append("(ETypeConstructPhase::Outer), TEXT(\"") .Append(scriptStruct.EngineName) .Append("\"));\r\n")
1208     Если scriptStruct.RigVMStructInfo != null && scriptStruct.RigVMStructInfo.Methods.Count > 0
1210       Вызывает builder.Append($"\t\t\tFRigVMRegistry::Get().RegisterCompiledInStruct({registrationName}.OuterSingleton, MakeArrayView(UHT_STATICS::RigVMFunctions));\r\n")
1213     Вызывает builder.Append("\t\t}\r\n")
1214     Вызывает builder.Append("\t\treturn ").Append(registrationName).Append(".OuterSingleton;\r\n")
1215     Вызывает builder.Append("\t}\r\n")
1216     Записывает в innerSingletonName значение $"{registrationName}.InnerSingleton"
1219   Иначе
1220     Вызывает builder.Append("\tstatic UScriptStruct* ReturnStruct = nullptr;\r\n")
1221     Записывает в innerSingletonName значение "ReturnStruct"
1223   Вызывает builder.Append("\tif (!").Append(innerSingletonName).Append(")\r\n")
1224   Вызывает builder.Append("\t{\r\n")
1225   Если scriptStruct.IsVerseField
1227     Вызывает builder.Append("\t\tVerse::CodeGen::Private::ConstructUVerseStruct(").Append(innerSingletonName).Append(", UHT_STATICS::StructParams);\r\n")
1230   Иначе
1231     Вызывает builder.Append("\t\tUECodeGen_Private::ConstructUScriptStruct(").Append(innerSingletonName).Append(", UHT_STATICS::StructParams);\r\n")
1233   Вызывает builder.Append("\t}\r\n")
1234   Вызывает builder.Append($"\treturn CastChecked<U{scriptStruct.EngineClassName}>({innerSingletonName});\r\n")
1235   Вызывает builder.Append("}\r\n")
1238 Область использования — using (UhtRentedPoolBuffer<char> borrowBuffer = builder.RentPoolBuffer(hashCodeBlockStart, builder.Length - hashCodeBlockStart))
1240   Записывает в ObjectInfos[scriptStruct.ObjectTypeIndex].Hash значение IoHash.Compute<char>(borrowBuffer.Buffer.Memory.Span)
1246 Если scriptStruct.RigVMStructInfo != null
1248   Объявляет — string constPrefix = "";
1249   Если !scriptStruct.RigVMStructInfo.HasAnyExecuteContextMember || scriptStruct.RigVMStructInfo.IsPure
1251     Записывает в constPrefix значение "const "
1254   Перебор — foreach (UhtRigVMMethodInfo methodInfo in scriptStruct.RigVMStructInfo.Methods)
1256     Если methodInfo.IsPredicate
1258       Переходит к следующей итерации — continue;
1261     Вызывает builder .Append(methodInfo.ReturnType) .Append(' ') .Append(scriptStruct.Namespace.FullSourceName) .Append(scriptStruct.SourceName) .Append("::") .Append(methodInfo.Name) .Append("()\r\n")
1269     Вызывает builder.Append("{\r\n")
1270     Если String.IsNullOrEmpty(scriptStruct.RigVMStructInfo.ExecuteContextMember)
1272       Вызывает builder.Append('\t').Append(scriptStruct.RigVMStructInfo.ExecuteContextType).Append(" TemporaryExecuteContext;\r\n")
1275     Иначе
1276       Вызывает builder.Append('\t').Append(scriptStruct.RigVMStructInfo.ExecuteContextType).Append("& TemporaryExecuteContext = ").Append(scriptStruct.RigVMStructInfo.ExecuteContextMember).Append(";\r\n")
1279     Вызывает builder.Append("\tTemporaryExecuteContext.Initialize();\r\n")
1280     Вызывает builder.Append('\t')
1281     Если methodInfo.ReturnType != "void"
1283       Вызывает builder.Append("return ")
1285     Вызывает builder .Append(methodInfo.Name) .Append("(TemporaryExecuteContext);\r\n") .Append("}\r\n")
1290     Вызывает builder .Append(methodInfo.ReturnType) .Append(' ') .Append(scriptStruct.Namespace.FullSourceName) .Append(scriptStruct.SourceName) .Append("::") .Append(methodInfo.Name) .Append('(') .Append(constPrefix) .Append(scriptStruct.RigVMStructInfo.ExecuteContextType) .Append("& InExecuteContext)\r\n")
1301     Вызывает builder.Append("{\r\n")
1303     Перебор — foreach (UhtRigVMParameter parameter in scriptStruct.RigVMStructInfo.Members)
1305       Если !parameter.RequiresCast()
1307         Переходит к следующей итерации — continue;
1309       Вызывает builder.Append('\t').Append(parameter.CastType).Append(' ').Append(parameter.CastName).Append('(').Append(parameter.Name).Append(");\r\n")
1312     Перебор — foreach (UhtRigVMMethodInfo predicateInfo in scriptStruct.RigVMStructInfo.Methods)
1314       Если predicateInfo.IsPredicate
1316         Вызывает builder.Append('\t').Append(predicateInfo.Name).Append("Struct ").Append(predicateInfo.Name).Append("Predicate; \r\n")
1320     Вызывает builder.Append('\t').Append(methodInfo.ReturnPrefix()).Append("Static").Append(methodInfo.Name).Append("(\r\n")
1321     Вызывает builder.Append("\t\tInExecuteContext")
1322     Вызывает builder.AppendParameterNames(scriptStruct.RigVMStructInfo.Members, true, ",\r\n\t\t", true)
1324     Перебор — foreach (UhtRigVMMethodInfo predicateInfo in scriptStruct.RigVMStructInfo.Methods)
1326       Если predicateInfo.IsPredicate
1328         Вызывает builder.Append(", \r\n\t\t").Append(predicateInfo.Name).Append("Predicate")
1332     Вызывает builder.Append("\r\n")
1333     Вызывает builder.Append("\t);\r\n")
1334     Вызывает builder.Append("}\r\n")
1337 Возвращает builder
```

<a id="sym-17340"></a>

## AppendPartial

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1340 · method

```
AppendPartial(StringBuilder builder, UhtPartial partial)
```

AST · строки 1340–1484

```
1344 Перебор — foreach (UhtFunction function in partial.Functions)
1346   Вызывает AppendClassFunction(builder, partial.OwnerClass!, function)
1349 Объявляет — string registrationName = $"Z_Registration_Info_Partial_{partial.SourceName}";
1351 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1353   Вызывает builder.Append("static FPartialRegistrationInfo ").Append(registrationName).Append(";\r\n")
1357 Объявляет — UhtPropertyMemberContextImpl context = new(this, partial);
1358 Объявляет — UhtUsedDefineScopes<UhtProperty> properties = new(partial.Properties);
1360 Объявляет — using UhtStaticsEmitter statics = new(builder, this, partial);
1362 Вызывает builder.Append($"struct UHT_STATICS\r\n")
1363 Вызывает builder.Append("{\r\n")
1367 Вызывает builder.AppendConditionalMetaData(partial, UhtNames.TypeId, context, properties, 1)
1371 Вызывает AppendPropertiesDecl(builder, context, properties, 1)
1373 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit) && partial.Functions.Any()
1375   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1376   Вызывает builder.Append("\tstatic consteval UFunction* GetFirstFunction()\r\n")
1377   Вызывает builder.Append("\t{\r\n")
1378   Вызывает builder.AppendScopeLink(partial.FirstFunction, context, 2, "return ", ";\r\n")
1379   Вызывает builder.Append("\t}\r\n")
1382 Вызывает builder.Append("};\r\n\r\n")
1385 Вызывает AppendPropertiesDefs(builder, context, properties, 0)
1386 Вызывает builder.Append("\r\n")
1390 Вызывает builder.Append($"static void Construct_{partial.SourceName}(void* Memory) {{ new(Memory) {partial.Namespace.FullSourceName}{partial.SourceName}(); }}\r\n")
1391 Вызывает builder.Append($"static void Destruct_{partial.SourceName}(void* Memory) {{ (({partial.Namespace.FullSourceName}{partial.SourceName}*)Memory)->~{partial.SourceName}(); }}\r\n")
1392 Если partial.HasBeginDestroy
1396   Вызывает builder.Append($"static void BeginDestroy_{partial.SourceName}(void* Memory) {{ (({partial.Namespace.FullSourceName}{partial.SourceName}*)Memory)->BeginDestroy(); }}\r\n")
1400 Вызывает builder.Append($"int32 {partial.Namespace.FullSourceName}{partial.SourceName}::PartialOffset;\r\n\r\n")
1403 Если partial.Functions.Any()
1405   Вызывает builder.Append($"class {partial.OwnerClass!.Namespace.FullSourceName}{partial.OwnerClass.SourceName};\r\n\r\n")
1409 Если !Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit) && partial.Functions.Any()
1411   Объявляет — bool allIsEditorOnly = partial.Functions.All(f => f.FunctionFlags.HasAnyFlags(EFunctionFlags.EditorOnly));
1412   Объявляет — using UhtConditionalMacroBlock editorBlock = new(builder, UhtNames.WithEditorOnlyData, allIsEditorOnly);
1415   Вызывает builder.Append($"static UFunction* (*PartialFunctionConstructors_{partial.SourceName}[])(ETypeConstructPhase) = {{\r\n")
1416   Перебор — foreach (UhtFunction function in partial.Functions)
1418     Вызывает builder.Append($"\t&{GetSingletonName(function, UhtSingletonType.Registered)},\r\n")
1420   Вызывает builder.Append("};\r\n")
1423   Вызывает builder.Append($"static constexpr UE::CodeGen::FClassNativeFunction PartialNativeFunctions_{partial.SourceName}[] = {{\r\n")
1424   Перебор — foreach (UhtFunction function in partial.Functions)
1426     Вызывает builder.Append($"\t{{ .NameUTF8 = UTF8TEXT(\"{function.EngineName}\"), .Pointer = &{partial.SourceName}::{function.UnMarshalAndCallName} }},\r\n")
1428   Вызывает builder.Append("};\r\n\r\n")
1434 Вызывает builder.Append($"UE_CONSTINIT_UOBJECT_DECL UE::CoreUObject::Private::FPartialClass {GetSingletonName(partial, UhtSingletonType.Registered)}_PartialParams\r\n")
1435 Вызывает builder.Append("{\r\n")
1436 Вызывает builder.Append($"\t.Name = TEXT(\"{partial.SourceName}\"),\r\n")
1437 Вызывает builder.Append($"\t.Size = sizeof({partial.Namespace.FullSourceName}{partial.SourceName}),\r\n")
1438 Вызывает builder.Append($"\t.Alignment = alignof({partial.Namespace.FullSourceName}{partial.SourceName}),\r\n")
1440 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
1442   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1443   Вызывает builder.Append($"\t.Class = &{GetSingletonName(partial.OwnerClass, UhtSingletonType.ConstInit)},\r\n")
1445   Если partial.Properties.Any()
1447     Вызывает builder.Append($"\t.FirstProperty = UHT_STATICS::GetFirstProperty(),\r\n")
1449   Если partial.Functions.Any()
1451     Вызывает builder.Append($"\t.FirstChild = UHT_STATICS::GetFirstFunction(),\r\n")
1455 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1457   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1458   Вызывает builder.Append($"\t.Class = {GetSingletonName(partial.OwnerClass, UhtSingletonType.Registered)},\r\n")
1459   Если partial.Properties.Any()
1461     Объявляет — bool allIsEditorOnly = partial.Properties.All(p => p.PropertyFlags.HasAnyFlags(EPropertyFlags.EditorOnly));
1462     Объявляет — using UhtConditionalMacroBlock editorBlock = new(builder, UhtNames.WithEditorOnlyData, allIsEditorOnly);
1463     Вызывает builder.Append($"\t.Properties = UHT_STATICS::PropPointers,\r\n")
1464     Вызывает builder.Append($"\t.NumProperties = UE_ARRAY_COUNT(UHT_STATICS::PropPointers),\r\n")
1466   Если partial.Functions.Any()
1468     Объявляет — bool allIsEditorOnly = partial.Functions.All(f => f.FunctionFlags.HasAnyFlags(EFunctionFlags.EditorOnly));
1469     Объявляет — using UhtConditionalMacroBlock editorBlock = new(builder, UhtNames.WithEditorOnlyData, allIsEditorOnly);
1470     Вызывает builder.Append($"\t.FunctionConstructors = PartialFunctionConstructors_{partial.SourceName},\r\n")
1471     Вызывает builder.Append($"\t.NativeFunctions = PartialNativeFunctions_{partial.SourceName},\r\n")
1472     Вызывает builder.Append($"\t.NumFunctions = {partial.Functions.Count()},\r\n")
1476 Вызывает builder.Append($"\t.PartialOffsetPtr = &{partial.Namespace.FullSourceName}{partial.SourceName}::PartialOffset,\r\n")
1477 Вызывает builder.Append($"\t.Constructor = &Construct_{partial.SourceName},\r\n")
1478 Вызывает builder.Append($"\t.BeginDestroy = {(partial.HasBeginDestroy ? $"BeginDestroy_{partial.SourceName}" : "nullptr")},\r\n")
1479 Вызывает builder.Append($"\t.Destructor = &Destruct_{partial.SourceName},\r\n")
1480 Вызывает builder.Append($"\t.GetLifetimeReplicatedProps = nullptr, // TODO: Detect if method exists\r\n")
1481 Вызывает builder.Append("};\r\n")
1483 Возвращает builder
```

<a id="sym-17341"></a>

## AppendFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1486 · method

```
AppendFunction(StringBuilder builder, UhtFunction function, bool isNoExport, bool isVerseNativeCallable)
```

AST с фрагментами · строки 1486–1705

```
1488 Объявляет — string singletonName = GetSingletonName(function, UhtSingletonType.Registered);
1489 Объявляет — string constinitName = GetSingletonName(function, UhtSingletonType.ConstInit);
1490 Объявляет — bool paramsInStatic = isNoExport || !IsCallbackFunction(function);
1491 Объявляет — bool isNet = function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetRequest | EFunctionFlags.NetResponse);
1493 Объявляет — string fullSourceName = "";
1494 Объявляет — string callName = "";
1497 Если function.Outer is UhtClass outerClass
1499   Записывает в fullSourceName значение outerClass.Namespace.FullSourceName
1500   Записывает в callName значение outerClass.NativeFunctionCallName
1502 Иначе
1502   Если function.Outer is UhtPartial partial
1504     Записывает в fullSourceName значение partial.SourceName
1507 Объявляет — using UhtStaticsEmitter statics = new(builder, this, function);
1509 Объявляет — string strippedFunctionName = function.StrippedFunctionName;
1510 Объявляет — string eventParameters = GetEventStructParametersName(function.Outer, strippedFunctionName);
1513 Объявляет — int hashCodeBlockStart = builder.Length;
1516 Объявляет — UhtPropertyMemberContextImpl context = new(this, function, "", eventParameters);
1517 Объявляет — UhtUsedDefineScopes<UhtProperty> properties = new(function.Properties);
1521 Вызывает builder.Append("struct UHT_STATICS\r\n")
1522 Вызывает builder.Append("{\r\n")
1524 Если paramsInStatic
1526   Объявляет — List<UhtScriptStruct> noExportStructs = FindNoExportStructs(function);
1527   Перебор — foreach (UhtScriptStruct noExportStruct in noExportStructs)
1529     Вызывает AppendMirrorsForNoexportStruct(builder, noExportStruct, 1)
1531   Вызывает AppendEventParameter(builder, function, strippedFunctionName, UhtPropertyTextType.EventParameterFunctionMember, false, 1, "\r\n")
1534 Вызывает builder.AppendConditionalMetaData(function, UhtNames.TypeId, context, properties, 1)
1536 Вызывает AppendPropertiesDecl(builder, context, properties, 1)
1538 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
1540   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1541   Если function.FunctionFlags.HasExactFlags(EFunctionFlags.Native | EFunctionFlags.NetRequest, EFunctionFlags.Native) && function.FunctionExportFlags.HasAllFlags(UhtFunctionExportFlags.CustomThunk)
1545     Вызывает builder.Append($"\tUE_CONSTEVAL static FNativeFuncPtr GetCustomThunk_{function.SourceName}()\r\n") .Append("\t{\r\n") .Append($"\t\treturn &{(function.Outer as UhtClass)!.NativeFunctionCallName}::exec{function.SourceName};\r\n") .Append("\t}\r\n")
1551 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1553   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1554   Вызывает builder.Append("\tstatic const UECodeGen_Private::").AppendFunctionParamsType(function).Append(" FuncParams;\r\n")
1557 Вызывает builder.Append("};\r\n")
1562 Вызывает AppendPropertiesDefs(builder, context, properties, 0)
1564 Объявляет — string functionEngineName = isVerseNativeCallable ? function.GetEncodedVerseScopeAndName(UhtVerseNameMode.Default) : function.EngineName;
1566 Объявляет — string? sizeOfStatic = null;
1567 Объявляет — string? dataSizeOfStatic = null;
1568 Объявляет — string? alignOfStatic = null;
1569 Если function.Children.Count > 0
1571   Объявляет — UhtFunction tempFunction = function;
1572   Цикл с условием — while (tempFunction.SuperFunction != null)
1574     Записывает в tempFunction значение tempFunction.SuperFunction
1577   Объявляет — string eventStructName = GetEventStructParametersName(tempFunction.Outer, tempFunction.StrippedFunctionName);
1578   Объявляет — UhtCppIdentifier identifier = paramsInStatic ? new UhtCppIdentifier(eventStructName).MakeStatics() : new UhtCppIdentifier(eventStructName);
1579   Записывает в dataSizeOfStatic значение $"DataSizeOf<{identifier}>()"
1580   Записывает в sizeOfStatic значение $"sizeof({identifier})"
1581   Записывает в alignOfStatic значение $"alignof({identifier})"
1584 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
1586   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1587   Вызывает builder.Append($"UE_CONSTINIT_UOBJECT_DECL TNoDestroy<U{function.EngineClassName}> {constinitName}{{NoDestroyConstEval,\r\n") .AppendConstInitObjectParams(function, this, 1)
1589   Вызывает builder.Append("\tUE::CodeGen::ConstInit::FUFieldParams{ \r\n") .AppendScopeLink(function.NextFunction, context, 2, ".Next = ", ",\r\n") .Append("\t},\r\n")
1592   Вызывает builder.Append("\tUE::CodeGen::ConstInit::FStructParams{\r\n") .AppendLine($"\t\t.Super = {ConstInitSingletonRef(this, function.SuperFunction)}, ") .Append("\t\t.ChildProperties = UHT_STATICS::GetFirstProperty(),\r\n") .Append(dataSizeOfStatic is null ? null : $"\t\t.PropertiesSize = {dataSizeOfStatic},\r\n") .Append(alignOfStatic is null ? null : $"\t\t.MinAlignment = {alignOfStatic},\r\n") .Append("\t\tIF_WITH_METADATA(.MetaData = ").AppendMetaDataArrayView(function.MetaData, UhtNames.StaticsTypeId, 0, ",)\r\n") .Append("\t},\r\n")
1599   Вызывает builder.Append("\tUE::CodeGen::ConstInit::FFunctionParams{\r\n") .Append((function.FunctionFlags & EFunctionFlags.Native, function.FunctionFlags & EFunctionFlags.NetRequest, function.FunctionExportFlags & UhtFunctionExportFlags.CustomThunk) switch { // Native non-service with custom thunk (EFunctionFlags.Native, EFunctionFlags.None, UhtFunctionExportFlags.CustomThunk) => $"\t\t.NativeFunction = UHT_STATICS::GetCustomThunk_{function.SourceName}(),\r\n", // Native without custom thunk (EFunctionFlags.Native, EFunctionFlags.None, _) => $"\t\t.NativeFunction = &{fullSourceName}{callName}::exec{function.SourceName},\r\n", // Non-native function // Can't use cross-dll assignment in modular builds here (EFunctionFlags.None, _, _) => ".NativeFunction = UE_IF(IS_MONOLITHIC, &UObject::ProcessInternal, nullptr),\r\n", // No thunk for whatever reason - e.g. net service function _ => $"", }) .Append($"\t\t.FunctionFlags = (EFunctionFlags)0x{(uint)function.FunctionFlags:X8}, \r\n") .Append(isNet ? $"\t\t.RPCId = {function.RPCId}, \r\n" : null) .Append(isNet ? $"\t\t.RPCResponseId = {function.RPCResponseId}, \r\n" : null) .Append("\t},\r\n")
1618   Если function.FunctionType == UhtFunctionType.SparseDelegate
1620     Вызывает builder.Append("\tUE::CodeGen::ConstInit::FSparseDelegateParams{\r\n") .Append("\t\tUTF8TEXT(").AppendUTF8LiteralString(function.SparseOwningClassName).Append("), \r\n") .Append("\t\tUTF8TEXT(").AppendUTF8LiteralString(function.SparseDelegateName).Append("), \r\n") .Append("\t},\r\n")
1625   Если function.IsVerseField
1627     Вызывает builder.Append("\tUE::CodeGen::ConstInit::FVerseFunctionParams{\r\n") .Append("\t\t.AlternateNameUTF8 = IF_WITH_VERSE_VM(") .Append("UTF8TEXT(").AppendUTF8LiteralString(function.GetVerseScopeAndName(UhtVerseNameMode.Default)).Append("), ") .Append("UTF8TEXT(").AppendUTF8LiteralString(function.GetEncodedVerseScopeAndName(UhtVerseNameMode.Default)).Append(") ") .Append("), \r\n") .Append("\t},\r\n")
1634   Вызывает builder.Append(" };\r\n")
1637 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1639   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1640   Вызывает builder.Append("const UECodeGen_Private::").AppendFunctionParamsType(function).Append(' ') .Append("UHT_STATICS::FuncParams = { { ") .Append("(FTypeConstructFunc*)").Append(GetFunctionOuterFunc(function)).Append(", ") .Append(GetSingletonName(function.SuperFunction, UhtSingletonType.Registered)).Append(", ") .AppendUTF8LiteralString(functionEngineName).Append(", ") .AppendArrayPtrLine(properties, UhtNames.StaticsPropPointersId, 0, ", ") .AppendArrayCountLine(properties, UhtNames.StaticsPropPointersId, 0, ", ") .Append(dataSizeOfStatic ?? "0").Append(", ") .Append("RF_Public|RF_Transient|RF_MarkAsNative, ") .Append($"(EFunctionFlags)0x{(uint)function.FunctionFlags:X8}, ") .Append(isNet ? function.RPCId : 0).Append(", ") .Append(isNet ? function.RPCResponseId : 0).Append(", ") .AppendMetaDataParams(function, UhtNames.StaticsTypeId) .Append("}, ")
1655   Выбор ветви — switch (function.FunctionType)
1656     Операция — { case UhtFunctionType.Function: if (function.IsVerseField) { builder.Append("IF_WITH_VERSE_VM("); builder.AppendUTF8LiteralString(function.GetVerseScopeAndName(UhtVerseNameMode.Default)).Append(", "); builder.AppendUTF8LiteralString(function.GetEncodedVerseScopeAndName(UhtVerseNameMode.Default)).Append("), "); } break; case UhtFunctionType.Delegate: break; case UhtFunctionType.SparseDelegate: builder .AppendUTF8LiteralString(function.SparseOwningClassName).Append(", ") .AppendUTF8LiteralString(function.SparseDelegateName).Append(", "); break; }
1676   Вызывает builder.Append(" };\r\n")
1679 Если sizeOfStatic is not null
1681   Вызывает builder.Append("static_assert(").Append(sizeOfStatic).Append(" < MAX_uint16);\r\n")
1686 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1688   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1689   Вызывает builder.Append("UFunction* ").Append(singletonName).Append("(ETypeConstructPhase Phase)\r\n")
1690   Вызывает builder.Append("{\r\n")
1691   Вызывает builder.Append("\tstatic UFunction* ReturnFunction = nullptr;\r\n")
1692   Вызывает builder.Append("\tif (!ReturnFunction)\r\n")
1693   Вызывает builder.Append("\t{\r\n")
1694   Вызывает builder.Append("\t\t").AppendFunctionConstructorName(function).Append("(&ReturnFunction, UHT_STATICS::FuncParams);\r\n")
1695   Вызывает builder.Append("\t}\r\n")
1696   Вызывает builder.Append("\treturn ReturnFunction;\r\n")
1697   Вызывает builder.Append("}\r\n")
1700 Область использования — using (UhtRentedPoolBuffer<char> borrowBuffer = builder.RentPoolBuffer(hashCodeBlockStart, builder.Length - hashCodeBlockStart))
1702   Записывает в ObjectInfos[function.ObjectTypeIndex].Hash значение IoHash.Compute<char>(borrowBuffer.Buffer.Memory.Span)
1704 Возвращает builder
```

<a id="sym-17342"></a>

## GetFunctionOuterFunc

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1707 · method

```
GetFunctionOuterFunc(UhtFunction function)
```

AST · строки 1707–1725

```
1709 Если function.Outer == null
1711   Возвращает "nullptr"
1713 Иначе
1713   Если function.Outer is UhtPackage package
1715     Возвращает GetSingletonName(package, UhtSingletonType.Registered)
1717   Иначе
1717     Если function.Outer is UhtPartial partial
1719       Возвращает GetSingletonName(partial.OwnerClass, UhtSingletonType.Registered)
1722     Иначе
1723       Возвращает GetSingletonName((UhtObject)function.Outer, UhtSingletonType.Registered)
```

<a id="sym-17343"></a>

## AppendMirrorsForNoexportStruct

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1727 · method

```
AppendMirrorsForNoexportStruct(StringBuilder builder, UhtScriptStruct noExportStruct, int tabs)
```

AST · строки 1727–1743

```
1729 Вызывает builder.AppendTabs(tabs).Append("struct ").Append(noExportStruct.SourceName)
1730 Если noExportStruct.SuperScriptStruct != null
1732   Вызывает builder.Append(" : public ").Append(noExportStruct.SuperScriptStruct.SourceName)
1734 Вызывает builder.Append("\r\n")
1735 Вызывает builder.AppendTabs(tabs).Append("{\r\n")
1738 Вызывает AppendExportProperties(builder, noExportStruct, tabs + 1)
1740 Вызывает builder.AppendTabs(tabs).Append("};\r\n")
1741 Вызывает builder.Append("\r\n")
1742 Возвращает builder
```

<a id="sym-17344"></a>

## AppendExportProperties

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1745 · method

```
AppendExportProperties(StringBuilder builder, UhtScriptStruct scriptStruct, int tabs)
```

AST · строки 1745–1756

```
1747 Область использования — using (UhtMacroBlockEmitter emitter = new(builder, UhtDefineScope.None))
1749   Перебор — foreach (UhtProperty property in scriptStruct.Properties)
1751     Вызывает emitter.Set(property.DefineScope)
1752     Вызывает builder.AppendTabs(tabs).AppendFullDecl(property, UhtPropertyTextType.ExportMember, false).Append(";\r\n")
1755 Возвращает builder
```

<a id="sym-17345"></a>

## AppendPropertiesDecl

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1758 · method

```
AppendPropertiesDecl(StringBuilder builder, UhtPropertyMemberContextImpl context, UhtUsedDefineScopes<UhtProperty> properties, int tabs)
```

AST · строки 1758–1827

```
1760 Объявляет — using UhtCodeBlockComment block = new(builder, context.OuterStruct, "constinit property declarations");
1761 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
1763   Объявляет — using UhtConditionalMacroBlock macroBlock = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1764   Если properties.IsEmpty
1766     Вызывает builder.AppendTabs(tabs).Append("static consteval FProperty* GetFirstProperty() { return nullptr; }\r\n")
1769   Иначе
1770     Вызывает builder.AppendInstances(properties, (builder, property) => { UhtCppIdentifier identifier = UhtNames.GetPropertyIdentifier(property); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#if WITH_VERSE_VM"); context.IsLegacy = false; builder.AppendConstInitDecl(property, context, identifier.AppendSuffix("_Legacy"), tabs); context.IsLegacy = true; UhtProperty.AppendConstInitDecl(builder, property, identifier, tabs, "VRestValueProperty"); builder.AppendLine("#else"); } builder.AppendConstInitDecl(property, context, identifier, tabs); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#endif"); } })
1790     Вызывает builder.AppendTabs(tabs).Append("static consteval FProperty* GetFirstProperty();\r\n")
1793     Вызывает builder.AppendInstances(properties, (builder, property) => { property.AppendGetNextProperty(builder, tabs); })
1799 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1801   Объявляет — using UhtConditionalMacroBlock macroBlock = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1802   Вызывает builder.AppendInstances(properties, builder => { }, (builder, property) => { UhtCppIdentifier identifier = UhtNames.GetPropertyIdentifier(property); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#if WITH_VERSE_VM"); context.IsLegacy = false; builder.AppendParamsDecl(property, context, identifier.AppendSuffix("_Legacy"), tabs); context.IsLegacy = true; UhtProperty.AppendParamsDecl(builder, identifier, tabs, "FVerseValuePropertyParams"); builder.AppendLine("#else"); } builder.AppendParamsDecl(property, context, identifier, tabs); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#endif"); } }, builder => builder.AppendTabs(tabs).Append("static const UECodeGen_Private::FPropertyParamsBase* const PropPointers[];\r\n") )
1826 Возвращает builder
```

<a id="sym-17346"></a>

## AppendPropertiesDefs

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1829 · method

```
AppendPropertiesDefs(StringBuilder builder, UhtPropertyMemberContextImpl context, UhtUsedDefineScopes<UhtProperty> properties, int tabs)
```

AST · строки 1829–1919

```
1831 Если properties.IsEmpty
1833   Возвращает builder
1836 Объявляет — using UhtCodeBlockComment block = new(builder, context.OuterStruct, "Property Definitions");
1837 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
1839   Объявляет — using UhtConditionalMacroBlock macroBlock = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1840   Вызывает builder.AppendInstances(properties, (builder, property) => { UhtCppIdentifier identifier = UhtNames.GetPropertyIdentifier(property); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#if WITH_VERSE_VM"); context.IsLegacy = false; builder.AppendConstInitDef(property, context, identifier.AppendSuffix("_Legacy"), (builder) => property.AppendConstInitPtr(builder, identifier, tabs, ""), "0", tabs); context.IsLegacy = true; UhtProperty.AppendConstInitDefStart(builder, property, context, identifier, null, null, tabs, "VRestValueProperty"); context.IsLegacy = false; property.AppendConstInitPtr(builder, identifier.AppendSuffix("_Legacy"), 0, ", "); context.IsLegacy = true; UhtProperty.AppendConstInitDefEnd(builder, property, context); builder.AppendLine("#else"); } builder.AppendConstInitDef(property, context, identifier, null, null, tabs); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#endif"); } })
1863   Вызывает builder .AppendTabs(tabs).Append($"consteval FProperty* UHT_STATICS::GetFirstProperty() {{\r\n") .AppendScopeLink(context.OuterStruct.FirstProperty, tabs + 1, "return ", ";\r\n") .Append("}\r\n")
1868 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
1870   Объявляет — using UhtConditionalMacroBlock macroBlock = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
1871   Вызывает builder.AppendInstances(properties, (builder, property) => { UhtCppIdentifier identifier = UhtNames.GetPropertyIdentifier(property); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#if WITH_VERSE_VM"); context.IsLegacy = false; builder.AppendParamsDef(property, context, identifier.AppendSuffix("_Legacy"), "0", tabs); context.IsLegacy = true; UhtProperty.AppendParamsDefStart(builder, property, context, identifier, null, tabs, "FVerseValuePropertyParams", "UECodeGen_Private::EPropertyGenFlags::VerseLegacyValue", true); UhtProperty.AppendParamsDefEnd(builder, property, context, identifier); builder.AppendLine("#else"); } builder.AppendParamsDef(property, context, identifier, null, tabs); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#endif"); } })
1892   Вызывает builder.AppendInstances(properties, builder => builder.AppendTabs(tabs).Append("const UECodeGen_Private::FPropertyParamsBase* const UHT_STATICS::PropPointers[] = {\r\n"), (builder, property) => { UhtCppIdentifier identifier = UhtNames.GetPropertyIdentifier(property); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#if WITH_VERSE_VM"); context.IsLegacy = false; builder.AppendParamsPtr(property, context, identifier.AppendSuffix("_Legacy"), tabs + 1); context.IsLegacy = true; builder.AppendParamsPtr(property, context, identifier, tabs + 1); builder.AppendLine("#else"); } builder.AppendParamsPtr(property, context, UhtNames.GetPropertyIdentifier(property), tabs + 1); if (property.CodeGenWrapInRestValue) { builder.AppendLine("#endif"); } }, builder => { builder.AppendTabs(tabs).Append("};\r\n"); builder.AppendTabs(tabs).Append("static_assert(UE_ARRAY_COUNT(UHT_STATICS::PropPointers) < 2048);\r\n"); })
1918 Возвращает builder
```

<a id="sym-17347"></a>

## AppendClassFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1921 · method

```
AppendClassFunction(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 1921–1979

```
1923 Объявляет — bool isNotDelegate = !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate);
1924 Объявляет — bool isRpc = IsRpcFunction(function) && ShouldExportFunction(function);
1925 Объявляет — bool isCallback = IsCallbackFunction(function);
1926 Объявляет — bool isVerseNativeCallable = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNativeCallable);
1927 Объявляет — bool isVerseCallable = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseCallable);
1929 Если isNotDelegate || isRpc || isCallback
1931   Объявляет — using UhtCodeBlockComment blockComment = new(builder, classObj, function);
1932   Объявляет — using UhtMacroBlockEmitter blockEmitter = new(builder, function.DefineScope);
1933   Если isCallback
1935     Вызывает AppendEventParameter(builder, function, function.StrippedFunctionName, UhtPropertyTextType.EventParameterMember, true, 0, "\r\n")
1936     Вызывает AppendClassFunctionCallback(builder, classObj, function)
1937     Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
1939       Вызывает AppendInterfaceCallFunction(builder, classObj, function)
1942   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate)
1944     Вызывает AppendFunction(builder, function, classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.NoExport), false)
1945     Если isVerseNativeCallable
1947       Вызывает AppendVerseNativeCallableFunctionStub(builder, classObj, function)
1948       Вызывает AppendVerseNativeCallableFunction(builder, classObj, function, "")
1949       Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
1951         Вызывает AppendVerseNativeCallableFunction(builder, classObj, function, UhtNames.VerseProxySuffix)
1954     Если isVerseCallable
1956       Вызывает AppendVerseCallableFunction(builder, classObj, function)
1959   Если isRpc
1961     Если function.Outer is UhtPartial partial
1963       Вызывает builder.Append($"DEFINE_FUNCTION({partial.SourceName}::{function.UnMarshalAndCallName})\r\n")
1964       Вызывает builder.Append("{\r\n")
1965       Вызывает builder.Append($"\ttypedef {classObj.Namespace.FullSourceName}{classObj.SourceName} ThisClass;\r\n")
1966       Вызывает AppendFunctionThunk(builder, classObj, function)
1967       Вызывает builder.Append("}\r\n")
1970     Иначе
1971       Вызывает builder.Append($"DEFINE_FUNCTION({classObj.Namespace.FullSourceName}{classObj.NativeFunctionCallName}::{function.UnMarshalAndCallName})\r\n")
1972       Вызывает builder.Append("{\r\n")
1973       Вызывает AppendFunctionThunk(builder, classObj, function)
1974       Вызывает builder.Append("}\r\n")
1978 Возвращает builder
```

<a id="sym-17348"></a>

## AppendNativeInterfaceVerseProxyFunctions

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1981 · method

```
AppendNativeInterfaceVerseProxyFunctions(StringBuilder builder, UhtClass classObj, UhtClass? funcClassObj)
```

AST · строки 1981–1991

```
1983 Если funcClassObj != null
1985   Объявляет — UhtUsedDefineScopes<UhtFunction> verseNativeCallableFunctions = new(funcClassObj.Functions.Where(x => x.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNativeCallable)));
1986   Вызывает builder.Append("\r\n")
1987   Вызывает builder.Append("// Verse native callable thunks for ").Append(classObj.SourceName).Append("\r\n")
1988   Вызывает AppendVerseNativeCallableProxyFunctions(builder, classObj, verseNativeCallableFunctions)
1990 Возвращает builder
```

<a id="sym-17349"></a>

## AppendVerseNativeCallableProxyFunctions

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 1993 · method

```
AppendVerseNativeCallableProxyFunctions(StringBuilder builder, UhtClass classObj, UhtUsedDefineScopes<UhtFunction> verseNativeCallableFunctions)
```

AST · строки 1993–2000

```
1995 Возвращает builder.AppendInstances(verseNativeCallableFunctions, (builder, function) => { AppendVerseNativeCallableFunction(builder, classObj, function, UhtNames.VerseProxySuffix); })
```

<a id="sym-17350"></a>

## AppendVerseNativeCallableFunctionStub

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2002 · method

```
AppendVerseNativeCallableFunctionStub(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 2002–2065

```
2004 Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
2005 Объявляет — bool isSuspends = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends);
2007 Если returnProperty != null
2009   Вызывает builder.AppendTokens(returnProperty.TypeTokens.AllTokens).Append(' ')
2012 Иначе
2013   Вызывает builder.Append(isSuspends ? "TVerseTask<void> " : "void ")
2016 Вызывает builder.Append(classObj.Namespace.FullSourceName).AppendClassSourceNameOrInterfaceName(classObj).Append("::").Append(function.SourceName).Append('(')
2017 Объявляет — bool needsComma = false;
2018 Перебор — foreach (UhtType type in function.ParameterProperties.Span)
2020   Если type is UhtProperty property
2022     Если needsComma
2024       Вызывает builder.Append(", ")
2026     Записывает в needsComma значение true
2027     Вызывает builder.AppendTokens(property.TypeTokens.AllTokens).Append(' ').Append(property.SourceName)
2030 Вызывает builder.Append(")\r\n")
2031 Вызывает builder.Append("{\r\n")
2032 Если returnProperty != null || isSuspends
2034   Вызывает builder.Append("\treturn ")
2037 Иначе
2038   Вызывает builder.Append('\t')
2040 Вызывает builder.Append(function.SourceName).Append("(verse::FExecutionContext::GetActiveContext()")
2041 Перебор — foreach (UhtType type in function.ParameterProperties.Span)
2043   Если type is UhtProperty property
2045     Вызывает builder.Append(", std::forward<decltype(").Append(property.SourceName).Append(")>(").Append(property.SourceName).Append(')')
2048 Если returnProperty != null
2050   Если function.Session.IsIncompleteReturn(returnProperty)
2052     Вызывает builder.Append(");\r\n")
2055   Иначе
2056     Вызывает builder.Append(").GetValue();\r\n")
2060 Иначе
2061   Вызывает builder.Append(");\r\n")
2063 Вызывает builder.Append("}\r\n")
2064 Возвращает builder
```

<a id="sym-17351"></a>

## AppendVerseNativeCallableFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2067 · method

```
AppendVerseNativeCallableFunction(StringBuilder builder, UhtClass classObj, UhtFunction function, string classNameSuffix)
```

AST · строки 2067–2094

```
2069 Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
2070 Объявляет — bool isSuspends = returnProperty != null || function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends);
2072 Вызывает builder.AppendVerseNativeCallableSignature(classObj, function, classNameSuffix).Append("\r\n")
2073 Вызывает builder.Append("{\r\n")
2076 Если isSuspends
2078   Вызывает builder.Append('\t').AppendVerseNativeCallableReturnType(function).Append("Result;\r\n")
2082 Вызывает builder.Append("#if WITH_VERSE_VM\r\n")
2083 Вызывает AppendVerseNativeCallableFunctionBody(builder, classObj, function, returnProperty, true)
2084 Вызывает builder.Append("#else\r\n")
2085 Вызывает AppendVerseNativeCallableFunctionBody(builder, classObj, function, returnProperty, false)
2086 Вызывает builder.Append("#endif\r\n")
2088 Если isSuspends
2090   Вызывает builder.Append("\treturn Result;\r\n")
2092 Вызывает builder.Append("}\r\n")
2093 Возвращает builder
```

<a id="sym-17352"></a>

## AppendVerseNativeCallableFunctionBody

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2096 · method

```
AppendVerseNativeCallableFunctionBody(StringBuilder builder, UhtClass classObj, UhtFunction function, UhtProperty? returnProperty, bool isVerseVM)
```

AST · строки 2096–2142

```
2098 Вызывает builder.Append(isVerseVM ? "\tAutoRTFM::Open([&] AUTORTFM_DISABLE {\r\n" : "\t{\r\n")
2101 Вызывает builder.Append("\t\tusing CalleeType = ").AppendVerseNativeCallableTypeDef(function).Append(";\r\n")
2104 Объявляет — string verseScopeAndName = function.GetVerseScopeAndName(UhtVerseNameMode.Default);
2105 Если isVerseVM
2107   Вызывает builder.Append("\t\tconst char* CalleePath = \"").Append(verseScopeAndName).Append("\";\r\n")
2110 Иначе
2111   Вызывает builder.Append("\t\tconst TCHAR* CalleePath = TEXT(\"").AppendEncodedVerseName(verseScopeAndName).Append("\");\r\n")
2115 Если classObj.ClassType == UhtClassType.Interface
2117   Вызывает builder.Append("\t\tPRAGMA_DISABLE_DEPRECATION_WARNINGS\r\n")
2118   Вызывает builder.Append("\t\tCalleeType Callee{_V_EXEC_CONTEXT_PARAM_NAME, _getUObject(), CalleePath};\r\n")
2119   Вызывает builder.Append("\t\tPRAGMA_ENABLE_DEPRECATION_WARNINGS\r\n")
2121 Иначе
2121   Если classObj.ClassType == UhtClassType.VModule
2123     Вызывает builder.Append("\t\tCalleeType Callee{_V_EXEC_CONTEXT_PARAM_NAME, V_SAFE_STATIC_CONTEXT(), CalleePath};\r\n")
2126   Иначе
2127     Вызывает builder.Append("\t\tCalleeType Callee{_V_EXEC_CONTEXT_PARAM_NAME, this, CalleePath};\r\n")
2131 Вызывает builder.Append("\t\t")
2132 Если returnProperty != null || function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends)
2134   Вызывает builder.Append("Result = ")
2136 Вызывает builder.Append("Callee(_V_EXEC_CONTEXT_PARAM_NAME")
2137 Вызывает builder.AppendVerseFunctionArgs(function, true, false, property => builder.Append(property.SourceName), () => builder.Append("FDecidesContext(FDecidesContext::EDefaultContruct::UnsafeDoNotUse)"))
2138 Вызывает builder.Append(");\r\n")
2140 Вызывает builder.Append(isVerseVM ? "\t});\r\n" : "\t}\r\n")
2141 Возвращает builder
```

<a id="sym-17353"></a>

## AppendVerseCallableFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2144 · method

```
AppendVerseCallableFunction(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 2144–2179

```
2146 Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
2148 Объявляет — bool isCoroutine = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends);
2149 Объявляет — bool isNoRollback = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNoRollback);
2152 Если isNoRollback
2154   Вызывает builder.Append($"V_DEFINE_EXEC_NOROLLBACK({classObj.Namespace.FullSourceName}{classObj.SourceName}, {function.VerseName})\r\n")
2156 Иначе
2156   Если isCoroutine
2158     Вызывает builder.Append($"V_DEFINE_EXEC_SUSPENDS({classObj.Namespace.FullSourceName}{classObj.SourceName}, {function.VerseName})\r\n")
2161   Иначе
2162     Вызывает builder.Append($"V_DEFINE_EXEC({classObj.Namespace.FullSourceName}{classObj.SourceName}, {function.VerseName})\r\n")
2165 Вызывает builder.Append("{\r\n")
2166 Вызывает builder.Append($"\tV_CALL_IMPL_NO_PRED({function.VerseName});\r\n")
2167 Вызывает builder.Append("}\r\n")
2169 Вызывает builder.Append($"V_DEFINE_IMPL_NO_PRED({classObj.Namespace.FullSourceName}{classObj.SourceName}, {function.VerseName})\r\n")
2170 Вызывает builder.Append("{\r\n")
2172 Вызывает builder.Append("#if WITH_VERSE_VM\r\n")
2173 Вызывает AppendVerseCallableFunctionBody(builder, classObj, function, returnProperty, true)
2174 Вызывает builder.Append("#else\r\n")
2175 Вызывает AppendVerseCallableFunctionBody(builder, classObj, function, returnProperty, false)
2176 Вызывает builder.Append("#endif\r\n")
2177 Вызывает builder.Append("}\r\n")
2178 Возвращает builder
```

<a id="sym-17354"></a>

## AppendVerseCallableFunctionBody

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2181 · method

```
AppendVerseCallableFunctionBody(StringBuilder builder, UhtClass classObj, UhtFunction function, UhtProperty? returnProperty, bool isVerseVM)
```

AST · строки 2181–2378

```
2183 Объявляет — bool isModule = classObj.ClassType == UhtClassType.VModule;
2184 Объявляет — bool isDecides = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseDecides);
2185 Объявляет — bool isCoroutine = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends);
2186 Объявляет — bool isExtensionMethod = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseExtensionMethod);
2187 Объявляет — bool isIncompleteReturn = function.Session.IsIncompleteReturn(returnProperty);
2188 Объявляет — bool isAlwaysOpen = function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseRTFMAlwaysOpen);
2192 Вызывает builder.Append("\tV_MARSHALLING_PARAM_BEGIN\r\n")
2193 Если isVerseVM || !isCoroutine
2195   Объявляет — ReadOnlySpan<UhtType> arguments = function.ParameterProperties.Span;
2196   Если arguments.Length != 1
2198     Вызывает builder.Append("\tV_MARSHAL_TUPLE_BEGIN\r\n")
2200   Перебор — foreach (UhtType argumentType in arguments)
2202     Объявляет — UhtProperty argument = (UhtProperty)argumentType;
2203     Вызывает builder.Append('\t').AppendVerseArgumentUnmarshal(argument, isVerseVM).Append("\r\n")
2205   Если arguments.Length != 1
2207     Вызывает builder.Append("\tV_MARSHAL_TUPLE_END\r\n")
2210 Вызывает builder.Append("\tV_MARSHALLING_END\r\n")
2215 Вызывает builder.Append("\tV_NATIVE_BEGIN(")
2216 Вызывает builder.Append(classObj.SourceName)
2217 Вызывает builder.Append(", ")
2218 Вызывает builder.Append(isAlwaysOpen ? "true" : "false")
2219 Вызывает builder.Append(", V_COMMA_SEPARATED(")
2220 Если !isVerseVM && isCoroutine
2222   Вызывает builder.Append("FVerseResult")
2224 Иначе
2224   Если returnProperty == null
2226     Вызывает builder.Append("EVerseTrue")
2229   Иначе
2230     Объявляет — UhtProperty adjustedReturnProperty = returnProperty;
2231     Если isVerseVM && adjustedReturnProperty is UhtOptionalProperty optionalProperty
2233       Записывает в adjustedReturnProperty значение optionalProperty.ValueProperty
2235     Вызывает builder.AppendTokens(adjustedReturnProperty.TypeTokens.FullDeclarationTokens)
2237 Вызывает builder.Append("))\r\n")
2241 Если !isVerseVM && isCoroutine
2243   Объявляет — ReadOnlySpan<UhtType> arguments = function.ParameterProperties.Span;
2244   Вызывает builder.Append("\tstruct FTask : verse::task\r\n")
2245   Вызывает builder.Append("\t{\r\n")
2246   Если !isModule
2248     Вызывает builder.Append("\t\tV_THIS_CLASS* _Self;\r\n")
2250   Если isModule && isExtensionMethod && arguments.Length > 0
2252     Объявляет — UhtProperty thisProperty = (UhtProperty)arguments[0];
2253     Записывает в arguments значение arguments[1..]
2254     Вызывает builder.Append("\t\t").AppendTokens(thisProperty.TypeTokens.FullDeclarationTokens).Append($" {thisProperty.SourceName};\r\n")
2256   Вызывает builder.Append("\t\tstruct\r\n")
2257   Вызывает builder.Append("\t\t{\r\n")
2258   Перебор — foreach (UhtType argument in arguments)
2260     Объявляет — UhtProperty property = (UhtProperty)argument;
2261     Вызывает builder.Append("\t\t\t").AppendTokens(property.TypeTokens.FullDeclarationTokens).Append($" {property.SourceName};\r\n")
2263   Вызывает builder.Append("\t\t};\r\n")
2264   Если returnProperty != null
2266     Вызывает builder.Append("\t\t").AppendTokens(returnProperty.TypeTokens.FullDeclarationTokens).Append(" _RetVal;\r\n")
2268   Вызывает builder.Append("\t};\r\n")
2271 Если isVerseVM && !isCoroutine && !isDecides && (isIncompleteReturn || returnProperty == null)
2273   Вызывает builder.Append("\t__NativeReturnValue.Emplace();")
2278 Вызывает builder.Append('\t')
2279 Если isCoroutine
2281   Если !isVerseVM
2283     Вызывает builder.Append("*__NativeReturnValue = ")
2286   Иначе
2287     Вызывает builder.Append("__ControlFlow = ")
2290 Иначе
2290   Если !isIncompleteReturn && (isDecides || returnProperty != null)
2292     Если !isVerseVM
2294       Вызывает builder.Append('*')
2296     Вызывает builder.Append("__NativeReturnValue = ")
2298 Если isModule
2300   Вызывает builder.Append($"{classObj.Namespace.FullSourceName}")
2303 Иначе
2304   Если !isVerseVM && isCoroutine
2306     Вызывает builder.Append("((FTask*)V_THIS)->_Self->")
2309   Иначе
2310     Вызывает builder.Append("V_THIS->")
2314 Вызывает builder.Append(function.SourceName).Append('(')
2316 Объявляет — bool needsComma = false;
2317 Если isCoroutine
2319   Если !isVerseVM
2321     Вызывает builder.Append("(FTask*)V_THIS")
2324   Иначе
2325     Вызывает builder.Append("{__Context}")
2327   Записывает в needsComma значение true
2330 Перебор — foreach (UhtType argumentType in function.ParameterProperties.Span)
2332   Если argumentType is UhtProperty argument
2334     Если needsComma
2336       Вызывает builder.Append(", ")
2338     Если !isVerseVM && isCoroutine
2340       Вызывает builder.Append("((FTask*)V_THIS)->")
2342     Вызывает builder.Append(argument.SourceName)
2343     Записывает в needsComma значение true
2346 Если !isCoroutine && isIncompleteReturn
2348   Если needsComma
2350     Вызывает builder.Append(", ")
2352   Если !isVerseVM
2354     Вызывает builder.Append("*__NativeReturnValue")
2357   Иначе
2358     Если isDecides
2360       Вызывает builder.Append("__NativeReturnValue")
2363     Иначе
2364       Вызывает builder.Append("*__NativeReturnValue")
2368 Вызывает builder.Append(");\r\n")
2371 Если !isVerseVM && isCoroutine
2373   Вызывает builder.Append("\t((FTask*)V_THIS)->_bEverSuspended = true;\r\n")
2375 Вызывает builder.Append("\tV_NATIVE_END(").Append(isAlwaysOpen ? "true" : "false").Append(")\r\n")
2376 Вызывает builder.Append("\tV_REPORT_FUNCTION_CALL(").AppendUTF8LiteralString(function.GetVerseName(UhtVerseNameMode.Default)).Append(", ").AppendUTF8LiteralString(function.GetVerseScope(UhtVerseNameMode.Default)).Append(");\r\n")
2377 Возвращает builder
```

<a id="sym-17355"></a>

## AppendClassFunctionCallback

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2380 · method

```
AppendClassFunctionCallback(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 2380–2538

```
2383 Если classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.NoExport) || function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetResponse)
2385   Возвращает builder
2389 Объявляет — bool isInterfaceClass = classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface);
2390 Объявляет — using UhtMacroBlockEmitter blockEmitter = new(builder, function.DefineScope);
2392 Если !isInterfaceClass
2395   Вызывает builder.Append("static FName NAME_").Append(classObj.SourceName).Append('_').Append(function.EngineName).Append(" = FName(TEXT(\"").Append(function.EngineName).Append("\"));\r\n")
2398 Вызывает AppendNativeFunctionHeader(builder, function, UhtPropertyTextType.EventFunctionArgOrRetVal, false, null, null, UhtFunctionExportFlags.None, 0, "\r\n")
2400 Если isInterfaceClass
2402   Вызывает builder.Append("{\r\n")
2405   Вызывает builder .Append("\tcheck(0 && \"Do not directly call Event functions in Interfaces. Call Execute_") .Append(function.EngineName) .Append(" instead.\");\r\n")
2411   Если function.ReturnProperty != null
2413     Объявляет — string eventParmStructName = GetEventStructParametersName(classObj, function.EngineName);
2414     Вызывает builder.Append('\t').Append(eventParmStructName).Append(" Parms;\r\n")
2415     Вызывает builder.Append("\treturn Parms.ReturnValue;\r\n")
2417   Вызывает builder.Append("}\r\n")
2420 Иначе
2421   Объявляет — bool isBlueprintEvent = function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent);
2422   Объявляет — bool isNetEvent = function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net);
2423   Объявляет — bool isNetRemoteEvent = isNetEvent && !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetClient | EFunctionFlags.NetServer | EFunctionFlags.NetMulticast);
2424   Объявляет — bool isCallInEditor = function.MetaData.ContainsKey(UhtNames.CallInEditor);
2425   Объявляет — bool isEditorFunction = function.FunctionFlags.HasAnyFlags(EFunctionFlags.EditorOnly);
2426   Объявляет — bool hasValidCppImpl = (function.StrippedFunctionName != function.CppImplName);
2436   Объявляет — bool doNativeImplOptimization = isBlueprintEvent && !isNetEvent && !isCallInEditor && !isEditorFunction && hasValidCppImpl;
2443   Если !doNativeImplOptimization
2445     Вызывает AppendEventFunctionPrologue(builder, function, function.EngineName, 0, "\r\n", false)
2447     Вызывает AppendFindUFunction(builder, classObj, function, 1, "\r\n")
2450   Иначе
2451     Вызывает builder.Append("{\r\n")
2453     Вызывает AppendFindUFunction(builder, classObj, function, 1, "\r\n")
2455     Вызывает builder .Append("\tif (!Func->GetOwnerClass()->HasAnyClassFlags(CLASS_Native))\r\n") .Append("\t{\r\n")
2459     Вызывает AppendEventFunctionPrologue(builder, function, function.EngineName, /*tabs*/ 1, "\r\n", /*addEventParameterStruct=*/false,/*addEventParameterStruct*/ false)
2463   Если isNetRemoteEvent
2465     Вызывает builder.Append("\tUE::Net::Private::FScopedRemoteRPCMode CallingRemoteRPC(Func, UE::Net::Private::ERemoteFunctionMode::Sending);\r\n")
2469   Вызывает builder.Append('\t')
2470   Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Const)
2472     Вызывает builder.AppendTabs(1).Append("const_cast<").Append(classObj.SourceName).Append("*>(this)->")
2475   Вызывает builder .Append("ProcessEvent(Func,") .Append(function.Children.Count > 0 ? "&Parms" : "NULL") .Append(");\r\n")
2483   Если doNativeImplOptimization
2485     Вызывает AppendEventFunctionEpilogue(builder, function, /*tabs*/ 1, "\r\n", /*bAddFunctionScopeBracket=*/true)
2487     Вызывает builder .AppendTabs(1) .Append("else\r\n") .AppendTabs(1) .Append("{\r\n") .AppendTabs(2) .Append(function.HasReturnProperty ? "return " : "")
2496     Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Const)
2498       Вызывает builder.Append("const_cast<").Append(classObj.SourceName).Append("*>(this)->")
2502     Вызывает builder .Append(function.CppImplName) .Append('(')
2507     Объявляет — int numParams = function.ParameterProperties.Length;
2508     Объявляет — ReadOnlySpan<UhtType> paramSpan = function.ParameterProperties.Span;
2509     Цикл — for (int i = 0; i < numParams; i++)
2511       Объявляет — UhtType parameter = paramSpan[i];
2513       Если parameter is UhtProperty property
2515         Вызывает builder.Append(property.SourceName)
2519       Если (i + 1) != numParams
2521         Вызывает builder.Append(", ")
2526     Вызывает builder .Append(");\r\n") .AppendTabs(1) .Append("}\r\n}\r\n")
2532   Иначе
2533     Вызывает AppendEventFunctionEpilogue(builder, function, /*tabs*/ 0, "\r\n", /*bAddFunctionScopeBracket=*/true)
2537 Возвращает builder
```

<a id="sym-17356"></a>

## AppendInterfaceCallFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2540 · method

```
AppendInterfaceCallFunction(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 2540–2621

```
2542 Вызывает builder.Append("static FName NAME_").Append(function.Outer?.SourceName).Append('_').Append(function.SourceName).Append(" = FName(TEXT(\"").Append(function.EngineName).Append("\"));\r\n")
2543 Объявляет — string extraParameter = function.FunctionFlags.HasAnyFlags(EFunctionFlags.Const) ? "const UObject* O" : "UObject* O";
2544 Вызывает AppendNativeFunctionHeader(builder, function, UhtPropertyTextType.InterfaceFunctionArgOrRetVal, false, null, extraParameter, UhtFunctionExportFlags.None, 0, "\r\n")
2545 Вызывает builder.Append("{\r\n")
2546 Вызывает builder.Append("\tcheck(O != NULL);\r\n")
2547 Вызывает builder.Append("\tcheck(O->GetClass()->ImplementsInterface(").Append(classObj.SourceName).Append("::StaticClass()));\r\n")
2548 Если function.Children.Count > 0
2550   Вызывает builder.Append('\t').Append(GetEventStructParametersName(classObj, function.StrippedFunctionName)).Append(" Parms;\r\n")
2552 Вызывает builder.Append("\tUFunction* const Func = O->FindFunction(NAME_").Append(function.Outer?.SourceName).Append('_').Append(function.SourceName).Append(");\r\n")
2553 Вызывает builder.Append("\tif (Func)\r\n")
2554 Вызывает builder.Append("\t{\r\n")
2555 Перебор — foreach (UhtType parameter in function.ParameterProperties.Span)
2557   Если parameter is UhtProperty property
2559     Вызывает builder.Append("\t\tParms.").Append(property.SourceName).Append("=std::move(").Append(property.SourceName).Append(");\r\n")
2562 Вызывает builder .Append("\t\t") .Append(function.FunctionFlags.HasAnyFlags(EFunctionFlags.Const) ? "const_cast<UObject*>(O)" : "O") .Append("->ProcessEvent(Func, ") .Append(function.Children.Count > 0 ? "&Parms" : "NULL") .Append(");\r\n")
2568 Перебор — foreach (UhtType parameter in function.ParameterProperties.Span)
2570   Если parameter is UhtProperty property
2572     Если property.PropertyFlags.HasExactFlags(EPropertyFlags.OutParm | EPropertyFlags.ConstParm, EPropertyFlags.OutParm)
2574       Вызывает builder.Append("\t\t").Append(property.SourceName).Append("=std::move(Parms.").Append(property.SourceName).Append(");\r\n")
2578 Вызывает builder.Append("\t}\r\n")
2581 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Native)
2583   Вызывает builder .Append("\telse if (auto I = (") .Append(function.FunctionFlags.HasAnyFlags(EFunctionFlags.Const) ? "const I" : "I") .Append(classObj.SourceName[1..]) .Append("*)(O->GetNativeInterfaceAddress(") .Append(classObj.SourceName) .Append("::StaticClass())))\r\n")
2590   Вызывает builder.Append("\t{\r\n")
2591   Вызывает builder.Append("\t\t")
2592   Если function.HasReturnProperty
2594     Вызывает builder.Append("Parms.ReturnValue = ")
2596   Вызывает builder.Append("I->").Append(function.SourceName).Append("_Implementation(")
2598   Объявляет — bool first = true;
2599   Перебор — foreach (UhtType parameter in function.ParameterProperties.Span)
2601     Если parameter is UhtProperty property
2603       Если !first
2605         Вызывает builder.Append(',')
2607       Записывает в first значение false
2608       Вызывает builder.Append(property.SourceName)
2611   Вызывает builder.Append(");\r\n")
2612   Вызывает builder.Append("\t}\r\n")
2615 Если function.HasReturnProperty
2617   Вызывает builder.Append("\treturn Parms.ReturnValue;\r\n")
2619 Вызывает builder.Append("}\r\n")
2620 Возвращает builder
```

<a id="sym-17357"></a>

## AppendClass

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2623 · method

```
AppendClass(StringBuilder builder, UhtClass classObj, UhtUsedDefineScopes<UhtFunction> functions)
```

AST · строки 2623–2672

```
2626 Вызывает AppendAutoGettersSetters(builder, classObj)
2629 Вызывает AppendPropertyAccessors(builder, classObj)
2632 Вызывает AppendSparseAccessors(builder, classObj)
2634 Вызывает AppendNativeGeneratedInitCode(builder, classObj, functions)
2636 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasConstructor)
2638   Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.UsesGeneratedBodyLegacy)
2640     Выбор ветви — switch (GetConstructorType(classObj))
2641       Операция — { case ConstructorType.ObjectInitializer: builder.Append(classObj.Namespace.FullSourceName).Append(classObj.SourceName).Append("::").Append(classObj.SourceName).Append("(const FObjectInitializer& ObjectInitializer) : Super(ObjectInitializer) {}\r\n"); break; case ConstructorType.Default: builder.Append(classObj.Namespace.FullSourceName).Append(classObj.SourceName).Append("::").Append(classObj.SourceName).Append("() {}\r\n"); break; }
2653 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasCustomVTableHelperConstructor)
2655   Вызывает builder.Append($"DEFINE_VTABLE_PTR_HELPER_CTOR_NS({classObj.Namespace.FullSourceName}, {classObj.SourceName});\r\n")
2658 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasDestructor) && !classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
2660   Вызывает builder.Append($"{classObj.Namespace.FullSourceName}{classObj.SourceName}::~{classObj.SourceName}() {{}}\r\n")
2663 Вызывает AppendFieldNotify(builder, classObj)
2666 Если classObj.SerializerArchiveType != UhtSerializerArchiveType.None && classObj.SerializerArchiveType != UhtSerializerArchiveType.All
2668   Вызывает AppendSerializer(builder, classObj, UhtSerializerArchiveType.Archive, "IMPLEMENT_FARCHIVE_SERIALIZER")
2669   Вызывает AppendSerializer(builder, classObj, UhtSerializerArchiveType.StructuredArchiveRecord, "IMPLEMENT_FSTRUCTUREDARCHIVE_SERIALIZER")
2671 Возвращает builder
```

<a id="sym-17358"></a>

## AppendFieldNotify

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2674 · method

```
AppendFieldNotify(StringBuilder builder, UhtClass classObj)
```

AST · строки 2674–2700

```
2676 Если !NeedFieldNotifyCodeGen(classObj)
2678   Возвращает builder
2681 Объявляет — UhtUsedDefineScopes<UhtType> notifyTypes = GetFieldNotifyTypes(classObj);
2684 Вызывает builder.AppendInstances(notifyTypes, (builder, notifyType) => { builder.Append($"\tUE_FIELD_NOTIFICATION_IMPLEMENT_FIELD({classObj.SourceName}, {GetNotifyTypeName(notifyType)})\r\n"); })
2691 Вызывает builder.AppendInstances(notifyTypes, builder => builder.Append($"\tUE_FIELD_NOTIFICATION_IMPLEMENTATION_BEGIN({classObj.SourceName})\r\n"), (builder, notifyType) => { builder.Append($"\tUE_FIELD_NOTIFICATION_IMPLEMENT_ENUM_FIELD({classObj.SourceName}, {GetNotifyTypeName(notifyType)})\r\n"); }, builder => builder.Append($"\tUE_FIELD_NOTIFICATION_IMPLEMENTATION_END({classObj.SourceName});\r\n"))
2699 Возвращает builder
```

<a id="sym-17359"></a>

## AppendAutoGettersSetters

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2702 · method

```
AppendAutoGettersSetters(StringBuilder builder, UhtClass classObj)
```

AST · строки 2702–2730

```
2704 Объявляет — UhtUsedDefineScopes<UhtProperty> autoGetterSetterProperties = GetAutoGetterSetterProperties(classObj);
2705 Если autoGetterSetterProperties.IsEmpty
2707   Возвращает builder
2710 Возвращает builder.AppendInstances(autoGetterSetterProperties, (builder, property) => { if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterSpecifiedAuto)) { string getterCallText = property.Getter ?? "Get" + property.SourceName; builder.AppendPropertyText(property, UhtPropertyTextType.GetterRetVal).Append(classObj.Namespace.FullSourceName).Append(classObj.SourceName).Append("::").Append(getterCallText).Append("() const\r\n"); builder.Append("{\r\n"); builder.Append("\treturn ").Append(property.SourceName).Append(";\r\n"); builder.Append("}\r\n"); } if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.SetterSpecifiedAuto)) { string setterCallText = property.Setter ?? "Set" + property.SourceName; builder.Append("void ").Append(classObj.Namespace.FullSourceName).Append(classObj.SourceName).Append("::").Append(setterCallText).Append('(').AppendPropertyText(property, UhtPropertyTextType.SetterParameterArgType).Append("InValue").Append(")\r\n"); builder.Append("{\r\n"); // @todo: setter defn builder.Append("}\r\n"); } })
```

<a id="sym-17360"></a>

## AppendPropertyAccessors

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2732 · method

```
AppendPropertyAccessors(StringBuilder builder, UhtClass classObj)
```

AST · строки 2732–2849

```
2734 Перебор — foreach (UhtType type in classObj.Children)
2736   Если type is UhtProperty property
2738     Если property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterFound)
2740       Вызывает builder.Append("void ").Append(classObj.Namespace.FullSourceName).Append(classObj.SourceName).Append("::").AppendPropertyGetterWrapperName(property).Append("(const void* Object, void* OutValue)\r\n")
2741       Вызывает builder.Append("{\r\n")
2742       Область использования — using (UhtMacroBlockEmitter blockEmitter = new(builder, property.DefineScope))
2744         Вызывает builder.Append("\tconst ").Append(classObj.SourceName).Append("* Obj = (const ").Append(classObj.SourceName).Append("*)Object;\r\n")
2745         Если property.IsStaticArray
2747           Вызывает builder .Append('\t') .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("* Source = (") .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("*)Obj->") .Append(property.Getter!) .Append("();\r\n")
2755           Вызывает builder .Append('\t') .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("* Result = (") .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("*)OutValue;\r\n")
2761           Вызывает builder .Append("\tCopyAssignItems(Result, Source, ") .Append(property.ArrayDimensions) .Append(");\r\n")
2766         Иначе
2766           Если property is UhtByteProperty byteProperty && byteProperty.Enum != null
2771             Вызывает builder .Append('\t') .Append("uint8") .Append("& Result = *(") .Append("uint8") .Append("*)OutValue;\r\n")
2777             Вызывает builder .Append("\tResult = (") .Append("uint8") .Append(")Obj->") .Append(property.Getter!) .Append("();\r\n")
2785           Иначе
2786             Вызывает builder .Append('\t') .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("& Result = *(") .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("*)OutValue;\r\n")
2792             Вызывает builder .Append("\tResult = (") .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append(")Obj->") .Append(property.Getter!) .Append("();\r\n")
2800       Вызывает builder.Append("}\r\n")
2802     Если property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.SetterFound)
2804       Вызывает builder.Append("void ").Append(classObj.Namespace.FullSourceName).Append(classObj.SourceName).Append("::").AppendPropertySetterWrapperName(property).Append("(void* Object, const void* InValue)\r\n")
2805       Вызывает builder.Append("{\r\n")
2806       Область использования — using (UhtMacroBlockEmitter blockEmitter = new(builder, property.DefineScope))
2808         Вызывает builder.Append('\t').Append(classObj.SourceName).Append("* Obj = (").Append(classObj.SourceName).Append("*)Object;\r\n")
2809         Если property.IsStaticArray
2811           Вызывает builder .Append('\t') .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("* Value = (") .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("*)InValue;\r\n")
2818         Иначе
2818           Если property is UhtByteProperty byteProperty && byteProperty.Enum != null
2823             Вызывает builder .Append('\t') .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append(" Value = (") .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append(")*(uint8*)InValue;\r\n")
2831           Иначе
2832             Вызывает builder .Append('\t') .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("& Value = *(") .AppendPropertyText(property, UhtPropertyTextType.GetterSetterArg) .Append("*)InValue;\r\n")
2839         Вызывает builder .Append("\tObj->") .Append(property.Setter!) .Append("(Value);\r\n")
2844       Вызывает builder.Append("}\r\n")
2848 Возвращает builder
```

<a id="sym-17361"></a>

## AppendSparseAccessors

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2851 · method

```
AppendSparseAccessors(StringBuilder builder, UhtClass classObj)
```

AST · строки 2851–2878

```
2853 Перебор — foreach (UhtScriptStruct sparseScriptStruct in GetSparseDataStructsToExport(classObj))
2855   Объявляет — string sparseDataType = sparseScriptStruct.EngineName;
2857   Вызывает builder.Append('F').Append(sparseDataType).Append("* ").Append(classObj.SourceName).Append("::Get").Append(sparseDataType).Append("() const \r\n")
2858   Вызывает builder.Append("{\r\n")
2859   Вызывает builder.Append("\treturn static_cast<F").Append(sparseDataType).Append("*>(GetClass()->GetOrCreateSparseClassData());\r\n")
2860   Вызывает builder.Append("}\r\n")
2862   Вызывает builder.Append('F').Append(sparseDataType).Append("* ").Append(classObj.SourceName).Append("::GetMutable").Append(sparseDataType).Append("() const \r\n")
2863   Вызывает builder.Append("{\r\n")
2864   Вызывает builder.Append("\treturn static_cast<F").Append(sparseDataType).Append("*>(GetClass()->GetOrCreateSparseClassData());\r\n")
2865   Вызывает builder.Append("}\r\n")
2867   Вызывает builder.Append("const F").Append(sparseDataType).Append("* ").Append(classObj.SourceName).Append("::Get").Append(sparseDataType).Append("(EGetSparseClassDataMethod GetMethod) const\r\n")
2868   Вызывает builder.Append("{\r\n")
2869   Вызывает builder.Append("\treturn static_cast<const F").Append(sparseDataType).Append("*>(GetClass()->GetSparseClassData(GetMethod));\r\n")
2870   Вызывает builder.Append("}\r\n")
2872   Вызывает builder.Append("UScriptStruct* ").Append(classObj.SourceName).Append("::StaticGet").Append(sparseDataType).Append("ScriptStruct()\r\n")
2873   Вызывает builder.Append("{\r\n")
2874   Вызывает builder.Append("\treturn F").Append(sparseDataType).Append("::StaticStruct();\r\n")
2875   Вызывает builder.Append("}\r\n")
2877 Возвращает builder
```

<a id="sym-17362"></a>

## AppendSerializer

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2880 · method

```
AppendSerializer(StringBuilder builder, UhtClass classObj, UhtSerializerArchiveType serializerType, string macroText)
```

AST · строки 2880–2888

```
2882 Если !classObj.SerializerArchiveType.HasAnyFlags(serializerType)
2884   Вызывает builder.AppendScoped(classObj.SerializerDefineScope, builder => builder.Append(macroText).Append('(').Append(classObj.Namespace.FullSourceName).Append(classObj.SourceName).Append(")\r\n"))
2887 Возвращает builder
```

<a id="sym-17363"></a>

## AppendNativeGeneratedInitCode

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 2892 · method

```
AppendNativeGeneratedInitCode(StringBuilder builder, UhtClass classObj, UhtUsedDefineScopes<UhtFunction> functions)
```

AST · строки 2892–3447

```
2894 Объявляет — string singletonName = GetSingletonName(classObj, UhtSingletonType.Registered);
2895 Объявляет — string constinitName = GetSingletonName(classObj, UhtSingletonType.ConstInit);
2896 Объявляет — string registrationName = $"Z_Registration_Info_UClass_{classObj.SourceName}";
2897 Объявляет — string[]? sparseDataTypes = classObj.MetaData.GetStringArray(UhtNames.SparseClassDataTypes);
2899 Объявляет — using UhtStaticsEmitter statics = new(builder, this, classObj);
2901 Объявляет — UhtPropertyMemberContextImpl context = new(this, classObj);
2903 Объявляет — bool hasInterfaces = classObj.Bases.Any(x => x is UhtClass baseClass && baseClass.ClassFlags.HasAnyFlags(EClassFlags.Interface)) || classObj.FlattenedVerseInterfaces.Count > 0;
2907 Объявляет — int hashCodeBlockStart = builder.Length;
2910 Объявляет — UhtUsedDefineScopes<UhtProperty> properties = new(classObj.Properties);
2911 Объявляет — UhtUsedDefineScopes<UhtFunction> nativeFunctions = new();
2912 Объявляет — bool hasNativeFunctions = false;
2913 Объявляет — bool hasVerseCallableFunctions = false;
2917 Вызывает builder.Append("struct UHT_STATICS\r\n")
2918 Вызывает builder.Append("{\r\n")
2920 Вызывает builder.AppendConditionalMetaData(classObj, UhtNames.TypeId, context, properties, 1)
2922 Вызывает AppendPropertiesDecl(builder, context, properties, 1)
2924 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.NoExport)
2927   Вызывает nativeFunctions.AddRange(functions.Instances.Where(x => x.FunctionFlags.HasExactFlags(EFunctionFlags.Native | EFunctionFlags.NetRequest, EFunctionFlags.Native)))
2928   Записывает в hasNativeFunctions значение !nativeFunctions.IsEmpty
2929   Записывает в hasVerseCallableFunctions значение nativeFunctions.Instances.Any(x => x.IsVerseField && x.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseCallable))
2930   Если hasNativeFunctions
2932     Объявляет — using UhtMacroBlockEmitter blockEmitter = new(builder, nativeFunctions.SoleScope);
2933     Вызывает builder.Append("\tstatic constexpr UE::CodeGen::FClassNativeFunction Funcs[] = {\r\n")
2935     Перебор — foreach (UhtFunction function in nativeFunctions.Instances)
2937       Вызывает blockEmitter.Set(function.DefineScope)
2938       Вызывает builder .Append("\t\t{ .NameUTF8 = UTF8TEXT(") .AppendUTF8LiteralString(function.EngineName) .Append("), .Pointer = &") .AppendClassSourceNameOrInterfaceName(classObj) .Append($"::exec{function.EngineName} }},\r\n")
2946     Если hasVerseCallableFunctions
2948       Вызывает builder.Append("#if WITH_VERSE_BPVM\r\n")
2949       Перебор — foreach (UhtFunction function in nativeFunctions.Instances)
2951         Если function.IsVerseField && function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseCallable)
2953           Вызывает blockEmitter.Set(function.DefineScope)
2954           Вызывает builder .Append("\t\t{ UTF8TEXT(") .AppendUTF8LiteralString(function.GetEncodedVerseScopeAndName(UhtVerseNameMode.Default)) .Append("), &") .AppendClassSourceNameOrInterfaceName(classObj) .Append($"::_exec_{function.SourceName}___ }},\r\n")
2962       Вызывает builder.Append("#endif\r\n")
2966     Вызывает blockEmitter.Set(nativeFunctions.SoleScope)
2968     Вызывает builder.Append("\t};\r\n")
2971   Если hasVerseCallableFunctions
2973     Вызывает builder.Append("#if WITH_VERSE_VM\r\n")
2974     Объявляет — using UhtMacroBlockEmitter blockEmitter = new(builder, nativeFunctions.SoleScope);
2975     Вызывает builder.Append("\tstatic constexpr FVerseCallableThunk VerseFuncs[] = {\r\n")
2977     Перебор — foreach (UhtFunction function in nativeFunctions.Instances)
2979       Если function.IsVerseField && function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseCallable)
2981         Вызывает blockEmitter.Set(function.DefineScope)
2982         Вызывает builder .Append("\t\t{ ") .AppendUTF8LiteralString(function.GetVerseScopeAndName(UhtVerseNameMode.Default)) .Append(", &") .AppendClassSourceNameOrInterfaceName(classObj) .Append($"::_exec_{function.SourceName}___ }},\r\n")
2992     Вызывает blockEmitter.Set(nativeFunctions.SoleScope)
2994     Вызывает builder.Append("\t};\r\n")
2995     Вызывает builder.Append("#endif\r\n")
2999 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
3001   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3002   Вызывает builder.Append("\tstatic FTypeConstructFunc* DependentSingletons[];\r\n")
3006 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
3008   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3009   Вызывает builder.Append("\tstatic consteval UFunction* GetFirstFunction()\r\n")
3010   Вызывает builder.Append("\t{\r\n")
3011   Вызывает builder.AppendScopeLink(classObj.FirstFunction, context, 2, "return ", ";\r\n")
3012   Вызывает builder.Append("\t}\r\n")
3014 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
3016   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3017   Вызывает builder.AppendInstances(functions, builder => { builder.Append("\tstatic constexpr FClassFunctionLinkInfo ").Append("FuncInfo[] = {\r\n"); }, (builder, function) => { builder .Append("\t\t{ &") .Append(GetSingletonName(function, UhtSingletonType.Registered)) .Append(", ") .AppendUTF8LiteralString(function.EngineName) .Append(" },") .AppendObjectHash(classObj, context, function) .Append("\r\n"); }, builder => { builder.Append("\t};\r\n"); builder.Append("\tstatic_assert(UE_ARRAY_COUNT(").Append("FuncInfo) < 2048);\r\n"); })
3040 Если hasInterfaces
3042   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
3044     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3045     Вызывает builder.Append("\tstatic UE::CodeGen::ConstInit::FClassImplementedInterface Interfaces[];\r\n")
3047   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
3049     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3050     Вызывает builder.Append("\tstatic const UECodeGen_Private::FImplementedInterfaceParams InterfaceParams[];\r\n")
3054 Вызывает builder.Append("\tstatic constexpr FCppClassTypeInfoStatic StaticCppClassTypeInfo = {\r\n")
3055 Вызывает builder.Append($"\t\tTCppClassTypeTraits<{classObj.Namespace.FullSourceName}{classObj.NativeFunctionCallName}>::IsAbstract,\r\n")
3056 Вызывает builder.Append("\t};\r\n")
3058 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
3060   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3061   Вызывает builder.Append("\tstatic UE_CONSTINIT_UOBJECT_DECL inline UE::CodeGen::ConstInit::TCompiledInObjectPtr<const FStructBaseChain> StructBases[] = {\r\n")
3062   Если classObj.SuperClass is not null
3064     Объявляет — List<UhtClass> supers = [];
3065     Цикл — for (UhtClass? super = classObj.SuperClass; super is not null; super = super.SuperClass)
3067       Вызывает supers.Add(super)
3069     Перебор — foreach (UhtClass super in supers.AsEnumerable().Reverse())
3071       Вызывает builder.AppendLine($"\t\tUHT_STRUCT_BASE({ConstInitSingletonRef(this, super)}), ")
3074   Вызывает builder.AppendLine($"\t\tUHT_STRUCT_BASE({ConstInitSingletonRef(this, classObj)}),")
3075   Вызывает builder.Append("\t};\r\n")
3078 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
3080   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3081   Вызывает builder.Append("\tstatic const UECodeGen_Private::").AppendClassParamsType(classObj).Append(" ClassParams;\r\n")
3084 Если classObj.IsVerseField
3086   Вызывает AppendVniTypeDesc(builder, classObj)
3089 Вызывает builder.Append($"}}; // struct UHT_STATICS\r\n")
3094 Вызывает AppendPropertiesDefs(builder, context, properties, 0)
3097 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
3099   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3100   Вызывает builder.Append("FTypeConstructFunc* UHT_STATICS::DependentSingletons[] = {\r\n")
3101   Если classObj.SuperClass != null && classObj.SuperClass != classObj
3103     Вызывает builder.Append("\t(FTypeConstructFunc*)").Append(GetSingletonName(classObj.SuperClass, UhtSingletonType.Registered)).Append(",\r\n")
3105   Вызывает builder.Append("\t(FTypeConstructFunc*)").Append(GetSingletonName(classObj.Package, UhtSingletonType.Registered)).Append(",\r\n")
3106   Вызывает builder.Append("};\r\n")
3107   Вызывает builder.Append("static_assert(UE_ARRAY_COUNT(UHT_STATICS::DependentSingletons) < 16);\r\n")
3111 Если hasInterfaces
3113   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
3115     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3116     Вызывает builder.Append("UE::CodeGen::ConstInit::FClassImplementedInterface UHT_STATICS::Interfaces[] = {\r\n")
3117     Вложенное определение — void AppendConstInitInterfaceParam(UhtClass interfaceObj)
3133     Перебор — foreach (UhtStruct structObj in classObj.Bases)
3135       Если structObj is UhtClass interfaceObj
3137         Вызывает AppendConstInitInterfaceParam(interfaceObj)
3140     Перебор — foreach (UhtClass interfaceObj in classObj.FlattenedVerseInterfaces)
3142       Вызывает AppendConstInitInterfaceParam(interfaceObj)
3144     Вызывает builder.Append("};\r\n")
3146   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
3148     Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3149     Вызывает builder.Append("const UECodeGen_Private::FImplementedInterfaceParams UHT_STATICS::InterfaceParams[] = {\r\n")
3150     Перебор — foreach (UhtStruct structObj in classObj.Bases)
3152       Если structObj is UhtClass interfaceObj
3154         Вызывает AppendImplementedInterfaceParam(builder, context, classObj, interfaceObj, UhtSingletonType.Unregistered)
3157     Перебор — foreach (UhtClass interfaceObj in classObj.FlattenedVerseInterfaces)
3159       Вызывает AppendImplementedInterfaceParam(builder, context, classObj, interfaceObj, UhtSingletonType.Unregistered)
3161     Вызывает builder.Append("};\r\n")
3165 Объявляет — EClassFlags classFlags = classObj.ClassFlags & EClassFlags.SaveInCompiledInClasses;
3167 Цикл — for (UhtClass? superClass = classObj.SuperClass; superClass is not null; superClass = superClass.SuperClass)
3169   Обновляет classFlags операцией |= с superClass.ClassFlags & EClassFlags.SaveInCompiledInClasses & EClassFlags.Inherit
3171 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
3174   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3175   Вызывает builder.Append($"UE_CONSTINIT_UOBJECT_DECL TNoDestroy<U{classObj.EngineClassName}> {constinitName}{{NoDestroyConstEval,\r\n") .AppendConstInitObjectParams(classObj, this, 1, "|RF_Standalone") .Append("\tUE::CodeGen::ConstInit::FUFieldParams{},\r\n") .Append("\tUE::CodeGen::ConstInit::FStructParams{\r\n") .AppendLine($"\t\t.Super = {ConstInitSingletonRef(this, classObj.Super)}, ") .Append("\t\t.FirstChild = UHT_STATICS::GetFirstFunction(),\r\n") .Append("\t\t.BaseChain = MakeArrayView(UHT_STATICS::StructBases),\r\n") .Append("\t\t.ChildProperties = UHT_STATICS::GetFirstProperty(),\r\n") .Append($"\t\t.PropertiesSize = DataSizeOf<{classObj.Namespace.FullSourceName}{classObj.SourceName}>(),\r\n") .Append($"\t\t.MinAlignment = alignof({classObj.Namespace.FullSourceName}{classObj.SourceName}),\r\n") .Append("\t\tIF_WITH_METADATA(.MetaData = ").AppendMetaDataArrayView(classObj.MetaData, UhtNames.StaticsTypeId, 0, ",)\r\n") .Append("\t},\r\n") .Append("\tUE::CodeGen::ConstInit::FClassParams{\r\n") .Append($"\t\t.ConfigName = {classObj.Namespace.FullSourceName}{classObj.SourceName}::StaticConfigName(),\r\n") .Append($"\t\t.ClassConstructor = InternalConstructor<{classObj.Namespace.FullSourceName}{classObj.SourceName}>,\r\n") .Append($"\t\t.ClassVTableHelperCtorCaller = InternalVTableHelperCtorCaller<{classObj.Namespace.FullSourceName}{classObj.SourceName}>,\r\n") .Append($"\t\t.CppClassStaticFunctions = FUObjectCppClassStaticFunctions::ForClass<{classObj.Namespace.FullSourceName}{classObj.SourceName}>(),\r\n") .Append($"\t\t.ClassFlags = (EClassFlags)0x{(uint)classFlags:X8}u,\r\n") .Append($"\t\t.ClassCastFlags = {classObj.Namespace.FullSourceName}{classObj.SourceName}::StaticAllClassCastFlags(),\r\n") // Propagate cast flags at compile time .Append("\t\t.CppClassTypeInfo = &UHT_STATICS::StaticCppClassTypeInfo,\r\n")
3195   Если hasNativeFunctions
3197     Вызывает builder.Append("\t\t.NativeFunctions = ").AppendArrayView(nativeFunctions, UhtNames.StaticsFuncsId, 0, ",\r\n")
3199   Если classObj.ClassWithin is not null && classObj != Session.UObject
3201     Вызывает builder.AppendLine($"\t\t.ClassWithin = {ConstInitSingletonRef(this, classObj.ClassWithin)}, ")
3203   Если hasInterfaces
3205     Вызывает builder.Append("\t\t.Interfaces = MakeArrayView(UHT_STATICS::Interfaces),\r\n")
3207   Если classObj.SparseClassDataStruct is not null
3209     Вызывает builder.Append($"\t\t.SparseClassDataStruct = {ConstInitSingletonRef(this, classObj.SparseClassDataStruct)}\r\n")
3211   Вызывает builder.Append("\t},\r\n")
3212   Если classObj.IsVerseField
3214     Объявляет — EVerseClassFlags verseClassFlags = classObj.ClassType == UhtClassType.VModule ? EVerseClassFlags.Module : EVerseClassFlags.None;
3215     Вызывает builder.Append("\tUE::CodeGen::ConstInit::FVerseClassParams{\r\n") .Append("\t\t.PackageRelativeVersePath = UTF8TEXT(\"").AppendVerseScopeAndName(classObj, UhtVerseNameMode.PackageRelative).Append("\"),\r\n") .Append("\t\t.MangledPackageVersePath = UTF8TEXT(\"").Append(VerseNameMangling.MangleCasedName(classObj.Module.Module.VersePath).Result).Append("\"),\r\n") .Append("\t\t.NativeTypeDesc = &UHT_STATICS::NativeTypeDesc,\r\n")
3219     Если hasVerseCallableFunctions
3221       Вызывает builder.Append("\t\tIF_WITH_VERSE_VM((.VerseCallableThunks = ").AppendArrayView(UhtNames.StaticsVerseFuncsId, 0, ",)").Append(",)\r\n")
3223     Вызывает builder .Append($"\t\t.VerseClassFlags = 0x{(uint)verseClassFlags:X8}u,\r\n") .Append("\t},\r\n")
3227   Вызывает builder.Append("};\r\n")
3230 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
3233   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3234   Вызывает builder.Append("const UECodeGen_Private::").AppendClassParamsType(classObj).Append($" UHT_STATICS::ClassParams = {{\r\n")
3235   Если classObj.IsVerseField
3237     Вызывает builder.Append("\t{\r\n")
3239   Вызывает builder.Append("\t&").Append(GetSingletonName(classObj, UhtSingletonType.Registered)).Append(",\r\n")
3240   Если classObj.Config.Length > 0
3242     Вызывает builder.Append('\t').AppendUTF8LiteralString(classObj.Config).Append(",\r\n")
3245   Иначе
3246     Вызывает builder.Append("\tnullptr,\r\n")
3248   Вызывает builder.Append("\t&StaticCppClassTypeInfo,\r\n")
3249   Вызывает builder.Append("\tDependentSingletons,\r\n")
3250   Вызывает builder.AppendArrayPtrLine(functions, UhtNames.FuncInfoId, 1, ",\r\n")
3251   Вызывает builder.AppendArrayPtrLine(properties, UhtNames.StaticsPropPointersId, 1, ",\r\n")
3252   Вызывает builder.Append('\t').Append(hasInterfaces ? "InterfaceParams" : "nullptr").Append(",\r\n")
3253   Вызывает builder.Append("\tUE_ARRAY_COUNT(DependentSingletons),\r\n")
3254   Вызывает builder.AppendArrayCountLine(functions, UhtNames.FuncInfoId, 1, ",\r\n")
3255   Вызывает builder.AppendArrayCountLine(properties, UhtNames.StaticsPropPointersId, 1, ",\r\n")
3256   Вызывает builder.Append('\t').Append(hasInterfaces ? "UE_ARRAY_COUNT(InterfaceParams)" : "0").Append(",\r\n")
3257   Вызывает builder.Append($"\t0x{(uint)classFlags:X8}u,\r\n")
3258   Вызывает builder.Append('\t').AppendMetaDataParams(classObj, UhtNames.StaticsTypeId).Append("\r\n")
3259   Если classObj.IsVerseField
3261     Объявляет — EVerseClassFlags verseClassFlags = classObj.ClassType == UhtClassType.VModule ? EVerseClassFlags.Module : EVerseClassFlags.None;
3262     Вызывает builder.Append("\t},\r\n")
3263     Если classObj.ClassType == UhtClassType.Class || classObj.ClassType == UhtClassType.VModule || classObj.ClassType == UhtClassType.Interface
3265       Вызывает builder.Append("\t\"").AppendVerseScopeAndName(classObj, UhtVerseNameMode.PackageRelative).Append("\",\r\n")
3268     Иначе
3269       Вызывает builder.Append("\t\"\",\r\n")
3271     Вызывает builder.Append("\t\"").Append(VerseNameMangling.MangleCasedName(classObj.Module.Module.VersePath).Result).Append("\",\r\n")
3272     Вызывает builder.Append("\t&UHT_STATICS::NativeTypeDesc,\r\n")
3273     Вызывает builder.Append($"\t0x{(uint)verseClassFlags:X8}u,\r\n")
3275   Вызывает builder.Append("};\r\n")
3279 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
3281   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3283   Объявляет — string registerNativesFuncName = "nullptr";
3284   Если hasNativeFunctions
3286     Записывает в registerNativesFuncName значение $"{classObj.SourceName}_StaticRegisterNatives{classObj.SourceName}"
3287     Вызывает builder.Append($"static void {registerNativesFuncName}()\r\n")
3288     Вызывает builder.Append("{\r\n")
3289     Вызывает builder.Append($"\tUClass* Class = {classObj.Namespace.FullSourceName}{classObj.SourceName}::StaticClass();\r\n")
3290     Вызывает builder.Append($"\tFNativeFunctionRegistrar::RegisterFunctions(Class, ").AppendArrayView(nativeFunctions, UhtNames.StaticsFuncsId, 2, ");\r\n")
3291     Если hasVerseCallableFunctions
3293       Вызывает builder.Append("#if WITH_VERSE_VM\r\n")
3294       Вызывает builder.Append("\tVerse::CodeGen::Private::RegisterVerseCallableThunks(Class, UHT_STATICS::VerseFuncs, UE_ARRAY_COUNT(UHT_STATICS::VerseFuncs));\r\n")
3295       Вызывает builder.Append("#endif\r\n")
3297     Вызывает builder.Append("}\r\n")
3301   Вызывает builder.Append("FClassRegistrationInfo ").Append(registrationName).Append(";\r\n")
3302   Вызывает builder.Append("UClass* ").Append(singletonName).Append("(ETypeConstructPhase Phase)\r\n")
3303   Вызывает builder.Append("{\r\n")
3304   Вызывает builder.Append("\tif (Phase == ETypeConstructPhase::Inner)\r\n")
3305   Вызывает builder.Append("\t{\r\n")
3306   Вызывает builder.Append("\t\tusing TClass = ").Append(classObj.Namespace.FullSourceName).Append(classObj.SourceName).Append(";\r\n")
3307   Вызывает builder.Append("\t\tif (!").Append(registrationName).Append(".InnerSingleton)\r\n")
3308   Вызывает builder.Append("\t\t{\r\n")
3309   Вызывает builder.Append("\t\t\t").Append(classObj.IsVerseField ? "Verse::CodeGen::Private::ConstructUVerseClassNoInit" : "GetPrivateStaticClassBody").Append("(\r\n")
3310   Вызывает builder.Append("\t\t\t\tTClass::StaticPackage(),\r\n")
3311   Вызывает builder.Append("\t\t\t\tTEXT(\"").Append(classObj.EngineName).Append("\"),\r\n")
3312   Вызывает builder.Append("\t\t\t\t").Append(registrationName).Append(".InnerSingleton,\r\n")
3313   Вызывает builder.Append("\t\t\t\t").Append(registerNativesFuncName).Append(",\r\n")
3314   Вызывает builder.Append("\t\t\t\tDataSizeOf<TClass>(),\r\n")
3315   Вызывает builder.Append("\t\t\t\talignof(TClass),\r\n")
3316   Вызывает builder.Append("\t\t\t\tTClass::StaticClassFlags,\r\n")
3317   Вызывает builder.Append("\t\t\t\tTClass::StaticClassCastFlags(),\r\n")
3318   Вызывает builder.Append("\t\t\t\tTClass::StaticConfigName(),\r\n")
3319   Вызывает builder.Append("\t\t\t\t(UClass::ClassConstructorType)InternalConstructor<TClass>,\r\n")
3320   Вызывает builder.Append("\t\t\t\t(UClass::ClassVTableHelperCtorCallerType)InternalVTableHelperCtorCaller<TClass>,\r\n")
3321   Вызывает builder.Append("\t\t\t\tUOBJECT_CPPCLASS_STATICFUNCTIONS_FORCLASS(TClass),\r\n")
3322   Вызывает builder.Append("\t\t\t\t&TClass::Super::StaticClass,\r\n")
3323   Вызывает builder.Append("\t\t\t\t&TClass::WithinClass::StaticClass\r\n")
3324   Вызывает builder.Append("\t\t\t);\r\n")
3325   Вызывает builder.Append("\t\t}\r\n")
3326   Вызывает builder.Append("\t\treturn ").Append(registrationName).Append(".InnerSingleton;\r\n")
3327   Вызывает builder.Append("\t}\r\n")
3328   Вызывает builder.Append("\tif (!").Append(registrationName).Append(".OuterSingleton)\r\n")
3329   Вызывает builder.Append("\t{\r\n")
3330   Вызывает builder.Append("\t\t") .Append(classObj.IsVerseField ? "Verse::CodeGen::Private::ConstructUVerseClass(" : "UECodeGen_Private::ConstructUClass(") .Append(registrationName).Append(".OuterSingleton, UHT_STATICS::ClassParams);\r\n")
3333   Если sparseDataTypes != null
3335     Перебор — foreach (string sparseClass in sparseDataTypes)
3337       Вызывает builder.Append("\t\t").Append(registrationName).Append(".OuterSingleton->SetSparseClassDataStruct(").Append(classObj.SourceName).Append("::StaticGet").Append(sparseClass).Append("ScriptStruct());\r\n")
3340   Вызывает builder.Append("\t}\r\n")
3341   Вызывает builder.Append("\treturn ").Append(registrationName).Append(".OuterSingleton;\r\n")
3342   Вызывает builder.Append("}\r\n")
3344 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
3346   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
3347   Вызывает builder.Append("UClass* ").Append(singletonName).Append("(ETypeConstructPhase Phase)\r\n")
3348   Вызывает builder.Append("{\r\n")
3349   Вызывает builder.Append("\treturn &").Append(GetSingletonName(classObj, UhtSingletonType.ConstInit)).Append(";\r\n")
3350   Вызывает builder.Append("}\r\n")
3354 Область использования — using (BorrowStringBuilder hashBorrower = new(StringBuilderCache.Small))
3356   Объявляет — StringBuilder hashBuilder = hashBorrower.StringBuilder;
3357   Вызывает hashBuilder.Append(builder, hashCodeBlockStart, builder.Length - hashCodeBlockStart)
3359   Объявляет — int saveLength = hashBuilder.Length;
3363   Объявляет — IoHash baseClassHash = IoHash.Zero;
3364   Если classObj.SuperClass != null && !classObj.SuperClass.ClassFlags.HasAnyFlags(EClassFlags.Intrinsic)
3366     Записывает в baseClassHash значение ObjectInfos[classObj.SuperClass.ObjectTypeIndex].Hash
3368   Вызывает hashBuilder.Append($"\r\n// {baseClassHash}\r\n")
3371   Если sparseDataTypes != null
3373     Перебор — foreach (string sparseDataType in sparseDataTypes)
3375       Объявляет — UhtType? type = Session.FindType(classObj, UhtFindOptions.ScriptStruct | UhtFindOptions.EngineName, sparseDataType);
3376       Если type != null
3378         Вызывает hashBuilder.Append(type.EngineName).Append("\r\n")
3379         Цикл — for (UhtScriptStruct? sparseStruct = type as UhtScriptStruct; sparseStruct != null; sparseStruct = sparseStruct.SuperScriptStruct)
3381           Перебор — foreach (UhtProperty property in sparseStruct.Properties)
3383             Вызывает hashBuilder.AppendPropertyText(property, UhtPropertyTextType.SparseShort).Append(' ').Append(property.SourceName).Append("\r\n")
3390   Если classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.NoExport)
3392     Вызывает builder.Append("/* friend declarations for pasting into noexport class ").Append(classObj.SourceName).Append("\r\n")
3393     Вызывает builder.Append("friend struct UHT_STATICS;\r\n")
3394     Вызывает builder.Append("*/\r\n")
3397   Если Session.IncludeDebugOutput
3399     Объявляет — using UhtRentedPoolBuffer<char> borrowBuffer = hashBuilder.RentPoolBuffer(saveLength, hashBuilder.Length - saveLength);
3400     Вызывает builder.Append("#if 0\r\n")
3401     Вызывает builder.Append(borrowBuffer.Buffer.Memory)
3402     Вызывает builder.Append("#endif\r\n")
3407   Объявляет — using UhtRentedPoolBuffer<char> borrowBuffer = hashBuilder.RentPoolBuffer();
3408   Записывает в ObjectInfos[classObj.ObjectTypeIndex].Hash значение IoHash.Compute<char>(borrowBuffer.Buffer.Memory.Span)
3412 Если classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.SelfHasReplicatedProperties)
3414   Вызывает builder.Append("#if VALIDATE_CLASS_REPS\r\n")
3415   Вызывает builder.Append("void ").Append(classObj.SourceName).Append("::ValidateGeneratedRepEnums(const TArray<struct FRepRecord>& ClassReps) const\r\n")
3416   Вызывает builder.Append("{\r\n")
3418   Перебор — foreach (UhtProperty property in classObj.Properties)
3420     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.Net)
3423       Вызывает builder.Append("\tstatic FName Name_").Append(property.SourceName).Append("(TEXT(\"").Append(property.SourceName).Append("\"));\r\n")
3426   Вызывает builder.Append("\tconst bool bIsValid = true")
3427   Перебор — foreach (UhtProperty property in classObj.Properties)
3429     Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.Net)
3431       Если !property.IsStaticArray
3433         Вызывает builder.Append("\r\n\t\t&& Name_").Append(property.SourceName).Append(" == ClassReps[(int32)ENetFields_Private::").Append(property.SourceName).Append("].Property->GetFName()")
3436       Иначе
3437         Вызывает builder.Append("\r\n\t\t&& Name_").Append(property.SourceName).Append(" == ClassReps[(int32)ENetFields_Private::").Append(property.SourceName).Append("_STATIC_ARRAY].Property->GetFName()")
3441   Вызывает builder.Append(";\r\n")
3442   Вызывает builder.Append("\tcheckf(bIsValid, TEXT(\"UHT Generated Rep Indices do not match runtime populated Rep Indices for properties in ").Append(classObj.SourceName).Append("\"));\r\n")
3443   Вызывает builder.Append("}\r\n")
3444   Вызывает builder.Append("#endif\r\n")
3446 Возвращает builder
```

<a id="sym-17364"></a>

## AppendImplementedInterfaceParam

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3450 · method

```
AppendImplementedInterfaceParam(StringBuilder builder, UhtPropertyMemberContextImpl context, UhtClass classObj, UhtClass interfaceObj, UhtSingletonType singletonType)
```

AST · строки 3450–3481

```
3452 Если interfaceObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
3454   Вызывает builder .Append("\t{ ") .AppendSingletonRef(context, interfaceObj.AlternateObject, singletonType)
3457   Если interfaceObj.IsVerseField
3459     Вызывает builder .Append(", 0, true")
3461     Если classObj.VerseInterfaces.Contains(interfaceObj)
3463       Вызывает builder.Append(", true")
3467   Иначе
3468     Вызывает builder .Append(", (int32)VTABLE_OFFSET(") .Append(classObj.FullyQualifiedSourceName) .Append(", ") .Append(interfaceObj.FullyQualifiedSourceName) .Append("), false")
3475   Вызывает builder .Append(" }, ") .AppendObjectHash(classObj, context, interfaceObj.AlternateObject) .Append("\r\n")
3480 Возвращает builder
```

<a id="sym-17365"></a>

## AppendFunctionThunk

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3483 · method

```
AppendFunctionThunk(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 3483–3546

```
3487 Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends)
3489   Вызывает builder.Append("\tcheckf(false, TEXT(\"Verse coroutines can not be invoked from their UFunction\"));\r\n")
3490   Возвращает builder
3494 Перебор — foreach (UhtType parameter in function.ParameterProperties.Span)
3496   Если parameter is UhtProperty property
3498     Вызывает builder.Append('\t').AppendFunctionThunkParameterGet(property).Append(";\r\n")
3502 Вызывает builder.Append("\tP_FINISH;\r\n")
3503 Вызывает builder.Append("\tP_NATIVE_BEGIN;\r\n")
3506 Если !function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.CppStatic) && function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetValidate)
3508   Вызывает builder.Append("\tif (!P_THIS->").Append(function.CppValidationImplName).Append('(').AppendFunctionThunkParameterNames(function).Append("))\r\n")
3509   Вызывает builder.Append("\t{\r\n")
3510   Вызывает builder.Append("\t\tRPC_ValidateFailed(TEXT(\"").Append(function.CppValidationImplName).Append("\"));\r\n")
3511   Вызывает builder.Append("\t\treturn;\r\n")
3512   Вызывает builder.Append("\t}\r\n")
3516 Вызывает builder.Append('\t')
3517 Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
3518 Если returnProperty != null
3520   Вызывает builder.Append("*(").AppendFunctionThunkReturn(returnProperty).Append("*)Z_Param__Result=")
3524 Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.CppStatic)
3526   Если classObj.ClassType == UhtClassType.VModule
3528     Вызывает builder.Append($"{classObj.Namespace.FullSourceName}{function.CppImplName}(").AppendFunctionThunkParameterNames(function).Append(");\r\n")
3531   Иначе
3532     Вызывает builder.Append($"{classObj.SourceName}::{function.CppImplName}(").AppendFunctionThunkParameterNames(function).Append(");\r\n")
3535 Иначе
3535   Если function.Outer is UhtPartial partial
3538     Вызывает builder.Append("P_THIS->GetPartial<").Append(partial.SourceName).Append(">().").Append(function.CppImplName).Append('(').AppendFunctionThunkParameterNames(function).Append(");\r\n")
3541   Иначе
3542     Вызывает builder.Append("P_THIS->").Append(function.CppImplName).Append('(').AppendFunctionThunkParameterNames(function).Append(");\r\n")
3544 Вызывает builder.Append("\tP_NATIVE_END;\r\n")
3545 Возвращает builder
```

<a id="sym-17366"></a>

## AppendVniTypeDesc

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3548 · method

```
AppendVniTypeDesc(StringBuilder builder, UhtField fieldObj)
```

AST · строки 3548–3562

```
3550 Объявляет — UHTManifest.Module module = fieldObj.Package.Module.Module;
3551 Вызывает builder.AppendLine($$"""
					static constexpr FVniTypeDesc NativeTypeDesc
					{
						.UEPackageName = TEXT("{{fieldObj.Package.EngineName}}"),
						.UEName = TEXT("{{fieldObj.EngineName}}"),
						.VersePackageDesc = &{{VniModuleStatics(Module)}}::{{VniPackageDesc(Module)}},
						.VersePackageName = TEXT("{{module.VersePackageName}}"),
						.VerseModulePath = TEXT("{{module.VersePath}}"),
						.VerseScopeName = TEXT("{{fieldObj.VerseName}}"),
					};
				""")
```

<a id="sym-17367"></a>

## FindNoExportStructsRecursive

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3564 · method

```
FindNoExportStructsRecursive(List<UhtScriptStruct> outScriptStructs, UhtStruct structObj)
```

AST · строки 3564–3598

```
3566 Цикл — for (UhtStruct? current = structObj; current != null; current = current.SuperStruct)
3569   Если current is UhtScriptStruct scriptStruct
3571     Если scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native)
3573       Выходит из ближайшего цикла или switch — break;
3577     Если !scriptStruct.IsAlwaysAccessible
3579       Вызывает outScriptStructs.Remove(scriptStruct)
3580       Вызывает outScriptStructs.Add(scriptStruct)
3584   Перебор — foreach (UhtType type in current.Children)
3586     Если type is UhtProperty property
3588       Перебор — foreach (UhtType referenceType in property.EnumerateReferencedTypes())
3590         Если referenceType is UhtScriptStruct propertyScriptStruct
3592           Вызывает FindNoExportStructsRecursive(outScriptStructs, propertyScriptStruct)
```

<a id="sym-17368"></a>

## FindNoExportStructs

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3600 · method

```
FindNoExportStructs(UhtStruct structObj)
```

AST · строки 3600–3606

```
3602 Объявляет — List<UhtScriptStruct> outScriptStructs = [];
3603 Вызывает FindNoExportStructsRecursive(outScriptStructs, structObj)
3604 Вызывает outScriptStructs.Reverse()
3605 Возвращает outScriptStructs
```

<a id="sym-17369"></a>

## GetRegistrations

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3608 · method

```
GetRegistrations(Dictionary<UhtPackage, UhtRegistrations> packageRegistrations, UhtField fieldObj)
```

AST · строки 3608–3618

```
3610 Объявляет — UhtPackage package = fieldObj.Package;
3611 Если packageRegistrations.TryGetValue(package, out UhtRegistrations? registrations)
3613   Возвращает registrations
3615 Записывает в registrations значение new()
3616 Вызывает packageRegistrations.Add(package, registrations)
3617 Возвращает registrations
```

<a id="sym-17370"></a>

## UhtPropertyMemberContextImpl

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3626 · method

```
UhtPropertyMemberContextImpl(UhtHeaderCodeGenerator codeGenerator, UhtStruct outerStruct, string outerStructNamespaceName, string outerStructSourceName)
```

Границы Ctags · строки 3626–3631

```
3628 Записывает в _codeGenerator значение codeGenerator
3629 Записывает в _outerStruct значение outerStruct
3630 Записывает в _outerIdentifier значение new(outerStructNamespaceName, null, outerStructSourceName, null)
```

<a id="sym-17371"></a>

## UhtPropertyMemberContextImpl

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3633 · method

```
UhtPropertyMemberContextImpl(UhtHeaderCodeGenerator codeGenerator, UhtStruct outerStruct)
```

Границы Ctags · строки 3633–3640

```
3635 Записывает в _codeGenerator значение codeGenerator
3636 Записывает в _outerStruct значение outerStruct
3637 Объявляет — string outerStructNamespaceName = _outerStruct is UhtScriptStruct scriptStruct ? scriptStruct.NamespaceExportName : (_outerStruct is UhtPartial partial ? partial.NamespaceExportName : _outerStruct.Namespace.FullSourceName);
3638 Объявляет — string outerStructSourceName = _outerStruct.SourceName;
3639 Записывает в _outerIdentifier значение new(outerStructNamespaceName, null, outerStructSourceName, null)
```

<a id="sym-17372"></a>

## GetTypeHash

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3659 · method

```
GetTypeHash(UhtObject obj)
```

AST · строки 3659–3662

```
3661 Возвращает _codeGenerator.ObjectInfos[obj.ObjectTypeIndex].Hash
```

<a id="sym-17373"></a>

## AppendConstInitObjectParams

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3681 · method

```
AppendConstInitObjectParams(this StringBuilder builder, UhtObject uhtObject, IUhtObjectLinker linker, int tabs, string? additionalObjectFlags = null)
```

AST · строки 3681–3708

```
3683 Объявляет — const string ObjectFlags = "RF_Public|RF_Transient|RF_MarkAsNative";
3684 Если uhtObject == uhtObject.Session.UClass
3686   Вызывает builder.AppendTabs(tabs).AppendLine("UE::CodeGen::ConstInit::EClass::Class, ")
3688 Иначе
3688   Если uhtObject == uhtObject.Session.UObject
3690     Вызывает builder.AppendTabs(tabs).AppendLine("UE::CodeGen::ConstInit::EObject::Object, ")
3692 Вызывает builder.AppendTabs(tabs).Append("UE::CodeGen::ConstInit::FObjectParams{\r\n")
3693 Вызывает builder.AppendTabs(tabs + 1).Append($".Flags = {ObjectFlags}{additionalObjectFlags},\r\n")
3695 Если uhtObject != uhtObject.EngineClass
3697   Вызывает builder.AppendLine($"{Tabs(tabs + 1)}.Class = {SingletonRef(linker, uhtObject.EngineClass, UhtSingletonType.ConstInit)}, ")
3699 Объявляет — UhtObject? outer = uhtObject.Outer as UhtObject;
3700 Если outer is UhtPartial partial
3702   Записывает в outer значение partial.OwnerClass
3704 Вызывает builder.AppendTabs(tabs + 1).Append($".NameUTF8 = UTF8TEXT(").AppendUTF8LiteralString(uhtObject.EngineName).Append("),\r\n")
3705 Вызывает builder.AppendTabs(tabs + 1).AppendLine($".Outer = {ConstInitSingletonRef(linker, outer)},")
3706 Вызывает builder.AppendTabs(tabs).Append("},\r\n")
3707 Возвращает builder
```

<a id="sym-17374"></a>

## AppendFunctionThunkParameterNames

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3716 · method

```
AppendFunctionThunkParameterNames(this StringBuilder builder, UhtFunction function)
```

AST · строки 3716–3745

```
3718 Объявляет — bool first = true;
3719 Перебор — foreach (UhtType parameter in function.ParameterProperties.Span)
3721   Если parameter is UhtProperty property
3723     Если first
3725       Записывает в first значение false
3728     Иначе
3729       Вызывает builder.Append(',')
3732     Объявляет — bool needsGCBarrier = property.NeedsGCBarrierWhenPassedToFunction(function);
3733     Если needsGCBarrier
3735       Вызывает builder.Append("P_ARG_GC_BARRIER(")
3737     Вызывает builder.AppendFunctionThunkParameterArg(property)
3738     Если needsGCBarrier
3740       Вызывает builder.Append(')')
3744 Возвращает builder
```

<a id="sym-17375"></a>

## AppendFunctionParamsType

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3753 · method

```
AppendFunctionParamsType(this StringBuilder builder, UhtFunction function)
```

AST · строки 3753–3768

```
3755 Выбор ветви — switch (function.FunctionType)
3756   Операция — { case UhtFunctionType.Function: builder.Append(function.IsVerseField ? "FVerseFunctionParams" : "FFunctionParams"); break; case UhtFunctionType.Delegate: builder.Append("FDelegateFunctionParams"); break; case UhtFunctionType.SparseDelegate: builder.Append("FSparseDelegateFunctionParams"); break; }
3767 Возвращает builder
```

<a id="sym-17376"></a>

## AppendFunctionConstructorName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3776 · method

```
AppendFunctionConstructorName(this StringBuilder builder, UhtFunction function)
```

AST · строки 3776–3791

```
3778 Выбор ветви — switch (function.FunctionType)
3779   Операция — { case UhtFunctionType.Function: builder.Append(function.IsVerseField ? "Verse::CodeGen::Private::ConstructUVerseFunction" : "UECodeGen_Private::ConstructUFunction"); break; case UhtFunctionType.Delegate: builder.Append("UECodeGen_Private::ConstructUDelegateFunction"); break; case UhtFunctionType.SparseDelegate: builder.Append("UECodeGen_Private::ConstructUSparseDelegateFunction"); break; }
3790 Возвращает builder
```

<a id="sym-17377"></a>

## AppendClassParamsType

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3799 · method

```
AppendClassParamsType(this StringBuilder builder, UhtClass classObj)
```

AST · строки 3799–3803

```
3801 Вызывает builder.Append(classObj.IsVerseField ? "FVerseClassParams" : "FClassParams")
3802 Возвращает builder
```

<a id="sym-17378"></a>

## AppendStructParamsType

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3811 · method

```
AppendStructParamsType(this StringBuilder builder, UhtStruct structObj)
```

AST · строки 3811–3815

```
3813 Вызывает builder.Append(structObj.IsVerseField ? "FVerseStructParams" : "FStructParams")
3814 Возвращает builder
```

<a id="sym-17379"></a>

## AppendEnumParamsType

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorCppFile.cs, строка 3823 · method

```
AppendEnumParamsType(this StringBuilder builder, UhtEnum enumObj)
```

AST · строки 3823–3827

```
3825 Вызывает builder.Append(enumObj.IsVerseField ? "FVerseEnumParams" : "FEnumParams")
3826 Возвращает builder
```

<a id="sym-17380"></a>

## UhtHeaderCodeGeneratorHFile

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 26 · method

```
UhtHeaderCodeGeneratorHFile(UhtCodeGenerator codeGenerator, UhtHeaderFile headerFile)
```

Границы Ctags · строки 26–29

```
28 Пустое тело функции.
```

<a id="sym-17381"></a>

## Generate

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 35 · method

```
Generate(IUhtExportFactory factory)
```

AST · строки 35–232

```
37 Объявляет — ref UhtCodeGenerator.HeaderInfo headerInfo = ref HeaderInfos[HeaderFile.HeaderFileTypeIndex];
39 Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Big);
40 Объявляет — StringBuilder builder = borrower.StringBuilder;
42 Вызывает builder.Append(HeaderCopyright)
43 Вызывает builder.Append("// IWYU pragma: private, include \"").Append(HeaderFile.IncludeFilePath).Append("\"\r\n")
45 Объявляет — string strippedName = Path.GetFileNameWithoutExtension(HeaderFile.FilePath);
46 Объявляет — string defineName = $"{Module.ShortName.ToUpperInvariant()}_{strippedName}_generated_h".Replace('.', '_');
48 Вызывает builder.Append("\r\n")
49 Вызывает builder.Append("#ifdef ").Append(defineName).Append("\r\n")
50 Вызывает builder.Append("#error \"").Append(strippedName).Append(".generated.h already included, missing '#pragma once' in ").Append(strippedName).Append(".h\"\r\n")
51 Вызывает builder.Append("#endif\r\n")
52 Вызывает builder.Append("#define ").Append(defineName).Append("\r\n")
56 Вызывает builder.Append("\r\n")
58 Вызывает builder.Append("#include \"UObject/ObjectMacros.h\"\r\n")
60 Если HeaderFile.References.ExportTypes.Any(x => x is UhtEnum or UhtClass or UhtScriptStruct)
63   Вызывает builder.Append("#include \"UObject/ReflectedTypeAccessors.h\"\r\n")
65 Если HeaderFile.References.ExportTypes.Any(x => x is UhtEnum)
68   Вызывает builder.Append("#include \"Templates/IsUEnumClass.h\"\r\n")
71 Если Module.Module.MinimizeGeneratedIncludes || (HeaderFile.References.ExportTypes.Count > 0 && HeaderFile.References.ExportTypes.Find(x => x is not UhtEnum) == null)
73   Вызывает builder.Append("#include \"Templates/NoDestroy.h\"\r\n")
76 Иначе
77   Вызывает builder.Append("#include \"UObject/ScriptMacros.h\"\r\n")
80 Если headerInfo.NeedsPushModelHeaders
82   Вызывает builder.Append("#include \"Net/Core/PushModel/PushModelMacros.h\"\r\n")
84 Если headerInfo.NeedsVerseString
86   Вызывает builder.Append("#include \"VerseVM/VVMNativeString.h\"\r\n")
88 Если headerInfo.NeedsVerseValue
90   Вызывает builder.Append("#include \"VerseValue.h\"\r\n")
92 Если headerInfo.NeedsVerseCodeGen
94   Вызывает builder.Append("#include \"VerseInteropMacros.h\"\r\n")
96 Если headerInfo.NeedsVerseField
98   Вызывает builder.Append("#include \"VerseField.h\"\r\n")
100 Если headerInfo.NeedsVersePointer
102   Вызывает builder.Append("#include \"VersePointer.h\"\r\n")
104 Если headerInfo.NeedsVerseTask
106   Вызывает builder.Append("#include \"VerseTask.h\"\r\n")
108 Если headerInfo.NeedsVerseCoroutine
110   Вызывает builder.Append("#include \"VerseCoroutine.h\"\r\n")
113 Вызывает builder.Append("\r\n")
114 Вызывает builder.Append(DisableDeprecationWarnings).Append("\r\n")
116 Объявляет — StringComparerUE compareUE = StringComparerUE.OrdinalIgnoreCase;
117 Если HeaderFile.References.ForwardDeclarations.Count > 0
119   Объявляет — UhtField[] sorted = [.. HeaderFile.References.ForwardDeclarations];
120   Вызывает Array.Sort(sorted, (x, y) => { int compare; compare = compareUE.Compare(x.Namespace.FullSourceName, y.Namespace.FullSourceName); if (compare != 0) { return compare; } compare = compareUE.Compare(x.EngineClassName, y.EngineClassName); if (compare != 0) { return compare; } return compareUE.Compare(x.SourceName, y.SourceName); })
139   Цикл — for (int index = 0; index < sorted.Length;)
141     Объявляет — UhtNamespace namespaceObj = sorted[index].Namespace;
142     Вызывает namespaceObj.AppendMultipleLines(builder, (builder) => { for (; index < sorted.Length && sorted[index].Namespace == namespaceObj; index++) { builder.AppendForwardDeclaration(sorted[index]).Append("\r\n"); } })
151 Если HeaderFile.References.ForwardDeclarationStrings.Count > 0
153   Объявляет — string[] sorted = [.. HeaderFile.References.ForwardDeclarationStrings];
154   Вызывает Array.Sort(sorted, StringComparerUE.OrdinalIgnoreCase)
155   Вызывает builder.Append("\r\n")
156   Перебор — foreach (string forwardDeclaration in sorted)
158     Вызывает builder.Append(forwardDeclaration).Append("\r\n")
162 Перебор — foreach (UhtField field in HeaderFile.References.ExportTypes)
164   Если field is UhtEnum enumObj
167   Иначе
167     Если field is UhtScriptStruct scriptStruct
169       Если scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native)
171         Объявляет — using UhtCodeBlockComment blockComment = new(builder, field);
172         Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, scriptStruct.DefineScope);
173         Вызывает AppendScriptStruct(builder, scriptStruct)
176     Иначе
176       Если field is UhtPartial partial
178         Объявляет — using UhtCodeBlockComment blockComment = new(builder, field);
179         Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, partial.DefineScope);
180         Вызывает Appendpartial(builder, partial)
182       Иначе
182         Если field is UhtFunction function
185         Иначе
185           Если field is UhtClass classObj
187             Если !classObj.ClassFlags.HasAnyFlags(EClassFlags.Intrinsic)
189               Объявляет — using UhtCodeBlockComment blockComment = new(builder, field);
190               Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, classObj.DefineScope);
191               Вызывает AppendClass(builder, classObj)
196 Перебор — foreach (UhtField field in HeaderFile.References.ExportTypes)
198   Если field is UhtClass classObj
200     Если !classObj.ClassFlags.HasAnyFlags(EClassFlags.Intrinsic) && classObj.ClassType == UhtClassType.Interface && classObj.IsVerseField
202       Объявляет — using UhtCodeBlockComment blockComment = new(builder, field, "Verse Interface Proxy");
203       Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, classObj.DefineScope);
204       Вызывает AppendNativeInterfaceVerseProxy(builder, classObj)
209 Вызывает builder.Append("\r\n")
210 Вызывает builder.Append("#undef CURRENT_FILE_ID\r\n")
211 Вызывает builder.Append("#define CURRENT_FILE_ID ").Append(headerInfo.FileId).Append("\r\n")
213 Перебор — foreach (UhtField field in HeaderFile.References.ExportTypes)
215   Если field is UhtEnum enumObject
217     Объявляет — using UhtCodeBlockComment blockComment = new(builder, field);
218     Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, field.DefineScope);
219     Вызывает AppendEnum(builder, enumObject)
223 Вызывает builder.Append("\r\n")
224 Вызывает builder.Append(EnableDeprecationWarnings).Append("\r\n")
226 Если SaveExportedHeaders
228   Объявляет — string headerFilePath = factory.MakePath(HeaderFile, ".generated.h");
229   Вызывает factory.CommitOutput(headerFilePath, builder)
```

<a id="sym-17382"></a>

## AppendRigVmStructInfoDefine

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 234 · method

```
AppendRigVmStructInfoDefine(StringBuilder builder, UhtScriptStruct scriptStruct)
```

AST · строки 234–269

```
236 Если scriptStruct.RigVMStructInfo != null
238   Вызывает builder.Append("\r\n")
239   Перебор — foreach (UhtRigVMMethodInfo methodInfo in scriptStruct.RigVMStructInfo.Methods)
241     Если methodInfo.IsPredicate
243       Переходит к следующей итерации — continue;
246     Вызывает builder.Append("#define ").Append(scriptStruct.SourceName).Append('_').Append(methodInfo.Name).Append("() \\\r\n")
247     Вызывает builder.Append('\t').Append(methodInfo.ReturnType).Append(' ').Append(scriptStruct.SourceName).Append("::Static").Append(methodInfo.Name).Append("( \\\r\n")
248     Вызывает builder.Append("\t\t")
249     Если !scriptStruct.RigVMStructInfo.HasAnyExecuteContextMember || scriptStruct.RigVMStructInfo.IsPure
251       Вызывает builder.Append("const ")
253     Вызывает builder.Append(scriptStruct.RigVMStructInfo.ExecuteContextType).Append("& ").Append(RigVMExecuteContextParamName)
254     Вызывает builder.AppendParameterDecls(scriptStruct.RigVMStructInfo.Members, true, ", \\\r\n\t\t", true, false)
255     Перебор — foreach (UhtRigVMMethodInfo predicateInfo in scriptStruct.RigVMStructInfo.Methods)
257       Если predicateInfo.IsPredicate
259         Вызывает builder.Append(", \\\r\n\t\t").Append(predicateInfo.Name).Append("Struct& ").Append(predicateInfo.Name)
262     Вызывает builder.Append(" \\\r\n")
263     Вызывает builder.Append("\t)\r\n")
265   Вызывает builder.Append("\r\n")
268 Возвращает builder
```

<a id="sym-17383"></a>

## AppendRigVmStructInfoMethods

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 271 · method

```
AppendRigVmStructInfoMethods(StringBuilder builder, UhtScriptStruct scriptStruct)
```

AST · строки 271–497

```
275 Если scriptStruct.RigVMStructInfo != null
277   Объявляет — string constPrefix = "";
278   Если !scriptStruct.RigVMStructInfo.HasAnyExecuteContextMember || scriptStruct.RigVMStructInfo.IsPure
280     Записывает в constPrefix значение "const "
283   Вызывает builder.Append("\tvirtual const UScriptStruct* GetExecuteContextStruct() const override { return ")
284   Вызывает builder.Append(scriptStruct.RigVMStructInfo.ExecuteContextType)
285   Вызывает builder.Append("::StaticStruct(); } \\\r\n")
287   Перебор — foreach (UhtRigVMMethodInfo methodInfo in scriptStruct.RigVMStructInfo.Methods)
289     Если methodInfo.IsPredicate
291       Вызывает builder.Append('\t').Append("struct ").Append(methodInfo.Name).Append("Struct \\\r\n")
292       Вызывает builder.Append("\t{ \\\r\n")
293       Вызывает builder.Append("\t\t").Append(methodInfo.Name).Append("Struct(){  } \\\r\n")
294       Вызывает builder.Append("\t\t").Append(methodInfo.Name).Append("Struct(FRigVMExtendedExecuteContext& InContext, FRigVMPredicateBranch InBranch){ Context = &InContext; Branch = InBranch; } \\\r\n")
295       Вызывает builder.Append("\t\t").Append(methodInfo.ReturnType).Append(" Execute(\\\r\n\t\t\t")
296       Вызывает builder.AppendParameterDecls(methodInfo.Parameters, false, ", \\\r\n\t\t\t", true, false)
297       Вызывает builder.Append("\t\t)  \\\r\n")
298       Вызывает builder.Append("\t\t{  \\\r\n")
299       Вызывает builder.Append("\t\t\tif (Branch.IsValid())  \\\r\n")
300       Вызывает builder.Append("\t\t\t{  \\\r\n")
301       Объявляет — int parameterIndex = 0;
302       Перебор — foreach (UhtRigVMParameter parameter in methodInfo.Parameters)
304         Объявляет — string baseType = parameter.TypeOriginal().ToString();
305         Если baseType.StartsWith("const", StringComparison.Ordinal)
307           Записывает в baseType значение baseType[5..].Trim()
310         Если baseType.EndsWith('&')
312           Записывает в baseType значение baseType[..^1].Trim()
314         Вызывает builder.Append("\t\t\t\t*(").Append(baseType).Append("*) Branch.MemoryHandles[") .Append(parameterIndex++).Append("].GetOutputData() = ") .Append(parameter.Name).Append(";  \\\r\n")
319       Вызывает builder.Append("\t\t\t\tBranch.Execute(*Context);  \\\r\n")
320       Вызывает builder.Append("\t\t\t\treturn *(").Append(methodInfo.ReturnType).Append("*)Branch.MemoryHandles[").Append(methodInfo.Parameters.Count).Append("].GetInputData();  \\\r\n")
321       Вызывает builder.Append("\t\t\t}  \\\r\n")
322       Вызывает builder.Append("\t\t\treturn ").Append(methodInfo.Name).Append('(')
323       Вызывает builder.AppendParameterNames(methodInfo.Parameters, false, ", ", false, false)
324       Вызывает builder.Append("); \\\r\n")
325       Вызывает builder.Append("\t\t}  \\\r\n")
326       Вызывает builder.Append("\tprivate: \\\r\n")
327       Вызывает builder.Append("\t\tFRigVMExtendedExecuteContext* Context; \\\r\n")
328       Вызывает builder.Append("\t\tFRigVMPredicateBranch Branch; \\\r\n")
329       Вызывает builder.Append("\t};  \\\r\n")
333   Перебор — foreach (UhtRigVMMethodInfo methodInfo in scriptStruct.RigVMStructInfo.Methods)
335     Если methodInfo.IsPredicate
337       Переходит к следующей итерации — continue;
340     Вызывает builder.Append('\t').Append(methodInfo.DllStorage).Append(methodInfo.ReturnType).Append(' ').Append(methodInfo.Name).Append('(').Append(constPrefix).Append(scriptStruct.RigVMStructInfo.ExecuteContextType).Append("& InExecuteContext); \\\r\n")
341     Вызывает builder.Append("\tstatic ").Append(methodInfo.ReturnType).Append(' ').Append(methodInfo.DllStorage).Append("Static").Append(methodInfo.Name).Append("( \\\r\n")
342     Вызывает builder.Append("\t\t")
343     Если !scriptStruct.RigVMStructInfo.HasAnyExecuteContextMember || scriptStruct.RigVMStructInfo.IsPure
345       Вызывает builder.Append("const ")
347     Вызывает builder.Append(scriptStruct.RigVMStructInfo.ExecuteContextType).Append("& ").Append(RigVMExecuteContextParamName)
348     Вызывает builder.AppendParameterDecls(scriptStruct.RigVMStructInfo.Members, true, ", \\\r\n\t\t", true, false)
350     Перебор — foreach (UhtRigVMMethodInfo predicateInfo in scriptStruct.RigVMStructInfo.Methods)
352       Если predicateInfo.IsPredicate
354         Вызывает builder.Append(", \\\r\n\t\t").Append(predicateInfo.Name).Append("Struct& ").Append(predicateInfo.Name)
358     Вызывает builder.Append(" \\\r\n")
359     Вызывает builder.Append("\t); \\\r\n")
361     Вызывает builder.Append("\tFORCEINLINE_DEBUGGABLE static ").Append(methodInfo.ReturnType).Append(" RigVM").Append(methodInfo.Name).Append("( \\\r\n")
362     Вызывает builder.Append("\t\t")
363     Вызывает builder.Append(RigVMExecuteContextDeclaration).Append(", \\\r\n")
364     Вызывает builder.Append("\t\tFRigVMMemoryHandleArray RigVMMemoryHandles, \\\r\n")
365     Вызывает builder.Append("\t\tFRigVMPredicateBranchArray RigVMBranches \\\r\n")
366     Вызывает builder.Append("\t) \\\r\n")
367     Вызывает builder.Append("\t{ \\\r\n")
369     Если scriptStruct.RigVMStructInfo.Members.Count > 0
371       Объявляет — int operandIndex = 0;
372       Перебор — foreach (UhtRigVMParameter parameter in scriptStruct.RigVMStructInfo.Members)
374         Объявляет — string paramTypeOriginal = parameter.TypeOriginal(true);
375         Объявляет — string paramNameOriginal = parameter.NameOriginal(false);
376         Объявляет — string additionalParameters = String.Empty;
377         Если parameter.IsLazy || (!parameter.Input && !parameter.Output && !parameter.Singleton)
379           Записывает в additionalParameters значение "RigVMExecuteContext.GetSlice().GetIndex()"
382         Объявляет — string getDataMethod = "GetInputData";
383         Если parameter.IsLazy
385           Записывает в getDataMethod значение $"GetDataLazily<{parameter.TypeOriginal(false, false)}>"
387         Иначе
387           Если parameter.Output
389             Записывает в getDataMethod значение "GetOutputData"
391           Иначе
391             Если !parameter.Input && !parameter.Output && !parameter.Singleton
393               Записывает в getDataMethod значение "GetPrivateData"
396         Если parameter.IsArray
398           Объявляет — string extendedType = parameter.ExtendedType();
400           Если !parameter.IsLazy
402             Вызывает builder .Append("\t\tTArray") .Append(extendedType) .Append("& ") .Append(paramNameOriginal) .Append(" = ") .Append("*(TArray") .Append(extendedType) .Append("*)")
413           Иначе
414             Вызывает builder .Append("\t\tconst ") .Append(paramTypeOriginal) .Append("& ") .Append(paramNameOriginal) .Append(" = ")
422           Вызывает builder .Append("RigVMMemoryHandles[") .Append(operandIndex) .Append("].") .Append(getDataMethod) .Append('(') .Append(additionalParameters) .Append("); \\\r\n")
430           Операция — operandIndex++
433         Иначе
434           Объявляет — string variableType = parameter.TypeVariableRef(true);
435           Объявляет — string extractedType = parameter.TypeOriginal();
437           Если parameter.IsEnumAsByte
439             Записывает в extractedType значение parameter.TypeOriginal(true)
442           Вызывает builder .Append("\t\t") .Append(variableType) .Append(' ') .Append(paramNameOriginal) .Append(" = ")
449           Если !parameter.IsLazy
451             Вызывает builder .Append("*(") .Append(extractedType) .Append("*)")
457           Вызывает builder .Append("RigVMMemoryHandles[") .Append(operandIndex) .Append("].") .Append(getDataMethod) .Append('(') .Append(additionalParameters) .Append("); \\\r\n")
465           Операция — operandIndex++
468       Вызывает builder.Append("\t\t \\\r\n")
471     Объявляет — int predicateId = 0;
472     Перебор — foreach (UhtRigVMMethodInfo predicateInfo in scriptStruct.RigVMStructInfo.Methods)
474       Если predicateInfo.IsPredicate
476         Вызывает builder.Append("\t\t").Append(predicateInfo.Name).Append("Struct ").Append(predicateInfo.Name).Append("Predicate(RigVMExecuteContext, RigVMBranches[").Append(predicateId++).Append("]); \\\r\n")
480     Вызывает builder.Append("\t\t").Append(methodInfo.ReturnPrefix()).Append("Static").Append(methodInfo.Name).Append("( \\\r\n")
481     Вызывает builder.Append("\t\t\tRigVMExecuteContext.GetPublicData<").Append(scriptStruct.RigVMStructInfo.ExecuteContextType).Append(">()")
482     Вызывает builder.AppendParameterNames(scriptStruct.RigVMStructInfo.Members, true, ", \\\r\n\t\t\t", false)
483     Перебор — foreach (UhtRigVMMethodInfo predicateInfo in scriptStruct.RigVMStructInfo.Methods)
485       Если predicateInfo.IsPredicate
487         Вызывает builder.Append(", \\\r\n\t\t\t").Append(predicateInfo.Name).Append("Predicate")
490     Вызывает builder.Append(" \\\r\n")
491     Вызывает builder.Append("\t\t); \\\r\n")
492     Вызывает builder.Append("\t} \\\r\n")
496 Возвращает builder
```

<a id="sym-17384"></a>

## AppendScriptStruct

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 499 · method

```
AppendScriptStruct(StringBuilder builder, UhtScriptStruct scriptStruct)
```

AST · строки 499–729

```
501 Объявляет — string singleton = GetSingletonName(scriptStruct, UhtSingletonType.Registered);
502 Вызывает builder.Append("struct Z_Construct_UScriptStruct_").Append(scriptStruct.SourceName).Append("_Statics;\r\n")
503 Вызывает builder.Append(Module.Api).Append("UScriptStruct* ").Append(singleton).Append("(ETypeConstructPhase);\r\n")
504 Вызывает builder.Append("\r\n")
506 Вызывает AppendRigVmStructInfoDefine(builder, scriptStruct)
508 Если scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native)
510   Область использования — using (UhtMacroCreator macro = new(builder, this, scriptStruct, GeneratedBodyMacroSuffix))
512     Вызывает builder.Append("\tfriend struct ::Z_Construct_UScriptStruct_").Append(scriptStruct.SourceName).Append("_Statics; \\\r\n")
513     Вызывает builder.Append('\t')
514     Вызывает builder.Append("UE_NODEBUG ")
515     Вызывает builder.Append("static UScriptStruct* StaticStruct() { return ").Append(singleton).Append("(ETypeConstructPhase::Inner); } \\\r\n")
517     Вызывает AppendRigVmStructInfoMethods(builder, scriptStruct)
519     Если scriptStruct.SuperScriptStruct != null
521       Вызывает builder.Append("\ttypedef ").Append(scriptStruct.SuperScriptStruct.SourceName).Append(" Super; \\\r\n")
523     Объявляет — UhtProperty? fastArrayProperty = ObjectInfos[scriptStruct.ObjectTypeIndex].FastArrayProperty;
524     Если fastArrayProperty != null
526       Вызывает builder .Append("\tUE_NET_DECLARE_FASTARRAY(") .Append(scriptStruct.SourceName) .Append(", ") .Append(fastArrayProperty.SourceName) .Append(", ")
532       Если !scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.RequiredAPI) && (Module.Module.AlwaysExportStructs || scriptStruct.ScriptStructExportFlags.HasAnyFlags(UhtScriptStructExportFlags.MinimalAPI))
535         Вызывает builder.Append(Module.Api)
537       Вызывает builder.Append("); \\\r\n")
540     Если scriptStruct.MetaData.ContainsKey(UhtNames.StateStreamStaticState) || scriptStruct.MetaData.ContainsKey(UhtNames.StateStreamDynamicState)
542       Если scriptStruct.Properties.Count() > 64
544         Выбрасывает исключение — throw new UhtIceException("StateStream states cannot support more than 64 properties.");
547       Объявляет — string modifiedFlagsType = scriptStruct.Properties.Count() > 32 ? "uint64" : "uint32";
549       Вызывает builder.Append("\tenum class Fields : ").Append(modifiedFlagsType).Append(" \\\r\n")
550       Вызывает builder.Append("\t{ \\\r\n")
551       Объявляет — ulong enumValue = 1;
552       Перебор — foreach (UhtProperty property in scriptStruct.Properties)
554         Вызывает builder.Append("\t\tField_").Append(property.SourceName).Append(" = ").Append(enumValue).Append(", \\\r\n")
555         Обновляет enumValue операцией <<= с 1
557       Вызывает builder.Append("\t}; \\\r\n")
559       Вызывает builder.Append('\t').Append(modifiedFlagsType).Append(" ModifiedFlags = 0; \\\r\n")
561       Вызывает builder.Append('\t').Append(scriptStruct.SourceName).Append("() = default; \\\r\n")
563       Вызывает builder.Append('\t').Append(scriptStruct.SourceName).Append("(FStateStreamCopyContext& Context, const ").Append(scriptStruct.SourceName).Append("& Other) \\\r\n")
564       Объявляет — bool isFirst = true;
566       Вызывает builder.Append(isFirst ? "\t:\t" : "\t,\t").Append("ModifiedFlags(Other.ModifiedFlags) \\\r\n")
567       Записывает в isFirst значение false
569       Объявляет — bool hasHandles = false;
571       Перебор — foreach (UhtProperty property in scriptStruct.Properties)
573         Вызывает builder.Append(isFirst ? "\t:\t" : "\t,\t").Append(property.SourceName).Append('(')
574         Если property is UhtStructProperty structProperty
576           Если structProperty.ScriptStruct.MetaData.ContainsKey(UhtNames.StateStreamHandle)
578             Записывает в hasHandles значение true
579             Вызывает builder.Append("Context, ")
582         Вызывает builder.Append("Other.").Append(property.SourceName)
583         Вызывает builder.Append(") \\\r\n")
584         Записывает в isFirst значение false
587       Вызывает builder.Append("\t{} \\\r\n")
589       Перебор — foreach (UhtProperty property in scriptStruct.Properties)
591         Объявляет — string propName = property.SourceName;
592         Объявляет — bool isBoolWithB = (property is UhtBoolProperty && propName.StartsWith('b'));
593         Объявляет — string cleanPropName = isBoolWithB ? propName[1..] : propName;
594         Вызывает builder.Append("\tinline bool ").Append(cleanPropName).Append("Modified() const { return !!(ModifiedFlags & (").Append(modifiedFlagsType).Append(")Fields::Field_").Append(propName).Append("); } \\\r\n")
596         Вызывает builder.Append("\tinline void Set").Append(cleanPropName).Append("(const ")
597         Вызывает property.AppendText(builder, UhtPropertyTextType.Generic)
598         Вызывает builder.Append("& In) { ").Append(propName).Append(" = In; ModifiedFlags |= (").Append(modifiedFlagsType).Append(")Fields::Field_").Append(propName).Append("; } \\\r\n")
600         Если isBoolWithB
602           Вызывает builder.Append("\tinline bool Get").Append(cleanPropName).Append("() const { return ").Append(propName).Append("; } \\\r\n")
605         Иначе
606           Вызывает builder.Append("\tinline const ")
607           Вызывает property.AppendText(builder, UhtPropertyTextType.Generic)
608           Вызывает builder.Append("& Get").Append(propName).Append("() const { return ").Append(propName).Append("; } \\\r\n")
612       Объявляет — int dependencyCount = 0;
613       Вызывает builder.Append("\tuint32 GetDependencies(FStateStreamHandle** OutHandles, uint32 Capacity) \\\r\n")
614       Вызывает builder.Append("\t{ \\\r\n")
615       Если hasHandles
617         Перебор — foreach (UhtProperty property in scriptStruct.Properties)
619           Если property is UhtStructProperty structProperty
621             Если structProperty.ScriptStruct.MetaData.ContainsKey(UhtNames.StateStreamHandle)
623               Вызывает builder.Append("\t\tOutHandles[").Append(dependencyCount++).Append("] = &").Append(property.SourceName).Append("; \\\r\n")
628       Вызывает builder.Append("\t\treturn ").Append(dependencyCount).Append("; \\\r\n")
629       Вызывает builder.Append("\t} \\\r\n")
631       Вызывает builder.Append("\tvoid Apply(FStateStreamCopyContext& Context, const ").Append(scriptStruct.SourceName).Append("& Other) \\\r\n")
632       Вызывает builder.Append("\t{ \\\r\n")
633       Перебор — foreach (UhtProperty property in scriptStruct.Properties)
635         Объявляет — string propName = property.SourceName;
636         Объявляет — bool isBoolWithB = (property is UhtBoolProperty && propName.StartsWith('b'));
637         Объявляет — string cleanPropName = isBoolWithB ? propName[1..] : propName;
639         Вызывает builder.Append("\t\tif (Other.").Append(cleanPropName).Append("Modified()")
640         Вызывает builder.Append(" && !StateStreamEquals(").Append(propName).Append(", Other.").Append(propName)
641         Вызывает builder.Append(")) \\\r\n")
642         Вызывает builder.Append("\t\t{ \\\r\n")
644         Объявляет — bool assignHandled = false;
645         Если property is UhtStructProperty structProperty
647           Если structProperty.ScriptStruct.MetaData.ContainsKey(UhtNames.StateStreamHandle)
649             Вызывает builder.Append("\t\t\t").Append(propName).Append(".Apply(Context, Other.").Append(propName).Append("); \\\r\n")
650             Записывает в assignHandled значение true
653         Если !assignHandled
655           Вызывает builder.Append("\t\t\t").Append(propName).Append(" = Other.").Append(propName).Append("; \\\r\n")
657         Вызывает builder.Append("\t\t\tModifiedFlags |= (").Append(modifiedFlagsType).Append(")Fields::Field_").Append(propName).Append("; \\\r\n")
658         Вызывает builder.Append("\t\t} \\\r\n")
660       Вызывает builder.Append("\t} \\\r\n")
662       Вызывает builder.Append("\tvoid Interpolate(FStateStreamInterpolateContext& Context, const ").Append(scriptStruct.SourceName).Append("& From, const ").Append(scriptStruct.SourceName).Append("& To) \\\r\n")
663       Вызывает builder.Append("\t{ \\\r\n")
664       Вызывает builder.Append("\t\tModifiedFlags = 0; \\\r\n")
665       Перебор — foreach (UhtProperty property in scriptStruct.Properties)
667         Объявляет — string propName = property.SourceName;
668         Объявляет — bool isBool = property is UhtBoolProperty;
669         Объявляет — bool isBoolWithB = isBool && propName.StartsWith('b');
670         Объявляет — string cleanPropName = isBoolWithB ? propName[1..] : propName;
672         Вызывает builder.Append("\t\tif (To.").Append(cleanPropName).Append("Modified()) \\\r\n")
673         Вызывает builder.Append("\t\t{ \\\r\n")
674         Вызывает builder.Append("\t\t\tModifiedFlags |= (").Append(modifiedFlagsType).Append(")Fields::Field_").Append(propName).Append("; \\\r\n")
676         Объявляет — bool assignHandled = false;
677         Если property is UhtStructProperty structProperty
679           Если structProperty.ScriptStruct.MetaData.ContainsKey(UhtNames.StateStreamHandle)
681             Вызывает builder.Append("\t\t\t").Append(propName).Append(".Apply(Context, To.").Append(propName).Append("); \\\r\n")
682             Записывает в assignHandled значение true
685         Если !assignHandled
687           Если isBool
689             Вызывает builder.Append("\t\t\t").Append(propName).Append(" = To.").Append(propName).Append(";\\\r\n")
692           Иначе
693             Вызывает builder.Append("\t\t\tStateStreamInterpolate(Context, ").Append(propName).Append(", From.").Append(propName).Append(", To.").Append(propName).Append("); \\\r\n")
696         Вызывает builder.Append("\t\t} \\\r\n")
698       Вызывает builder.Append("\t} \\\r\n")
700     Иначе
700       Если scriptStruct.MetaData.ContainsKey(UhtNames.StateStreamHandle)
702         Объявляет — ReadOnlySpan<char> shortName = scriptStruct.SourceName.AsSpan(1, scriptStruct.SourceName.Length - 7);
703         Вызывает builder.Append("\tDECLARE_STATESTREAM_HANDLE(").Append(shortName).Append(") \\\r\n")
706     Вызывает Session.Tables!.CodeGeneratorInjectorTable.Inject(builder, scriptStruct, UhtCodeGeneratorInjectionLocation.GeneratedMacro)
710   Вызывает AppendForwardDeclarationWithNamespace(builder, scriptStruct)
713   Если scriptStruct.IsVerseField
715     Если !scriptStruct.FieldExportFlags.HasAnyFlags(UhtFieldExportFlags.NoVerseAlias)
717       Вызывает builder.Append("namespace verse { using ").Append(scriptStruct.VerseName).Append(" = ").Append(scriptStruct.SourceName).Append("; }\r\n")
719     Вызывает builder .Append("V_DECLARE_STRUCT_RUNTIME_TRAITS(, ") .Append(scriptStruct.SourceName).Append(", \"") .AppendVerseUEPackageName(scriptStruct).Append("\", \"") .AppendVerseScopeAndName(scriptStruct, UhtVerseNameMode.Default).Append("\")\r\n")
726   Вызывает Session.Tables!.CodeGeneratorInjectorTable.Inject(builder, scriptStruct, UhtCodeGeneratorInjectionLocation.Header)
728 Возвращает builder
```

<a id="sym-17385"></a>

## Appendpartial

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 731 · method

```
Appendpartial(StringBuilder builder, UhtPartial partial)
```

AST · строки 731–754

```
733 Область использования — using (UhtMacroCreator macro = new(builder, this, partial, GeneratedBodyMacroSuffix))
735   Вызывает builder.Append('\t').Append(Module.Api).Append("static int32 PartialOffset; \\\r\n")
736   Вызывает builder.Append('\t').Append(partial.OwnerClassName).Append("& GetOwner() {")
737   Вызывает builder.Append(" return *reinterpret_cast<").Append(partial.OwnerClassName).Append("*>((uint8*)this - PartialOffset); } \\\r\n")
738   Вызывает builder.Append("\tconst ").Append(partial.OwnerClassName).Append("& GetOwner() const {")
739   Вызывает builder.Append(" return *reinterpret_cast<const ").Append(partial.OwnerClassName).Append("*>((const uint8*)this - PartialOffset); } \\\r\n")
740   Если partial.Functions.Any()
742     Вызывает builder.Append("\t \\\r\n")
743     Перебор — foreach (UhtFunction function in partial.Functions)
745       Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Native)
747         Вызывает builder.Append("\tDECLARE_FUNCTION(").Append(function.UnMarshalAndCallName).Append("); \\\r\n")
753 Возвращает builder
```

<a id="sym-17386"></a>

## AppendEnum

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 756 · method

```
AppendEnum(StringBuilder builder, UhtEnum enumObj)
```

AST · строки 756–829

```
759 Вызывает builder.Append("#define FOREACH_ENUM_").Append(enumObj.EngineName.ToUpperInvariant()).Append("(op) ")
760 Объявляет — bool hasExistingMax = EnumHasExistingMax(enumObj);
761 Объявляет — long maxEnumValue = hasExistingMax ? GetMaxEnumValue(enumObj) : 0;
762 Перебор — foreach (UhtEnumValue enumValue in enumObj.EnumValues)
764   Если !hasExistingMax || enumValue.Value != maxEnumValue
766     Вызывает builder.Append("\\\r\n\top(").Append(enumValue.Name).Append(") ")
769 Вызывает builder.Append("\r\n")
771 Если enumObj.CppForm == UhtEnumCppForm.EnumClass
773   Вызывает builder.Append("\r\n")
774   Вызывает enumObj.Namespace.AppendSingleLine(builder, builder => { builder.Append("enum class ").Append(enumObj.CppType); if (enumObj.UnderlyingType != UhtEnumUnderlyingType.Unspecified) { #pragma warning disable CA1308 // Normalize strings to uppercase builder.Append(" : ").Append(enumObj.UnderlyingType.ToString().ToLowerInvariant()); #pragma warning restore CA1308 // Normalize strings to uppercase } builder.Append(';'); })
787   Вызывает builder.Append("template<> struct TIsUEnumClass<").Append(enumObj.Namespace.FullSourceName).Append(enumObj.CppType).Append("> { enum { Value = true }; };\r\n")
789 Иначе
789   Если enumObj.CppForm == UhtEnumCppForm.Regular && enumObj.UnderlyingType != UhtEnumUnderlyingType.Unspecified
791     Вызывает builder.Append("\r\n")
792     Вызывает enumObj.Namespace.AppendSingleLine(builder, builder => { #pragma warning disable CA1308 // Normalize strings to uppercase builder.Append("enum ").Append(enumObj.CppType).Append(" : ").Append(enumObj.UnderlyingType.ToString().ToLowerInvariant()).Append(';'); #pragma warning restore CA1308 // Normalize strings to uppercase })
799   Иначе
799     Если enumObj.CppForm == UhtEnumCppForm.Namespaced && enumObj.UnderlyingType != UhtEnumUnderlyingType.Unspecified
801       Объявляет — string[] splitName = enumObj.CppType.Split("::");
802       Вызывает builder.Append("\r\n")
803       Вызывает builder.Append("namespace ").Append(enumObj.Namespace.FullSourceName).Append(splitName[0]).Append(" { enum ").Append(splitName[1])
804       Операция — #pragma warning disable CA1308 // Normalize strings to uppercase
805       Вызывает builder.Append(" : ").Append(enumObj.UnderlyingType.ToString().ToLowerInvariant())
806       Операция — #pragma warning restore CA1308 // Normalize strings to uppercase
807       Вызывает builder.Append("; }\r\n")
810 Если enumObj.CppForm == UhtEnumCppForm.EnumClass || enumObj.UnderlyingType != UhtEnumUnderlyingType.Unspecified
813   Если Module.Module.AlwaysExportEnums || enumObj.EnumExportFlags.HasAnyFlags(UhtEnumExportFlags.MinimalAPI)
815     Вызывает builder.Append("template<> UE_NODEBUG ").Append(Module.NonAttributedApi).Append("UEnum* StaticEnum<").Append(enumObj.Namespace.FullSourceName).Append(enumObj.CppType).Append(">();\r\n")
818   Иначе
819     Вызывает builder.Append("template<> UE_NODEBUG ").Append("UEnum* StaticEnum<").Append(enumObj.Namespace.FullSourceName).Append(enumObj.CppType).Append(">();\r\n")
824 Если enumObj.IsVerseField
826   Вызывает builder.Append("V_DECLARE_IMPORTED_ENUM(").Append(Module.Api.TrimEnd()).Append(", ").Append(enumObj.SourceName).Append(");\r\n")
828 Возвращает builder
```

<a id="sym-17387"></a>

## AppendClass

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 831 · method

```
AppendClass(StringBuilder builder, UhtClass classObj)
```

AST · строки 831–1012

```
833 Объявляет — string api = classObj.ClassFlags.HasAnyFlags(EClassFlags.MinimalAPI) ? Module.Api : "NO_API ";
834 Объявляет — bool usesLegacy = classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.UsesGeneratedBodyLegacy);
835 Объявляет — UhtClass? nativeInterface = ObjectInfos[classObj.ObjectTypeIndex].NativeInterface;
836 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface) && nativeInterface == null
838   Выбрасывает исключение — throw new UhtIceException("Interfaces must have an associated native interface");
841 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
843   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
845   Вызывает builder.Append(GetExternalDecl(classObj.ObjectTypeIndex, UhtSingletonType.ConstInit))
849 Объявляет — bool alternateUsesLegacy = (classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface) ? nativeInterface! : classObj).ClassExportFlags.HasAnyFlags(UhtClassExportFlags.UsesGeneratedBodyLegacy);
852 Объявляет — IEnumerable<UhtScriptStruct> sparseScriptStructs = GetSparseDataStructsToExport(classObj);
853 Объявляет — UhtUsedDefineScopes<UhtProperty> sparseProperties = new(EnumerateSparseDataStructProperties(sparseScriptStructs));
856 Вызывает AppendSparseDeclarations(builder, classObj, sparseScriptStructs, sparseProperties)
859 Объявляет — UhtUsedDefineScopes<UhtFunction> rpcFunctions = new(classObj.Functions.Where(x => IsRpcFunction(x)));
860 Вызывает rpcFunctions.Instances.Reverse()
863 Вызывает AppendRpcFunctions(builder, classObj, alternateUsesLegacy, rpcFunctions)
866 Объявляет — UhtUsedDefineScopes<UhtFunction> verseNativeCallableFunctions = new(classObj.Functions.Where(x => x.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNativeCallable)));
869 Вызывает AppendVerseNativeCallableFunctions(builder, classObj, verseNativeCallableFunctions)
872 Объявляет — IEnumerable<UhtProperty> getterSetterProperties = classObj.Properties.Where(x => x.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterFound | UhtPropertyExportFlags.SetterFound));
873 Вызывает AppendPropertyAccessors(builder, classObj, getterSetterProperties)
876 Объявляет — List<UhtFunction> callbackFunctions = [.. classObj.Functions.Where(x => x.FunctionFlags.HasAnyFlags(EFunctionFlags.Event) && x.SuperFunction == null)];
877 Вызывает callbackFunctions.Sort((x, y) => StringComparerUE.OrdinalIgnoreCase.Compare(x.EngineName, y.EngineName))
878 Объявляет — bool hasCallbacks = callbackFunctions.Count > 0;
881 Объявляет — UhtUsedDefineScopes<UhtProperty> autoGetterSetterProperties = GetAutoGetterSetterProperties(classObj);
884 Вызывает AppendCallbackRpcWrapperDecls(builder, classObj, callbackFunctions)
887 Если classObj.SerializerArchiveType != UhtSerializerArchiveType.None && classObj.SerializerArchiveType != UhtSerializerArchiveType.All
889   Вызывает AppendSerializer(builder, classObj, api, UhtSerializerArchiveType.Archive, "DECLARE_FARCHIVE_SERIALIZER")
890   Вызывает AppendSerializer(builder, classObj, api, UhtSerializerArchiveType.StructuredArchiveRecord, "DECLARE_FSTRUCTUREDARCHIVE_SERIALIZER")
893 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.NoExport)
895   Вызывает builder.Append($"struct {GetSingletonName(classObj, UhtSingletonType.Statics)};\r\n")
899 Перебор — foreach (UhtType child in classObj.Children)
901   Если child is UhtFunction function && function.FunctionExportFlags.HasAllFlags(UhtFunctionExportFlags.CustomThunk)
903     Вызывает builder.Append($"\tstruct {GetSingletonName(function, UhtSingletonType.Statics)}; \\\r\n")
907 Вызывает builder.Append(classObj.Module.Api).Append("UClass* ").Append(ObjectInfos[classObj.ObjectTypeIndex].RegisteredSingletonName).Append("(ETypeConstructPhase);\r\n\r\n")
909 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
911   Если usesLegacy
913     Вызывает AppendStandardConstructors(builder, classObj, api)
916   Иначе
917     Вызывает AppendEnhancedConstructors(builder, classObj, api)
920   Область использования — using (UhtMacroCreator macro = new(builder, this, classObj, GeneratedUInterfaceBodyMacroSuffix))
922     Вызывает AppendCommonGeneratedBody(builder, classObj)
925   Если usesLegacy
927     Объявляет — using UhtMacroCreator macro = new(builder, this, classObj, GeneratedBodyLegacyMacroSuffix);
928     Вызывает builder.Append('\t')
929     Вызывает AppendGeneratedMacroDeprecationWarning(builder, "GENERATED_UINTERFACE_BODY")
930     Вызывает builder.Append('\t').Append(DisableDeprecationWarnings).Append(" \\\r\n")
931     Вызывает builder.Append('\t').AppendMacroName(this, classObj, GeneratedUInterfaceBodyMacroSuffix).Append(" \\\r\n")
932     Вызывает builder.Append('\t').AppendMacroName(this, classObj, StandardConstructorsMacroSuffix).Append(" \\\r\n")
933     Вызывает builder.Append('\t').Append(EnableDeprecationWarnings).Append(" \\\r\n")
936   Иначе
937     Объявляет — using UhtMacroCreator macro = new(builder, this, classObj, GeneratedBodyMacroSuffix);
938     Вызывает builder.Append('\t').Append(DisableDeprecationWarnings).Append(" \\\r\n")
939     Вызывает builder.Append('\t').AppendMacroName(this, classObj, GeneratedUInterfaceBodyMacroSuffix).Append(" \\\r\n")
940     Вызывает builder.Append('\t').AppendMacroName(this, classObj, EnchancedConstructorsMacroSuffix).Append(" \\\r\n")
941     Вызывает AppendAccessSpecifier(builder, classObj)
942     Вызывает builder.Append(" \\\r\n")
943     Вызывает builder.Append('\t').Append(EnableDeprecationWarnings).Append(" \\\r\n")
946   Если alternateUsesLegacy
948     Объявляет — using UhtMacroCreator macro = new(builder, this, classObj, InClassIInterfaceMacroSuffix);
949     Вызывает AppendInClassIInterface(builder, classObj, callbackFunctions, api)
952   Иначе
953     Объявляет — using UhtMacroCreator macro = new(builder, this, classObj, InClassIInterfaceNoPureDeclsMacroSuffix);
954     Вызывает AppendInClassIInterface(builder, classObj, callbackFunctions, api)
957   Вызывает AppendProlog(builder, classObj)
958   Вызывает AppendGeneratedBodyMacroBlock(builder, classObj, nativeInterface!, alternateUsesLegacy, rpcFunctions, verseNativeCallableFunctions, autoGetterSetterProperties, sparseScriptStructs.Any(), sparseProperties, getterSetterProperties, hasCallbacks, null)
962   Если classObj.VerseInterfacesLine != 0
964     Объявляет — using UhtMacroCreator macro = new(builder, this, classObj.VerseInterfacesLine, VInterfacesMacroSuffix);
968 Иначе
969   Если usesLegacy
971     Область использования — using (UhtMacroCreator macro = new(builder, this, classObj, InClassMacroSuffix))
973       Вызывает AppendClassGeneratedBody(builder, classObj, api)
975     Вызывает AppendStandardConstructors(builder, classObj, api)
978   Иначе
979     Область использования — using (UhtMacroCreator macro = new(builder, this, classObj, InClassNoPureDeclsMacroSuffix))
981       Вызывает AppendClassGeneratedBody(builder, classObj, api)
983     Вызывает AppendEnhancedConstructors(builder, classObj, api)
986   Вызывает AppendFieldNotify(builder, classObj)
987   Вызывает AppendAutoGettersSetters(builder, classObj, api, autoGetterSetterProperties)
988   Вызывает AppendProlog(builder, classObj)
989   Вызывает AppendGeneratedBodyMacroBlock(builder, classObj, classObj, usesLegacy, rpcFunctions, verseNativeCallableFunctions, autoGetterSetterProperties, sparseScriptStructs.Any(), sparseProperties, getterSetterProperties, hasCallbacks, usesLegacy ? "GENERATED_UCLASS_BODY" : null)
995 Вызывает AppendForwardDeclarationWithNamespace(builder, classObj)
998 Если classObj.IsVerseField
1000   Если !classObj.FieldExportFlags.HasAnyFlags(UhtFieldExportFlags.NoVerseAlias)
1002     Если classObj.ClassType == UhtClassType.Class
1004       Вызывает builder.Append("namespace verse { using ").Append(classObj.VerseName).Append(" = ").AppendClassSourceNameOrInterfaceProxyName(classObj).Append("; }\r\n")
1009 Вызывает Session.Tables!.CodeGeneratorInjectorTable.Inject(builder, classObj, UhtCodeGeneratorInjectionLocation.Header)
1010 Вызывает builder.Append("\r\n")
1011 Возвращает builder
```

<a id="sym-17388"></a>

## AppendNativeInterfaceVerseProxy

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1014 · method

```
AppendNativeInterfaceVerseProxy(StringBuilder builder, UhtClass classObj)
```

AST · строки 1014–1046

```
1016 Вызывает builder.Append("class ").AppendClassSourceNameOrInterfaceProxyName(classObj).Append("\r\n")
1017 Вызывает builder.Append("{\r\n")
1018 Вызывает builder.Append("public:\r\n")
1019 Вызывает builder.Append("\tusing StaticClassType = ").Append(classObj.SourceName).Append(";\r\n")
1020 Перебор — foreach (UhtClass baseClass in classObj.FlattenedVerseInterfaces)
1022   Вызывает AppendNativeInterfaceVerseProxyFunctions(builder, baseClass.AlternateObject as UhtClass)
1024 Вызывает AppendNativeInterfaceVerseProxyFunctions(builder, classObj)
1025 Вызывает builder.Append('\t').AppendClassSourceNameOrInterfaceProxyName(classObj).Append("(const TNonNullPtr<UObject>& InSelf) : Self(InSelf) {}\r\n")
1026 Вызывает builder.Append("\t[[deprecated(\"Do not call _getUObject().\")]] UObject* _getUObject() const { return Self; }\r\n")
1027 Вызывает builder.Append('\t').AppendClassSourceNameOrInterfaceProxyName(classObj).Append("* operator->() { return this; }\r\n")
1028 Вызывает builder.Append("private:\r\n")
1029 Вызывает builder.Append("\tTNonNullPtr<UObject> Self;\r\n")
1030 Вызывает builder.Append("};\r\n")
1031 Перебор — foreach (UhtClass baseClass in classObj.FlattenedVerseInterfaces)
1033   Вызывает builder .Append("template<> struct TIsSubinterfaceOf<") .AppendClassSourceNameOrInterfaceProxyName(baseClass) .Append(", ") .AppendClassSourceNameOrInterfaceProxyName(classObj) .Append("> { enum { Value = true }; };\r\n")
1041 Если !classObj.FieldExportFlags.HasAnyFlags(UhtFieldExportFlags.NoVerseAlias)
1043   Вызывает builder.Append("namespace verse { using ").Append(classObj.VerseName).Append(" = ").AppendClassSourceNameOrInterfaceProxyName(classObj).Append("; }\r\n")
1045 Возвращает builder
```

<a id="sym-17389"></a>

## AppendNativeInterfaceVerseProxyFunctions

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1048 · method

```
AppendNativeInterfaceVerseProxyFunctions(StringBuilder builder, UhtClass? classObj)
```

AST · строки 1048–1058

```
1050 Если classObj != null
1052   Объявляет — UhtUsedDefineScopes<UhtFunction> verseNativeCallableFunctions = new(classObj.Functions.Where(x => x.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNativeCallable)));
1053   Вызывает builder.Append("\t// Verse native callable thunks for ").Append(classObj.SourceName).Append("\r\n")
1054   Вызывает AppendVerseNativeCallableProxyFunctions(builder, classObj, verseNativeCallableFunctions)
1055   Вызывает builder.Append("\r\n")
1057 Возвращает builder
```

<a id="sym-17390"></a>

## AppendProlog

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1060 · method

```
AppendProlog(StringBuilder builder, UhtClass classObj )
```

AST · строки 1060–1070

```
1062 Область использования — using (UhtMacroCreator macro = new(builder, this, classObj.PrologLineNumber, PrologMacroSuffix))
1069 Возвращает builder
```

<a id="sym-17391"></a>

## AppendFieldNotify

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1072 · method

```
AppendFieldNotify(StringBuilder builder, UhtClass classObj)
```

AST · строки 1072–1108

```
1074 Если !NeedFieldNotifyCodeGen(classObj)
1076   Возвращает builder
1079 Объявляет — UhtUsedDefineScopes<UhtType> notifyTypes = GetFieldNotifyTypes(classObj);
1080 Возвращает builder.AppendSingleMacro(notifyTypes, this, classObj, FieldNotifyMacroSuffix, (builder, filteredTypes) => { builder.Append("\tUE_FIELD_NOTIFICATION_DECLARE_CLASS_DESCRIPTOR_BEGIN(").Append(Module.Api).Append(") \\\r\n"); // UE_FIELD_NOTIFICATION_DECLARE_FIELD foreach (UhtType notifyType in filteredTypes) { builder.Append("\tUE_FIELD_NOTIFICATION_DECLARE_FIELD(").Append(GetNotifyTypeName(notifyType)).Append(',').Append(Module.Api).Append(") \\\r\n"); } // UE_FIELD_NOTIFICATION_DECLARE_ENUM_FIELD bool isFirst = true; foreach (UhtType notifyType in filteredTypes) { if (isFirst) { isFirst = false; builder.Append("\tUE_FIELD_NOTIFICATION_DECLARE_ENUM_FIELD_BEGIN(").Append(GetNotifyTypeName(notifyType)).Append(") \\\r\n"); } else { builder.Append("\tUE_FIELD_NOTIFICATION_DECLARE_ENUM_FIELD(").Append(GetNotifyTypeName(notifyType)).Append(") \\\r\n"); } } builder.Append("\tUE_FIELD_NOTIFICATION_DECLARE_ENUM_FIELD_END() \\\r\n"); builder.Append("\tUE_FIELD_NOTIFICATION_DECLARE_CLASS_DESCRIPTOR_END(); \\\r\n"); })
```

<a id="sym-17392"></a>

## AppendAutoGettersSetters

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1110 · method

```
AppendAutoGettersSetters(StringBuilder builder, UhtClass classObj, string api, UhtUsedDefineScopes<UhtProperty> autoGetterSetterProperties)
```

AST · строки 1110–1134

```
1112 Если autoGetterSetterProperties.IsEmpty
1114   Возвращает builder
1117 Возвращает builder.AppendMultiScopedMacros(autoGetterSetterProperties, this, classObj, AutoGettersSettersMacroSuffix, (builder, properties) => { foreach (UhtProperty property in properties) { if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterSpecifiedAuto)) { string getterCallText = property.Getter ?? "Get" + property.SourceName; builder.Append('\t').Append(api).AppendPropertyText(property, UhtPropertyTextType.GetterRetVal).Append(getterCallText).Append("() const; \\\r\n"); } if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.SetterSpecifiedAuto)) { string setterCallText = property.Setter ?? "Set" + property.SourceName; builder.Append('\t').Append(api).Append("void ").Append(setterCallText).Append('(').AppendPropertyText(property, UhtPropertyTextType.SetterParameterArgType).Append("InValue").Append("); \\\r\n"); } } })
```

<a id="sym-17393"></a>

## EnumerateSparseDataStructProperties

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1136 · method

```
EnumerateSparseDataStructProperties(IEnumerable<UhtScriptStruct> sparseScriptStructs)
```

AST · строки 1136–1148

```
1138 Перебор — foreach (UhtScriptStruct sparseScriptStruct in sparseScriptStructs)
1140   Перебор — foreach (UhtProperty property in sparseScriptStruct.Properties)
1142     Если !property.MetaData.ContainsKey(UhtNames.NoGetter)
1144       Передаёт управление итератору — yield return property;
```

<a id="sym-17394"></a>

## AppendSparseDeclarations

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1150 · method

```
AppendSparseDeclarations(StringBuilder builder, UhtClass classObj, IEnumerable<UhtScriptStruct> sparseScriptStructs, UhtUsedDefineScopes<UhtProperty> sparseProperties)
```

AST · строки 1150–1183

```
1152 Если !sparseScriptStructs.Any()
1154   Возвращает builder
1157 Вызывает AppendSparseStructDeclarations(builder, classObj, sparseScriptStructs)
1159 Вызывает builder.AppendMultiScopedMacros(sparseProperties, this, classObj, SparseDataPropertyAccessorsMacroSuffix, (builder, properties) => { foreach (UhtProperty property in properties) { string propertyName = property.SourceName; ReadOnlySpan<char> cleanPropertyName = propertyName.AsSpan(); if (property is UhtBoolProperty && propertyName.StartsWith('b')) { cleanPropertyName = cleanPropertyName[1..]; } if (property.MetaData.ContainsKey(UhtNames.GetByRef)) { builder.Append("const ").AppendSparse(property).Append("& Get").Append(cleanPropertyName).Append("() const"); } else { builder.AppendSparse(property).Append(" Get").Append(cleanPropertyName).Append("() const"); } builder.Append(" { return Get").Append(property.Outer?.EngineName).Append("(EGetSparseClassDataMethod::ArchetypeIfNull)->").Append(propertyName).Append("; } \\\r\n"); } })
1182 Возвращает builder
```

<a id="sym-17395"></a>

## AppendSparseStructDeclarations

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1185 · method

```
AppendSparseStructDeclarations(StringBuilder builder, UhtClass classObj, IEnumerable<UhtScriptStruct> sparseScriptStructs)
```

AST · строки 1185–1205

```
1187 Область использования — using (UhtMacroCreator macro = new(builder, this, classObj, SparseDataMacroSuffix))
1189   Объявляет — string api = classObj.ClassFlags.HasAnyFlags(EClassFlags.MinimalAPI) ? Module.Api : "";
1191   Перебор — foreach (UhtScriptStruct sparseScriptStruct in sparseScriptStructs)
1193     Объявляет — string sparseDataType = sparseScriptStruct.EngineName;
1195     Вызывает builder.Append("UE_DEPRECATED(5.6, \"Use (preferably) Get").Append(sparseDataType).Append("(EGetSparseClassDataMethod::ArchetypeIfNull), or GetMutable").Append(sparseDataType).Append("() instead if you need to mutate the sparse class data (best avoided at runtime)\")\\\r\n")
1196     Вызывает builder.Append(api).Append('F').Append(sparseDataType).Append("* Get").Append(sparseDataType).Append("() const; \\\r\n")
1198     Вызывает builder.Append(api).Append('F').Append(sparseDataType).Append("* GetMutable").Append(sparseDataType).Append("() const; \\\r\n")
1199     Вызывает builder.Append(api).Append("const F").Append(sparseDataType).Append("* Get").Append(sparseDataType).Append("(EGetSparseClassDataMethod GetMethod) const; \\\r\n")
1200     Вызывает builder.Append(api).Append("static UScriptStruct* StaticGet").Append(sparseDataType).Append("ScriptStruct(); \\\r\n")
1204 Возвращает builder
```

<a id="sym-17396"></a>

## AppendRpcFunctions

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1207 · method

```
AppendRpcFunctions(StringBuilder builder, UhtClass classObj, bool usesLegacy, UhtUsedDefineScopes<UhtFunction> functions)
```

AST · строки 1207–1227

```
1209 Вызывает builder.AppendMultiScopedMacros(functions, this, classObj, usesLegacy ? RpcWrappersMacroSuffix : RpcWrappersNoPureDeclsMacroSuffix, (builder, functions) => { if (usesLegacy) { AppendAutogeneratedBlueprintFunctionDeclarations(builder, classObj, functions); AppendRpcWrappers(builder, functions); } else { if (classObj.GeneratedCodeVersion <= EGeneratedCodeVersion.V1) { AppendAutogeneratedBlueprintFunctionDeclarationsOnlyNotDeclared(builder, classObj, functions); } AppendRpcWrappers(builder, functions); } })
1226 Возвращает builder
```

<a id="sym-17397"></a>

## AppendVerseNativeCallableFunctions

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1229 · method

```
AppendVerseNativeCallableFunctions(StringBuilder builder, UhtClass classObj, UhtUsedDefineScopes<UhtFunction> functions)
```

AST · строки 1229–1240

```
1231 Вызывает builder.AppendMultiScopedMacros(functions, this, classObj, VerseNativeCallableWrappersMacroSuffix, (builder, functions) => { foreach (UhtFunction function in functions) { builder.Append('\t').AppendVerseNativeCallableSignature(null, function, "").Append("; \\\r\n"); } })
1239 Возвращает builder
```

<a id="sym-17398"></a>

## AppendVerseNativeCallableProxyFunctions

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1242 · method

```
AppendVerseNativeCallableProxyFunctions(StringBuilder builder, UhtClass classObj, UhtUsedDefineScopes<UhtFunction> functions)
```

AST · строки 1242–1258

```
1244 Если classObj.SuperClass != null && classObj.SuperClass.IsVerseField && classObj.SuperClass.ClassType == UhtClassType.Interface
1246   Вызывает AppendVerseNativeCallableProxyFunctions(builder, classObj.SuperClass, new(classObj.SuperClass.Functions.Where(x => x.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNativeCallable))))
1249 Вызывает builder.AppendMultiScoped(functions, (builder, functions) => { foreach (UhtFunction function in functions) { builder.Append('\t').AppendVerseNativeCallableSignature(null, function, "").Append(";\r\n"); } })
1257 Возвращает builder
```

<a id="sym-17399"></a>

## AppendPropertyAccessors

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1260 · method

```
AppendPropertyAccessors(StringBuilder builder, UhtClass classObj, IEnumerable<UhtProperty> getterSetterProperties)
```

AST · строки 1260–1279

```
1262 Записывает в getterSetterProperties значение [.. getterSetterProperties]
1263 Если getterSetterProperties.Any()
1265   Объявляет — using UhtMacroCreator macro = new(builder, this, classObj, AccessorsMacroSuffix);
1266   Перебор — foreach (UhtProperty property in getterSetterProperties)
1268     Если property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.GetterFound)
1270       Вызывает builder.Append("static void ").AppendPropertyGetterWrapperName(property).Append("(const void* Object, void* OutValue); \\\r\n")
1272     Если property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.SetterFound)
1274       Вызывает builder.Append("static void ").AppendPropertySetterWrapperName(property).Append("(void* Object, const void* InValue); \\\r\n")
1278 Возвращает builder
```

<a id="sym-17400"></a>

## AppendAutogeneratedBlueprintFunctionDeclarations

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1281 · method

```
AppendAutogeneratedBlueprintFunctionDeclarations(StringBuilder builder, UhtClass classObj, IEnumerable<UhtFunction> functions)
```

AST · строки 1281–1299

```
1283 Перебор — foreach (UhtFunction function in functions)
1285   Если function.CppImplName == function.SourceName
1287     Переходит к следующей итерации — continue;
1289   Если !function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ValidationImplFound)
1291     Вызывает AppendNetValidateDeclaration(builder, classObj, function)
1293   Если !function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ImplFound)
1295     Вызывает AppendNativeFunctionHeader(builder, function, UhtPropertyTextType.ClassFunctionArgOrRetVal, true, null, null, UhtFunctionExportFlags.None, 1, "; \\\r\n")
1298 Возвращает builder
```

<a id="sym-17401"></a>

## AppendAutogeneratedBlueprintFunctionDeclarationsOnlyNotDeclared

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1301 · method

```
AppendAutogeneratedBlueprintFunctionDeclarationsOnlyNotDeclared(StringBuilder builder, UhtClass classObj, IEnumerable<UhtFunction> functions)
```

AST · строки 1301–1319

```
1303 Перебор — foreach (UhtFunction function in functions)
1305   Если function.CppImplName == function.SourceName
1307     Переходит к следующей итерации — continue;
1309   Если !function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ValidationImplFound)
1311     Вызывает AppendNetValidateDeclaration(builder, classObj, function)
1313   Если !function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.ImplFound)
1315     Вызывает AppendNativeFunctionHeader(builder, function, UhtPropertyTextType.ClassFunctionArgOrRetVal, true, null, null, UhtFunctionExportFlags.None, 1, "; \\\r\n")
1318 Возвращает builder
```

<a id="sym-17402"></a>

## AppendNetValidateDeclaration

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1321 · method

```
AppendNetValidateDeclaration(StringBuilder builder, UhtClass classObj, UhtFunction function)
```

AST · строки 1321–1343

```
1323 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetValidate)
1325   Вызывает builder.Append('\t')
1327   Если !classObj.ClassFlags.HasAnyFlags(EClassFlags.RequiredAPI) && function.FunctionFlags.HasAnyFlags(EFunctionFlags.RequiredAPI)
1329     Вызывает builder.Append(Module.Api)
1332   Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Static) && !function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.Final) && !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.Final)
1336     Вызывает builder.Append("virtual")
1338   Вызывает builder.Append(" bool ").Append(function.CppValidationImplName)
1339   Вызывает AppendParameters(builder, function, UhtPropertyTextType.ClassFunctionArgOrRetVal, null, true)
1340   Вызывает builder.Append("; \\\r\n")
1342 Возвращает builder
```

<a id="sym-17403"></a>

## AppendRpcWrappers

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1345 · method

```
AppendRpcWrappers(StringBuilder builder, IEnumerable<UhtFunction> functions)
```

AST · строки 1345–1371

```
1347 Перебор — foreach (UhtFunction function in functions)
1349   Если ShouldExportFunction(function)
1351     Вызывает builder.Append("\tDECLARE_FUNCTION(").Append(function.UnMarshalAndCallName).Append("); \\\r\n")
1353   Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseCallable)
1355     Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseNoRollback)
1357       Вызывает builder.Append("\tV_DECLARE_EXEC_NOROLLBACK(").Append(function.VerseName).Append("); \\\r\n")
1359     Иначе
1359       Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseSuspends)
1361         Вызывает builder.Append("\tV_DECLARE_EXEC_SUSPENDS(").Append(function.VerseName).Append("); \\\r\n")
1364       Иначе
1365         Вызывает builder.Append("\tV_DECLARE_EXEC(").Append(function.VerseName).Append("); \\\r\n")
1367     Вызывает builder.Append("\tV_DECLARE_IMPL_NO_PRED(").Append(function.VerseName).Append("); \\\r\n")
1370 Возвращает builder
```

<a id="sym-17404"></a>

## AppendCallbackRpcWrapperDecls

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1373 · method

```
AppendCallbackRpcWrapperDecls(StringBuilder builder, UhtClass classObj, List<UhtFunction> callbackFunctions)
```

AST · строки 1373–1389

```
1375 Если callbackFunctions.Count > 0
1377   Объявляет — using UhtMacroCreator macro = new(builder, this, classObj, CallbackWrappersMacroSuffix);
1378   Перебор — foreach (UhtFunction function in callbackFunctions)
1380     Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetResponse) && function.EngineName != function.MarshalAndCallName
1383       Вызывает AppendNativeFunctionHeader(builder, function, UhtPropertyTextType.EventFunctionArgOrRetVal, true, null, null, UhtFunctionExportFlags.None, 1, " \\\r\n")
1384       Вызывает builder.Append(" \\\r\n")
1388 Возвращает builder
```

<a id="sym-17405"></a>

## AppendSerializer

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1391 · method

```
AppendSerializer(StringBuilder builder, UhtClass classObj, string api, UhtSerializerArchiveType type, string declare)
```

AST · строки 1391–1399

```
1393 Если !classObj.SerializerArchiveType.HasAnyFlags(type)
1395   Вызывает builder.AppendScopedMacro(classObj.SerializerDefineScope, this, classObj, ArchiveSerializerMacroSuffix, false, builder => builder.Append('\t').Append(declare).Append('(').Append(classObj.SourceName).Append(", ").Append(api[0..^1]).Append(") \\\r\n"))
1398 Возвращает builder
```

<a id="sym-17406"></a>

## AppendStandardConstructors

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1408 · method

```
AppendStandardConstructors(StringBuilder builder, UhtClass classObj, string api)
```

AST · строки 1408–1436

```
1410 Область использования — using (UhtMacroCreator macro = new(builder, this, classObj, StandardConstructorsMacroSuffix))
1412   Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasCustomConstructor)
1414     Вызывает builder.Append("\t/** Standard constructor, called after all reflected properties have been initialized */ \\\r\n")
1415     Вызывает builder.Append('\t').Append(api).Append(classObj.SourceName).Append("(const FObjectInitializer& ObjectInitializer")
1416     Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasDefaultConstructor)
1418       Вызывает builder.Append(" = FObjectInitializer::Get()")
1420     Вызывает builder.Append("); \\\r\n")
1422   Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Abstract)
1424     Вызывает builder.Append("\tDEFINE_ABSTRACT_DEFAULT_OBJECT_INITIALIZER_CONSTRUCTOR_CALL(").Append(classObj.SourceName).Append(") \\\r\n")
1427   Иначе
1428     Вызывает builder.Append("\tDEFINE_DEFAULT_OBJECT_INITIALIZER_CONSTRUCTOR_CALL(").Append(classObj.SourceName).Append(") \\\r\n")
1431   Вызывает AppendVTableHelperCtorAndCaller(builder, classObj, api)
1432   Вызывает AppendCopyConstructorDefinition(builder, classObj)
1433   Вызывает AppendDestructorDefinition(builder, classObj, api)
1435 Возвращает builder
```

<a id="sym-17407"></a>

## AppendEnhancedConstructors

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1445 · method

```
AppendEnhancedConstructors(StringBuilder builder, UhtClass classObj, string api)
```

AST · строки 1445–1455

```
1447 Область использования — using (UhtMacroCreator macro = new(builder, this, classObj, EnchancedConstructorsMacroSuffix))
1449   Вызывает AppendConstructorDefinition(builder, classObj, api)
1450   Вызывает AppendVTableHelperCtorAndCaller(builder, classObj, api)
1451   Вызывает AppendDefaultConstructorCallDefinition(builder, classObj)
1452   Вызывает AppendDestructorDefinition(builder, classObj, api)
1454 Возвращает builder
```

<a id="sym-17408"></a>

## AppendVTableHelperCtorAndCaller

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1464 · method

```
AppendVTableHelperCtorAndCaller(StringBuilder builder, UhtClass classObj, string api)
```

AST · строки 1464–1472

```
1466 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasCustomVTableHelperConstructor)
1468   Вызывает builder.Append("\tDECLARE_VTABLE_PTR_HELPER_CTOR(").Append(api[0..^1]).Append(", ").Append(classObj.SourceName).Append("); \\\r\n")
1470 Вызывает builder.Append("\tDEFINE_VTABLE_PTR_HELPER_CTOR_CALLER(").Append(classObj.SourceName).Append("); \\\r\n")
1471 Возвращает builder
```

<a id="sym-17409"></a>

## AppendCopyConstructorDefinition

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1480 · method

```
AppendCopyConstructorDefinition(StringBuilder builder, UhtClass classObj)
```

AST · строки 1480–1486

```
1482 Вызывает builder.Append("\t/** Deleted move- and copy-constructors, should never be used */ \\\r\n")
1483 Вызывает builder.Append('\t').Append(classObj.SourceName).Append('(').Append(classObj.SourceName).Append("&&) = delete; \\\r\n")
1484 Вызывает builder.Append('\t').Append(classObj.SourceName).Append("(const ").Append(classObj.SourceName).Append("&) = delete; \\\r\n")
1485 Возвращает builder
```

<a id="sym-17410"></a>

## AppendDestructorDefinition

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1495 · method

```
AppendDestructorDefinition(StringBuilder builder, UhtClass classObj, string api)
```

AST · строки 1495–1523

```
1497 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasDestructor)
1499   Вызывает builder.Append('\t')
1501   Если !classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
1503     Вызывает builder.Append(api)
1506   Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.Final)
1508     Вызывает builder.Append("virtual ")
1511   Вызывает builder.Append('~').Append(classObj.SourceName)
1513   Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
1515     Вызывает builder.Append("() = default; \\\r\n")
1518   Иначе
1519     Вызывает builder.Append("(); \\\r\n")
1522 Возвращает builder
```

<a id="sym-17411"></a>

## AppendConstructorDefinition

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1532 · method

```
AppendConstructorDefinition(StringBuilder builder, UhtClass classObj, string api)
```

AST · строки 1532–1550

```
1534 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasConstructor)
1536   Вызывает builder.Append("\t/** Standard constructor, called after all reflected properties have been initialized */ \\\r\n")
1537   Выбор ветви — switch (GetConstructorType(classObj))
1538     Операция — { case ConstructorType.ObjectInitializer: builder.Append('\t').Append(api).Append(classObj.SourceName).Append("(const FObjectInitializer& ObjectInitializer = FObjectInitializer::Get()); \\\r\n"); break; case ConstructorType.Default: builder.Append('\t').Append(api).Append(classObj.SourceName).Append("(); \\\r\n"); break; }
1548 Вызывает AppendCopyConstructorDefinition(builder, classObj)
1549 Возвращает builder
```

<a id="sym-17412"></a>

## AppendDefaultConstructorCallDefinition

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1558 · method

```
AppendDefaultConstructorCallDefinition(StringBuilder builder, UhtClass classObj)
```

AST · строки 1558–1592

```
1560 Выбор ветви — switch (GetConstructorType(classObj))
1561   Операция — { case ConstructorType.ObjectInitializer: if (classObj.ClassFlags.HasAnyFlags(EClassFlags.Abstract)) { builder.Append("\tDEFINE_ABSTRACT_DEFAULT_OBJECT_INITIALIZER_CONSTRUCTOR_CALL(").Append(classObj.SourceName).Append(") \\\r\n"); } else { builder.Append("\tDEFINE_DEFAULT_OBJECT_INITIALIZER_CONSTRUCTOR_CALL(").Append(classObj.SourceName).Append(") \\\r\n"); } break; case ConstructorType.Default: if (classObj.ClassFlags.HasAnyFlags(EClassFlags.Abstract)) { builder.Append("\tDEFINE_ABSTRACT_DEFAULT_CONSTRUCTOR_CALL(").Append(classObj.SourceName).Append(") \\\r\n"); } else { builder.Append("\tDEFINE_DEFAULT_CONSTRUCTOR_CALL(").Append(classObj.SourceName).Append(") \\\r\n"); } break; case ConstructorType.ForbiddenDefault: builder.Append("\tDEFINE_FORBIDDEN_DEFAULT_CONSTRUCTOR_CALL(").Append(classObj.SourceName).Append(") \\\r\n"); break; default: throw new UhtIceException("Unexpected constructor type"); }
1591 Возвращает builder
```

<a id="sym-17413"></a>

## AppendClassGeneratedBody

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1601 · method

```
AppendClassGeneratedBody(StringBuilder builder, UhtClass classObj, string api)
```

AST · строки 1601–1631

```
1603 Вызывает AppendCommonGeneratedBody(builder, classObj)
1606 Объявляет — UhtClass? superClass = classObj.SuperClass;
1607 Если classObj.Config.Length > 0 && (superClass == null || classObj.Config != superClass.Config)
1609   Вызывает builder.Append("\tstatic constexpr const TCHAR* StaticConfigName() {return TEXT(\"").Append(classObj.Config).Append("\");} \\\r\n \\\r\n")
1613 Перебор — foreach (UhtStruct baseStruct in classObj.Bases)
1615   Если baseStruct is UhtClass baseClass
1617     Если baseClass.ClassFlags.HasAnyFlags(EClassFlags.Interface)
1619       Вызывает builder.Append("\t[[deprecated(\"Do not call _getUObject(), use Cast.\")]] virtual UObject* _getUObject() const override { return const_cast<").Append(classObj.SourceName).Append("*>(this); } \\\r\n")
1620       Выходит из ближайшего цикла или switch — break;
1625 Если classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.SelfHasReplicatedProperties)
1627   Вызывает AppendReplicatedMacroData(builder, classObj, api)
1630 Возвращает builder
```

<a id="sym-17414"></a>

## AppendCommonGeneratedBody

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1639 · method

```
AppendCommonGeneratedBody(StringBuilder builder, UhtClass classObj)
```

AST · строки 1639–1720

```
1641 Объявляет — UhtCodeGenerator.ObjectInfo info = ObjectInfos[classObj.ObjectTypeIndex];
1643 Вызывает builder.Append("private: \\\r\n")
1644 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.NoExport)
1646   Вызывает builder.Append($"\tfriend struct ::{info.RegisteredSingletonName}_Statics; \\\r\n")
1651 Перебор — foreach (UhtType child in classObj.Children)
1653   Если child is UhtFunction function && function.FunctionExportFlags.HasAllFlags(UhtFunctionExportFlags.CustomThunk)
1655     Вызывает builder.Append($"\tfriend struct ::{GetSingletonName(function, UhtSingletonType.Statics)}; \\\r\n")
1659 Вызывает builder.Append("\tfriend ").Append(classObj.Module.Api).Append("UClass* ::").Append(info.RegisteredSingletonName).Append("(ETypeConstructPhase); \\\r\n")
1661 Вызывает builder.Append("public: \\\r\n")
1663 Объявляет — UhtClass? superClass = classObj.SuperClass;
1664 Объявляет — bool castedClass = classObj.ClassCastFlags.HasAnyFlags(EClassCastFlags.AllFlags) && superClass != null && classObj.ClassCastFlags != superClass.ClassCastFlags;
1666 Вызывает builder .Append("\tDECLARE_CLASS2(") .Append(classObj) .Append(", ") .Append(superClass != null ? superClass.SourceName : classObj.SourceName) // UObject passes itself as super to the macro .Append(", COMPILED_IN_FLAGS(") .Append(classObj.ClassFlags.HasAnyFlags(EClassFlags.Abstract) ? "CLASS_Abstract" : "0")
1674 Вызывает AppendClassFlags(builder, classObj)
1675 Вызывает builder.Append("), ")
1676 Если castedClass
1678   Вызывает builder .Append("CASTCLASS_") .Append(classObj.ClassCastFlags.ToString())
1683 Иначе
1684   Вызывает builder.Append("CASTCLASS_None")
1686 Вызывает builder.Append(", TEXT(\"").Append(classObj.Package.SourceName).Append("\"), ").Append(info.RegisteredSingletonName).Append(") \\\r\n")
1688 Если classObj != Session.UObject
1690   Вызывает builder.Append("\tDECLARE_SERIALIZER(").Append(classObj.SourceName).Append(") \\\r\n")
1694 Если classObj.SerializerArchiveType != UhtSerializerArchiveType.None && classObj.SerializerArchiveType != UhtSerializerArchiveType.All
1696   Вызывает builder.Append('\t').AppendMacroName(this, classObj, ArchiveSerializerMacroSuffix).Append(" \\\r\n")
1699 Если superClass != null && classObj.ClassWithin != superClass.ClassWithin
1701   Если classObj.ClassWithin == Session.UPackage
1703     Вызывает builder.Append("\tDECLARE_WITHIN_UPACKAGE() \\\r\n")
1707   Иначе
1708     Вызывает builder.Append("\tDECLARE_WITHIN(").Append(classObj.ClassWithin.SourceName).Append(") \\\r\n")
1713 Если classObj.ClassFlags.HasFlag(EClassFlags.Partial) && (classObj.SuperClass == null || !classObj.SuperClass.ClassFlags.HasFlag(EClassFlags.Partial))
1715   Вызывает builder.Append("\ttemplate<typename T> T& GetPartial() { return *reinterpret_cast<T*>((uint8*)this + T::PartialOffset); } \\\r\n")
1716   Вызывает builder.Append("\ttemplate<typename T> const T& GetPartial() const { return *reinterpret_cast<const T*>((const uint8*)this + T::PartialOffset); } \\\r\n")
1719 Возвращает builder
```

<a id="sym-17415"></a>

## AppendClassFlags

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1729 · method

```
AppendClassFlags(StringBuilder builder, UhtClass classObj)
```

AST · строки 1729–1772

```
1731 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Transient)
1733   Вызывает builder.Append(" | CLASS_Transient")
1735 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Optional)
1737   Вызывает builder.Append(" | CLASS_Optional")
1739 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Partial)
1741   Вызывает builder.Append(" | CLASS_Partial")
1743 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.DefaultConfig)
1745   Вызывает builder.Append(" | CLASS_DefaultConfig")
1747 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.GlobalUserConfig)
1749   Вызывает builder.Append(" | CLASS_GlobalUserConfig")
1751 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.ProjectUserConfig)
1753   Вызывает builder.Append(" | CLASS_ProjectUserConfig")
1755 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.PerPlatformConfig)
1757   Вызывает builder.Append(" | CLASS_PerPlatformConfig")
1759 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Config)
1761   Вызывает builder.Append(" | CLASS_Config")
1763 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
1765   Вызывает builder.Append(" | CLASS_Interface")
1767 Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Deprecated)
1769   Вызывает builder.Append(" | CLASS_Deprecated")
1771 Возвращает builder
```

<a id="sym-17416"></a>

## AppendGeneratedMacroDeprecationWarning

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1781 · method

```
AppendGeneratedMacroDeprecationWarning(StringBuilder builder, string macroName)
```

AST · строки 1781–1786

```
1785 Возвращает builder
```

<a id="sym-17417"></a>

## AppendAccessSpecifier

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1788 · method

```
AppendAccessSpecifier(StringBuilder builder, UhtClass classObj)
```

AST · строки 1788–1806

```
1790 Выбор ветви — switch (classObj.GeneratedBodyAccessSpecifier)
1791   Операция — { case UhtAccessSpecifier.Public: builder.Append("public:"); break; case UhtAccessSpecifier.Private: builder.Append("private:"); break; case UhtAccessSpecifier.Protected: builder.Append("protected:"); break; default: builder.Append("static_assert(false, \"Unknown access specifier for GENERATED_BODY() macro in class ").Append(classObj.EngineName).Append(".\");"); break; }
1805 Возвращает builder
```

<a id="sym-17418"></a>

## AppendInClassIInterface

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1808 · method

```
AppendInClassIInterface(StringBuilder builder, UhtClass classObj, List<UhtFunction> callbackFunctions, string api)
```

AST · строки 1808–1835

```
1810 Объявляет — string interfaceSourceName = classObj.GetNativeInterfaceName();
1812 Вызывает builder.Append("protected: \\\r\n")
1813 Вызывает builder.Append("\tvirtual ~").Append(interfaceSourceName).Append("() {} \\\r\n")
1814 Вызывает builder.Append("public: \\\r\n")
1815 Вызывает builder.Append("\ttypedef ").Append(classObj.SourceName).Append(" UClassType; \\\r\n")
1816 Вызывает builder.Append("\ttypedef ").Append(interfaceSourceName).Append(" ThisClass; \\\r\n")
1818 Вызывает AppendInterfaceCallFunctions(builder, callbackFunctions)
1822 Если classObj.IsVerseField || (classObj.SuperClass != null && classObj.SuperClass == Session.UInterface)
1826   Вызывает builder.Append("\t[[deprecated(\"Do not call _getUObject(), use Cast.\")]] virtual UObject* _getUObject() const { return nullptr; } \\\r\n")
1829 Если classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.SelfHasReplicatedProperties)
1831   Вызывает AppendReplicatedMacroData(builder, classObj, api)
1834 Возвращает builder
```

<a id="sym-17419"></a>

## AppendReplicatedMacroData

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1837 · method

```
AppendReplicatedMacroData(StringBuilder builder, UhtClass classObj, string api)
```

AST · строки 1837–1871

```
1839 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasGetLifetimeReplicatedProps)
1842   Если classObj.GeneratedCodeVersion == EGeneratedCodeVersion.V1
1844     Вызывает builder.Append('\t').Append(api).Append("void GetLifetimeReplicatedProps(TArray<FLifetimeProperty>& OutLifetimeProps) const override; \\\r\n")
1848 Вызывает AppendNetData(builder, classObj, api)
1852 Если classObj.ClassExportFlags.HasExactFlags(UhtClassExportFlags.HasReplciatedProperties, UhtClassExportFlags.SelfHasReplicatedProperties)
1855   Объявляет — bool alreadyDefinedPushModel = false;
1856   Объявляет — UhtClass? checkForReplicatedBaseClass = classObj;
1857   Цикл с условием — while (!alreadyDefinedPushModel && checkForReplicatedBaseClass != null)
1859     Записывает в alreadyDefinedPushModel значение checkForReplicatedBaseClass.TryGetDeclaration("REPLICATED_BASE_CLASS", out _)
1860     Записывает в checkForReplicatedBaseClass значение checkForReplicatedBaseClass.SuperClass
1863   Если !alreadyDefinedPushModel
1865     Вызывает builder.Append("private: \\\r\n")
1866     Вызывает builder.Append("\tREPLICATED_BASE_CLASS(").Append(classObj.SourceName).Append(") \\\r\n")
1867     Вызывает builder.Append("public: \\\r\n")
1870 Возвращает builder
```

<a id="sym-17420"></a>

## AppendNetData

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1873 · method

```
AppendNetData(StringBuilder builder, UhtClass classObj, string api)
```

AST · строки 1873–1952

```
1875 Объявляет — bool hasArray = false;
1876 Перебор — foreach (UhtProperty property in classObj.EnumerateReplicatedProperties(false))
1878   Если property.IsStaticArray
1880     Если !hasArray
1882       Записывает в hasArray значение true
1883       Вызывает builder.Append("\tenum class EArrayDims_Private : uint16 \\\r\n")
1884       Вызывает builder.Append("\t{ \\\r\n")
1886     Вызывает builder.Append("\t\t").Append(property.SourceName).Append('=').Append(property.ArrayDimensions).Append(", \\\r\n")
1890 Если hasArray
1892   Вызывает builder.Append("\t}; \\\r\n")
1895 Вызывает builder.Append("\tenum class ENetFields_Private : uint16 \\\r\n")
1896 Вызывает builder.Append("\t{ \\\r\n")
1897 Вызывает builder.Append("\t\tNETFIELD_REP_START=(uint16)((int32)Super::ENetFields_Private::NETFIELD_REP_END + (int32)1), \\\r\n")
1899 Объявляет — bool isFirst = true;
1900 Объявляет — UhtProperty? lastProperty = null;
1901 Перебор — foreach (UhtProperty property in classObj.EnumerateReplicatedProperties(false))
1903   Записывает в lastProperty значение property
1904   Если !property.IsStaticArray
1906     Если isFirst
1908       Вызывает builder.Append("\t\t").Append(property.SourceName).Append("=NETFIELD_REP_START, \\\r\n")
1909       Записывает в isFirst значение false
1912     Иначе
1913       Вызывает builder.Append("\t\t").Append(property.SourceName).Append(", \\\r\n")
1917   Иначе
1918     Если isFirst
1920       Вызывает builder.Append("\t\t").Append(property.SourceName).Append("_STATIC_ARRAY=NETFIELD_REP_START, \\\r\n")
1921       Записывает в isFirst значение false
1924     Иначе
1925       Вызывает builder.Append("\t\t").Append(property.SourceName).Append("_STATIC_ARRAY, \\\r\n")
1928     Вызывает builder .Append("\t\t") .Append(property.SourceName) .Append("_STATIC_ARRAY_END=((uint16)") .Append(property.SourceName) .Append("_STATIC_ARRAY + (uint16)EArrayDims_Private::") .Append(property.SourceName) .Append(" - (uint16)1), \\\r\n")
1939 Если lastProperty != null
1941   Вызывает builder.Append("\t\tNETFIELD_REP_END=").Append(lastProperty.SourceName)
1942   Если lastProperty.IsStaticArray
1944     Вызывает builder.Append("_STATIC_ARRAY_END")
1947 Вызывает builder.Append("\t}; \\\r\n")
1949 Вызывает builder.Append('\t').Append("DECLARE_VALIDATE_GENERATED_REP_ENUMS(").Append(api[0..^1]).Append(") \\\r\n")
1951 Возвращает builder
```

<a id="sym-17421"></a>

## AppendInterfaceCallFunctions

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1954 · method

```
AppendInterfaceCallFunctions(StringBuilder builder, List<UhtFunction> callbackFunctions)
```

AST · строки 1954–1966

```
1956 Объявляет — const string ExtraArg = "UObject* O";
1957 Объявляет — const string ConstExtraArg = "const UObject* O";
1959 Перебор — foreach (UhtFunction function in callbackFunctions)
1961   Вызывает AppendNativeFunctionHeader(builder, function, UhtPropertyTextType.InterfaceFunctionArgOrRetVal, true, null, function.FunctionFlags.HasAnyFlags(EFunctionFlags.Const) ? ConstExtraArg : ExtraArg, UhtFunctionExportFlags.None, 1, "; \\\r\n")
1965 Возвращает builder
```

<a id="sym-17422"></a>

## AppendGeneratedBodyMacroBlock

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 1968 · method

```
AppendGeneratedBodyMacroBlock(StringBuilder builder, UhtClass classObj, UhtClass bodyClassObj, bool isLegacy, UhtUsedDefineScopes<UhtFunction> rpcFunctions, UhtUsedDefineScopes<UhtFunction> verseNativeCallableFunctions, UhtUsedDefineScopes<UhtProperty> autoGetterSetterProperties, bool hasSparseStructs, UhtUsedDefineScopes<UhtProperty> sparseProperties, IEnumerable<UhtProperty> getterSetterProperties, bool hasCallbacks, string? deprecatedMacroName)
```

AST · строки 1968–2048

```
1973 Объявляет — bool isInterface = classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface);
1974 Область использования — using (UhtMacroCreator macro = new(builder, this, bodyClassObj, isLegacy ? GeneratedBodyLegacyMacroSuffix : GeneratedBodyMacroSuffix))
1976   Если deprecatedMacroName != null
1978     Вызывает AppendGeneratedMacroDeprecationWarning(builder, deprecatedMacroName)
1980   Вызывает builder.Append(DisableDeprecationWarnings).Append(" \\\r\n")
1981   Вызывает builder.Append("public: \\\r\n")
1982   Если hasSparseStructs
1984     Вызывает builder.Append('\t').AppendMacroName(this, classObj, SparseDataMacroSuffix).Append(" \\\r\n")
1985     Вызывает builder.AppendMultiMacroRefs(sparseProperties, this, classObj, SparseDataPropertyAccessorsMacroSuffix)
1987   Вызывает builder.AppendMultiMacroRefs(rpcFunctions, this, classObj, isLegacy ? RpcWrappersMacroSuffix : RpcWrappersNoPureDeclsMacroSuffix)
1988   Вызывает builder.AppendMultiMacroRefs(verseNativeCallableFunctions, this, classObj, VerseNativeCallableWrappersMacroSuffix)
1989   Если getterSetterProperties.Any()
1991     Вызывает builder.Append('\t').AppendMacroName(this, classObj, AccessorsMacroSuffix).Append(" \\\r\n")
1993   Вызывает builder.AppendMultiMacroRefs(autoGetterSetterProperties, this, classObj, AutoGettersSettersMacroSuffix)
1994   Если hasCallbacks
1996     Вызывает builder.Append('\t').AppendMacroName(this, classObj, CallbackWrappersMacroSuffix).Append(" \\\r\n")
1998   Если isInterface
2000     Если isLegacy
2002       Вызывает builder.Append('\t').AppendMacroName(this, classObj, InClassIInterfaceMacroSuffix).Append(" \\\r\n")
2005     Иначе
2006       Вызывает builder.Append('\t').AppendMacroName(this, classObj, InClassIInterfaceNoPureDeclsMacroSuffix).Append(" \\\r\n")
2010   Иначе
2011     Если isLegacy
2013       Вызывает builder.Append('\t').AppendMacroName(this, classObj, InClassMacroSuffix).Append(" \\\r\n")
2016     Иначе
2017       Вызывает builder.Append('\t').AppendMacroName(this, classObj, InClassNoPureDeclsMacroSuffix).Append(" \\\r\n")
2020   Если !isInterface
2022     Если isLegacy
2024       Вызывает builder.Append('\t').AppendMacroName(this, classObj, StandardConstructorsMacroSuffix).Append(" \\\r\n")
2027     Иначе
2028       Вызывает builder.Append('\t').AppendMacroName(this, classObj, EnchancedConstructorsMacroSuffix).Append(" \\\r\n")
2030     Если NeedFieldNotifyCodeGen(classObj)
2032       Вызывает builder.Append('\t').AppendMacroName(this, classObj, FieldNotifyMacroSuffix).Append(" \\\r\n")
2035   Если isLegacy
2037     Вызывает builder.Append("public: \\\r\n")
2040   Иначе
2041     Вызывает AppendAccessSpecifier(builder, classObj)
2042     Вызывает builder.Append(" \\\r\n")
2044   Вызывает builder.Append(EnableDeprecationWarnings).Append(" \\\r\n")
2045   Вызывает Session.Tables!.CodeGeneratorInjectorTable.Inject(builder, classObj, UhtCodeGeneratorInjectionLocation.GeneratedMacro)
2047 Возвращает builder
```

<a id="sym-17423"></a>

## AppendForwardDeclarationWithNamespace

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 2050 · method

```
AppendForwardDeclarationWithNamespace(StringBuilder builder, UhtField field)
```

AST · строки 2050–2053

```
2052 Возвращает field.Namespace.AppendSingleLine(builder, (builder) => builder.AppendForwardDeclaration(field))
```

<a id="sym-17424"></a>

## IsFullEnumName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 2056 · method

```
IsFullEnumName(string inEnumName)
```

AST · строки 2056–2059

```
2058 Возвращает inEnumName.Contains("::", StringComparison.Ordinal)
```

<a id="sym-17425"></a>

## GenerateEnumPrefix

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 2061 · method

```
GenerateEnumPrefix(UhtEnum enumObj)
```

AST · строки 2061–2110

```
2063 Объявляет — StringView prefix = new();
2064 Если enumObj.EnumValues.Count > 0
2066   Записывает в prefix значение enumObj.EnumValues[0].Name
2071   Цикл — for (int nameIdx = 1; nameIdx < enumObj.EnumValues.Count; ++nameIdx)
2073     Объявляет — StringView enumItemName = enumObj.EnumValues[nameIdx].Name;
2076     Объявляет — int prefixIdx = 0;
2077     Цикл с условием — while (prefixIdx < prefix.Length && prefixIdx < enumItemName.Length && prefix.Span[prefixIdx] == enumItemName.Span[prefixIdx])
2079       Операция — prefixIdx++
2083     Записывает в prefix значение new StringView(prefix, 0, prefixIdx)
2087   Объявляет — int underscoreIdx = prefix.Span.LastIndexOf('_');
2090   Если underscoreIdx > 0
2092     Записывает в prefix значение new StringView(prefix, 0, underscoreIdx)
2095   Иначе
2099     Записывает в prefix значение new StringView()
2105 Если prefix.Length == 0
2107   Записывает в prefix значение enumObj.EngineName
2109 Возвращает prefix
```

<a id="sym-17426"></a>

## GenerateFullEnumName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 2112 · method

```
GenerateFullEnumName(UhtEnum enumObj, string inEnumName)
```

AST · строки 2112–2119

```
2114 Если enumObj.CppForm == UhtEnumCppForm.Regular || IsFullEnumName(inEnumName)
2116   Возвращает inEnumName
2118 Возвращает $"{enumObj.EngineName}::{inEnumName}"
```

<a id="sym-17427"></a>

## EnumHasExistingMax

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 2121 · method

```
EnumHasExistingMax(UhtEnum enumObj)
```

AST · строки 2121–2134

```
2123 Если enumObj.GetIndexByName(GenerateFullEnumName(enumObj, "MAX")) != -1
2125   Возвращает true
2128 Объявляет — string maxEnumItem = GenerateFullEnumName(enumObj, GenerateEnumPrefix(enumObj).ToString() + "_MAX");
2129 Если enumObj.GetIndexByName(maxEnumItem) != -1
2131   Возвращает true
2133 Возвращает false
```

<a id="sym-17428"></a>

## GetMaxEnumValue

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 2136 · method

```
GetMaxEnumValue(UhtEnum enumObj)
```

AST · строки 2136–2154

```
2138 Если enumObj.EnumValues.Count == 0
2140   Возвращает 0
2143 Объявляет — long maxValue = enumObj.EnumValues[0].Value;
2144 Цикл — for (int i = 1; i < enumObj.EnumValues.Count; ++i)
2146   Объявляет — long currentValue = enumObj.EnumValues[i].Value;
2147   Если currentValue > maxValue
2149     Записывает в maxValue значение currentValue
2153 Возвращает maxValue
```

<a id="sym-17429"></a>

## EnumerateReplicatedProperties

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtHeaderCodeGeneratorHFile.cs, строка 2160 · method

```
EnumerateReplicatedProperties(this UhtClass classObj, bool includeSuper)
```

AST · строки 2160–2177

```
2162 Если includeSuper && classObj.SuperClass != null
2164   Перебор — foreach (UhtProperty property in classObj.SuperClass.EnumerateReplicatedProperties(true))
2166     Передаёт управление итератору — yield return property;
2170 Перебор — foreach (UhtProperty property in classObj.Properties)
2172   Если property.PropertyFlags.HasAnyFlags(EPropertyFlags.Net)
2174     Передаёт управление итератору — yield return property;
```

<a id="sym-17430"></a>

## UhtMacroBlockEmitter

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroBlockEmitter.cs, строка 15 · method

```
UhtMacroBlockEmitter(StringBuilder builder, UhtDefineScope initialState)
```

Границы Ctags · строки 15–19

```
17 Записывает в _builder значение builder
18 Вызывает Set(initialState)
```

<a id="sym-17431"></a>

## Set

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroBlockEmitter.cs, строка 25 · method

```
Set(UhtDefineScope defineScope)
```

AST · строки 25–46

```
27 Если defineScope == UhtDefineScope.Invalid
29   Записывает в defineScope значение UhtDefineScope.None
31 Если _current == defineScope
33   Завершает вызов без значения
35 Вызывает _builder.AppendEndIfPreprocessor(_current)
36 Если defineScope != UhtDefineScope.None
38   Вызывает _builder.AppendIfPreprocessor(defineScope)
39   Записывает в _open значение true
42 Иначе
43   Записывает в _open значение false
45 Записывает в _current значение defineScope
```

<a id="sym-17432"></a>

## SetElse

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroBlockEmitter.cs, строка 55 · method

```
SetElse(UhtDefineScope defineScope)
```

AST · строки 55–80

```
57 Если defineScope == UhtDefineScope.Invalid
59   Записывает в defineScope значение UhtDefineScope.None
61 Если _current == defineScope
63   Завершает вызов без значения
65 Если _current == UhtDefineScope.None
67   Вызывает _builder.AppendIfPreprocessor(defineScope)
69 Иначе
69   Если defineScope == UhtDefineScope.None
71     Вызывает _builder.AppendElsePreprocessor(_current)
74   Иначе
75     Вызывает _builder.AppendElseIfPreprocessor(defineScope)
78 Записывает в _current значение defineScope
79 Записывает в _open значение true
```

<a id="sym-17433"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroBlockEmitter.cs, строка 82 · method

```
Dispose()
```

AST · строки 82–89

```
84 Если _open
86   Вызывает _builder.AppendLine("#endif")
87   Записывает в _open значение false
```

<a id="sym-17434"></a>

## UhtConditionalMacroBlock

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroBlockEmitter.cs, строка 103 · method

```
UhtConditionalMacroBlock(StringBuilder builder, string macroName, bool isEnabled)
```

Границы Ctags · строки 103–112

```
105 Записывает в _builder значение builder
106 Записывает в _macroName значение macroName
107 Записывает в _enabled значение isEnabled
108 Если isEnabled
110   Вызывает _builder.Append($"#if {_macroName}\r\n")
```

<a id="sym-17435"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroBlockEmitter.cs, строка 114 · method

```
Dispose()
```

AST · строки 114–121

```
116 Если _enabled
118   Вызывает _builder.Append($"#endif // {_macroName}\r\n")
119   Записывает в _enabled значение false
```

<a id="sym-17436"></a>

## UhtMacroCreator

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroCreator.cs, строка 15 · method

```
UhtMacroCreator(StringBuilder builder, UhtHeaderCodeGenerator generator, int lineNumber, string macroSuffix)
```

Границы Ctags · строки 15–20

```
17 Вызывает builder.Append("#define ").AppendMacroName(generator.FileId, lineNumber, macroSuffix).Append(" \\\r\n")
18 Записывает в _builder значение builder
19 Записывает в _startingLength значение builder.Length
```

<a id="sym-17437"></a>

## UhtMacroCreator

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroCreator.cs, строка 22 · method

```
UhtMacroCreator(StringBuilder builder, UhtHeaderCodeGenerator generator, UhtType type, string macroSuffix)
```

Границы Ctags · строки 22–27

```
24 Вызывает builder.Append("#define ").AppendMacroName(generator.FileId, type.GetMacroLineNumber(), macroSuffix).Append(" \\\r\n")
25 Записывает в _builder значение builder
26 Записывает в _startingLength значение builder.Length
```

<a id="sym-17438"></a>

## UhtMacroCreator

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroCreator.cs, строка 29 · method

```
UhtMacroCreator(StringBuilder builder, UhtHeaderCodeGenerator generator, UhtType type, string macroSuffix, UhtDefineScope defineScope = UhtDefineScope.None, bool includeSuffix = true)
```

Границы Ctags · строки 29–34

```
31 Вызывает builder.Append("#define ").AppendMacroName(generator.FileId, type.GetMacroLineNumber(), macroSuffix, defineScope, includeSuffix).Append(" \\\r\n")
32 Записывает в _builder значение builder
33 Записывает в _startingLength значение builder.Length
```

<a id="sym-17439"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtMacroCreator.cs, строка 36 · method

```
Dispose()
```

AST · строки 36–57

```
38 Объявляет — int finalLength = _builder.Length;
39 Если finalLength < 4 || _builder[finalLength - 4] != ' ' || _builder[finalLength - 3] != '\\' || _builder[finalLength - 2] != '\r' || _builder[finalLength - 1] != '\n'
45   Выбрасывает исключение — throw new UhtException("Macro line must end in ' \\\\\\r\\n'");
48 Обновляет _builder.Length операцией -= с 4
49 Если finalLength == _startingLength
51   Вызывает _builder.Append("\r\n")
54 Иначе
55   Вызывает _builder.Append("\r\n\r\n\r\n")
```

<a id="sym-17440"></a>

## UhtPackageCodeGenerator

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 36 · method

```
UhtPackageCodeGenerator(UhtCodeGenerator codeGenerator, UhtModule module)
```

Границы Ctags · строки 36–40

```
38 Записывает в CodeGenerator значение codeGenerator
39 Записывает в Module значение module
```

<a id="sym-17441"></a>

## GetModuleIndex

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 59 · method

```
GetModuleIndex(UhtModule otherModule)
```

AST · строки 59–73

```
61 Если Module.Linking == null
63   Выбрасывает исключение — throw new UhtIceException("Cannot link modules before link indices have been assigned by UhtSession");
65 Если Module.Linking.ReferencedModules.TryGetValue(otherModule, out int value)
67   Возвращает value
70 Иначе
71   Выбрасывает исключение — throw new UhtIceException($"Module {otherModule.ShortName} was not discovered by reference collection from module {Module.ShortName}, so objects in it cannot be linked");
```

<a id="sym-17442"></a>

## GetObjectIndex

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 76 · method

```
GetObjectIndex(UhtObject obj)
```

AST · строки 76–90

```
78 Если obj.Module.Linking == null
80   Выбрасывает исключение — throw new UhtIceException("Cannot link modules before link indices have been assigned by UhtSession");
82 Если obj.Module.Linking.LinkableObjects.TryGetValue(obj, out int value)
84   Возвращает value
87 Иначе
88   Выбрасывает исключение — throw new UhtIceException($"Object {obj.FullName} is not linkable from module {obj.Module.ShortName}");
```

<a id="sym-17443"></a>

## GetExternalDecl

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 98 · method

```
GetExternalDecl(UhtObject obj, UhtSingletonType type)
```

AST · строки 98–101

```
100 Возвращает CodeGenerator.GetExternalDecl(obj, type)
```

<a id="sym-17444"></a>

## GetExternalDecl

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 109 · method

```
GetExternalDecl(int objectIndex, UhtSingletonType type)
```

AST · строки 109–112

```
111 Возвращает CodeGenerator.GetExternalDecl(objectIndex, type)
```

<a id="sym-17445"></a>

## IsDelegateFunction

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 119 · method

```
IsDelegateFunction(UhtField field)
```

AST · строки 119–126

```
121 Если field is UhtFunction function
123   Возвращает function.FunctionType.IsDelegate()
125 Возвращает false
```

<a id="sym-17446"></a>

## AppendSingletonRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 143 · method

```
AppendSingletonRef(this StringBuilder builder, IUhtSingletonNameProvider provider, UhtObject? obj, UhtSingletonType singletonType)
```

AST · строки 143–151

```
145 Если obj == null
147   Возвращает builder.Append("nullptr")
149 Возвращает builder.Append(singletonType == UhtSingletonType.ConstInit ? '&' : null) .Append(provider.GetSingletonName(obj, singletonType))
```

<a id="sym-17447"></a>

## AppendConstInitSingletonRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 160 · method

```
AppendConstInitSingletonRef(this StringBuilder builder, IUhtSingletonNameProvider provider, UhtObject? obj)
```

AST · строки 160–163

```
162 Возвращает builder.AppendSingletonRef(provider, obj, UhtSingletonType.ConstInit)
```

<a id="sym-17448"></a>

## AppendLinkingMacros

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 165 · method

```
AppendLinkingMacros(this StringBuilder builder, UhtSession session, IEnumerable<UhtModule> modules)
```

AST · строки 165–188

```
167 Если modules.Any() && session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
169   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", session.IsUsingMultipleCompiledInObjectFormats);
170   Объявляет — UhtModule[] modulesSorted = [.. modules.OrderBy(x => x.ShortName)];
172   Вызывает builder.AppendLine("// Monolithic linking macros")
173   Вызывает builder.AppendLine("#if IS_MONOLITHIC")
174   Перебор — foreach (UhtModule otherModule in modulesSorted)
176     Вызывает builder.AppendLine($"#define UHT_LINK_{otherModule.ShortName}(MODULE_INDEX, OBJECT_INDEX, POINTER) POINTER")
179   Вызывает builder.AppendLine("// Modular linking macros")
180   Вызывает builder.AppendLine("#else // IS_MONOLITHIC")
181   Перебор — foreach (UhtModule otherModule in modulesSorted)
183     Вызывает builder.AppendLine($"#define UHT_LINK_{otherModule.ShortName}(MODULE_INDEX, OBJECT_INDEX, POINTER) UE::CodeGen::ConstInit::FCompiledInObjectReference{{ MODULE_INDEX, OBJECT_INDEX }}")
185   Вызывает builder.AppendLine("#endif // IS_MONOLITHIC")
187 Возвращает builder
```

<a id="sym-17449"></a>

## AppendLinkingMacrosUndef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGenerator.cs, строка 190 · method

```
AppendLinkingMacrosUndef(this StringBuilder builder, UhtSession session, IEnumerable<UhtModule> modules)
```

AST · строки 190–202

```
192 Если modules.Any() && session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
194   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", session.IsUsingMultipleCompiledInObjectFormats);
195   Объявляет — UhtModule[] modulesSorted = [.. modules.OrderBy(x => x.ShortName)];
196   Перебор — foreach (UhtModule otherModule in modulesSorted)
198     Вызывает builder.AppendLine($"#undef UHT_LINK_{otherModule.ShortName}")
201 Возвращает builder
```

<a id="sym-17450"></a>

## UhtPackageCodeGeneratorCppFile

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGeneratorCppFile.cs, строка 23 · method

```
UhtPackageCodeGeneratorCppFile(UhtCodeGenerator codeGenerator, UhtModule module)
```

Границы Ctags · строки 23–26

```
25 Пустое тело функции.
```

<a id="sym-17451"></a>

## Generate

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGeneratorCppFile.cs, строка 33 · method

```
Generate(IUhtExportFactory factory, List<UhtHeaderFile> packageSortedHeaders)
```

AST · строки 33–376

```
36 Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Big);
37 Объявляет — StringBuilder builder = borrower.StringBuilder;
40 Объявляет — List<UhtField> singletons = [];
41 Объявляет — StringBuilder declarations = new();
42 Объявляет — IoHash bodiesHash = IoHash.Zero;
43 Перебор — foreach (UhtHeaderFile headerFile in packageSortedHeaders)
45   Объявляет — ref UhtCodeGenerator.HeaderInfo headerInfo = ref HeaderInfos[headerFile.HeaderFileTypeIndex];
46   Объявляет — IReadOnlyList<string> sorted = headerFile.References.Declaration.GetSortedReferences( (objectIndex, type) => type switch { UhtSingletonType.Registered or UhtSingletonType.Unregistered => GetExternalDecl(objectIndex, type), _ => null });
52   Перебор — foreach (string declaration in sorted)
54     Вызывает declarations.Append(declaration)
57   Вызывает singletons.AddRange(headerFile.References.Singletons)
59   Объявляет — IoHash bodyHash = HeaderInfos[headerFile.HeaderFileTypeIndex].BodyHash;
60   Если bodiesHash == IoHash.Zero
63     Записывает в bodiesHash значение bodyHash
66   Иначе
67     Записывает в bodiesHash значение IoHash.Combine(bodyHash, bodiesHash)
72 Если declarations.Length == 0
74   Если SaveExportedHeaders
77     Вызывает System.IO.Directory.CreateDirectory(Module.Module.OutputDirectory)
79   Завершает вызов без значения
81 Объявляет — IoHash declarationsHash = IoHash.Compute(declarations.ToString());
83 Вызывает singletons.Sort((lhs, rhs) => { bool lhsIsDel = IsDelegateFunction(lhs); bool rhsIsDel = IsDelegateFunction(rhs); if (lhsIsDel != rhsIsDel) { return !lhsIsDel ? -1 : 1; } return StringComparerUE.OrdinalIgnoreCase.Compare( ObjectInfos[lhs.ObjectTypeIndex].RegisteredSingletonName, ObjectInfos[rhs.ObjectTypeIndex].RegisteredSingletonName); })
96 Вызывает builder.Append(HeaderCopyright)
97 Вызывает builder.Append(RequiredCPPIncludes)
98 Если Module.Module.HasVerse
100   Вызывает builder.Append("#include \"VerseInteropMacros.h\"\r\n")
102 Вызывает builder.Append(DisableDeprecationWarnings).Append("\r\n")
103 Вызывает builder.Append("void EmptyLinkFunctionForGeneratedCode").Append(Module.ShortName).Append("_init() {}\r\n")
105 Если !Session.IsUsingMultipleCompiledInObjectFormats
107   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
109     Вызывает builder.AppendLine("static_assert(UE_WITH_CONSTINIT_UOBJECT, \"This generated code can only be compiled with UE_WITH_CONSTINIT_OBJECT\");")
111   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
113     Вызывает builder.AppendLine("static_assert(!UE_WITH_CONSTINIT_UOBJECT, \"This generated code can only be compiled with !UE_WITH_CONSTINIT_OBJECT\");")
117 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
119   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
120   Вызывает builder.Append(GetExternalDecl(Session.UPackage, UhtSingletonType.ConstInit))
123 Если Session.IncludeDebugOutput
125   Вызывает builder.Append("#if 0\r\n")
126   Перебор — foreach (UhtHeaderFile headerFile in packageSortedHeaders)
128     Вызывает builder.Append('\t').Append(headerFile.FilePath).Append("\r\n")
130   Вызывает builder.Append(declarations)
131   Вызывает builder.Append("#endif\r\n")
134 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
136   Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
137   Перебор — foreach (UhtObject obj in singletons)
139     Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.Registered))
143 Объявляет — List<UhtObject> linkableObjectsOrdered = [.. Module.Linking!.LinkableObjects .Select((int order, UhtObject obj) (p) => (p.Value, p.Key)) .OrderBy(p => p.order) .Select(p => p.obj)];
148 Объявляет — List<UhtPartial> partials = Module.Packages.SelectMany(p => p.Children.OfType<UhtPartial>().Where(o => o.AlternateObject is null)).ToList();
150 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
152   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
153   Перебор — foreach (UhtObject obj in singletons)
155     Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.ConstInit))
157   Перебор — foreach ((UhtObject obj, int index) in Module.Linking!.LinkableObjects)
159     Вызывает builder.Append(GetExternalDecl(obj, UhtSingletonType.ConstInit))
162   Перебор — foreach (UhtPartial partial in partials)
164     Вызывает builder.Append(GetExternalDecl(partial, UhtSingletonType.ConstInit))
167   Вызывает builder.AppendLine($$"""
						extern {{Module.Api}}UObject* const {{ModuleLinkableObjects(Module)}}[{{linkableObjectsOrdered.Count}}] = 
						{
						""")
171   Перебор — foreach (UhtObject obj in linkableObjectsOrdered)
173     Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, obj.DefineScope);
174     Вызывает builder.AppendLine($"\t{SingletonRef(this, obj, UhtSingletonType.ConstInit)}, ")
175     Если obj.DefineScope != UhtDefineScope.None
177       Вызывает macroBlockEmitter.SetElse(UhtDefineScope.None)
178       Вызывает builder.AppendLine("\tnullptr, ")
181   Вызывает builder.AppendLine($$"""
						};	

						""")
186   Если partials.Count != 0
188     Вызывает builder.AppendLine($$"""
							extern UE::CoreUObject::Private::FPartialClass* const Z_Partials_{{Module.ShortName}}[{{partials.Count}}] = 
							{
							""")
192     Перебор — foreach (UhtPartial partial in partials)
194       Объявляет — using UhtMacroBlockEmitter macroBlockEmitter = new(builder, partial.DefineScope);
195       Вызывает builder.AppendLine($"\t{SingletonRef(this, partial, UhtSingletonType.ConstInit)}, ")
196       Если partial.DefineScope != UhtDefineScope.None
198         Вызывает macroBlockEmitter.SetElse(UhtDefineScope.None)
199         Вызывает builder.AppendLine("\tnullptr, ")
202     Вызывает builder.AppendLine($$"""
							};	

							""")
208   Объявляет — List<UhtModule> orderedLinkedModules = [.. Module.Linking!.ReferencedModules .Select((int Index, UhtModule M) (p) => (p.Value, p.Key)) .OrderBy(p => p.Index) .Select(p => p.M) ];
213   Если orderedLinkedModules.Count > 0
215     Вызывает builder.AppendLine("// Linkable object arrays from other modules")
216     Вызывает builder.AppendLine("#if !IS_MONOLITHIC")
217     Перебор — foreach (UhtModule otherModule in orderedLinkedModules)
219       Вызывает builder.AppendLine($"extern {otherModule.Api}UObject* const {ModuleLinkableObjects(otherModule)}[{otherModule.Linking!.LinkableObjects.Count}];")
222     Вызывает builder.AppendLine($$"""
							const TConstArrayView<UObject* const> {{ModuleLinkedModules(Module)}}[{{orderedLinkedModules.Count}}] = 
							{
							""")
226     Перебор — foreach (UhtModule module in orderedLinkedModules)
228       Вызывает builder.AppendLine($"\tMakeArrayView({ModuleLinkableObjects(module)}, {module.Linking!.LinkableObjects.Count}), ")
230     Вызывает builder.AppendLine($$"""
							};	

							""")
234     Вызывает builder.AppendLine("#endif // !IS_MONOLITHIC")
238 Вызывает builder.AppendLinkingMacros(Session, Module.Linking!.ReferencedModules.Keys)
240 Перебор — foreach (UhtPackage package in Module.Packages)
242   Объявляет — string strippedName = PackageInfos[package.PackageTypeIndex].StrippedName;
243   Объявляет — string singletonName = GetSingletonName(package, UhtSingletonType.Registered);
244   Объявляет — UhtUsedDefineScopes<UhtField> packageSingletons = new([.. singletons.Where(x => x.Package == package)]);
245   Объявляет — EPackageFlags flags = package.PackageFlags & (EPackageFlags.ClientOptional | EPackageFlags.ServerSideOnly | EPackageFlags.EditorOnly | EPackageFlags.Developer | EPackageFlags.UncookedOnly);
248   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
250     Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
251     Вызывает builder.Append($"constinit UPackage {GetSingletonName(package, UhtSingletonType.ConstInit)}( \r\n") .Append("\tUE::CodeGen::ConstInit::FPackageParams{\r\n") .Append("\t\t.Object = UE::CodeGen::ConstInit::FObjectParams{\r\n") .Append("\t\t\t.Flags = RF_Public,\r\n") .Append($"\t\t\t.Class = {ConstInitSingletonRef(this, Session.UPackage)},\r\n") .Append("\t\t\t.NameUTF8 = UTF8TEXT(").AppendUTF8LiteralString(package.SourceName).Append("),\r\n") .Append("\t\t\t.Outer = nullptr,\r\n") .Append("\t\t},\r\n") .Append($"\t\t.Flags = EPackageFlags(PKG_CompiledIn | 0x{(uint)flags:X8}),\r\n") .Append($"\t\tIF_WITH_METADATA(.MetaData = ").AppendMetaDataArrayView(package.MetaData, UhtNames.TypeId, 0, ",)\r\n") .Append($"\t\t.BodiesHash = 0x{(uint)bodiesHash:X8},\r\n") .Append($"\t\t.DeclarationsHash = 0x{(uint)declarationsHash:X8},\r\n") .Append("});\r\n") .Append("\r\n")
267   Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.Params)
269     Объявляет — using UhtConditionalMacroBlock block = new(builder, "!UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
270     Вызывает builder.Append("\tstatic FPackageRegistrationInfo Z_Registration_Info_UPackage_").Append(strippedName).Append(";\r\n") .Append($"\tFORCENOINLINE UPackage* {singletonName}(ETypeConstructPhase)\r\n") .Append("\t{\r\n") .Append($"\t\tif (!Z_Registration_Info_UPackage_{strippedName}.OuterSingleton)\r\n") .Append("\t\t{\r\n")
276     Вызывает builder.AppendInstances(packageSingletons, builder => builder.Append("\t\tstatic FTypeConstructFunc* SingletonFuncArray[] = {\r\n"), (builder, fieldObj) => builder.Append($"\t\t\t(FTypeConstructFunc*)").Append(ObjectInfos[fieldObj.ObjectTypeIndex].RegisteredSingletonName).Append(",\r\n"), builder => builder.Append("\t\t};\r\n"))
281     Вызывает builder.Append("\t\tstatic const UECodeGen_Private::FPackageParams PackageParams = {\r\n")
282     Вызывает builder.Append("\t\t\t").AppendUTF8LiteralString(package.SourceName).Append(",\r\n")
283     Вызывает builder.AppendArrayPtrLine(packageSingletons, UhtNames.SingletonFuncArrayId, 3, ",\r\n")
284     Вызывает builder.AppendArrayCountLine(packageSingletons, UhtNames.SingletonFuncArrayId, 3, ",\r\n")
285     Вызывает builder.Append("\t\t\tPKG_CompiledIn | ").Append($"0x{(uint)flags:X8}").Append(",\r\n")
286     Вызывает builder.Append("\t\t\t").Append($"0x{(uint)bodiesHash:X8}").Append(",\r\n")
287     Вызывает builder.Append("\t\t\t").Append($"0x{(uint)declarationsHash:X8}").Append(",\r\n")
288     Вызывает builder.Append("\t\t\t").AppendMetaDataParams(package, UhtNames.TypeId).Append("\r\n")
289     Вызывает builder.Append("\t\t};\r\n")
290     Вызывает builder.Append("\t\tUECodeGen_Private::ConstructUPackage(Z_Registration_Info_UPackage_").Append(strippedName).Append(".OuterSingleton, PackageParams);\r\n")
291     Вызывает builder.Append("\t}\r\n")
292     Вызывает builder.Append("\treturn Z_Registration_Info_UPackage_").Append(strippedName).Append(".OuterSingleton;\r\n")
293     Вызывает builder.Append("}\r\n")
296     Вызывает builder.Append("static FRegisterCompiledInInfo Z_CompiledInDeferPackage_UPackage_").Append(strippedName).Append('(').Append(singletonName) .Append(", TEXT(\"").Append(package.SourceName).Append("\"), Z_Registration_Info_UPackage_").Append(strippedName).Append(", CONSTRUCT_RELOAD_VERSION_INFO(FPackageReloadVersionInfo, ") .Append($"0x{(uint)bodiesHash:X8}, 0x{(uint)declarationsHash:X8}").Append("));\r\n")
303 Если Session.IsUsingCompiledInObjectFormat(UhtCompiledInObjectFormat.ConstInit)
305   Объявляет — using UhtConditionalMacroBlock block = new(builder, "UE_WITH_CONSTINIT_UOBJECT", Session.IsUsingMultipleCompiledInObjectFormats);
307   Вызывает builder.AppendLine($"static UPackage* const Z_Packages_{Module.ShortName}[] = {{")
308   Перебор — foreach (UhtPackage package in Module.Packages)
310     Вызывает builder.AppendLine($"\t{SingletonRef(this, package, UhtSingletonType.ConstInit)}, ")
312   Вызывает builder.AppendLine($"}};")
315   Записывает в (int classesStart, int classesEnd) значение GetTypeRange<UhtClass>(linkableObjectsOrdered.AsReadOnly(), 0)
316   Записывает в (int structsStart, int structsEnd) значение GetTypeRange<UhtScriptStruct>(linkableObjectsOrdered.AsReadOnly(), classesEnd)
317   Записывает в (int enumsStart, int enumsEnd) значение GetTypeRange<UhtEnum>(linkableObjectsOrdered.AsReadOnly(), structsEnd)
318   Объявляет — int othersStart = enumsEnd;
319   Вызывает builder.AppendLine($$"""
						static FRegisterCompiledInObjects Z_Register_Module{{Module.ShortName}}{ {
						#if !IS_MONOLITHIC
							.LinkedModules = {{ModuleLinkedModules(Module)}},
							.LinkableObjects = MakeConstArrayView({{ModuleLinkableObjects(Module)}}),
						#endif // !IS_MONOLITHIC
							.Packages = MakeConstArrayView(Z_Packages_{{Module.ShortName}}),
							.Classes = MakeConstArrayView({{ModuleLinkableObjects(Module)}}).Mid({{classesStart}}, {{classesEnd - classesStart}}),
							.Structs = MakeConstArrayView({{ModuleLinkableObjects(Module)}}).Mid({{structsStart}}, {{structsEnd - structsStart}}),
							.Enums = MakeConstArrayView({{ModuleLinkableObjects(Module)}}).Mid({{enumsStart}}, {{enumsEnd - enumsStart}}),
							.Others = MakeConstArrayView({{ModuleLinkableObjects(Module)}}).RightChop({{othersStart}}),
						""")
331   Если partials.Count > 0
333     Вызывает builder.Append($"\t.Partials = MakeConstArrayView(Z_Partials_{Module.ShortName}),\r\n")
335   Вызывает builder.AppendLine("} };")
339 Если Module.Module.HasVerse
341   Вызывает builder.Append($"namespace {VniModuleStatics(Module)}\r\n")
342   Вызывает builder.Append("{\r\n")
343   Если Module.Module.VerseDependencies.Count > 0
345     Вызывает builder.Append("\tconst FVniPackageName Dependencies[] = {\r\n")
346     Перебор — foreach (string dependency in Module.Module.VerseDependencies)
348       Вызывает builder.Append($"\t\t{GetVniPackageName(dependency)},\r\n")
350     Вызывает builder.Append("\t};\r\n")
352   Вызывает builder.Append($"\tconst FVniPackageName Name = {GetVniPackageName(Module.Module.VersePackageName)};\r\n")
353   Вызывает builder.Append("\tV_DEFINE_CPP_MODULE_REGISTRAR(\r\n")
354   Вызывает builder.Append("\t\tUHT,\r\n")
355   Вызывает builder.Append($"\t\t{Module.Module.Name},\r\n")
356   Вызывает builder.Append("\t\tName,\r\n")
357   Вызывает builder.Append($"\t\tTEXT(\"{Module.Module.VersePath}\"),\r\n")
358   Вызывает builder.Append($"\t\tEVerseScope::{Module.Module.VerseScope},\r\n")
359   Вызывает builder.Append($"\t\tTEXT(\"{Module.Module.VerseDirectoryPath}\"),\r\n")
360   Вызывает builder.Append($"\t\t").Append(Module.Module.VerseDependencies.Count > 0 ? "Dependencies" : "nullptr").Append(",\r\n")
361   Вызывает builder.Append($"\t\t{Module.Module.VerseDependencies.Count},\r\n")
362   Вызывает builder.Append($"\t\tnullptr);\r\n")
363   Вызывает builder.Append("}\r\n")
366 Вызывает builder.AppendLinkingMacrosUndef(Session, Module.Linking!.ReferencedModules.Keys)
368 Вызывает builder.Append(EnableDeprecationWarnings).Append("\r\n")
370 Если SaveExportedHeaders
372   Объявляет — string cppFilePath = factory.MakePath(Module, ".init.gen.cpp");
373   Вызывает factory.CommitOutput(cppFilePath, builder)
```

<a id="sym-17452"></a>

## GetVniPackageName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGeneratorCppFile.cs, строка 378 · method

```
GetVniPackageName(ReadOnlySpan<char> packageName)
```

AST · строки 378–388

```
380 Объявляет — int slashIndex = packageName.IndexOf('/');
381 Если slashIndex == -1
383   Выбрасывает исключение — throw new UhtIceException("Verse package name expects a string containing a \"/\"");
385 Объявляет — ReadOnlySpan<char> mountPointName = packageName[..slashIndex];
386 Объявляет — ReadOnlySpan<char> cppModuleName = packageName[(slashIndex + 1)..];
387 Возвращает $"{{ TEXT(\"{mountPointName}\"), TEXT(\"{cppModuleName}\") }}"
```

<a id="sym-17453"></a>

## UhtPackageCodeGeneratorHFile

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGeneratorHFile.cs, строка 19 · method

```
UhtPackageCodeGeneratorHFile(UhtCodeGenerator codeGenerator, UhtModule module)
```

Границы Ctags · строки 19–22

```
21 Пустое тело функции.
```

<a id="sym-17454"></a>

## Generate

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtPackageCodeGeneratorHFile.cs, строка 29 · method

```
Generate(IUhtExportFactory factory, List<UhtHeaderFile> moduleSortedHeaders)
```

AST · строки 29–70

```
32 Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Big);
33 Объявляет — StringBuilder builder = borrower.StringBuilder;
35 Вызывает builder.Append(HeaderCopyright)
36 Вызывает builder.Append("#pragma once\r\n")
37 Вызывает builder.Append("\r\n")
38 Вызывает builder.Append("\r\n")
40 Объявляет — List<UhtHeaderFile> headerFiles = new(moduleSortedHeaders.Count + Module.Headers.Count);
41 Вызывает headerFiles.AddRange(moduleSortedHeaders)
43 Перебор — foreach (UhtHeaderFile headerFile in Module.Headers)
45   Если headerFile.HeaderFileType == UhtHeaderFileType.Classes
47     Вызывает headerFiles.Add(headerFile)
51 Объявляет — List<UhtHeaderFile> sortedHeaderFiles = [.. headerFiles.Distinct()];
52 Вызывает sortedHeaderFiles.Sort((x, y) => StringComparerUE.OrdinalIgnoreCase.Compare(x.FilePath, y.FilePath))
54 Перебор — foreach (UhtHeaderFile headerFile in sortedHeaderFiles)
56   Если headerFile.HeaderFileType == UhtHeaderFileType.Classes
58     Вызывает builder.Append("#include \"").Append(HeaderInfos[headerFile.HeaderFileTypeIndex].IncludePath).Append("\"\r\n")
62 Вызывает builder.Append("\r\n")
64 Если SaveExportedHeaders
66   Объявляет — string headerFilePath = factory.MakePath(Module, "Classes.h");
67   Вызывает factory.CommitOutput(headerFilePath, builder)
```

<a id="sym-17455"></a>

## AppendArgumentsName

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtRigVMStringBuilderExtensions.cs, строка 12 · method

```
AppendArgumentsName(this StringBuilder builder, UhtStruct structObj, UhtRigVMMethodInfo methodInfo)
```

AST · строки 12–15

```
14 Возвращает builder.Append("Arguments_").Append(structObj.SourceName).Append('_').Append(methodInfo.Name)
```

<a id="sym-17456"></a>

## AppendParameterNames

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtRigVMStringBuilderExtensions.cs, строка 17 · method

```
AppendParameterNames(this StringBuilder builder, IEnumerable<UhtRigVMParameter> parameters, bool leadingSeparator = false, string separator = ", ", bool castName = false, bool includeEditorOnly = false)
```

AST · строки 17–35

```
20 Объявляет — bool emitSeparator = leadingSeparator;
21 Перебор — foreach (UhtRigVMParameter parameter in parameters)
23   Если includeEditorOnly && !parameter.EditorOnly
25     Переходит к следующей итерации — continue;
27   Если emitSeparator
29     Вызывает builder.Append(separator)
31   Записывает в emitSeparator значение true
32   Вызывает builder.Append(parameter.NameOriginal(castName))
34 Возвращает builder
```

<a id="sym-17457"></a>

## AppendTypeConstRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtRigVMStringBuilderExtensions.cs, строка 37 · method

```
AppendTypeConstRef(this StringBuilder builder, UhtRigVMParameter parameter, bool castType = false)
```

AST · строки 37–58

```
39 Вызывает builder.Append("const ")
40 Объявляет — string paramterType = parameter.TypeOriginal(castType);
41 Объявляет — ReadOnlySpan<char> parameterTypeSpan = paramterType.AsSpan();
42 Если parameterTypeSpan.EndsWith("&", StringComparison.Ordinal)
44   Записывает в parameterTypeSpan значение parameterTypeSpan[0..^1]
46 Вызывает builder.Append(parameterTypeSpan)
48 Если parameterTypeSpan.Length > 0
50   Объявляет — int namespaceEndIndex = parameterTypeSpan.LastIndexOf(':');
51   Объявляет — int firstTypeCharIndex = namespaceEndIndex >= 0 ? (namespaceEndIndex + 1) : 0;
52   Если parameterTypeSpan[firstTypeCharIndex] == 'T' || parameterTypeSpan[firstTypeCharIndex] == 'F'
54     Вызывает builder.Append('&')
57 Возвращает builder
```

<a id="sym-17458"></a>

## AppendTypeRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtRigVMStringBuilderExtensions.cs, строка 60 · method

```
AppendTypeRef(this StringBuilder builder, UhtRigVMParameter parameter, bool castType = false)
```

AST · строки 60–73

```
62 Объявляет — string paramterType = parameter.TypeOriginal(castType);
63 Объявляет — ReadOnlySpan<char> parameterTypeSpan = paramterType.AsSpan();
64 Если parameterTypeSpan.EndsWith("&", StringComparison.Ordinal)
66   Вызывает builder.Append(parameterTypeSpan)
69 Иначе
70   Вызывает builder.Append(parameterTypeSpan).Append('&')
72 Возвращает builder
```

<a id="sym-17459"></a>

## AppendTypeNoRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtRigVMStringBuilderExtensions.cs, строка 75 · method

```
AppendTypeNoRef(this StringBuilder builder, UhtRigVMParameter parameter, bool castType = false)
```

AST · строки 75–84

```
77 Объявляет — string paramterType = parameter.TypeOriginal(castType);
78 Объявляет — ReadOnlySpan<char> parameterTypeSpan = paramterType.AsSpan();
79 Если parameterTypeSpan.EndsWith("&", StringComparison.Ordinal)
81   Записывает в parameterTypeSpan значение parameterTypeSpan[0..^1]
83 Возвращает builder.Append(parameterTypeSpan)
```

<a id="sym-17460"></a>

## AppendTypeVariableRef

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtRigVMStringBuilderExtensions.cs, строка 86 · method

```
AppendTypeVariableRef(this StringBuilder builder, UhtRigVMParameter parameter, bool castType = false)
```

AST · строки 86–97

```
88 Если parameter.IsConst()
90   Вызывает builder.AppendTypeConstRef(parameter, castType)
93 Иначе
94   Вызывает builder.AppendTypeRef(parameter, castType)
96 Возвращает builder
```

<a id="sym-17461"></a>

## AppendParameterDecls

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtRigVMStringBuilderExtensions.cs, строка 99 · method

```
AppendParameterDecls(this StringBuilder builder, IEnumerable<UhtRigVMParameter> parameters, bool leadingSeparator = false, string separator = ", ", bool castType = false, bool castName = false, bool includeEditorOnly = false)
```

AST · строки 99–120

```
102 Объявляет — bool emitSeparator = leadingSeparator;
103 Перебор — foreach (UhtRigVMParameter parameter in parameters)
105   Если includeEditorOnly && !parameter.EditorOnly
107     Переходит к следующей итерации — continue;
109   Если emitSeparator
111     Вызывает builder.Append(separator)
113   Записывает в emitSeparator значение true
114   Вызывает builder .AppendTypeVariableRef(parameter, castType) .Append(' ') .Append(castName ? parameter.CastName : parameter.Name)
119 Возвращает builder
```

<a id="sym-17462"></a>

## UhtStaticsEmitter

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtStaticsEmitter.cs, строка 13 · method

```
UhtStaticsEmitter(StringBuilder builder, IUhtSingletonNameProvider provider, UhtObject obj)
```

Границы Ctags · строки 13–17

```
15 Записывает в _builder значение builder
16 Вызывает EmitMacro(provider.GetSingletonName(obj, UhtSingletonType.Statics))
```

<a id="sym-17463"></a>

## UhtStaticsEmitter

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtStaticsEmitter.cs, строка 19 · method

```
UhtStaticsEmitter(StringBuilder builder, string definition)
```

Границы Ctags · строки 19–23

```
21 Записывает в _builder значение builder
22 Вызывает EmitMacro(definition)
```

<a id="sym-17464"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtStaticsEmitter.cs, строка 25 · method

```
Dispose()
```

AST · строки 25–28

```
27 Вызывает _builder.AppendLine("#undef UHT_STATICS")
```

<a id="sym-17465"></a>

## EmitMacro

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtStaticsEmitter.cs, строка 30 · method

```
EmitMacro(string definition)
```

AST · строки 30–38

```
32 Вызывает _builder.AppendLine($$"""
				#ifdef UHT_STATICS
				#error UHT_STATICS already defined
				#endif
				#define UHT_STATICS {{definition}}
				""")
```

<a id="sym-17466"></a>

## UhtUsedDefineScopes

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 60 · method

```
UhtUsedDefineScopes()
```

Границы Ctags · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-17467"></a>

## UhtUsedDefineScopes

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 68 · method

```
UhtUsedDefineScopes(IEnumerable<T> instances)
```

Границы Ctags · строки 68–71

```
70 Вызывает AddRange(instances)
```

<a id="sym-17468"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 77 · method

```
Add(T instance)
```

AST · строки 77–92

```
79 Объявляет — UhtDefineScope defineScope = instance.DefineScope;
80 Если _first
82   Записывает в _soleScope значение defineScope
83   Записывает в _first значение false
85 Иначе
85   Если _soleScope != UhtDefineScope.Invalid && _soleScope != defineScope
87     Записывает в _soleScope значение UhtDefineScope.Invalid
89 Обновляет _allScopes операцией |= с defineScope
90 Обновляет _present операцией |= с ScopeToMask(defineScope)
91 Вызывает Instances.Add(instance)
```

<a id="sym-17469"></a>

## AddRange

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 98 · method

```
AddRange(IEnumerable<T> instances)
```

AST · строки 98–104

```
100 Перебор — foreach (T instance in instances)
102   Вызывает Add(instance)
```

<a id="sym-17470"></a>

## HasScope

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 111 · method

```
HasScope(UhtDefineScope defineScope)
```

AST · строки 111–114

```
113 Возвращает (_present & ScopeToMask(defineScope)) != 0
```

<a id="sym-17471"></a>

## OrderByDefineScope

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 119 · method

```
OrderByDefineScope()
```

AST · строки 119–122

```
121 Вызывает Instances.SortBy(x => x.DefineScope)
```

<a id="sym-17472"></a>

## EnumerateDefinedScopes

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 128 · method

```
EnumerateDefinedScopes()
```

AST · строки 128–138

```
130 Объявляет — ulong present = _present;
131 Цикл — for (int index = 0; present != 0; ++index, present >>= 1)
133   Если (present & 1) != 0
135     Передаёт управление итератору — yield return (UhtDefineScope)index;
```

<a id="sym-17473"></a>

## EnumerateDefinedScopesNoneAtEnd

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 144 · method

```
EnumerateDefinedScopesNoneAtEnd()
```

AST · строки 144–157

```
146 Объявляет — ulong present = _present >> 1;
147 Цикл — for (int index = 1; present != 0; ++index, present >>= 1)
149   Если (present & 1) != 0
151     Передаёт управление итератору — yield return (UhtDefineScope)index;
156 Передаёт управление итератору — yield return UhtDefineScope.None;
```

<a id="sym-17474"></a>

## ScopeToMask

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 159 · method

```
ScopeToMask(UhtDefineScope defineScope)
```

AST · строки 159–162

```
161 Возвращает (uint)1 << (int)defineScope
```

<a id="sym-17475"></a>

## UhtDefineScopeListBuilder

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 176 · method

```
UhtDefineScopeListBuilder(UhtDefineScope scope)
```

Границы Ctags · строки 176–180

```
178 Записывает в Head значение new UhtDefineScopeLink<T>(scope)
179 Вызывает _pending.Add(Head)
```

<a id="sym-17476"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 192 · method

```
Add(T inNext)
```

AST · строки 192–202

```
194 Перебор — foreach (UhtDefineScopeLink<T> link in _pending)
196   Вызывает link.Add(inNext)
198 Вызывает _pending.RemoveAll(x => x.IsComplete)
199 Объявляет — UhtDefineScopeLink<T> newLink = new(inNext.DefineScope);
200 Вызывает _pending.Add(newLink)
201 Возвращает newLink
```

<a id="sym-17477"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 205 · method

```
Dispose()
```

AST · строки 205–209

```
207 Вызывает Dispose(true)
208 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17478"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 214 · method

```
Dispose(bool disposing)
```

AST · строки 214–223

```
216 Если disposing
218   Перебор — foreach (UhtDefineScopeLink<T> link in _pending)
220     Вызывает link.Terminate()
```

<a id="sym-17479"></a>

## UhtDefineScopeLink

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 240 · method

```
UhtDefineScopeLink(UhtDefineScope thisScope)
```

Границы Ctags · строки 240–246

```
242 Записывает в _thisScope значение thisScope
243 Записывает в _completionMask значение ToCompletionMask(thisScope)
245 Обновляет _completionMask операцией |= с ToCompletionMask(UhtDefineScope.None)
```

<a id="sym-17480"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 256 · method

```
Add(T inNext)
```

AST · строки 256–270

```
258 Объявляет — uint addedMask = ToAddedMask(inNext.DefineScope);
259 Если (addedMask & _addedScopes) == 0
261   Обновляет _addedScopes операцией |= с addedMask
262   Вызывает _next.Add(inNext)
264   Объявляет — uint completionCandidateMask = ToCompletionMask(inNext.DefineScope);
265   Если (completionCandidateMask & _completionMask) != 0
267     Записывает в IsComplete значение true
```

<a id="sym-17481"></a>

## Terminate

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 276 · method

```
Terminate()
```

AST · строки 276–283

```
278 Если IsComplete
280   Выбрасывает исключение — throw new InvalidOperationException("Attemping to terminate an already-complete link. Such links should be removed from the pending list by the builder.");
282 Вызывает _next.Add(null)
```

<a id="sym-17482"></a>

## ToCompletionMask

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 315 · method

```
ToCompletionMask(UhtDefineScope scope)
```

AST · строки 315–319

```
318 Возвращает scope == UhtDefineScope.None ? 1 : (uint)scope << 1
```

<a id="sym-17483"></a>

## ToAddedMask

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 323 · method

```
ToAddedMask(UhtDefineScope scope)
```

AST · строки 323–331

```
330 Возвращает (uint)1 << (int)(scope | _thisScope)
```

<a id="sym-17484"></a>

## AppendScoped

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 363 · method

```
AppendScoped(this StringBuilder builder, UhtDefineScope defineScope, Action<StringBuilder> appendAction)
```

AST · строки 363–368

```
365 Объявляет — using UhtMacroBlockEmitter blockEmitter = new(builder, defineScope);
366 Вызывает appendAction(builder)
367 Возвращает builder
```

<a id="sym-17485"></a>

## AppendScopedMacro

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 397 · method

```
AppendScopedMacro(this StringBuilder builder, UhtDefineScope defineScope, UhtHeaderCodeGenerator generator, UhtType outerType, string macroSuffix, bool includeSuffix, Action<StringBuilder> appendAction)
```

AST · строки 397–430

```
400 Область использования — using (UhtMacroBlockEmitter blockEmitter = new(builder, defineScope))
402   Область использования — using (UhtMacroCreator macro = new(builder, generator, outerType, macroSuffix, defineScope, includeSuffix))
404     Вызывает appendAction(builder)
408   Если defineScope != UhtDefineScope.None
411     Если builder.Length > 4 && builder[^4] == '\r' && builder[^3] == '\n' && builder[^2] == '\r' && builder[^1] == '\n'
417       Обновляет builder.Length операцией -= с 4
420     Вызывает builder.AppendElsePreprocessor(defineScope)
421     Объявляет — using UhtMacroCreator macro = new(builder, generator, outerType, macroSuffix, defineScope, includeSuffix);
425 Если defineScope != UhtDefineScope.None
427   Вызывает builder.Append("\r\n\r\n")
429 Возвращает builder
```

<a id="sym-17486"></a>

## AppendScopeLink

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 792 · method

```
AppendScopeLink(this StringBuilder builder, UhtDefineScopeLink<UhtProperty>? link, int tabs, string? prefix, string? endl)
```

AST · строки 792–810

```
795 Если link is null
797   Возвращает builder.AppendTabs(tabs).Append(prefix).Append("nullptr").Append(endl)
800 Область использования — using (UhtMacroBlockEmitter blockEmitter = new(builder, link.InitialScope))
802   Перебор — foreach (UhtProperty? next in link.Next)
804     Вызывает blockEmitter.Set(next?.DefineScope ?? UhtDefineScope.None)
805     Вызывает builder.AppendTabs(tabs).Append(prefix)
806     Вызывает builder.AppendConstInitPtr(next, UhtNames.GetPropertyIdentifier(next), 0, endl)
809 Возвращает builder
```

<a id="sym-17487"></a>

## AppendScopeLink

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 822 · method

```
AppendScopeLink(this StringBuilder builder, UhtDefineScopeLink<UhtFunction>? link, IUhtPropertyMemberContext context, int tabs, string? prefix, string? endl)
```

AST · строки 822–840

```
825 Если link is null
827   Возвращает builder.AppendTabs(tabs).Append(prefix).Append("nullptr").Append(endl)
830 Область использования — using (UhtMacroBlockEmitter blockEmitter = new(builder, link.InitialScope))
832   Перебор — foreach (UhtFunction? next in link.Next)
834     Вызывает blockEmitter.SetElse(next?.DefineScope ?? UhtDefineScope.None)
835     Вызывает builder.AppendTabs(tabs).Append(prefix)
836     Вызывает builder.AppendConstInitSingletonRef(context, next).Append(endl)
839 Возвращает builder
```

<a id="sym-17488"></a>

## AppendIfPreprocessor

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 848 · method

```
AppendIfPreprocessor(this StringBuilder builder, UhtDefineScope defineScope)
```

AST · строки 848–855

```
850 Если defineScope != UhtDefineScope.None && defineScope != UhtDefineScope.Invalid
852   Вызывает builder.Append("#if ").AppendScopeExpression(defineScope).Append("\r\n")
854 Возвращает builder
```

<a id="sym-17489"></a>

## AppendElsePreprocessor

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 863 · method

```
AppendElsePreprocessor(this StringBuilder builder, UhtDefineScope defineScope)
```

AST · строки 863–870

```
865 Если defineScope != UhtDefineScope.None && defineScope != UhtDefineScope.Invalid
867   Вызывает builder.Append("#else // ").AppendScopeExpression(defineScope).Append("\r\n")
869 Возвращает builder
```

<a id="sym-17490"></a>

## AppendElseIfPreprocessor

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 878 · method

```
AppendElseIfPreprocessor(this StringBuilder builder, UhtDefineScope defineScope)
```

AST · строки 878–885

```
880 Если defineScope != UhtDefineScope.None && defineScope != UhtDefineScope.Invalid
882   Вызывает builder.Append("#elif ").AppendScopeExpression(defineScope).Append("\r\n")
884 Возвращает builder
```

<a id="sym-17491"></a>

## AppendEndIfPreprocessor

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 893 · method

```
AppendEndIfPreprocessor(this StringBuilder builder, UhtDefineScope defineScope)
```

AST · строки 893–900

```
895 Если defineScope != UhtDefineScope.None && defineScope != UhtDefineScope.Invalid
897   Вызывает builder.Append("#endif // ").AppendScopeExpression(defineScope).Append("\r\n")
899 Возвращает builder
```

<a id="sym-17492"></a>

## AppendScopeExpression

Source/Programs/Shared/EpicGames.UHT/Exporters/CodeGen/UhtUsedDefineScopes.cs, строка 908 · method

```
AppendScopeExpression(this StringBuilder builder, UhtDefineScope defineScope)
```

AST · строки 908–928

```
910 Если defineScope != UhtDefineScope.None && defineScope != UhtDefineScope.Invalid
912   Объявляет — int scopes = (int)defineScope;
913   Объявляет — bool needAnd = false;
914   Цикл — for (int mask = 1; mask <= scopes; mask <<= 1)
916     Если (mask & scopes) != 0
918       Если needAnd
920         Вызывает builder.Append(" && ")
922       Вызывает builder.Append(((UhtDefineScope)(mask & scopes)).GetCompilerDirective().GetCompilerDirectiveText())
923       Записывает в needAnd значение true
927 Возвращает builder
```

<a id="sym-17493"></a>

## JsonExporter

Source/Programs/Shared/EpicGames.UHT/Exporters/Json/UhtJsonExporter.cs, строка 18 · method

```
JsonExporter(IUhtExportFactory factory)
```

AST · строки 18–21

```
20 Вызывает new UhtJsonExporter(factory).Export()
```

<a id="sym-17494"></a>

## UhtJsonExporter

Source/Programs/Shared/EpicGames.UHT/Exporters/Json/UhtJsonExporter.cs, строка 26 · method

```
UhtJsonExporter(IUhtExportFactory factory)
```

Границы Ctags · строки 26–29

```
28 Записывает в Factory значение factory
```

<a id="sym-17495"></a>

## Export

Source/Programs/Shared/EpicGames.UHT/Exporters/Json/UhtJsonExporter.cs, строка 31 · method

```
Export()
```

AST · строки 31–56

```
34 Объявляет — List<Task?> generatedPackages = new(Session.PackageTypeCount);
35 Объявляет — JsonSerializerOptions options = new() { WriteIndented = true, DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull };
36 Перебор — foreach (UhtModule module in Session.Modules)
38   Вызывает generatedPackages.Add(Factory.CreateTask( factory => { string jsonPath = factory.MakePath(module, ".json"); factory.CommitOutput(jsonPath, JsonSerializer.Serialize(module, options)); }))
47 Объявляет — List<Task> packageTasks = new(Session.PackageTypeCount);
48 Перебор — foreach (Task? output in generatedPackages)
50   Если output != null
52     Вызывает packageTasks.Add(output)
55 Вызывает Task.WaitAll([.. packageTasks])
```

<a id="sym-17496"></a>

## StatsExporter

Source/Programs/Shared/EpicGames.UHT/Exporters/Stats/UhtStatsExporter.cs, строка 17 · method

```
StatsExporter(IUhtExportFactory factory)
```

AST · строки 17–36

```
19 Объявляет — SortedDictionary<string, int> countByType = [];
20 Перебор — foreach (UhtModule module in factory.Session.Modules)
22   Перебор — foreach (UhtPackage package in module.Packages)
24     Вызывает Collect(countByType, package)
28 Объявляет — ILogger logger = factory.Session.Logger;
29 Вызывает logger.LogInformation("Counts by type:")
31 Перебор — foreach (KeyValuePair<string, int> kvp in countByType)
33   Вызывает logger.LogInformation("{Key} {Value}", kvp.Key, kvp.Value)
35 Вызывает logger.LogInformation("")
```

<a id="sym-17497"></a>

## Collect

Source/Programs/Shared/EpicGames.UHT/Exporters/Stats/UhtStatsExporter.cs, строка 38 · method

```
Collect(SortedDictionary<string, int> countByType, UhtType type)
```

AST · строки 38–53

```
40 Если countByType.TryGetValue(type.EngineClassName, out int count)
42   Записывает в countByType[type.EngineClassName] значение count + 1
45 Иначе
46   Записывает в countByType[type.EngineClassName] значение 1
49 Перебор — foreach (UhtType child in type.Children)
51   Вызывает Collect(countByType, child)
```

<a id="sym-17498"></a>

## UCLASSKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtClassParser.cs, строка 23 · method

```
UCLASSKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 23–26

```
25 Возвращает ParseUClass(topScope, ref token)
```

<a id="sym-17499"></a>

## VMODULEKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtClassParser.cs, строка 31 · method

```
VMODULEKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 31–34

```
33 Возвращает ParseUClass(topScope, ref token)
```

<a id="sym-17500"></a>

## GENERATED_UCLASS_BODYKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtClassParser.cs, строка 40 · method

```
GENERATED_UCLASS_BODYKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 40–62

```
42 Объявляет — UhtClass classObj = (UhtClass)topScope.ScopeType;
44 Если token.IsValue("GENERATED_BODY")
46   Записывает в classObj.HasGeneratedBody значение true
47   Записывает в classObj.GeneratedBodyAccessSpecifier значение topScope.AccessSpecifier
50 Иначе
51   Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.UsesGeneratedBodyLegacy
52   Записывает в topScope.AccessSpecifier значение UhtAccessSpecifier.Public
55 Вызывает UhtParserHelpers.ParseCompileVersionDeclaration(topScope.TokenReader, topScope.Session.Config!, classObj)
57 Записывает в classObj.GeneratedBodyLineNumber значение topScope.TokenReader.InputLine
61 Возвращает UhtParseResult.Handled
```

<a id="sym-17501"></a>

## ParseUClass

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtClassParser.cs, строка 65 · method

```
ParseUClass(UhtParsingScope parentScope, ref UhtToken token)
```

AST · строки 65–161

```
67 Объявляет — UhtClass classObj = new(parentScope.HeaderFile, parentScope.HeaderParser.GetNamespace(), parentScope.ScopeType, token.InputLine);
68 Если token.IsIdentifier("VMODULE")
70   Записывает в classObj.ClassType значение UhtClassType.VModule
74 Объявляет — using UhtParsingScope topScope = new(parentScope, classObj, parentScope.Session.GetKeywordTable(UhtTableNames.Class), UhtAccessSpecifier.Private);
75 Объявляет — const string ScopeName = "class";
78 Объявляет — using UhtMessageContext tokenContext = new(ScopeName);
80 Объявляет — UhtSpecifierContext specifierContext = new(topScope, topScope.TokenReader, classObj.MetaData);
81 Объявляет — UhtSpecifierParser specifiers = UhtSpecifierParser.GetThreadInstance(specifierContext, ScopeName, parentScope.Session.GetSpecifierTable(UhtTableNames.Class));
82 Вызывает specifiers.ParseSpecifiers()
83 Записывает в classObj.PrologLineNumber значение topScope.TokenReader.InputLine
84 Обновляет classObj.ClassFlags операцией |= с EClassFlags.Native
85 Если classObj.ClassType == UhtClassType.VModule
87   Обновляет classObj.ClassFlags операцией |= с EClassFlags.Hidden
90 Вызывает topScope.AddFormattedCommentsAsTooltipMetaData()
93 Вызывает topScope.TokenReader.OptionalAttributes(false)
94 Вызывает topScope.TokenReader.Require("class")
95 Вызывает topScope.TokenReader.OptionalAttributes(true)
98 Вызывает topScope.TokenReader.TryOptionalAPIMacro(out UhtToken apiMacroToken)
99 Записывает в classObj.SourceName значение topScope.TokenReader.GetIdentifier().Value.ToString()
102 Вызывает tokenContext.Reset($"class '{classObj.SourceName}'")
105 Объявляет — UhtEngineNameParts nameParts = UhtUtilities.GetEngineNameParts(classObj.SourceName);
106 Записывает в classObj.EngineName значение nameParts.EngineName.ToString()
109 Если classObj.EngineName.Length == 0
111   Вызывает topScope.TokenReader.LogError($"When compiling class definition for '{classObj.SourceName}', attempting to strip prefix results in an empty name. Did you leave off a prefix?")
115 Если topScope.TokenReader.TryOptional("final")
117   Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.Final
121 Вызывает UhtParserHelpers.ParseInheritance(parentScope.HeaderParser, topScope.Session.Config!, out UhtInheritance inheritance)
122 Записывает в classObj.SuperIdentifier значение inheritance.SuperIdentifier
123 Записывает в classObj.BaseIdentifiers значение inheritance.BaseIdentifiers
124 Записывает в classObj.VerseInterfaceIdentifiers значение inheritance.VerseInterfaceIdentifiers
125 Записывает в classObj.VerseInterfacesLine значение inheritance.VerseInterfacesLine
127 Если apiMacroToken
129   Обновляет classObj.ClassFlags операцией |= с EClassFlags.RequiredAPI
132 Вызывает specifiers.ParseDeferred()
135 Если classObj.IsVerseField
137   Вызывает classObj.MetaData.Add(UhtNames.IsBlueprintBase, "false")
138   Вызывает classObj.MetaData.Add(UhtNames.DisplayName, classObj.VerseName!)
139   Обновляет classObj.ClassFlags операцией |= с EClassFlags.EditInlineNew | EClassFlags.HasInstancedReference
142 Объявляет — UhtCompilerDirective compilerDirective = topScope.HeaderParser.GetCurrentCompositeCompilerDirective();
143 Обновляет classObj.DefineScope операцией |= с compilerDirective.GetDefaultDefineScopes()
145 Вызывает classObj.Outer?.AddChild(classObj)
147 Вызывает topScope.AddModuleRelativePathToMetaData()
149 Вызывает topScope.HeaderParser.ParseStatements('{', '}', true)
151 Вызывает topScope.TokenReader.Require(';')
153 Если classObj.GeneratedBodyLineNumber == -1
155   Вызывает topScope.TokenReader.LogError("Expected a GENERATED_BODY() at the start of the class")
160 Возвращает UhtParseResult.Handled
```

<a id="sym-17502"></a>

## UENUMKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtEnumParser.cs, строка 22 · method

```
UENUMKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 22–25

```
24 Возвращает ParseUEnum(topScope, token)
```

<a id="sym-17503"></a>

## ParseUEnum

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtEnumParser.cs, строка 28 · method

```
ParseUEnum(UhtParsingScope parentScope, UhtToken keywordToken)
```

AST · строки 28–247

```
30 Объявляет — UhtEnum enumObject = new(parentScope.HeaderFile, parentScope.HeaderParser.GetNamespace(), parentScope.ScopeType, keywordToken.InputLine);
32 Объявляет — using UhtParsingScope topScope = new(parentScope, enumObject, parentScope.Session.GetKeywordTable(UhtTableNames.Enum), UhtAccessSpecifier.Public);
33 Объявляет — const string ScopeName = "UENUM";
36 Объявляет — using UhtMessageContext tokenContext = new(ScopeName);
39 Объявляет — UhtSpecifierContext specifierContext = new(topScope, topScope.TokenReader, enumObject.MetaData);
40 Объявляет — UhtSpecifierParser specifiers = UhtSpecifierParser.GetThreadInstance(specifierContext, ScopeName, parentScope.Session.GetSpecifierTable(UhtTableNames.Enum));
41 Вызывает specifiers.ParseSpecifiers()
44 Если topScope.TokenReader.TryOptional("namespace")
46   Записывает в enumObject.CppForm значение UhtEnumCppForm.Namespaced
49 Иначе
50   Вызывает topScope.TokenReader.OptionalAttributes(false)
51   Если topScope.TokenReader.TryOptional("enum")
53     Записывает в enumObject.CppForm значение topScope.TokenReader.TryOptional("class") || topScope.TokenReader.TryOptional("struct") ? UhtEnumCppForm.EnumClass : UhtEnumCppForm.Regular
56   Иначе
57     Выбрасывает исключение — throw new UhtTokenException(topScope.TokenReader, topScope.TokenReader.PeekToken(), null);
61 Вызывает topScope.TokenReader.OptionalAttributes(false)
63 Объявляет — UhtToken enumToken = topScope.TokenReader.GetIdentifier("enumeration name");
65 Записывает в enumObject.SourceName значение enumToken.Value.ToString()
67 Вызывает specifiers.ParseFieldMetaData()
68 Вызывает specifiers.ParseDeferred()
70 Вызывает enumObject.Outer?.AddChild(enumObject)
72 Объявляет — UhtCompilerDirective compilerDirective = topScope.HeaderParser.GetCurrentCompositeCompilerDirective();
73 Обновляет enumObject.DefineScope операцией |= с compilerDirective.GetDefaultDefineScopes()
76 Если enumObject.CppForm == UhtEnumCppForm.EnumClass
78   Вызывает ParseUnderlyingType(topScope, enumObject)
80   Если enumObject.UnderlyingType != UhtEnumUnderlyingType.Uint8 && enumObject.MetaData.ContainsKey("BlueprintType")
82     Вызывает topScope.TokenReader.LogError("Invalid BlueprintType enum base - currently only uint8 supported")
86 Иначе
87   Если enumObject.CppForm == UhtEnumCppForm.Regular
89     Вызывает ParseUnderlyingType(topScope, enumObject)
91   Если (enumObject.EnumFlags & EEnumFlags.Flags) != 0
93     Вызывает topScope.TokenReader.LogError("The 'Flags' specifier can only be used on enum classes")
100 Вызывает topScope.TokenReader.Require('{')
102 Выбор ветви — switch (enumObject.CppForm)
103   Операция — { case UhtEnumCppForm.Namespaced: // Now handle the inner true enum portion topScope.TokenReader.OptionalAttributes(false); topScope.TokenReader.Require("enum"); topScope.TokenReader.OptionalAttributes(true); UhtToken innerEnumToken = topScope.TokenReader.GetIdentifier("enumeration type name"); ParseUnderlyingType(topScope, enumObject); topScope.TokenReader.Require('{'); enumObject.CppType = $"{enumObject.SourceName}::{innerEnumToken.Value}"; break; case UhtEnumCppForm.EnumClass: case UhtEnumCppForm.Regular: enumObject.CppType = enumObject.SourceName; break; }
124 Если enumObject.CppForm != UhtEnumCppForm.EnumClass && enumObject.UnderlyingType == UhtEnumUnderlyingType.Unspecified
126   Объявляет — string logMessage = $"Underlying type must be specified.";
127   Выбор ветви — switch (topScope.Session.Config!.EnumUnderlyingTypeNotSet.GetBehavior(enumObject.Module))
128     Операция — { case UhtIssueBehavior.AllowSilently: break; case UhtIssueBehavior.AllowAndLog: topScope.TokenReader.LogTrace(enumToken.InputLine, logMessage); break; default: topScope.TokenReader.LogError(enumToken.InputLine, logMessage); break; }
142 Вызывает tokenContext.Reset($"UENUM {enumObject.SourceName}")
144 Вызывает topScope.AddModuleRelativePathToMetaData()
145 Вызывает topScope.AddFormattedCommentsAsTooltipMetaData()
148 Объявляет — bool hasUnparsedValue = false;
149 Объявляет — long currentEnumValue = 0;
151 Вызывает topScope.TokenReader.RequireList('}', ',', true, () => { UhtToken tagToken = topScope.TokenReader.GetIdentifier(); if (tagToken.IsValue("true", true) || tagToken.IsValue("false", true)) { // C++ UHT compatibility - TODO topScope.TokenReader.LogError("Enumerations can't have any elements named 'true' or 'false' regardless of case"); } StringView fullEnumName; switch (enumObject.CppForm) { case UhtEnumCppForm.Namespaced: case UhtEnumCppForm.EnumClass: fullEnumName = new StringView($"{enumObject.SourceName}::{tagToken.Value}"); break; case UhtEnumCppForm.Regular: fullEnumName = tagToken.Value; break; default: throw new UhtIceException("Unexpected EEnumCppForm value"); } // Save the new tag with a default value. This will be replaced later //COMPATIBILITY-TODO: If a enum value has a comment and a tooltip, it will generate an error. // This is the reverse of all other parsing. This code should be modified to process the comment // after the UMETA. int enumIndex = enumObject.AddEnumValue(tagToken.Value.ToString(), 0); topScope.AddFormattedCommentsAsTooltipMetaData(enumIndex); // Skip any deprecation topScope.TokenReader.OptionalAttributes(false); // Try to read an optional explicit enum value specification if (topScope.TokenReader.TryOptional('=')) { bool parsedValue = topScope.TokenReader.TryOptionalConstLong(out long scatchValue); if (parsedValue) { currentEnumValue = scatchValue; } else { // We didn't parse a literal, so set an invalid value
								currentEnumValue = -1;
								hasUnparsedValue = true;
							}

							// Skip tokens until we encounter a comma, a closing brace or a UMETA declaration
							// There are tokens after the initializer so it's not a standalone literal, // so set it to an invalid value. int skippedCount = topScope.TokenReader.ConsumeUntil([",", "}", "UMETA"]); if (skippedCount == 0 && !parsedValue) { throw new UhtTokenException(topScope.TokenReader, topScope.TokenReader.PeekToken(), "enumerator initializer"); } if (skippedCount > 0) { currentEnumValue = -1; hasUnparsedValue = true; } } // Save the value and auto increment UhtEnumValue value = enumObject.EnumValues[enumIndex]; value.Value = currentEnumValue; enumObject.EnumValues[enumIndex] = value; if (currentEnumValue != -1) { ++currentEnumValue; } enumObject.MetaData.Add(UhtNames.Name, enumIndex, enumObject.EnumValues[enumIndex].Name.ToString()); // check for metadata on this enum value specifierContext.MetaNameIndex = enumIndex; specifiers.ParseFieldMetaData(); })
233 Вызывает topScope.TokenReader.Require(';')
234 Если enumObject.CppForm == UhtEnumCppForm.Namespaced
236   Вызывает topScope.TokenReader.Require('}')
239 Если !hasUnparsedValue && !enumObject.IsValidEnumValue(0) && enumObject.MetaData.ContainsKey(UhtNames.BlueprintType)
241   Вызывает enumObject.LogWarning($"'{enumObject.SourceName}' does not have a 0 entry! (This is a problem when the enum is initialized by default)")
245 Возвращает UhtParseResult.Handled
```

<a id="sym-17504"></a>

## ParseUnderlyingType

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtEnumParser.cs, строка 249 · method

```
ParseUnderlyingType(UhtParsingScope topScope, UhtEnum enumObject)
```

AST · строки 249–265

```
251 Если topScope.TokenReader.TryOptional(':')
253   Объявляет — UhtToken enumType = topScope.TokenReader.GetIdentifier("enumeration base");
255   Если !System.Enum.TryParse<UhtEnumUnderlyingType>(enumType.Value.ToString(), true, out UhtEnumUnderlyingType underlyingType) || underlyingType == UhtEnumUnderlyingType.Unspecified
257     Вызывает topScope.TokenReader.LogError(enumType.InputLine, $"Unsupported enum underlying base type '{enumType.Value}'")
259   Записывает в enumObject.UnderlyingType значение underlyingType
262 Иначе
263   Записывает в enumObject.UnderlyingType значение UhtEnumUnderlyingType.Unspecified
```

<a id="sym-17505"></a>

## UhtAdvancedDisplayParameterHandler

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 28 · method

```
UhtAdvancedDisplayParameterHandler(UhtMetaData metaData)
```

Границы Ctags · строки 28–48

```
30 Записывает в _metaData значение metaData
31 Записывает в _parameterNames значение null
32 Записывает в _numberLeaveUnmarked значение -1
33 Записывает в _alreadyLeft значение 0
34 Записывает в _bUseNumber значение false
36 Если _metaData.TryGetValue(UhtNames.AdvancedDisplay, out string? foundString)
38   Записывает в _parameterNames значение foundString.ToString().Split(',', StringSplitOptions.RemoveEmptyEntries)
39   Цикл — for (int index = 0, endIndex = _parameterNames.Length; index < endIndex; ++index)
41     Записывает в _parameterNames[index] значение _parameterNames[index].Trim()
43   Если _parameterNames.Length == 1
45     Записывает в _bUseNumber значение Int32.TryParse(_parameterNames[0], out _numberLeaveUnmarked)
```

<a id="sym-17506"></a>

## ShouldMarkParameter

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 54 · method

```
ShouldMarkParameter(StringView parameterName)
```

AST · строки 54–83

```
56 Если _bUseNumber
58   Если _numberLeaveUnmarked < 0
60     Возвращает false
62   Если _alreadyLeft < _numberLeaveUnmarked
64     Операция — ++_alreadyLeft
65     Возвращает false
67   Возвращает true
70 Если _parameterNames == null
72   Возвращает false
75 Перебор — foreach (string element in _parameterNames)
77   Если parameterName.Span.Equals(element, StringComparison.OrdinalIgnoreCase)
79     Возвращает true
82 Возвращает false
```

<a id="sym-17507"></a>

## CanMarkMore

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 86 · method

```
CanMarkMore()
```

AST · строки 86–89

```
88 Возвращает _bUseNumber ? _numberLeaveUnmarked > 0 : (_parameterNames != null && _parameterNames.Length > 0)
```

<a id="sym-17508"></a>

## UDELEGATEKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 103 · method

```
UDELEGATEKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 103–106

```
105 Возвращает ParseUDelegate(topScope, token, true)
```

<a id="sym-17509"></a>

## UFUNCTIONKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 115 · method

```
UFUNCTIONKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 115–118

```
117 Возвращает ParseUFunction(topScope, token)
```

<a id="sym-17510"></a>

## ParseCatchAllKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 122 · method

```
ParseCatchAllKeyword(UhtParsingScope topScope, ref UhtToken token)
```

AST · строки 122–129

```
124 Если topScope.HeaderParser.NamespaceDepth == 1 && IsValidateDelegateDeclaration(token)
126   Возвращает ParseUDelegate(topScope, token, false)
128 Возвращает UhtParseResult.Unhandled
```

<a id="sym-17511"></a>

## ParseUDelegate

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 132 · method

```
ParseUDelegate(UhtParsingScope parentScope, UhtToken token, bool hasSpecifiers)
```

AST · строки 132–308

```
134 Объявляет — UhtFunction function = new(parentScope.HeaderFile, parentScope.HeaderParser.GetNamespace(), parentScope.ScopeType, token.InputLine);
137 Объявляет — using UhtParsingScope topScope = new(parentScope, function, parentScope.Session.GetKeywordTable(UhtTableNames.Function), UhtAccessSpecifier.Public);
138 Объявляет — const string ScopeName = "delegate declaration";
141 Объявляет — using UhtMessageContext tokenContext = new(ScopeName);
142 Вызывает topScope.AddModuleRelativePathToMetaData()
144 Объявляет — UhtSpecifierContext specifierContext = new(topScope, topScope.TokenReader, function.MetaData);
145 Объявляет — UhtSpecifierParser specifiers = UhtSpecifierParser.GetThreadInstance(specifierContext, ScopeName, parentScope.Session.GetSpecifierTable(UhtTableNames.Function));
147 Объявляет — UhtCompilerDirective compilerDirective = topScope.HeaderParser.GetCurrentCompositeCompilerDirective();
148 Если (compilerDirective & UhtCompilerDirective.WithEditor) != 0
150   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.EditorOnly
151   Обновляет function.DefineScope операцией |= с UhtDefineScope.Editor
153 Обновляет function.DefineScope операцией |= с (compilerDirective & ~(UhtCompilerDirective.WithEditorOnlyData | UhtCompilerDirective.WithEditor)).GetDefaultDefineScopes()
156 Объявляет — StringView delegateMacro = new();
157 Если hasSpecifiers
159   Вызывает specifiers.ParseSpecifiers()
160   Вызывает specifiers.ParseDeferred()
161   Вызывает FinalizeFunctionSpecifiers(function)
163   Объявляет — UhtToken macroToken = topScope.TokenReader.GetToken();
164   Если !IsValidateDelegateDeclaration(macroToken)
166     Выбрасывает исключение — throw new UhtTokenException(topScope.TokenReader, macroToken, "delegate macro");
168   Записывает в delegateMacro значение macroToken.Value
171 Иначе
172   Записывает в delegateMacro значение token.Value
176 Объявляет — bool hasReturnValue = delegateMacro.Span.Contains("_RetVal".AsSpan(), StringComparison.Ordinal);
177 Объявляет — bool declaredConst = delegateMacro.Span.Contains("_Const".AsSpan(), StringComparison.Ordinal);
178 Объявляет — bool isMulticast = delegateMacro.Span.Contains("_MULTICAST".AsSpan(), StringComparison.Ordinal);
179 Объявляет — bool isSparse = delegateMacro.Span.Contains("_SPARSE".AsSpan(), StringComparison.Ordinal);
182 Объявляет — int foundParamIndex = topScope.Session.Config!.FindDelegateParameterCount(delegateMacro);
185 Объявляет — string expectedOriginalString = String.Format("DECLARE_DYNAMIC{0}{1}_DELEGATE{2}{3}{4}", isMulticast ? "_MULTICAST" : "", isSparse ? "_SPARSE" : "", hasReturnValue ? "_RetVal" : "", topScope.Session.Config!.GetDelegateParameterCountString(foundParamIndex), declaredConst ? "_Const" : "");
191 Если delegateMacro != expectedOriginalString
193   Выбрасывает исключение — throw new UhtException(topScope.TokenReader, $"Unable to parse delegate declaration; expected '{expectedOriginalString}' but found '{delegateMacro}'.");
197 Если hasReturnValue && isMulticast
199   Выбрасывает исключение — throw new UhtException(topScope.TokenReader, "Multi-cast delegates function signatures must not return a value");
203 Записывает в function.FunctionType значение isSparse ? UhtFunctionType.SparseDelegate : UhtFunctionType.Delegate
204 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Public | EFunctionFlags.Delegate
205 Если isMulticast
207   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.MulticastDelegate
211 Вызывает topScope.TokenReader.Require('(')
214 Объявляет — UhtProperty? returnValueProperty = null;
215 Если hasReturnValue
217   Вызывает UhtPropertyParser.Parse(topScope, EPropertyFlags.None, function.GetPropertyParseOptions(true), UhtPropertyCategory.Return, (UhtParsingScope topScope, UhtProperty property, ref UhtToken nameToken, UhtPropertyMacroType propertyMacroType) => { property.PropertyFlags |= EPropertyFlags.Parm | EPropertyFlags.OutParm | EPropertyFlags.ReturnParm; returnValueProperty = property; })
224   Вызывает topScope.TokenReader.Require(',')
228 Вызывает topScope.TokenReader.SkipWhitespaceAndComments()
231 Объявляет — UhtToken funcNameToken = topScope.TokenReader.GetIdentifier("name");
232 Записывает в function.SourceName значение funcNameToken.Value.ToString()
240 Если function.SourceName[0] != 'F'
242   Вызывает topScope.TokenReader.LogError("Delegate type declarations must start with F")
244 Записывает в function.StrippedFunctionName значение function.SourceName[1..]
245 Записывает в function.EngineName значение $"{function.StrippedFunctionName}{UhtFunction.GeneratedDelegateSignatureSuffix}"
248 Вызывает SetFunctionNames(function)
249 Вызывает AddFunction(function)
252 Если declaredConst
254   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Const
255   Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.DeclaredConst
258 Если isSparse
260   Вызывает topScope.TokenReader.Require(',')
261   Объявляет — UhtToken name = topScope.TokenReader.GetIdentifier("OwningClass specifier");
262   Объявляет — UhtEngineNameParts parts = UhtUtilities.GetEngineNameParts(name.Value);
263   Записывает в function.SparseOwningClassName значение parts.EngineName.ToString()
264   Вызывает topScope.TokenReader.Require(',')
265   Записывает в function.SparseDelegateName значение topScope.TokenReader.GetIdentifier("delegate name").Value.ToString()
269 Если foundParamIndex >= 0
271   Вызывает topScope.TokenReader.Require(',')
273   Вызывает ParseParameterList(topScope, function.GetPropertyParseOptions(false))
276 Иначе
278   Вызывает topScope.TokenReader.Require(')')
282 Если returnValueProperty != null
284   Вызывает topScope.ScopeType.AddChild(returnValueProperty)
288 Объявляет — int expectedProperties = foundParamIndex + 1 + (hasReturnValue ? 1 : 0);
289 Объявляет — int propertiesCount = function.Properties.Count();
290 Если propertiesCount != expectedProperties
292   Выбрасывает исключение — throw new UhtException(topScope.TokenReader, $"Expected {expectedProperties} parameters but found {propertiesCount} parameters");
296 Записывает в function.MacroLineNumber значение topScope.TokenReader.InputLine
299 Вызывает specifiers.ParseFieldMetaData()
301 Вызывает topScope.AddFormattedCommentsAsTooltipMetaData()
304 Вызывает topScope.TokenReader.Require(';')
306 Возвращает UhtParseResult.Handled
```

<a id="sym-17512"></a>

## ParseUFunction

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 310 · method

```
ParseUFunction(UhtParsingScope parentScope, UhtToken token)
```

AST · строки 310–608

```
312 Объявляет — UhtFunction function = new(parentScope.HeaderFile, parentScope.HeaderParser.GetNamespace(), parentScope.ScopeType, token.InputLine);
315 Объявляет — using UhtParsingScope topScope = new(parentScope, function, parentScope.Session.GetKeywordTable(UhtTableNames.Function), UhtAccessSpecifier.Public);
316 Объявляет — UhtParsingScope outerClassScope = topScope.CurrentClassScope;
319 Объявляет — UhtClass? outerClass = outerClassScope.ScopeType as UhtClass;
320 Объявляет — UhtPartial? outerPartial = null;
321 Если outerClass == null && outerClassScope.ScopeType is UhtPartial partial
323   Записывает в outerPartial значение partial
324   Записывает в outerClass значение partial.OwnerClass
328 Если outerClass == null && outerPartial == null
330   Выбрасывает исключение — throw new UhtException(function, "UFUNCTIONs must be declared in a class or partial");
333 Объявляет — string scopeName = "function";
336 Объявляет — using UhtMessageContext tokenContext = new(scopeName);
337 Вызывает topScope.AddModuleRelativePathToMetaData()
339 Объявляет — UhtSpecifierContext specifierContext = new(topScope, topScope.TokenReader, function.MetaData);
340 Объявляет — UhtSpecifierParser specifierParser = UhtSpecifierParser.GetThreadInstance(specifierContext, scopeName, parentScope.Session.GetSpecifierTable(UhtTableNames.Function));
341 Вызывает specifierParser.ParseSpecifiers()
344 Если outerClass != null && !outerClass.ClassFlags.HasAnyFlags(EClassFlags.Native)
346   Выбрасывает исключение — throw new UhtException(function, "Should only be here for native classes!");
349 Записывает в function.MacroLineNumber значение topScope.TokenReader.InputLine
350 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Native
352 Объявляет — bool automaticallyFinal = true;
353 Выбор ветви — switch (outerClassScope.AccessSpecifier)
354   Операция — { case UhtAccessSpecifier.Public: function.FunctionFlags |= EFunctionFlags.Public; break; case UhtAccessSpecifier.Protected: function.FunctionFlags |= EFunctionFlags.Protected; break; case UhtAccessSpecifier.Private: function.FunctionFlags |= EFunctionFlags.Private | EFunctionFlags.Final; // This is automatically final as well, but in a different way and for a different reason automaticallyFinal = false; break; }
371 Вызывает topScope.TokenReader.OptionalAttributes(false)
373 Если topScope.TokenReader.TryOptional("static")
375   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Static
376   Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.CppStatic
379 Если function.MetaData.ContainsKey(UhtNames.CppFromBpEvent)
381   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Event
384 Объявляет — UhtCompilerDirective compilerDirective = topScope.HeaderParser.GetCurrentCompositeCompilerDirective();
385 Если (compilerDirective & UhtCompilerDirective.WithEditor) != 0
387   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.EditorOnly
388   Обновляет function.DefineScope операцией |= с UhtDefineScope.Editor
390 Иначе
390   Если (compilerDirective & UhtCompilerDirective.WithEditorOnlyData) != 0
392     Обновляет function.FunctionFlags операцией |= с EFunctionFlags.EditorOnly
393     Обновляет function.DefineScope операцией |= с UhtDefineScope.EditorOnlyData
395 Обновляет function.DefineScope операцией |= с (compilerDirective & ~(UhtCompilerDirective.WithEditorOnlyData | UhtCompilerDirective.WithEditor)).GetDefaultDefineScopes()
397 Вызывает specifierParser.ParseDeferred()
398 Вызывает FinalizeFunctionSpecifiers(function)
400 Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.CustomThunk) && !function.MetaData.ContainsKey(UhtNames.CustomThunk)
402   Вызывает function.MetaData.Add(UhtNames.CustomThunk, true)
405 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
408   Записывает в scopeName значение "event"
409   Вызывает tokenContext.Reset(scopeName)
410   Записывает в automaticallyFinal значение false
413 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
415   Записывает в scopeName значение function.FunctionFlags.HasAnyFlags(EFunctionFlags.Native) ? "BlueprintNativeEvent" : "BlueprintImplementableEvent"
416   Вызывает tokenContext.Reset(scopeName)
417   Записывает в automaticallyFinal значение false
422 Объявляет — using UhtTokenRecorder tokenRecorder = new(parentScope, function);
424 Если topScope.TokenReader.TryOptional("virtual")
426   Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.Virtual
429 Объявляет — bool internalOnly = function.MetaData.GetBoolean(UhtNames.BlueprintInternalUseOnly);
432 Если topScope.TokenReader.TryOptionalAPIMacro(out UhtToken apiMacroToken)
435   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.RequiredAPI
436   Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.RequiredAPI
440 Если apiMacroToken && topScope.TokenReader.TryOptional("static")
442   Вызывает topScope.TokenReader.LogError($"Unexpected API macro '{apiMacroToken.Value}'. Did you mean to put '{apiMacroToken.Value}' after the static keyword?")
446 Если topScope.TokenReader.TryOptional("virtual")
448   Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.Virtual
452 Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.Virtual)
454   Записывает в automaticallyFinal значение false
459 Если automaticallyFinal || function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.SealedEvent)
461   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Final
462   Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.Final | UhtFunctionExportFlags.AutoFinal
466 Объявляет — UhtToken funcNameToken = new();
467 Объявляет — UhtProperty? returnValueProperty = null;
468 Объявляет — bool firstArgIsReturnValue = false;
469 Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.VerseCallable)
471   Если topScope.TokenReader.TryOptional("FVerseResult")
473     Записывает в firstArgIsReturnValue значение true
474     Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.VerseSuspends
475     Записывает в funcNameToken значение topScope.TokenReader.GetIdentifier()
478 Если !firstArgIsReturnValue
480   Вызывает UhtPropertyParser.Parse(topScope, EPropertyFlags.None, function.GetPropertyParseOptions(true), UhtPropertyCategory.Return, (UhtParsingScope topScope, UhtProperty property, ref UhtToken nameToken, UhtPropertyMacroType propertyMacroType) => { property.PropertyFlags |= EPropertyFlags.Parm | EPropertyFlags.OutParm | EPropertyFlags.ReturnParm; funcNameToken = nameToken; if (property is not UhtVoidProperty) { returnValueProperty = property; } if (property.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TVerseTask)) { function.FunctionExportFlags |= UhtFunctionExportFlags.VerseSuspends; } })
497 Если funcNameToken.Value.Length == 0
499   Выбрасывает исключение — throw new UhtException(topScope.TokenReader, "expected return value and function name");
503 Записывает в function.SourceName значение funcNameToken.Value.ToString()
506 Если function.IsVerseField && String.IsNullOrEmpty(function.VerseName)
508   Записывает в function.VerseName значение function.SourceName
511 Записывает в scopeName значение $"{scopeName} '{function.SourceName}'"
512 Вызывает tokenContext.Reset(scopeName)
514 Вызывает topScope.TokenReader.Require('(')
516 Вызывает SetFunctionNames(function)
517 Вызывает AddFunction(function)
520 Вызывает ParseParameterList(topScope, function.GetPropertyParseOptions(false))
523 Если firstArgIsReturnValue && function.Children.Count > 1
525   Объявляет — UhtProperty firstProperty = (UhtProperty)function.Children[0];
526   Вызывает function.Children.RemoveAt(0)
527   Если !firstProperty.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TVerseCall)
529     Вызывает firstProperty.LogError("The first argument for a verse_callable coroutine must be TVerseCall<ReturnType>")
531   Иначе
531     Если firstProperty is not UhtVoidProperty
533       Обновляет firstProperty.PropertyFlags операцией |= с EPropertyFlags.Parm | EPropertyFlags.OutParm | EPropertyFlags.ReturnParm
534       Записывает в returnValueProperty значение firstProperty
539 Если returnValueProperty != null
541   Вызывает topScope.ScopeType.AddChild(returnValueProperty)
545 Если topScope.TokenReader.TryOptional("const")
547   Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Native)
553   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Const
554   Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.DeclaredConst
558 Вызывает specifierParser.ParseFieldMetaData()
561 Вызывает topScope.TokenReader.PeekToken()
562 Вызывает topScope.TokenReader.CommitPendingComments()
564 Вызывает topScope.AddFormattedCommentsAsTooltipMetaData()
567 Объявляет — bool foundFinal = topScope.TokenReader.TryOptional("final");
568 Объявляет — bool foundOverride = topScope.TokenReader.TryOptional("override");
569 Если !foundFinal && foundOverride
571   Записывает в foundFinal значение topScope.TokenReader.TryOptional("final")
575 Если topScope.TokenReader.TryOptional('=')
577   Объявляет — bool gotZero = topScope.TokenReader.TryOptionalConstInt(out int zeroValue);
578   Записывает в gotZero значение gotZero && (zeroValue == 0)
579   Если !gotZero || zeroValue != 0
581     Выбрасывает исключение — throw new UhtException(topScope.TokenReader, "Expected 0 to indicate function is abstract");
586 Если foundFinal
589   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Final
590   Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.Final
595 Если topScope.TokenReader.TryOptional(';')
599 Иначе
599   Если topScope.TokenReader.TryPeekOptional('{')
602     Вызывает topScope.SkipDeclaration(new())
606 Возвращает UhtParseResult.Handled
```

<a id="sym-17513"></a>

## FinalizeFunctionSpecifiers

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 610 · method

```
FinalizeFunctionSpecifiers(UhtFunction function)
```

AST · строки 610–617

```
612 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
615   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Event
```

<a id="sym-17514"></a>

## IsValidateDelegateDeclaration

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 619 · method

```
IsValidateDelegateDeclaration(UhtToken token)
```

AST · строки 619–622

```
621 Возвращает (token.IsIdentifier() && token.Value.Span.StartsWith("DECLARE_DYNAMIC_", StringComparison.Ordinal))
```

<a id="sym-17515"></a>

## ParseParameterList

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 624 · method

```
ParseParameterList(UhtParsingScope topScope, UhtPropertyParseOptions options)
```

AST · строки 624–692

```
626 Объявляет — UhtFunction function = (UhtFunction)topScope.ScopeType;
628 Объявляет — bool isNetFunc = function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net);
629 Объявляет — UhtPropertyCategory propertyCategory = isNetFunc ? UhtPropertyCategory.ReplicatedParameter : UhtPropertyCategory.RegularParameter;
630 Объявляет — EPropertyFlags disallowFlags = ~(EPropertyFlags.ParmFlags | EPropertyFlags.AutoWeak | EPropertyFlags.RepSkip | EPropertyFlags.UObjectWrapper | EPropertyFlags.NativeAccessSpecifiers);
632 Объявляет — UhtAdvancedDisplayParameterHandler advancedDisplay = new(topScope.ScopeType.MetaData);
634 Вызывает topScope.TokenReader.RequireList(')', ',', false, () => { UhtPropertyParser.Parse(topScope, disallowFlags, options, propertyCategory, (UhtParsingScope topScope, UhtProperty property, ref UhtToken nameToken, UhtPropertyMacroType propertyMacroType) => { property.PropertyFlags |= EPropertyFlags.Parm; if (advancedDisplay.CanMarkMore() && advancedDisplay.ShouldMarkParameter(property.EngineName)) { property.PropertyFlags |= EPropertyFlags.AdvancedDisplay; } // Default value. if (topScope.TokenReader.TryOptional('=')) { List<UhtToken> defaultValueTokens = []; int parenthesisNestCount = 0; while (!topScope.TokenReader.IsEOF) { UhtToken token = topScope.TokenReader.PeekToken(); if (token.IsSymbol(',')) { if (parenthesisNestCount == 0) { break; } defaultValueTokens.Add(token); topScope.TokenReader.ConsumeToken(); } else if (token.IsSymbol(')')) { if (parenthesisNestCount == 0) { break; } defaultValueTokens.Add(token); topScope.TokenReader.ConsumeToken(); --parenthesisNestCount; } else if (token.IsSymbol('(')) { ++parenthesisNestCount; defaultValueTokens.Add(token); topScope.TokenReader.ConsumeToken(); } else { defaultValueTokens.Add(token); topScope.TokenReader.ConsumeToken(); } } if (defaultValueTokens.Count > 0) { property.DefaultValueTokens = defaultValueTokens; } } }); })
```

<a id="sym-17516"></a>

## AddFunction

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 694 · method

```
AddFunction(UhtFunction function)
```

AST · строки 694–697

```
696 Вызывает function.Outer?.AddChild(function)
```

<a id="sym-17517"></a>

## SetFunctionNames

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtFunctionParser.cs, строка 699 · method

```
SetFunctionNames(UhtFunction function)
```

AST · строки 699–762

```
703 Объявляет — string functionName = function.EngineName;
704 Если functionName.EndsWith(UhtFunction.GeneratedDelegateSignatureSuffix, StringComparison.Ordinal)
706   Записывает в functionName значение functionName[..^UhtFunction.GeneratedDelegateSignatureSuffix.Length]
709 Записывает в function.UnMarshalAndCallName значение "exec" + functionName
711 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
713   Записывает в function.MarshalAndCallName значение functionName
714   Если function.FunctionFlags.HasAllFlags(EFunctionFlags.BlueprintEvent | EFunctionFlags.Native)
716     Записывает в function.CppImplName значение function.EngineName + "_Implementation"
719 Иначе
719   Если function.FunctionFlags.HasAllFlags(EFunctionFlags.Native | EFunctionFlags.Net)
721     Записывает в function.MarshalAndCallName значение functionName
722     Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetResponse)
725       Записывает в function.CppImplName значение function.EngineName
728     Иначе
729       Если function.CppImplName.Length == 0
731         Записывает в function.CppImplName значение function.EngineName + "_Implementation"
733       Иначе
733         Если function.CppImplName == functionName
735           Вызывает function.LogError("Native implementation function must be different than original function name.")
738       Если function.CppValidationImplName.Length == 0 && function.FunctionFlags.HasAnyFlags(EFunctionFlags.NetValidate)
740         Записывает в function.CppValidationImplName значение function.EngineName + "_Validate"
742       Иначе
742         Если function.CppValidationImplName == functionName
744           Вызывает function.LogError("Validation function must be different than original function name.")
748   Иначе
748     Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Delegate)
750       Записывает в function.MarshalAndCallName значение "delegate" + functionName
753 Если function.CppImplName.Length == 0
755   Записывает в function.CppImplName значение functionName
758 Если function.MarshalAndCallName.Length == 0
760   Записывает в function.MarshalAndCallName значение "event" + functionName
```

<a id="sym-17518"></a>

## GetCompilerDirectiveText

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 175 · method

```
GetCompilerDirectiveText(this UhtCompilerDirective compilerDirective)
```

AST · строки 175–193

```
177 Выбор ветви — switch (compilerDirective)
178   Операция — { case UhtCompilerDirective.CPPBlock: return "CPP"; case UhtCompilerDirective.NotCPPBlock: return "!CPP"; case UhtCompilerDirective.ZeroBlock: return "0"; case UhtCompilerDirective.OneBlock: return "1"; case UhtCompilerDirective.WithHotReload: return UhtNames.WithHotReload; case UhtCompilerDirective.WithEditor: return UhtNames.WithEditor; case UhtCompilerDirective.WithEditorOnlyData: return UhtNames.WithEditorOnlyData; case UhtCompilerDirective.WithEngine: return UhtNames.WithEngine; case UhtCompilerDirective.WithCoreUObject: return UhtNames.WithCoreUObject; case UhtCompilerDirective.WithVerseVM: return UhtNames.WithVerseVM; case UhtCompilerDirective.WithVerseBPVM: return UhtNames.WithVerseBPVM; case UhtCompilerDirective.WithTests: return UhtNames.WithTests; default: return "<unrecognized>"; }
```

<a id="sym-17519"></a>

## GetDefaultDefineScopes

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 200 · method

```
GetDefaultDefineScopes(this UhtCompilerDirective compilerDirectives)
```

AST · строки 200–220

```
202 Объявляет — UhtDefineScope defineScope = UhtDefineScope.None;
203 Если compilerDirectives.HasAnyFlags(UhtCompilerDirective.WithTests)
205   Обновляет defineScope операцией |= с UhtDefineScope.Tests
207 Если compilerDirectives.HasAnyFlags(UhtCompilerDirective.WithVerseBPVM)
209   Обновляет defineScope операцией |= с UhtDefineScope.VerseBPVM
211 Если compilerDirectives.HasAnyFlags(UhtCompilerDirective.WithVerseVM)
213   Обновляет defineScope операцией |= с UhtDefineScope.VerseVM
215 Если compilerDirectives.HasAnyFlags(UhtCompilerDirective.WithEditorOnlyData)
217   Обновляет defineScope операцией |= с UhtDefineScope.EditorOnlyData
219 Возвращает defineScope
```

<a id="sym-17520"></a>

## ToStringList

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 227 · method

```
ToStringList(this UhtCompilerDirective inFlags)
```

AST · строки 227–245

```
229 Объявляет — List<string> names = s_names.Value;
230 Объявляет — ulong intFlags = (ulong)inFlags;
231 Объявляет — List<string> outList = [];
232 Цикл — for (int bit = 0; bit < 32; ++bit)
234   Объявляет — ulong mask = (ulong)1 << bit;
235   Если mask > intFlags
237     Выходит из ближайшего цикла или switch — break;
239   Если (mask & intFlags) != 0
241     Вызывает outList.Add(names[bit])
244 Возвращает outList
```

<a id="sym-17521"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 253 · method

```
HasAnyFlags(this UhtCompilerDirective inFlags, UhtCompilerDirective testFlags)
```

AST · строки 253–256

```
255 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-17522"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 264 · method

```
HasAllFlags(this UhtCompilerDirective inFlags, UhtCompilerDirective testFlags)
```

AST · строки 264–267

```
266 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-17523"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 276 · method

```
HasExactFlags(this UhtCompilerDirective inFlags, UhtCompilerDirective testFlags, UhtCompilerDirective matchFlags)
```

AST · строки 276–279

```
278 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-17524"></a>

## PublicKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 293 · method

```
PublicKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 293–296

```
295 Возвращает SetAccessSpecifier(topScope, UhtAccessSpecifier.Public)
```

<a id="sym-17525"></a>

## ProtectedKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 302 · method

```
ProtectedKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 302–305

```
304 Возвращает SetAccessSpecifier(topScope, UhtAccessSpecifier.Protected)
```

<a id="sym-17526"></a>

## PrivateKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 311 · method

```
PrivateKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 311–314

```
313 Возвращает SetAccessSpecifier(topScope, UhtAccessSpecifier.Private)
```

<a id="sym-17527"></a>

## SetAccessSpecifier

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 317 · method

```
SetAccessSpecifier(UhtParsingScope topScope, UhtAccessSpecifier accessSpecifier)
```

AST · строки 317–322

```
319 Записывает в topScope.AccessSpecifier значение accessSpecifier
320 Вызывает topScope.TokenReader.Require(':')
321 Возвращает UhtParseResult.Handled
```

<a id="sym-17528"></a>

## Parse

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 397 · method

```
Parse(UhtHeaderFile headerFile)
```

AST · строки 397–447

```
399 Объявляет — UhtHeaderFileParser headerParser = new(headerFile);
400 Объявляет — using UhtParsingScope topScope = new(headerParser, headerFile.Session.GetKeywordTable(UhtTableNames.Global));
401 Вызывает headerParser.ParseStatements()
403 Если !headerParser.SpottedAutogeneratedHeaderInclude && headerParser.HeaderFile.Data.Length > 0
405   Объявляет — bool noExportClassesOnly = true;
406   Объявляет — bool missingGeneratedHeader = false;
407   Перебор — foreach (UhtType type in headerParser.HeaderFile.Children)
409     Если type is UhtClass classObj
411       Если classObj.ClassType != UhtClassType.NativeInterface && !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.NoExport)
413         Записывает в noExportClassesOnly значение false
414         Выходит из ближайшего цикла или switch — break;
417     Иначе
417       Если !headerParser.HeaderFile.IsNoExportTypes
419         Записывает в missingGeneratedHeader значение true
423   Объявляет — string logMessage = $"The given include must appear at the top of the header following all other includes: '#include \"{headerParser.HeaderFile.GeneratedHeaderFileName}\"'";
424   Если !noExportClassesOnly
426     Вызывает headerParser.HeaderFile.LogError(logMessage)
429   Если missingGeneratedHeader
431     Выбор ветви — switch (headerFile.Session.Config!.MissingGeneratedHeaderIncludeBehavior.GetBehavior(headerFile.Module))
432       Операция — { case UhtIssueBehavior.AllowSilently: break; case UhtIssueBehavior.AllowAndLog: headerParser.HeaderFile.LogTrace(logMessage); break; default: headerParser.HeaderFile.LogError(logMessage); break; }
446 Возвращает headerParser
```

<a id="sym-17529"></a>

## UhtHeaderFileParser

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 449 · method

```
UhtHeaderFileParser(UhtHeaderFile headerFile)
```

Границы Ctags · строки 449–457

```
451 Объявляет — UhtNamespace globalNamespace = headerFile.Session.GlobalNamespace;
452 Записывает в TokenReader значение new UhtTokenBufferReader(headerFile, headerFile.Data.Memory)
453 Записывает в HeaderFile значение headerFile
454 Записывает в TokenReader.TokenPreprocessor значение this
455 Вызывает _namespaces.Add(new("", globalNamespace))
456 Вызывает _namespaceLookupCache.Add("", globalNamespace)
```

<a id="sym-17530"></a>

## PushScope

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 464 · method

```
PushScope(UhtParsingScope scope)
```

AST · строки 464–471

```
466 Если scope.ParentScope != _topScope
468   Выбрасывает исключение — throw new UhtIceException("Pushing a new scope whose parent isn't the current top scope.");
470 Записывает в _topScope значение scope
```

<a id="sym-17531"></a>

## PopScope

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 478 · method

```
PopScope(UhtParsingScope scope)
```

AST · строки 478–485

```
480 Если scope != _topScope
482   Выбрасывает исключение — throw new UhtIceException("Attempt to pop a scope that isn't the top scope");
484 Записывает в _topScope значение scope.ParentScope
```

<a id="sym-17532"></a>

## PushNamespace

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 491 · method

```
PushNamespace(UhtToken token)
```

AST · строки 491–494

```
493 Вызывает _namespaces.Add(new(token.Value, null))
```

<a id="sym-17533"></a>

## PopNamespaces

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 500 · method

```
PopNamespaces(int count)
```

AST · строки 500–507

```
502 Если count > _namespaces.Count
504   Выбрасывает исключение — throw new UhtException(TokenReader, "Mismatch when looking for closing brace");
506 Вызывает _namespaces.RemoveRange(_namespaces.Count - count, count)
```

<a id="sym-17534"></a>

## GetNamespace

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 513 · method

```
GetNamespace()
```

AST · строки 513–520

```
515 Если _topScope == null
517   Выбрасывает исключение — throw new UhtIceException("Expected a top scope");
519 Возвращает _topScope.Session.GetNamespace(_namespaces, _namespaceLookupCache)
```

<a id="sym-17535"></a>

## GetCurrentCompositeCompilerDirective

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 526 · method

```
GetCurrentCompositeCompilerDirective()
```

AST · строки 526–529

```
528 Возвращает _compilerDirectives.Count > 0 ? _compilerDirectives[^1]._composite : UhtCompilerDirective.None
```

<a id="sym-17536"></a>

## GetCurrentNonCompositeCompilerDirective

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 535 · method

```
GetCurrentNonCompositeCompilerDirective()
```

AST · строки 535–538

```
537 Возвращает _compilerDirectives.Count > 0 ? _compilerDirectives[^1]._element : UhtCompilerDirective.None
```

<a id="sym-17537"></a>

## ParsePreprocessorDirective

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 542 · method

```
ParsePreprocessorDirective(ref UhtToken token, bool isBeingIncluded, out bool clearComments, out bool illegalContentsCheck)
```

AST · строки 542–551

```
544 Записывает в clearComments значение true
545 Если ParseDirectiveInternal(isBeingIncluded)
547   Записывает в clearComments значение ClearCommentsCompilerDirective()
549 Записывает в illegalContentsCheck значение !GetCurrentNonCompositeCompilerDirective().HasAnyFlags(UhtCompilerDirective.ZeroBlock | UhtCompilerDirective.WithEditorOnlyData)
550 Возвращает IncludeCurrentCompilerDirective()
```

<a id="sym-17538"></a>

## SaveState

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 554 · method

```
SaveState()
```

AST · строки 554–558

```
556 Вызывает _savedCompilerDirectives.Clear()
557 Вызывает _savedCompilerDirectives.AddRange(_compilerDirectives)
```

<a id="sym-17539"></a>

## RestoreState

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 561 · method

```
RestoreState()
```

AST · строки 561–565

```
563 Вызывает _compilerDirectives.Clear()
564 Вызывает _compilerDirectives.AddRange(_savedCompilerDirectives)
```

<a id="sym-17540"></a>

## ParseStatements

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 573 · method

```
ParseStatements()
```

AST · строки 573–576

```
575 Вызывает ParseStatements((char)0, (char)0, true)
```

<a id="sym-17541"></a>

## ParseStatements

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 584 · method

```
ParseStatements(char initiator, char terminator, bool logUnhandledKeywords)
```

AST · строки 584–617

```
586 Если _topScope == null
588   Завершает вызов без значения
591 Если initiator != 0
593   Вызывает TokenReader.Require(initiator)
595 Цикл с условием — while (true)
597   Объявляет — UhtToken token = TokenReader.GetToken();
598   Если token.TokenType.IsEndType()
600     Если _topScope != null && _topScope.ParentScope == null
602       Вызывает CheckEof(ref token)
604     Завершает вызов без значения
606   Иначе
606     Если terminator != 0 && token.IsSymbol(terminator)
608       Завершает вызов без значения
611   Если _topScope != null
613     Вызывает ParseStatement(_topScope, ref token, logUnhandledKeywords)
614     Вызывает TokenReader.ClearComments()
```

<a id="sym-17542"></a>

## ParseStatement

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 626 · method

```
ParseStatement(UhtParsingScope topScope, ref UhtToken token, bool logUnhandledKeywords)
```

AST · строки 626–719

```
628 Объявляет — UhtParseResult parseResult = UhtParseResult.Unhandled;
630 Выбор ветви — switch (token.TokenType)
631   Операция — { case UhtTokenType.Identifier: parseResult = DispatchKeyword(topScope, ref token); break; case UhtTokenType.Symbol: // C++ UHT TODO - Generate errors when extra ';' are found. // UPROPERTY has code to remove extra ';' if (token.IsSymbol(';')) { UhtToken nextToken = topScope.TokenReader.PeekToken(); if (nextToken.TokenType.IsEndType()) { topScope.TokenReader.LogError("Extra ';' before end of file"); } else { topScope.TokenReader.LogError($"Extra ';' before '{nextToken}'"); } return true; } parseResult = DispatchKeyword(topScope, ref token); break; }
656 Если parseResult == UhtParseResult.Unhandled
658   Записывает в parseResult значение DispatchCatchAll(topScope, ref token)
661 Если parseResult == UhtParseResult.Unhandled
663   Записывает в parseResult значение ProbablyAnUnknownObjectLikeMacro(topScope.TokenReader, ref token)
666 Если parseResult == UhtParseResult.Unhandled && logUnhandledKeywords
668   Вызывает topScope.Session.LogUnhandledKeywordError(topScope.TokenReader, token)
671 Если parseResult == UhtParseResult.Unhandled || parseResult == UhtParseResult.Invalid
673   Если topScope.ScopeType is UhtClass classObj
675     Объявляет — using UhtTokenRecorder recorder = new(topScope, ref token);
676     Вызывает topScope.SkipDeclaration(token)
677     Если recorder.Stop()
679       Если classObj.Declarations != null
681         Объявляет — UhtDeclaration declaration = classObj.Declarations[classObj.Declarations.Count - 1];
682         Если topScope.HeaderParser.CheckForConstructor(classObj, declaration)
685         Иначе
685           Если topScope.HeaderParser.CheckForDestructor(classObj, declaration)
688           Иначе
688             Если classObj.ClassType == UhtClassType.Class
690               Если topScope.HeaderParser.CheckForSerialize(classObj, declaration)
697   Иначе
697     Если topScope.ScopeType is UhtPartial partial
699       Объявляет — using UhtTokenRecorder recorder = new(topScope, ref token);
700       Вызывает topScope.SkipDeclaration(token)
701       Если recorder.Stop()
703         Если partial.Declarations != null
705           Объявляет — UhtDeclaration declaration = partial.Declarations[partial.Declarations.Count - 1];
706           Если topScope.HeaderParser.CheckForBeginDestroy(partial, declaration)
714     Иначе
715       Вызывает topScope.SkipDeclaration(token)
718 Возвращает true
```

<a id="sym-17543"></a>

## DispatchKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 721 · method

```
DispatchKeyword(UhtParsingScope topScope, ref UhtToken token)
```

AST · строки 721–742

```
723 Объявляет — UhtParseResult parseResult = UhtParseResult.Unhandled;
724 Цикл — for (UhtParsingScope? currentScope = topScope; currentScope != null && parseResult == UhtParseResult.Unhandled; currentScope = currentScope.ParentScope)
726   Если currentScope.ScopeKeywordTable.TryGetValue(token.Value, out UhtKeyword keywordInfo)
728     Если keywordInfo.AllScopes || topScope == currentScope
730       Объявляет — UhtCompilerDirective currentDirective = topScope.HeaderParser.GetCurrentCompositeCompilerDirective() & ~UhtCompilerDirective.AllowedCheckIgnoredFlags;
731       Если currentDirective.HasAnyFlags(~keywordInfo.AllowedCompilerDirectives)
733         Объявляет — List<string> strings = keywordInfo.AllowedCompilerDirectives.ToStringList();
734         Объявляет — string directives = UhtUtilities.MergeTypeNames(strings, "or", false);
735         Вызывает topScope.TokenReader.LogError($"'{token.Value}' must not be inside preprocessor blocks, except for {directives}")
737       Записывает в parseResult значение keywordInfo.Delegate(topScope, currentScope, ref token)
741 Возвращает parseResult
```

<a id="sym-17544"></a>

## DispatchCatchAll

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 744 · method

```
DispatchCatchAll(UhtParsingScope topScope, ref UhtToken token)
```

AST · строки 744–758

```
746 Цикл — for (UhtParsingScope? currentScope = topScope; currentScope != null; currentScope = currentScope.ParentScope)
748   Перебор — foreach (UhtKeywordCatchAllDelegate catchAll in currentScope.ScopeKeywordTable.CatchAlls)
750     Объявляет — UhtParseResult parseResult = catchAll(topScope, ref token);
751     Если parseResult != UhtParseResult.Unhandled
753       Возвращает parseResult
757 Возвращает UhtParseResult.Unhandled
```

<a id="sym-17545"></a>

## ProbablyAnUnknownObjectLikeMacro

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 766 · method

```
ProbablyAnUnknownObjectLikeMacro(IUhtTokenReader tokenReader, ref UhtToken token)
```

AST · строки 766–818

```
769 Если !token.IsIdentifier()
771   Возвращает UhtParseResult.Unhandled
775 Объявляет — char firstChar = token.Value.Span[0];
776 Если firstChar != '_' && (firstChar < 'A' || firstChar > 'Z')
778   Возвращает UhtParseResult.Unhandled
782 Объявляет — int underscoreCount = 0;
783 Перебор — foreach (char ch in token.Value.Span[1..])
785   Если ch == '_'
787     Операция — ++underscoreCount
789   Иначе
789     Если (ch < 'A' || ch > 'Z') && (ch < '0' || ch > '9')
791       Возвращает UhtParseResult.Unhandled
797 Если underscoreCount == 0
799   Возвращает UhtParseResult.Unhandled
803 Если token.Value.Span.Length > 4 && token.Value.Span.EndsWith("_API", StringComparison.Ordinal)
805   Возвращает UhtParseResult.Unhandled
809 Если token.IsValue("FORCEINLINE_DEBUGGABLE") || token.IsValue("FORCEINLINE_STATS") || token.IsValue("SIZE_T")
813   Возвращает UhtParseResult.Unhandled
817 Возвращает tokenReader.PeekToken().IsSymbol('(') ? UhtParseResult.Unhandled : UhtParseResult.Handled
```

<a id="sym-17546"></a>

## CheckEof

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 820 · method

```
CheckEof(ref UhtToken token)
```

AST · строки 820–826

```
822 Если _compilerDirectives.Count > 0
824   Выбрасывает исключение — throw new UhtException(TokenReader, token.InputLine, "Missing #endif");
```

<a id="sym-17547"></a>

## ParseDirectiveInternal

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 835 · method

```
ParseDirectiveInternal(bool isBeingIncluded)
```

AST · строки 835–1018

```
837 Объявляет — bool checkClearComments = false;
842 Объявляет — int startingLine = TokenReader.InputLine;
843 Объявляет — StringViewBuilder builder = new();
844 Цикл с условием — while (true)
846   Объявляет — UhtToken lineToken = TokenReader.GetLine();
847   Если lineToken.TokenType != UhtTokenType.Line
849     Выходит из ближайшего цикла или switch — break;
851   Если lineToken.Value.Span.Length > 0 && lineToken.Value.Span[^1] == '\\'
853     Вызывает builder.Append(new StringView(lineToken.Value, 0, lineToken.Value.Span.Length - 1))
856   Иначе
857     Вызывает builder.Append(lineToken.Value)
858     Выходит из ближайшего цикла или switch — break;
861 Объявляет — StringView line = builder.ToStringView();
864 Объявляет — UhtTokenBufferReader lineTokenReader = new(HeaderFile, line.Memory);
865 Записывает в lineTokenReader.InputLine значение startingLine
867 Если !lineTokenReader.TryOptionalIdentifier(out UhtToken directive)
869   Если isBeingIncluded
871     Выбрасывает исключение — throw new UhtException(TokenReader, directive.InputLine, "Missing compiler directive after '#'");
873   Возвращает checkClearComments
876 Если directive.IsValue("error")
878   Вызывает CheckRestrictedMode()
879   Если isBeingIncluded
881     Выбрасывает исключение — throw new UhtException(TokenReader, directive.InputLine, "#error directive encountered");
884 Иначе
884   Если directive.IsValue("pragma")
886     Вызывает CheckRestrictedMode()
889   Иначе
889     Если directive.IsValue("linenumber")
891       Вызывает CheckRestrictedMode()
892       Если !lineTokenReader.TryOptionalConstInt(out int newInputLine)
894         Выбрасывает исключение — throw new UhtException(TokenReader, directive.InputLine, "Missing line number in line number directive");
896       Записывает в TokenReader.InputLine значение newInputLine
898     Иначе
898       Если directive.IsValue("include")
900         Вызывает CheckRestrictedMode()
901         Если isBeingIncluded
903           Если SpottedAutogeneratedHeaderInclude
905             Вызывает HeaderFile.LogError("#include found after .generated.h file - the .generated.h file should always be the last #include in a header")
908           Объявляет — StringView includeNameString = new();
910           Объявляет — UhtToken includeName = lineTokenReader.GetToken();
911           Если includeName.IsConstString()
913             Записывает в includeNameString значение includeName.GetUnescapedString(HeaderFile)
915           Иначе
915             Если includeName.IsSymbol('<')
917               Записывает в includeNameString значение new StringView(lineTokenReader.GetRawString('>', UhtRawStringOptions.DontConsumeTerminator).Memory.Trim())
920           Если includeNameString.Length > 0
922             Если HeaderFile.GeneratedHeaderFileName.AsSpan().Equals(includeNameString.Span, StringComparison.OrdinalIgnoreCase)
924               Записывает в SpottedAutogeneratedHeaderInclude значение true
926             Если !includeNameString.Span.Contains(".generated.h", StringComparison.Ordinal)
928               Вызывает HeaderFile.AddReferencedHeader(includeNameString.ToString(), UhtHeaderReferenceType.Include)
933       Иначе
933         Если directive.IsValue("if")
935           Записывает в checkClearComments значение true
936           Вызывает PushCompilerDirective(ParserConditional(lineTokenReader))
937           Если IsRestrictedDirective(GetCurrentNonCompositeCompilerDirective())
939             Вызывает CheckRestrictedMode()
942         Иначе
942           Если directive.IsValue("ifdef") || directive.IsValue("ifndef")
944             Записывает в checkClearComments значение true
945             Вызывает PushCompilerDirective(UhtCompilerDirective.Unrecognized)
947           Иначе
947             Если directive.IsValue("elif")
949               Записывает в checkClearComments значение true
950               Объявляет — UhtCompilerDirective oldCompilerDirective = PopCompilerDirective(directive);
951               Объявляет — UhtCompilerDirective newCompilerDirective = ParserConditional(lineTokenReader);
952               Если SupportsElif(oldCompilerDirective) != SupportsElif(newCompilerDirective)
954                 Выбрасывает исключение — throw new UhtException(TokenReader, directive.InputLine, $"Mixing {oldCompilerDirective.GetCompilerDirectiveText()} with {newCompilerDirective.GetCompilerDirectiveText()} in an #elif preprocessor block is not supported");
957               Вызывает PushCompilerDirective(newCompilerDirective)
958               Если IsRestrictedDirective(GetCurrentNonCompositeCompilerDirective())
960                 Вызывает CheckRestrictedMode()
963             Иначе
963               Если directive.IsValue("else")
965                 Записывает в checkClearComments значение true
966                 Объявляет — UhtCompilerDirective oldCompilerDirective = PopCompilerDirective(directive);
967                 Выбор ветви — switch (oldCompilerDirective)
968                   Операция — { case UhtCompilerDirective.ZeroBlock: PushCompilerDirective(UhtCompilerDirective.OneBlock); break; case UhtCompilerDirective.OneBlock: PushCompilerDirective(UhtCompilerDirective.ZeroBlock); break; case UhtCompilerDirective.NotCPPBlock: PushCompilerDirective(UhtCompilerDirective.CPPBlock); break; case UhtCompilerDirective.CPPBlock: PushCompilerDirective(UhtCompilerDirective.NotCPPBlock); break; case UhtCompilerDirective.WithEngine: PushCompilerDirective(UhtCompilerDirective.Unrecognized); break; case UhtCompilerDirective.WithCoreUObject: PushCompilerDirective(UhtCompilerDirective.Unrecognized); break; case UhtCompilerDirective.WithHotReload: throw new UhtException(TokenReader, directive.InputLine, "Can not use WITH_HOT_RELOAD with an #else clause"); default: PushCompilerDirective(oldCompilerDirective); break; }
993                 Если IsRestrictedDirective(GetCurrentNonCompositeCompilerDirective())
995                   Вызывает CheckRestrictedMode()
998               Иначе
998                 Если directive.IsValue("endif")
1000                   Вызывает PopCompilerDirective(directive)
1002                 Иначе
1002                   Если directive.IsValue("define")
1004                     Вызывает CheckRestrictedMode()
1006                   Иначе
1006                     Если directive.IsValue("undef")
1008                       Вызывает CheckRestrictedMode()
1011                     Иначе
1012                       Если isBeingIncluded
1014                         Выбрасывает исключение — throw new UhtException(TokenReader, directive.InputLine, $"Unrecognized compiler directive {directive.Value}");
1017 Возвращает checkClearComments
```

<a id="sym-17548"></a>

## CheckRestrictedMode

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1020 · method

```
CheckRestrictedMode()
```

AST · строки 1020–1026

```
1022 Если RestrictedPreprocessorContext != null
1024   Вызывает TokenReader.LogError($"Preprocessor statement not allowed while {RestrictedPreprocessorContext}")
```

<a id="sym-17549"></a>

## ParserConditional

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1028 · method

```
ParserConditional(UhtTokenBufferReader lineTokenReader)
```

AST · строки 1028–1114

```
1031 Объявляет — UhtToken define = lineTokenReader.GetToken();
1032 Объявляет — bool notPresent = define.IsSymbol('!');
1033 Если notPresent
1035   Записывает в define значение lineTokenReader.GetToken()
1041 Ветка препроцессора — #if COMPATIBILITY_DISABLE
1043   Объявляет — UhtToken end = LineTokenReader.GetToken();
1044   Если !end.TokenType.IsEndType()
1046     Возвращает UhtCompilerDirective.Unrecognized
1050 Выбор ветви — switch (define.TokenType)
1051   Операция — { case UhtTokenType.DecimalConst: if (define.IsValue("0")) { return UhtCompilerDirective.ZeroBlock; } else if (define.IsValue("1")) { return UhtCompilerDirective.OneBlock; } break; case UhtTokenType.Identifier: if (define.IsValue(UhtNames.WithEditorOnlyData)) { return notPresent ? UhtCompilerDirective.Unrecognized : UhtCompilerDirective.WithEditorOnlyData; } else if (define.IsValue(UhtNames.WithEditor)) { return notPresent ? UhtCompilerDirective.Unrecognized : UhtCompilerDirective.WithEditor; } else if (define.IsValue(UhtNames.WithHotReload)) { return UhtCompilerDirective.WithHotReload; } else if (define.IsValue(UhtNames.WithEngine)) { return notPresent ? UhtCompilerDirective.Unrecognized : UhtCompilerDirective.WithEngine; } else if (define.IsValue(UhtNames.WithCoreUObject)) { return notPresent ? UhtCompilerDirective.Unrecognized : UhtCompilerDirective.WithCoreUObject; } else if (define.IsValue(UhtNames.WithVerseVM)) { return notPresent ? UhtCompilerDirective.Unrecognized : UhtCompilerDirective.WithVerseVM; } else if (define.IsValue(UhtNames.WithVerseBPVM)) { return notPresent ? UhtCompilerDirective.Unrecognized : UhtCompilerDirective.WithVerseBPVM; } else if (define.IsValue(UhtNames.WithTests)) { return notPresent ? UhtCompilerDirective.Unrecognized : UhtCompilerDirective.WithTests; } else if (define.IsValue("CPP")) { return notPresent ? UhtCompilerDirective.NotCPPBlock : UhtCompilerDirective.CPPBlock; } else if (define.ValueStartsWith("UE_VERSION")) { return ParserEngineVersionConditional(define, notPresent, lineTokenReader); } break; case UhtTokenType.EndOfFile: case UhtTokenType.EndOfDefault: case UhtTokenType.EndOfType: case UhtTokenType.EndOfDeclaration: throw new UhtException(TokenReader, define.InputLine, "#if with no expression"); }
1113 Возвращает UhtCompilerDirective.Unrecognized
```

<a id="sym-17550"></a>

## ParserEngineVersionConditional

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1116 · method

```
ParserEngineVersionConditional(UhtToken define, bool notPresent, UhtTokenBufferReader lineTokenReader)
```

AST · строки 1116–1159

```
1118 Вызывает lineTokenReader.Require('(')
1119 Объявляет — UhtToken majorToken = lineTokenReader.GetToken();
1120 Вызывает lineTokenReader.Require(',')
1121 Объявляет — UhtToken minorToken = lineTokenReader.GetToken();
1122 Вызывает lineTokenReader.Require(',')
1123 Объявляет — UhtToken patchToken = lineTokenReader.GetToken();
1124 Вызывает lineTokenReader.Require(')')
1126 Объявляет — EngineVersion engineVersion = HeaderFile.Session.EngineVersion;
1128 Вызывает majorToken.GetConstInt(out int major)
1129 Вызывает minorToken.GetConstInt(out int minor)
1130 Вызывает patchToken.GetConstInt(out int patch)
1131 Объявляет — EngineVersion defineVersion = new(major, minor, patch);
1133 Объявляет — bool? conditionPasses = null;
1134 Если define.IsValue("UE_VERSION_NEWER_THAN_OR_EQUAL")
1136   Записывает в conditionPasses значение engineVersion.CompareTo(defineVersion) >= 0
1138 Иначе
1138   Если define.IsValue("UE_VERSION_NEWER_THAN")
1140     Записывает в conditionPasses значение engineVersion.CompareTo(defineVersion) > 0
1142   Иначе
1142     Если define.IsValue("UE_VERSION_OLDER_THAN")
1144       Записывает в conditionPasses значение engineVersion.CompareTo(defineVersion) < 0
1147 Если conditionPasses.HasValue
1149   Если notPresent
1151     Записывает в conditionPasses значение !conditionPasses.Value
1153   Возвращает conditionPasses.Value ? UhtCompilerDirective.OneBlock : UhtCompilerDirective.ZeroBlock
1156 Иначе
1157   Выбрасывает исключение — throw new UhtException(String.Format("Unknown engine version preprocessor conditional: {0}", define.Value));
```

<a id="sym-17551"></a>

## PushCompilerDirective

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1165 · method

```
PushCompilerDirective(UhtCompilerDirective compilerDirective)
```

AST · строки 1165–1171

```
1167 Объявляет — CompilerDirective newCompileDirective = new();
1168 Записывает в newCompileDirective._element значение compilerDirective
1169 Записывает в newCompileDirective._composite значение GetCurrentCompositeCompilerDirective() | compilerDirective
1170 Вызывает _compilerDirectives.Add(newCompileDirective)
```

<a id="sym-17552"></a>

## PopCompilerDirective

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1176 · method

```
PopCompilerDirective(UhtToken token)
```

AST · строки 1176–1185

```
1178 Если _compilerDirectives.Count == 0
1180   Выбрасывает исключение — throw new UhtException(TokenReader, token.InputLine, $"Unmatched '#{token.Value}'");
1182 Объявляет — UhtCompilerDirective compilerDirective = _compilerDirectives[^1]._element;
1183 Вызывает _compilerDirectives.RemoveAt(_compilerDirectives.Count - 1)
1184 Возвращает compilerDirective
```

<a id="sym-17553"></a>

## IncludeCurrentCompilerDirective

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1187 · method

```
IncludeCurrentCompilerDirective()
```

AST · строки 1187–1194

```
1189 Если _compilerDirectives.Count == 0
1191   Возвращает true
1193 Возвращает !GetCurrentCompositeCompilerDirective().HasAnyFlags(UhtCompilerDirective.CPPBlock | UhtCompilerDirective.ZeroBlock | UhtCompilerDirective.Unrecognized)
```

<a id="sym-17554"></a>

## ClearCommentsCompilerDirective

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1204 · method

```
ClearCommentsCompilerDirective()
```

AST · строки 1204–1233

```
1206 Если _compilerDirectives.Count == 0
1208   Возвращает true
1210 Объявляет — UhtCompilerDirective compilerDirective = _compilerDirectives[^1]._element;
1211 Выбор ветви — switch (compilerDirective)
1212   Операция — { case UhtCompilerDirective.CPPBlock: case UhtCompilerDirective.NotCPPBlock: case UhtCompilerDirective.ZeroBlock: case UhtCompilerDirective.OneBlock: case UhtCompilerDirective.Unrecognized: return false; case UhtCompilerDirective.WithEditor: case UhtCompilerDirective.WithEditorOnlyData: case UhtCompilerDirective.WithEngine: case UhtCompilerDirective.WithCoreUObject: case UhtCompilerDirective.WithHotReload: case UhtCompilerDirective.WithVerseVM: case UhtCompilerDirective.WithVerseBPVM: case UhtCompilerDirective.WithTests: return true; default: throw new UhtIceException("Unknown compiler directive flag"); }
```

<a id="sym-17555"></a>

## IsRestrictedDirective

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1235 · method

```
IsRestrictedDirective(UhtCompilerDirective compilerDirective)
```

AST · строки 1235–1259

```
1237 Выбор ветви — switch (compilerDirective)
1238   Операция — { case UhtCompilerDirective.CPPBlock: case UhtCompilerDirective.NotCPPBlock: case UhtCompilerDirective.ZeroBlock: case UhtCompilerDirective.OneBlock: case UhtCompilerDirective.Unrecognized: return false; case UhtCompilerDirective.WithEditor: case UhtCompilerDirective.WithEditorOnlyData: case UhtCompilerDirective.WithEngine: case UhtCompilerDirective.WithCoreUObject: case UhtCompilerDirective.WithHotReload: case UhtCompilerDirective.WithVerseVM: case UhtCompilerDirective.WithVerseBPVM: case UhtCompilerDirective.WithTests: return true; default: throw new UhtIceException("Unknown compiler directive flag"); }
```

<a id="sym-17556"></a>

## SupportsElif

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1261 · method

```
SupportsElif(UhtCompilerDirective compilerDirective)
```

AST · строки 1261–1272

```
1263 Возвращает compilerDirective == UhtCompilerDirective.WithEditor || compilerDirective == UhtCompilerDirective.WithEditorOnlyData || compilerDirective == UhtCompilerDirective.WithHotReload || compilerDirective == UhtCompilerDirective.WithEngine || compilerDirective == UhtCompilerDirective.WithCoreUObject || compilerDirective == UhtCompilerDirective.WithVerseVM || compilerDirective == UhtCompilerDirective.WithVerseBPVM || compilerDirective == UhtCompilerDirective.WithTests
```

<a id="sym-17557"></a>

## SkipVirtualAndAPI

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1274 · method

```
SkipVirtualAndAPI(IUhtTokenReader replayReader)
```

AST · строки 1274–1285

```
1276 Цикл с условием — while (true)
1278   Объявляет — UhtToken peekToken = replayReader.PeekToken();
1279   Если !peekToken.IsValue("virtual") && !peekToken.Value.Span.EndsWith("_API", StringComparison.Ordinal)
1281     Выходит из ближайшего цикла или switch — break;
1283   Вызывает replayReader.ConsumeToken()
```

<a id="sym-17558"></a>

## CheckForConstructor

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1287 · method

```
CheckForConstructor(UhtClass classObj, UhtDeclaration declaration)
```

AST · строки 1287–1399

```
1289 Объявляет — using UhtTokenReplayReaderBorrower borrowedReader = new(HeaderFile, HeaderFile.Data.Memory, declaration.Tokens, UhtTokenType.EndOfDeclaration);
1290 Объявляет — IUhtTokenReader replayReader = borrowedReader.Reader;
1294 Объявляет — bool foundExplicit = replayReader.TryOptional("explicit");
1295 Если replayReader.PeekToken().Value.Span.EndsWith("_API", StringComparison.Ordinal)
1297   Вызывает replayReader.ConsumeToken()
1298   Если !foundExplicit
1300     Вызывает replayReader.TryOptional("explicit")
1305 Если !replayReader.TryOptional(classObj.SourceName) || !replayReader.TryOptional('(')
1308   Возвращает false
1311 Объявляет — bool oiCtor = false;
1312 Объявляет — bool vtCtor = false;
1314 Если !classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasDefaultConstructor) && replayReader.TryOptional(')')
1316   Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.HasDefaultConstructor
1318 Иначе
1318   Если !classObj.ClassExportFlags.HasAllFlags(UhtClassExportFlags.HasObjectInitializerConstructor | UhtClassExportFlags.HasCustomVTableHelperConstructor)
1320     Объявляет — bool isConst = false;
1321     Объявляет — bool isRef = false;
1322     Объявляет — int parenthesesNestingLevel = 1;
1324     Цикл с условием — while (parenthesesNestingLevel != 0)
1326       Объявляет — UhtToken token = replayReader.GetToken();
1327       Если !token
1329         Выходит из ближайшего цикла или switch — break;
1333       Если token.IsValue(',') || token.IsValue('<')
1335         Записывает в oiCtor значение false
1336         Записывает в vtCtor значение false
1337         Выходит из ближайшего цикла или switch — break;
1340       Если token.IsValue('(')
1342         Операция — parenthesesNestingLevel++
1343         Переходит к следующей итерации — continue;
1346       Если token.IsValue(')')
1348         Операция — parenthesesNestingLevel--
1349         Переходит к следующей итерации — continue;
1352       Если token.IsValue("const")
1354         Записывает в isConst значение true
1355         Переходит к следующей итерации — continue;
1358       Если token.IsValue('&')
1360         Записывает в isRef значение true
1361         Переходит к следующей итерации — continue;
1365       Если token.IsValue("FObjectInitializer") || token.IsValue("FPostConstructInitializeProperties")
1367         Записывает в oiCtor значение true
1370       Если token.IsValue("FVTableHelper")
1372         Записывает в vtCtor значение true
1377     Если parenthesesNestingLevel != 0
1379       Вызывает replayReader.SkipBrackets('(', ')', parenthesesNestingLevel)
1382     Если oiCtor && isRef && isConst
1384       Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.HasObjectInitializerConstructor
1385       Вызывает classObj.MetaData.Add(UhtNames.ObjectInitializerConstructorDeclared, "")
1387     Если vtCtor && isRef
1389       Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.HasCustomVTableHelperConstructor
1393 Если !vtCtor
1395   Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.HasConstructor
1398 Возвращает false
```

<a id="sym-17559"></a>

## CheckForDestructor

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1401 · method

```
CheckForDestructor(UhtClass classObj, UhtDeclaration declaration)
```

AST · строки 1401–1419

```
1403 Если classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.HasDestructor)
1405   Возвращает false
1408 Объявляет — using UhtTokenReplayReaderBorrower borrowedReader = new(HeaderFile, HeaderFile.Data.Memory, declaration.Tokens, UhtTokenType.EndOfDeclaration);
1409 Объявляет — IUhtTokenReader replayReader = borrowedReader.Reader;
1411 Вызывает SkipVirtualAndAPI(replayReader)
1413 Если replayReader.TryOptional('~') && replayReader.TryOptional(classObj.SourceName)
1415   Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.HasDestructor
1416   Возвращает true
1418 Возвращает false
```

<a id="sym-17560"></a>

## CheckForSerialize

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1421 · method

```
CheckForSerialize(UhtClass classObj, UhtDeclaration declaration)
```

AST · строки 1421–1500

```
1423 Объявляет — using UhtTokenReplayReaderBorrower borrowedReader = new(HeaderFile, HeaderFile.Data.Memory, declaration.Tokens, UhtTokenType.EndOfDeclaration);
1424 Объявляет — IUhtTokenReader replayReader = borrowedReader.Reader;
1426 Вызывает SkipVirtualAndAPI(replayReader)
1428 Если !replayReader.TryOptional("void") || !replayReader.TryOptional("Serialize") || !replayReader.TryOptional('(')
1432   Возвращает false
1435 Вызывает replayReader.Optional("class")
1437 Объявляет — UhtToken token = replayReader.GetToken();
1439 Объявляет — UhtSerializerArchiveType archiveType = UhtSerializerArchiveType.None;
1440 Если token.IsValue("FArchive")
1442   Если replayReader.TryOptional('&')
1445     Если !replayReader.PeekToken().IsValue(')')
1447       Вызывает replayReader.SkipOne()
1449     Если replayReader.TryOptional(')')
1451       Записывает в archiveType значение UhtSerializerArchiveType.Archive
1455 Иначе
1455   Если token.IsValue("FStructuredArchive")
1457     Если replayReader.TryOptional("::") && replayReader.TryOptional("FRecord")
1461       Если !replayReader.PeekToken().IsValue(')')
1463         Вызывает replayReader.SkipOne()
1465       Если replayReader.TryOptional(')')
1467         Записывает в archiveType значение UhtSerializerArchiveType.StructuredArchiveRecord
1471   Иначе
1471     Если token.IsValue("FStructuredArchiveRecord")
1474       Если !replayReader.PeekToken().IsValue(')')
1476         Вызывает replayReader.SkipOne()
1478       Если replayReader.TryOptional(')')
1480         Записывает в archiveType значение UhtSerializerArchiveType.StructuredArchiveRecord
1484 Если archiveType != UhtSerializerArchiveType.None
1487   Если declaration.CompilerDirectives == UhtCompilerDirective.None || declaration.CompilerDirectives == UhtCompilerDirective.WithEditorOnlyData
1489     Обновляет classObj.SerializerArchiveType операцией |= с archiveType
1490     Записывает в classObj.SerializerDefineScope значение declaration.CompilerDirectives == UhtCompilerDirective.None ? UhtDefineScope.None : UhtDefineScope.EditorOnlyData
1493   Иначе
1494     Вызывает classObj.LogError("Serialize functions must not be inside preprocessor blocks, except for WITH_EDITORONLY_DATA")
1496   Возвращает true
1499 Возвращает false
```

<a id="sym-17561"></a>

## CheckForBeginDestroy

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtHeaderFileParser.cs, строка 1502 · method

```
CheckForBeginDestroy(UhtPartial partial, UhtDeclaration declaration)
```

AST с фрагментами · строки 1502–1517

```
1504 Объявляет — using UhtTokenReplayReaderBorrower borrowedReader = new(HeaderFile, HeaderFile.Data.Memory, declaration.Tokens, UhtTokenType.EndOfDeclaration);
1505 Объявляет — IUhtTokenReader replayReader = borrowedReader.Reader;
1507 Если !replayReader.TryOptional("void") || !replayReader.TryOptional("BeginDestroy") || !replayReader.TryOptional('(')
1511   Возвращает false
1514 Объявляет — partial.HasBeginDestroy = true;
1516 Возвращает true
```

<a id="sym-17562"></a>

## UINTERFACEKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtInterfaceClassParser.cs, строка 24 · method

```
UINTERFACEKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 24–27

```
26 Возвращает ParseUInterface(topScope, ref token)
```

<a id="sym-17563"></a>

## GENERATED_UINTERFACE_BODYKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtInterfaceClassParser.cs, строка 33 · method

```
GENERATED_UINTERFACE_BODYKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 33–48

```
35 Объявляет — UhtClass classObj = (UhtClass)topScope.ScopeType;
37 Вызывает UhtParserHelpers.ParseCompileVersionDeclaration(topScope.TokenReader, topScope.Session.Config!, classObj)
39 Записывает в classObj.GeneratedBodyAccessSpecifier значение topScope.AccessSpecifier
40 Записывает в classObj.GeneratedBodyLineNumber значение topScope.TokenReader.InputLine
42 Если token.IsValue("GENERATED_UINTERFACE_BODY")
44   Записывает в topScope.AccessSpecifier значение UhtAccessSpecifier.Public
45   Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.UsesGeneratedBodyLegacy
47 Возвращает UhtParseResult.Handled
```

<a id="sym-17564"></a>

## ParseUInterface

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtInterfaceClassParser.cs, строка 51 · method

```
ParseUInterface(UhtParsingScope parentScope, ref UhtToken token)
```

AST · строки 51–135

```
53 Объявляет — UhtClass classObj = new(parentScope.HeaderFile, parentScope.HeaderParser.GetNamespace(), parentScope.ScopeType, token.InputLine);
54 Записывает в classObj.ClassType значение UhtClassType.Interface
57 Объявляет — using UhtParsingScope topScope = new(parentScope, classObj, parentScope.Session.GetKeywordTable(UhtTableNames.Interface), UhtAccessSpecifier.Private);
58 Объявляет — const string ScopeName = "interface";
61 Объявляет — using UhtMessageContext tokenContext = new(ScopeName);
64 Объявляет — UhtSpecifierContext specifierContext = new(topScope, topScope.TokenReader, classObj.MetaData);
65 Объявляет — UhtSpecifierParser specifiers = UhtSpecifierParser.GetThreadInstance(specifierContext, ScopeName, parentScope.Session.GetSpecifierTable(UhtTableNames.Interface));
66 Вызывает specifiers.ParseSpecifiers()
67 Записывает в classObj.PrologLineNumber значение topScope.TokenReader.InputLine
68 Обновляет classObj.ClassFlags операцией |= с EClassFlags.Native | EClassFlags.Interface | EClassFlags.Abstract
69 Обновляет classObj.InternalObjectFlags операцией |= с EInternalObjectFlags.Native
72 Вызывает topScope.TokenReader.Require("class")
75 Вызывает topScope.TokenReader.TryOptionalAPIMacro(out UhtToken apiMacroToken)
78 Записывает в classObj.SourceName значение topScope.TokenReader.GetIdentifier().Value.ToString()
81 Вызывает UhtParserHelpers.ParseInheritance(parentScope.HeaderParser, topScope.Session.Config!, out UhtInheritance inheritance)
82 Записывает в classObj.SuperIdentifier значение inheritance.SuperIdentifier
83 Записывает в classObj.VerseInterfaceIdentifiers значение inheritance.VerseInterfaceIdentifiers
84 Записывает в classObj.VerseInterfacesLine значение inheritance.VerseInterfacesLine
85 Если inheritance.BaseIdentifiers.Count > 0
87   Вызывает topScope.TokenReader.LogError($"Interfaces can not contain any extra base classes")
91 Объявляет — UhtEngineNameParts nameParts = UhtUtilities.GetEngineNameParts(classObj.SourceName);
92 Записывает в classObj.EngineName значение nameParts.EngineName.ToString()
95 Если nameParts.Prefix != "U"
97   Вызывает topScope.TokenReader.LogError($"Interface name '{classObj.SourceName}' is invalid, the first class should be identified as 'U{nameParts.EngineName}'")
101 Если classObj.EngineName.Length == 0
103   Вызывает topScope.TokenReader.LogError($"When compiling class definition for '{classObj.SourceName}', attempting to strip prefix results in an empty name. Did you leave off a prefix?")
106 Если apiMacroToken
108   Обновляет classObj.ClassFlags операцией |= с EClassFlags.RequiredAPI
111 Вызывает specifiers.ParseDeferred()
114 Если classObj.IsVerseField
116   Обновляет classObj.ClassFlags операцией |= с EClassFlags.EditInlineNew | EClassFlags.HasInstancedReference
119 Вызывает classObj.Outer?.AddChild(classObj)
121 Вызывает topScope.AddModuleRelativePathToMetaData()
123 Вызывает topScope.HeaderParser.ParseStatements('{', '}', true)
125 Вызывает topScope.TokenReader.Require(';')
127 Если classObj.GeneratedBodyLineNumber == -1
129   Вызывает topScope.TokenReader.LogError("Expected a GENERATED_BODY() at the start of the interface")
134 Возвращает UhtParseResult.Handled
```

<a id="sym-17565"></a>

## NamespaceKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtNamespaceParser.cs, строка 22 · method

```
NamespaceKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 22–25

```
24 Возвращает topScope.Module.Module.AllowUETypesInNamespaces ? ParseNamespace(topScope) : UhtParseResult.Unhandled
```

<a id="sym-17566"></a>

## ParseNamespaceIdentifiers

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtNamespaceParser.cs, строка 27 · method

```
ParseNamespaceIdentifiers(UhtParsingScope topScope)
```

AST · строки 27–43

```
30 Объявляет — int namespaceCount = 0;
31 Если topScope.TokenReader.TryOptionalIdentifier(out UhtToken token)
33   Операция — namespaceCount++
34   Вызывает topScope.HeaderParser.PushNamespace(token)
35   Цикл с условием — while (topScope.TokenReader.TryOptional("::"))
37     Операция — namespaceCount++
38     Вызывает topScope.TokenReader.Optional("inline")
39     Вызывает topScope.HeaderParser.PushNamespace(topScope.TokenReader.GetIdentifier())
42 Возвращает namespaceCount
```

<a id="sym-17567"></a>

## ParseNamespace

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtNamespaceParser.cs, строка 45 · method

```
ParseNamespace(UhtParsingScope parentScope)
```

AST · строки 45–81

```
47 Объявляет — using UhtParsingScope topScope = new(parentScope, parentScope.ScopeType, parentScope.Session.GetKeywordTable(UhtTableNames.Global), UhtAccessSpecifier.Public);
48 Объявляет — const string ScopeName = "namespace";
49 Объявляет — using UhtMessageContext tokenContext = new(ScopeName);
52 Вызывает topScope.TokenReader.OptionalAttributes(false)
55 Объявляет — int namespaceCount = ParseNamespaceIdentifiers(topScope);
58 Если topScope.TokenReader.TryOptional('=')
60   Цикл с условием — while (true)
62     Объявляет — UhtToken skipped = topScope.TokenReader.GetToken();
63     Если skipped.IsSymbol(';')
65       Выходит из ближайшего цикла или switch — break;
70 Иначе
72   Вызывает topScope.HeaderParser.ParseStatements('{', '}', true)
75   Вызывает topScope.TokenReader.Optional(';')
79 Вызывает topScope.HeaderParser.PopNamespaces(namespaceCount)
80 Возвращает UhtParseResult.Handled
```

<a id="sym-17568"></a>

## ClassKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtNativeInterfaceClassParser.cs, строка 24 · method

```
ClassKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 24–38

```
27 Объявляет — using UhtTokenSaveState saveState = new(topScope.TokenReader);
28 Объявляет — UhtToken sourceName = new();
29 Объявляет — UhtToken[] superName = [];
30 Если TryParseIInterface(topScope, out sourceName, out superName)
32   Вызывает saveState.AbandonState()
33   Вызывает ParseIInterface(topScope, ref token, sourceName, superName)
34   Возвращает UhtParseResult.Handled
37 Возвращает UhtParseResult.Unhandled
```

<a id="sym-17569"></a>

## GENERATED_IINTERFACE_BODYKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtNativeInterfaceClassParser.cs, строка 44 · method

```
GENERATED_IINTERFACE_BODYKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 44–60

```
46 Объявляет — UhtClass classObj = (UhtClass)topScope.ScopeType;
48 Вызывает UhtParserHelpers.ParseCompileVersionDeclaration(topScope.TokenReader, topScope.Session.Config!, classObj)
50 Записывает в classObj.GeneratedBodyAccessSpecifier значение topScope.AccessSpecifier
51 Записывает в classObj.GeneratedBodyLineNumber значение topScope.TokenReader.InputLine
52 Записывает в classObj.HasGeneratedBody значение true
54 Если token.IsValue("GENERATED_IINTERFACE_BODY")
56   Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.UsesGeneratedBodyLegacy
57   Записывает в topScope.AccessSpecifier значение UhtAccessSpecifier.Public
59 Возвращает UhtParseResult.Handled
```

<a id="sym-17570"></a>

## TryParseIInterface

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtNativeInterfaceClassParser.cs, строка 63 · method

```
TryParseIInterface(UhtParsingScope parentScope, out UhtToken sourceName, out UhtToken[] superName)
```

AST · строки 63–102

```
65 Объявляет — IUhtTokenReader tokenReader = parentScope.TokenReader;
68 Вызывает tokenReader.TryOptionalAPIMacro(out UhtToken _)
71 Записывает в sourceName значение tokenReader.GetIdentifier()
74 Записывает в superName значение []
75 Если tokenReader.TryOptional(':')
77   Если !tokenReader.TryOptional("public")
79     Возвращает false
81   Записывает в superName значение tokenReader.GetCppIdentifier(UhtCppIdentifierOptions.None).ToArray()
85 Если sourceName.Value.Span[0] != 'I'
87   Возвращает false
91 Если tokenReader.TryOptional(';')
93   Возвращает false
97 Если !tokenReader.TryPeekOptional('{')
99   Возвращает false
101 Возвращает true
```

<a id="sym-17571"></a>

## ParseIInterface

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtNativeInterfaceClassParser.cs, строка 104 · method

```
ParseIInterface(UhtParsingScope parentScope, ref UhtToken token, UhtToken sourceName, UhtToken[] superName)
```

AST · строки 104–146

```
106 Объявляет — IUhtTokenReader tokenReader = parentScope.TokenReader;
108 Объявляет — UhtClass classObj = new(parentScope.HeaderFile, parentScope.HeaderParser.GetNamespace(), parentScope.ScopeType, token.InputLine);
109 Записывает в classObj.ClassType значение UhtClassType.NativeInterface
110 Записывает в classObj.SourceName значение sourceName.Value.ToString()
111 Обновляет classObj.ClassFlags операцией |= с EClassFlags.Native | EClassFlags.Interface
114 Объявляет — UhtEngineNameParts nameParts = UhtUtilities.GetEngineNameParts(classObj.SourceName);
115 Записывает в classObj.EngineName значение nameParts.EngineName.ToString()
118 Если classObj.EngineName.Length == 0
120   Вызывает tokenReader.LogError($"When compiling class definition for '{classObj.SourceName}', attempting to strip prefix results in an empty name. Did you leave off a prefix?")
123 Вызывает classObj.Outer?.AddChild(classObj)
124 Записывает в classObj.SuperIdentifier значение superName
128 Объявляет — bool logUnhandledKeywords = false;
129 Объявляет — string interfaceName = "U" + classObj.EngineName;
130 Перебор — foreach (UhtType outerChild in parentScope.HeaderFile.Children)
132   Если outerChild.SourceName == interfaceName && outerChild is UhtClass outerChildClass && outerChildClass.ClassType == UhtClassType.Interface
134     Записывает в logUnhandledKeywords значение true
135     Выходит из ближайшего цикла или switch — break;
140 Объявляет — using UhtParsingScope topScope = new(parentScope, classObj, parentScope.Session.GetKeywordTable(UhtTableNames.NativeInterface), UhtAccessSpecifier.Private);
141 Объявляет — using UhtMessageContext tokenContext = new("native interface");
142 Вызывает topScope.HeaderParser.ParseStatements('{', '}', logUnhandledKeywords)
143 Вызывает tokenReader.Require(';')
145 Завершает вызов без значения
```

<a id="sym-17572"></a>

## UhtInheritance

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParserHelpers.cs, строка 42 · method

```
UhtInheritance()
```

Границы Ctags · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-17573"></a>

## ParseInheritance

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParserHelpers.cs, строка 59 · method

```
ParseInheritance(UhtHeaderFileParser headerFileParser, IUhtConfig config, out UhtInheritance inheritance)
```

AST · строки 59–106

```
62 Объявляет — string? restrictedPreprocessorContext = headerFileParser.RestrictedPreprocessorContext;
63 Записывает в headerFileParser.RestrictedPreprocessorContext значение "parsing inheritance list"
65 Защищённый блок — try
67   Объявляет — UhtInheritance scratch = new();
68   Объявляет — IUhtTokenReader tokenReader = headerFileParser.TokenReader;
69   Вызывает tokenReader.Optional(':', () => { tokenReader .Require("public", "public access modifier") .RequireCppIdentifier(UhtCppIdentifierOptions.None, identifier => { identifier.RedirectTypeIdentifier(config); scratch.SuperIdentifier = identifier.ToArray(); }) .While(',', () => { tokenReader .Require("public", "public interface access specifier") .RequireCppIdentifier(UhtCppIdentifierOptions.AllowTemplates, identifier => { scratch.BaseIdentifiers.Add(identifier.ToArray()); }); }) .Optional("VINTERFACES", () => { tokenReader.Require('('); tokenReader.RequireList(')', ',', false, () => { tokenReader.RequireCppIdentifier(UhtCppIdentifierOptions.None, identifier => { scratch.VerseInterfaceIdentifiers.Add(identifier.ToArray()); }); }); scratch.VerseInterfacesLine = tokenReader.InputLine; }); })
100   Записывает в inheritance значение scratch
102 finally
104   Записывает в headerFileParser.RestrictedPreprocessorContext значение restrictedPreprocessorContext
```

<a id="sym-17574"></a>

## ParseCompileVersionDeclaration

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParserHelpers.cs, строка 114 · method

```
ParseCompileVersionDeclaration(IUhtTokenReader tokenReader, IUhtConfig config, UhtStruct structObj)
```

AST · строки 114–138

```
118 Объявляет — EGeneratedCodeVersion version = structObj.Module.Module.GeneratedCodeVersion;
119 Если version == EGeneratedCodeVersion.None
121   Записывает в version значение config.DefaultGeneratedCodeVersion
125 Вызывает tokenReader .Require('(') .OptionalIdentifier((ref UhtToken identifier) => { if (!Enum.TryParse(identifier.Value.ToString(), true, out version)) { version = EGeneratedCodeVersion.None; } }) .Require(')')
137 Записывает в structObj.GeneratedCodeVersion значение version
```

<a id="sym-17575"></a>

## UhtParsingScope

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 91 · method

```
UhtParsingScope(UhtHeaderFileParser headerParser, UhtKeywordTable keywordTable)
```

Границы Ctags · строки 91–99

```
93 Записывает в HeaderParser значение headerParser
94 Записывает в TokenReader значение headerParser.TokenReader
95 Записывает в ParentScope значение null
96 Записывает в ScopeType значение headerParser.Module.ScriptPackage
97 Записывает в ScopeKeywordTable значение keywordTable
98 Вызывает HeaderParser.PushScope(this)
```

<a id="sym-17576"></a>

## UhtParsingScope

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 108 · method

```
UhtParsingScope(UhtParsingScope parentScope, UhtType scopeType, UhtKeywordTable keywordTable, UhtAccessSpecifier accessSpecifier)
```

Границы Ctags · строки 108–117

```
110 Записывает в HeaderParser значение parentScope.HeaderParser
111 Записывает в TokenReader значение parentScope.TokenReader
112 Записывает в ParentScope значение parentScope
113 Записывает в ScopeType значение scopeType
114 Записывает в ScopeKeywordTable значение keywordTable
115 Записывает в AccessSpecifier значение accessSpecifier
116 Вызывает HeaderParser.PushScope(this)
```

<a id="sym-17577"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 122 · method

```
Dispose()
```

AST · строки 122–126

```
124 Вызывает Dispose(true)
125 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-17578"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 132 · method

```
Dispose(bool disposing)
```

AST · строки 132–138

```
134 Если disposing
136   Вызывает HeaderParser.PopScope(this)
```

<a id="sym-17579"></a>

## AddModuleRelativePathToMetaData

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 143 · method

```
AddModuleRelativePathToMetaData()
```

AST · строки 143–146

```
145 Вызывает AddModuleRelativePathToMetaData(ScopeType.MetaData, ScopeType.HeaderFile)
```

<a id="sym-17580"></a>

## AddModuleRelativePathToMetaData

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 153 · method

```
AddModuleRelativePathToMetaData(UhtMetaData metaData, UhtHeaderFile headerFile)
```

AST · строки 153–156

```
155 Вызывает metaData.Add(UhtNames.ModuleRelativePath, headerFile.ModuleRelativeFilePath)
```

<a id="sym-17581"></a>

## AddFormattedCommentsAsTooltipMetaData

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 162 · method

```
AddFormattedCommentsAsTooltipMetaData(int metaNameIndex = UhtMetaData.IndexNone)
```

AST · строки 162–165

```
164 Вызывает AddFormattedCommentsAsTooltipMetaData(ScopeType, metaNameIndex)
```

<a id="sym-17582"></a>

## AddFormattedCommentsAsTooltipMetaData

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 172 · method

```
AddFormattedCommentsAsTooltipMetaData(UhtType type, int metaNameIndex = UhtMetaData.IndexNone)
```

AST · строки 172–222

```
176 Если type.MetaData.ContainsKey(UhtNames.ToolTip, metaNameIndex)
178   Завершает вызов без значения
182 Объявляет — ReadOnlySpan<StringView> comments = TokenReader.Comments;
185 Если comments.Length == 0
187   Завершает вызов без значения
191 Объявляет — string mergedString = String.Empty;
192 Если comments.Length == 1
194   Записывает в mergedString значение comments[0].ToString()
195   Вызывает type.MetaData.Add(UhtNames.Comment, metaNameIndex, mergedString)
198 Иначе
199   Объявляет — using BorrowStringBuilder borrower = new(StringBuilderCache.Small);
200   Объявляет — StringBuilder builder = borrower.StringBuilder;
201   Перебор — foreach (StringView comment in comments)
203     Вызывает builder.Append(comment)
205   Записывает в mergedString значение builder.ToString()
206   Вызывает type.MetaData.Add(UhtNames.Comment, metaNameIndex, mergedString)
210 Объявляет — string toolTip = FormatCommentForToolTip(mergedString);
211 Если !String.IsNullOrEmpty(toolTip)
213   Вызывает type.MetaData.Add(UhtNames.ToolTip, metaNameIndex, toolTip)
216   Вызывает TokenReader.ClearComments()
```

<a id="sym-17583"></a>

## HasValidCommentChar

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 230 · method

```
HasValidCommentChar(ReadOnlySpan<char> comments)
```

AST · строки 230–240

```
232 Перебор — foreach (char c in comments)
234   Если UhtFCString.IsAlnum(c) || c > 0xFF
236     Возвращает true
239 Возвращает false
```

<a id="sym-17584"></a>

## FormatCommentForToolTip

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 260 · method

```
FormatCommentForToolTip(string comments)
```

AST · строки 260–443

```
262 Если !HasValidCommentChar(comments)
264   Возвращает String.Empty
268 Объявляет — char[] scratchChars = ArrayPool<char>.Shared.Rent(comments.Length);
269 Вызывает comments.CopyTo(0, scratchChars, 0, comments.Length)
277 Объявляет — int commentsLength = RemoveIgnoreComments(scratchChars, comments.Length);
278 Объявляет — ReadOnlySpan<char> span = scratchChars.AsSpan(0, commentsLength);
279 Объявляет — bool javaDocStyle = span.Contains("/**", StringComparison.Ordinal);
280 Объявляет — bool cStyle = javaDocStyle || span.Contains("/*", StringComparison.Ordinal);
281 Объявляет — bool cppStyle = span.StartsWith("//", StringComparison.Ordinal);
282 Записывает в commentsLength значение javaDocStyle || cStyle ? RemoveBlockCommentMarkers(scratchChars, commentsLength, javaDocStyle) : commentsLength
283 Записывает в commentsLength значение cppStyle ? RemoveLineCommentMarkers(scratchChars, commentsLength) : commentsLength
287 Объявляет — const int SpacesPerTab = 8;
290 Записывает в span значение scratchChars.AsSpan(0, commentsLength)
291 Объявляет — int tabIndex = span.IndexOf('\t');
292 Если tabIndex != -1
294   Объявляет — using BorrowStringBuilder tabsBorrower = new(StringBuilderCache.Small);
295   Объявляет — StringBuilder tabsBuilder = tabsBorrower.StringBuilder;
296   Вызывает UhtFCString.TabsToSpaces(span, SpacesPerTab, true, tabIndex, tabsBuilder)
297   Записывает в commentsLength значение tabsBuilder.Length
298   Если commentsLength > scratchChars.Length
300     Вызывает ArrayPool<char>.Shared.Return(scratchChars)
301     Записывает в scratchChars значение ArrayPool<char>.Shared.Rent(commentsLength)
303   Вызывает tabsBuilder.CopyTo(0, scratchChars, 0, commentsLength)
307 Вложенное определение — static bool IsAllSameChar(ReadOnlySpan<char> line, int startIndex, char testChar)
319 Вложенное определение — static bool IsWhitespaceOrLineSeparator(ReadOnlySpan<char> line)
337 Записывает в span значение scratchChars.AsSpan(0, commentsLength)
338 Объявляет — bool firstLine = true;
339 Объявляет — int maxNumWhitespaceToRemove = 0;
340 Объявляет — int lastNonWhitespaceLength = 0;
341 Объявляет — int outEndPos = 0;
342 Цикл с условием — while (span.Length > 0)
346   Объявляет — int eolIndex = span.IndexOf('\n');
347   Объявляет — ReadOnlySpan<char> line = eolIndex != -1 ? span[..eolIndex] : span;
348   Записывает в span значение eolIndex != -1 ? span[(eolIndex + 1)..] : new ReadOnlySpan<char>()
349   Записывает в line значение line.TrimEnd()
352   Если javaDocStyle || cStyle
355     Объявляет — int pos = 0;
356     Цикл с условием — while (pos < line.Length && UhtFCString.IsWhitespace(line[pos]))
358       Операция — ++pos
362     Если pos < line.Length && line[pos] == '*'
365       Если pos + 1 < line.Length && UhtFCString.IsWhitespace(line[pos + 1])
367         Операция — ++pos
370       Записывает в line значение line[(pos + 1)..]
375   Объявляет — bool isWhitespaceOrLineSeparator = IsWhitespaceOrLineSeparator(line);
376   Если firstLine && isWhitespaceOrLineSeparator
378     Переходит к следующей итерации — continue;
382   Если firstLine
384     Цикл — for (; maxNumWhitespaceToRemove < line.Length; maxNumWhitespaceToRemove++)
386       Если !UhtFCString.IsWhitespace(line[maxNumWhitespaceToRemove])
388         Выходит из ближайшего цикла или switch — break;
391     Записывает в line значение line[maxNumWhitespaceToRemove..]
394   Иначе
397     Цикл — for (int i = 0; i < maxNumWhitespaceToRemove && line.Length > 0; i++)
399       Если !UhtFCString.IsWhitespace(line[0])
401         Выходит из ближайшего цикла или switch — break;
403       Записывает в line значение line[1..]
406     Записывает в scratchChars[outEndPos++] значение '\n'
409   Если line.Length > 0 && !IsAllSameChar(line, 0, '=')
411     Цикл — for (int i = 0; i < line.Length; i++)
413       Записывает в scratchChars[outEndPos++] значение line[i]
417   Если !isWhitespaceOrLineSeparator
419     Записывает в lastNonWhitespaceLength значение outEndPos
421   Записывает в firstLine значение false
424 Записывает в outEndPos значение lastNonWhitespaceLength
428 Объявляет — int outStartPos = 0;
429 Если outStartPos < outEndPos && scratchChars[outStartPos] == '\n'
431   Операция — outStartPos++
435 Если outStartPos < outEndPos && scratchChars[outEndPos - 1] == '\n'
437   Операция — outEndPos--
440 Объявляет — string results = scratchChars.AsSpan(outStartPos, outEndPos - outStartPos).ToString();
441 Вызывает ArrayPool<char>.Shared.Return(scratchChars)
442 Возвращает results
```

<a id="sym-17585"></a>

## RemoveIgnoreComments

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 451 · method

```
RemoveIgnoreComments(char[] comments, int inLength)
```

AST · строки 451–491

```
453 Объявляет — ReadOnlySpan<char> span = comments.AsSpan(0, inLength);
454 Объявляет — int commentStart, commentEnd;
457 Цикл с условием — while ((commentStart = span.IndexOf("/*~", StringComparison.Ordinal)) != -1)
459   Записывает в commentEnd значение span[commentStart..].IndexOf("*/", StringComparison.Ordinal)
460   Если commentEnd != -1
462     Обновляет commentEnd операцией += с 2
463     Вызывает Array.Copy(comments, commentStart + commentEnd, comments, commentStart, span.Length - (commentStart + commentEnd))
464     Записывает в span значение span[..(span.Length - commentEnd)]
467   Иначе
469     Выходит из ближайшего цикла или switch — break;
474 Цикл с условием — while ((commentStart = span.IndexOf("//~", StringComparison.Ordinal)) != -1)
476   Записывает в commentEnd значение span[commentStart..].IndexOf("\n", StringComparison.Ordinal)
477   Если commentEnd != -1
479     Операция — commentEnd++
480     Вызывает Array.Copy(comments, commentStart + commentEnd, comments, commentStart, span.Length - (commentStart + commentEnd))
481     Записывает в span значение span[..(span.Length - commentEnd)]
484   Иначе
485     Записывает в span значение span[..commentStart]
486     Выходит из ближайшего цикла или switch — break;
490 Возвращает span.Length
```

<a id="sym-17586"></a>

## RemoveBlockCommentMarkers

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 500 · method

```
RemoveBlockCommentMarkers(char[] comments, int inLength, bool javaDocStyle)
```

AST · строки 500–547

```
502 Объявляет — int outPos = 0;
503 Объявляет — int inPos = 0;
504 Цикл с условием — while (inPos < inLength)
506   Выбор ветви — switch (comments[inPos])
507     Операция — { case '\r': inPos++; break; case '/': // This block of code is mimicking the old pattern of replacing "/**" with "" followed by "/*" with "". // Thus "//***" -> "/*" -> "" if (javaDocStyle && inPos + 4 < inLength && comments[inPos + 1] == '/' && comments[inPos + 2] == '*' && comments[inPos + 3] == '*' && comments[inPos + 4] == '*') { inPos += 5; } else if (inPos + 2 < inLength && comments[inPos + 1] == '*' && comments[inPos + 2] == '*') { inPos += 3; } else if (inPos + 1 < inLength && comments[inPos + 1] == '*') { inPos += 2; } else { comments[outPos++] = comments[inPos++]; } break; case '*': if (inPos + 1 < inLength && comments[inPos + 1] == '/') { inPos += 2; } else { comments[outPos++] = comments[inPos++]; } break; default: comments[outPos++] = comments[inPos++]; break; }
546 Возвращает outPos
```

<a id="sym-17587"></a>

## RemoveLineCommentMarkers

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 555 · method

```
RemoveLineCommentMarkers(char[] comments, int inLength)
```

AST · строки 555–602

```
557 Объявляет — ReadOnlySpan<char> span = comments.AsSpan(0, inLength);
558 Объявляет — int outPos = 0;
559 Объявляет — int inPos = 0;
560 Цикл с условием — while (inPos < inLength)
562   Выбор ветви — switch (comments[inPos])
563     Операция — { case '\r': inPos++; break; case '/': if (inPos + 1 < inLength && comments[inPos + 1] == '/') { if (inPos + 2 < inLength && comments[inPos + 2] == '/') { inPos += 3; } else { inPos += 2; } } else { comments[outPos++] = comments[inPos++]; } break; case '(': { if (span[inPos..].StartsWith("(cpptext)", StringComparison.Ordinal)) { inPos += 9; } else { comments[outPos++] = comments[inPos++]; } } break; default: comments[outPos++] = comments[inPos++]; break; }
601 Возвращает outPos
```

<a id="sym-17588"></a>

## UhtTokenRecorder

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 620 · method

```
UhtTokenRecorder(UhtParsingScope scope, ref UhtToken initialToken)
```

Границы Ctags · строки 620–631

```
622 Записывает в _scope значение scope
623 Записывает в _compilerDirective значение _scope.HeaderParser.GetCurrentCompositeCompilerDirective()
624 Записывает в _function значение null
625 Записывает в _flushed значение false
626 Если _scope.ScopeType is UhtClass or UhtPartial
628   Вызывает _scope.TokenReader.EnableRecording()
629   Вызывает _scope.TokenReader.RecordToken(ref initialToken)
```

<a id="sym-17589"></a>

## UhtTokenRecorder

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 638 · method

```
UhtTokenRecorder(UhtParsingScope scope, UhtFunction function)
```

Границы Ctags · строки 638–648

```
640 Записывает в _scope значение scope
641 Записывает в _compilerDirective значение _scope.HeaderParser.GetCurrentCompositeCompilerDirective()
642 Записывает в _function значение function
643 Записывает в _flushed значение false
644 Если _scope.ScopeType is UhtClass or UhtPartial
646   Вызывает _scope.TokenReader.EnableRecording()
```

<a id="sym-17590"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 653 · method

```
Dispose()
```

AST · строки 653–656

```
655 Вызывает Stop()
```

<a id="sym-17591"></a>

## Stop

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtParsingScope.cs, строка 662 · method

```
Stop()
```

AST · строки 662–681

```
664 Если !_flushed
666   Записывает в _flushed значение true
667   Если _scope.ScopeType is UhtClass classObj
669     Вызывает classObj.AddDeclaration(_compilerDirective, _scope.TokenReader.RecordedTokens, _function)
670     Вызывает _scope.TokenReader.DisableRecording()
671     Возвращает true
673   Иначе
673     Если _scope.ScopeType is UhtPartial partialObj
675       Вызывает partialObj.AddDeclaration(_compilerDirective, _scope.TokenReader.RecordedTokens, _function)
676       Вызывает _scope.TokenReader.DisableRecording()
677       Возвращает true
680 Возвращает false
```

<a id="sym-17592"></a>

## UPARTIALKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPartialParser.cs, строка 21 · method

```
UPARTIALKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 21–24

```
23 Возвращает ParseUPartial(topScope, token)
```

<a id="sym-17593"></a>

## GENERATED_BODYKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPartialParser.cs, строка 29 · method

```
GENERATED_BODYKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST с фрагментами · строки 29–49

```
31 Объявляет — UhtPartial partial = (UhtPartial)topScope.ScopeType;
32 Если topScope.AccessSpecifier != UhtAccessSpecifier.Public
34   Вызывает topScope.TokenReader.LogError($"{token.Value} must be in the public scope of '{partial.SourceName}', not private or protected.")
37 Если partial.MacroDeclaredLineNumber != -1
39   Вызывает topScope.TokenReader.LogError($"Multiple {token.Value} declarations found in '{partial.SourceName}'")
42 Объявляет — partial.MacroDeclaredLineNumber = topScope.TokenReader.InputLine;
44 Вызывает topScope.TokenReader .Require('(') .Require(')') .OptionalAttributes(false)
48 Возвращает UhtParseResult.Handled
```

<a id="sym-17594"></a>

## ParseUPartial

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPartialParser.cs, строка 52 · method

```
ParseUPartial(UhtParsingScope parentScope, UhtToken keywordToken)
```

AST с фрагментами · строки 52–133

```
54 Объявляет — UhtPartial partial = new(parentScope.HeaderFile, parentScope.HeaderParser.GetNamespace(), parentScope.ScopeType, keywordToken.InputLine);
57 Объявляет — using UhtParsingScope topScope = new(parentScope, partial, parentScope.Session.GetKeywordTable(UhtTableNames.Partial), UhtAccessSpecifier.Public);
59 Объявляет — const string ScopeName = "partial";
60 Объявляет — using UhtMessageContext tokenContext = new(ScopeName);
63 Вызывает topScope.TokenReader .Require('(') .RequireIdentifier((ref UhtToken classToken) => partial.OwnerClassName = classToken.Value.ToString()) .Require(')')
72 Вызывает topScope.TokenReader.OptionalAttributes(false)
73 Вызывает topScope.TokenReader.Require("struct")
74 Вызывает topScope.TokenReader.OptionalAttributes(true)
77 Вызывает topScope.TokenReader.TryOptionalAPIMacro(out UhtToken apiMacroToken)
78 Объявляет — partial.SourceName = topScope.TokenReader.GetIdentifier().Value.ToString();
80 Вызывает topScope.AddModuleRelativePathToMetaData()
83 Фрагмент с неоднозначным синтаксисом — if (partial.SourceName[0] == 'F') { partial.EngineName = partial.SourceName[1..]; } else { // This will be flagged later in the validation phase partial.EngineName = partial.SourceName; topScope.TokenReader.LogError($"partial struct '{partial.SourceName}' must start with 'F' prefix"); } // Check for an empty engine name if (partial.EngineName.Length == 0) { topScope.TokenReader.LogError($"When compiling partial definition for '{partial.SourceName}', attempting to strip prefix results in an empty name. Did you leave off a prefix?"); } // Partials cannot have inheritance topScope.TokenReader.Optional("final"); // Check for inheritance - partials cannot inherit if (topScope.TokenReader.TryOptional(':')) { topScope.TokenReader.LogError($"Partial '{partial.SourceName}' cannot have inheritance. Partials cannot inherit from other structs or partials."); } // Add the comments here for compatibility with old UHT topScope.TokenReader.PeekToken(); topScope.TokenReader.CommitPendingComments(); topScope.AddFormattedCommentsAsTooltipMetaData(); // Add metadata to indicate this is an partial partial.MetaData.Add("IsPartial", "true"); partial.MetaData.Add("OwnerClass", partial.OwnerClassName); UhtCompilerDirective compilerDirective = topScope.HeaderParser.GetCurrentCompositeCompilerDirective(); partial.DefineScope |= compilerDirective.GetDefaultDefineScopes(); partial.Outer?.AddChild(partial); topScope.HeaderParser.ParseStatements('{', '}', true); topScope.TokenReader.Require(';'); if (partial.MacroDeclaredLineNumber == -1) { topScope.TokenReader.LogError("Expected a GENERATED_BODY() at the start of the partial"); } return UhtParseResult.Handled
132 Операция — ;
```

<a id="sym-17595"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 84 · method

```
HasAnyFlags(this UhtPropertyParseOptions inFlags, UhtPropertyParseOptions testFlags)
```

AST · строки 84–87

```
86 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-17596"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 95 · method

```
HasAllFlags(this UhtPropertyParseOptions inFlags, UhtPropertyParseOptions testFlags)
```

AST · строки 95–98

```
97 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-17597"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 107 · method

```
HasExactFlags(this UhtPropertyParseOptions inFlags, UhtPropertyParseOptions testFlags, UhtPropertyParseOptions matchFlags)
```

AST · строки 107–110

```
109 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-17598"></a>

## IsEditorOnly

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 176 · method

```
IsEditorOnly(this UhtPropertyMacroType propertyMacroType)
```

AST · строки 176–183

```
176 Результат выражения — propertyMacroType switch { UhtPropertyMacroType.LayoutArrayEditorOnly or UhtPropertyMacroType.LayoutBitfieldEditorOnly or UhtPropertyMacroType.LayoutFieldEditorOnly => true, _ => false, }
```

<a id="sym-17599"></a>

## IsBitfield

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 190 · method

```
IsBitfield(this UhtPropertyMacroType propertyMacroType)
```

AST · строки 190–196

```
190 Результат выражения — propertyMacroType switch { UhtPropertyMacroType.LayoutBitfield or UhtPropertyMacroType.LayoutBitfieldEditorOnly => true, _ => false, }
```

<a id="sym-17600"></a>

## IsArray

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 203 · method

```
IsArray(this UhtPropertyMacroType propertyMacroType)
```

AST · строки 203–209

```
203 Результат выражения — propertyMacroType switch { UhtPropertyMacroType.LayoutArray or UhtPropertyMacroType.LayoutArrayEditorOnly => true, _ => false, }
```

<a id="sym-17601"></a>

## HasInitializer

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 216 · method

```
HasInitializer(this UhtPropertyMacroType propertyMacroType)
```

AST · строки 216–222

```
216 Результат выражения — propertyMacroType switch { UhtPropertyMacroType.LayoutFieldInitialized or UhtPropertyMacroType.VerseField => true, _ => false, }
```

<a id="sym-17602"></a>

## IsVerseField

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 229 · method

```
IsVerseField(this UhtPropertyMacroType propertyMacroType)
```

AST · строки 229–234

```
229 Результат выражения — propertyMacroType switch { UhtPropertyMacroType.VerseField => true, _ => false, }
```

<a id="sym-17603"></a>

## MacroName

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 242 · method

```
MacroName(this UhtPropertyMacroType propertyMacroType)
```

AST · строки 242–254

```
242 Результат выражения — propertyMacroType switch { UhtPropertyMacroType.LayoutArray => "LAYOUT_ARRAY", UhtPropertyMacroType.LayoutArrayEditorOnly => "LAYOUT_ARRAY_EDITORONLY", UhtPropertyMacroType.LayoutBitfield => "LAYOUT_BITFIELD", UhtPropertyMacroType.LayoutBitfieldEditorOnly => "LAYOUT_BITFIELD_EDITORONLY", UhtPropertyMacroType.LayoutField => "LAYOUT_FIELD", UhtPropertyMacroType.LayoutFieldEditorOnly => "LAYOUT_FIELD_EDITORONLY", UhtPropertyMacroType.LayoutFieldInitialized => "LAYOUT_FIELD_INITIALIZED", UhtPropertyMacroType.VerseField => "UE_VERSE_FIELD", _ => throw new UhtIceException("Invalid macro name for UhtPropertyMacroType"), }
```

<a id="sym-17604"></a>

## MacroNameAndValue

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 261 · method

```
MacroNameAndValue(this UhtPropertyMacroType propertyMacroType)
```

AST · строки 261–262

```
261 Результат выражения — new KeyValuePair<StringView, UhtPropertyMacroType>(propertyMacroType.MacroName(), propertyMacroType)
```

<a id="sym-17605"></a>

## UhtPropertyDelegate

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 272 · method

```
UhtPropertyDelegate(UhtParsingScope topScope, UhtProperty property, ref UhtToken nameToken, UhtPropertyMacroType propertyMacroType)
```

Явное объявление · строки 272–272

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17606"></a>

## UhtThreadBorrower

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 321 · method

```
UhtThreadBorrower(bool _)
```

Границы Ctags · строки 321–333

```
323 Объявляет — List<T> cache = s_tls.Value!;
324 Если cache.Count == 0
326   Записывает в _instance значение new()
329 Иначе
330   Записывает в _instance значение cache[^1]
331   Вызывает cache.RemoveAt(cache.Count - 1)
```

<a id="sym-17607"></a>

## Dispose

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 338 · method

```
Dispose()
```

AST · строки 338–341

```
340 Вызывает s_tls.Value!.Add(_instance)
```

<a id="sym-17608"></a>

## UhtPreResolveProperty

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 363 · method

```
UhtPreResolveProperty(UhtPropertySettings propertySettings)
```

Границы Ctags · строки 363–365

```
364 Пустое тело функции.
```

<a id="sym-17609"></a>

## UhtPreResolveProperty

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 372 · method

```
UhtPreResolveProperty(UhtInputCacheReader reader, UhtType outer)
```

Границы Ctags · строки 372–374

```
373 Пустое тело функции.
```

<a id="sym-17610"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 380 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 380–383

```
382 Вызывает base.Write(writer)
```

<a id="sym-17611"></a>

## IsSameType

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 386 · method

```
IsSameType(UhtProperty other)
```

AST · строки 386–389

```
388 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-17612"></a>

## AppendText

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 392 · method

```
AppendText(StringBuilder builder, UhtPropertyTextType textType, bool isTemplateArgument)
```

AST · строки 392–395

```
394 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-17613"></a>

## AppendFunctionThunkParameterGet

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 398 · method

```
AppendFunctionThunkParameterGet(StringBuilder builder)
```

AST · строки 398–401

```
400 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-17614"></a>

## AppendNullConstructorArg

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 404 · method

```
AppendNullConstructorArg(StringBuilder builder, bool isInitializer)
```

AST · строки 404–407

```
406 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-17615"></a>

## SanitizeDefaultValue

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 410 · method

```
SanitizeDefaultValue(IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

AST · строки 410–413

```
412 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-17616"></a>

## UhtPropertyCategoryExtraContext

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 416 · method

```
UhtPropertyCategoryExtraContext(UhtPropertyCategory Category)
```

Границы Ctags с фрагментами · строки 416–430

```
418 Операция — #region IMessageExtraContext implementation
420 Объявляет — public IEnumerable<object?>? MessageExtraContext
422 Фрагмент с неоднозначным синтаксисом — get
424 Объявляет — Stack<object?> extraContext = new(1);
425 Вызывает extraContext.Push(Category.GetHintText())
426 Возвращает extraContext
429 Операция — #endregion
```

<a id="sym-17617"></a>

## Parse

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 458 · method

```
Parse(UhtParsingScope topScope, EPropertyFlags disallowPropertyFlags, UhtPropertyParseOptions options, UhtPropertyCategory category, UhtPropertyDelegate propertyDelegate)
```

AST · строки 458–478

```
461 Объявляет — using UhtThreadBorrower<UhtPropertySpecifierContext> borrower = new(true);
462 Объявляет — UhtPropertySpecifierContext specifierContext = borrower.Instance;
463 Записывает в specifierContext.Type значение topScope.ScopeType
464 Записывает в specifierContext.TokenReader значение topScope.TokenReader
465 Записывает в specifierContext.AccessSpecifier значение topScope.AccessSpecifier
466 Записывает в specifierContext.MessageSite значение topScope.TokenReader
467 Вызывает specifierContext.PropertySettings.Reset(specifierContext.Type, 0, category, disallowPropertyFlags)
468 Записывает в specifierContext.MetaData значение specifierContext.PropertySettings.MetaData
469 Записывает в specifierContext.MetaNameIndex значение UhtMetaData.IndexNone
470 Записывает в specifierContext.SeenEditSpecifier значение false
471 Записывает в specifierContext.SeenBlueprintWriteSpecifier значение false
472 Записывает в specifierContext.SeenBlueprintReadOnlySpecifier значение false
473 Записывает в specifierContext.SeenBlueprintGetterSpecifier значение false
475 Объявляет — UhtPropertyCategoryExtraContext extraContext = new(category);
476 Объявляет — using UhtMessageContext tokenContext = new(extraContext);
477 Вызывает ParseInternal(topScope, options, specifierContext, propertyDelegate)
```

<a id="sym-17618"></a>

## ResolveProperty

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 487 · method

```
ResolveProperty(UhtPropertyResolvePhase resolvePhase, UhtPropertySettings propertySettings)
```

AST · строки 487–493

```
489 Вызывает Debug.Assert(propertySettings.TypeTokens.AllTokens.Length > 0)
490 Объявляет — using UhtTokenReplayReaderBorrower borrowedReader = new(propertySettings.Outer, propertySettings.Outer.HeaderFile.Data.Memory, propertySettings.TypeTokens.AllTokens, UhtTokenType.EndOfType);
491 Объявляет — UhtPropertyResolveArgs args = new(resolvePhase, propertySettings, borrowedReader.Reader);
492 Возвращает args.ResolveProperty()
```

<a id="sym-17619"></a>

## ResolveChildren

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 502 · method

```
ResolveChildren(UhtType type, UhtPropertyParseOptions options)
```

AST · строки 502–533

```
504 Объявляет — UhtPropertyOptions propertyOptions = UhtPropertyOptions.None;
505 Если options.HasAnyFlags(UhtPropertyParseOptions.NoAutoConst)
507   Обновляет propertyOptions операцией |= с UhtPropertyOptions.NoAutoConst
509 Объявляет — bool inSymbolTable = type.EngineType.AddChildrenToSymbolTable();
511 Объявляет — UhtPropertySettings? propertySettings = s_tlsPropertySettings.Value;
512 Если propertySettings == null
514   Выбрасывает исключение — throw new UhtIceException("Unable to acquire threaded property settings");
517 Цикл — for (int index = 0; index < type.Children.Count; ++index)
519   Если type.Children[index] is UhtPreResolveProperty property
521     Вызывает propertySettings.Reset(property, propertyOptions)
522     Объявляет — UhtProperty? resolved = ResolveProperty(UhtPropertyResolvePhase.Resolving, propertySettings);
523     Если resolved != null
525       Если inSymbolTable && resolved != property
527         Вызывает type.Session.ReplaceTypeInSymbolTable(property, resolved)
529       Записывает в type.Children[index] значение resolved
```

<a id="sym-17620"></a>

## ResolvePropertyType

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 542 · method

```
ResolvePropertyType(UhtPropertyResolveArgs args, UhtPropertyType propertyType)
```

AST · строки 542–638

```
544 Объявляет — UhtProperty? outProperty = propertyType.Delegate(args);
545 Если outProperty == null
547   Возвращает null
551 Если propertyType.Options.HasAnyFlags(UhtPropertyTypeOptions.Simple)
553   Если !args.SkipExpectedType()
555     Возвращает null
560 Если outProperty.PropertyCategory == UhtPropertyCategory.Member
563   Объявляет — UhtClass? outerClass = outProperty.Outer as UhtClass;
564   Если outerClass != null && outerClass.ClassFlags.HasAnyFlags(EClassFlags.Const)
567     Если args.TokenReader.TryOptional("const")
569       Вызывает outProperty.MetaData.Add(UhtNames.NativeConst, "")
574 Иначе
575   Если args.TokenReader.TryOptional("const")
577     Вызывает outProperty.MetaData.Add(UhtNames.NativeConst, "")
578     Обновляет outProperty.PropertyFlags операцией |= с EPropertyFlags.ConstParm
583 Если args.TokenReader.TryOptional('*')
585   Вызывает args.TokenReader.LogError($"Inappropriate '*' on variable of type '{outProperty.GetUserFacingDecl()}', cannot have an exposed pointer to this type.")
589 Если args.TokenReader.TryOptional('&')
591   Выбор ветви — switch (outProperty.PropertyCategory)
592     Операция — { case UhtPropertyCategory.RegularParameter: case UhtPropertyCategory.Return: outProperty.PropertyFlags |= EPropertyFlags.OutParm; //@TODO: UCREMOVAL: How to determine if we have a ref param? if (outProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm)) { outProperty.PropertyFlags |= EPropertyFlags.ReferenceParm; } break; case UhtPropertyCategory.ReplicatedParameter: outProperty.PropertyFlags |= EPropertyFlags.ReferenceParm; break; default: break; }
612   Если outProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.ConstParm)
614     Записывает в outProperty.RefQualifier значение UhtPropertyRefQualifier.ConstRef
617   Иначе
618     Записывает в outProperty.RefQualifier значение UhtPropertyRefQualifier.NonConstRef
622 Если !args.IsTemplate
624   Если !args.TokenReader.IsEOF
626     Выбрасывает исключение — throw new UhtTokenException(args.TokenReader, args.TokenReader.PeekToken(), "end of type declaration");
630 Иначе
631   Объявляет — ref UhtToken token = ref args.TokenReader.PeekToken();
632   Если !token.IsSymbol(',') && !token.IsSymbol('>')
634     Выбрасывает исключение — throw new UhtTokenException(args.TokenReader, args.TokenReader.PeekToken(), "end of type declaration");
637 Возвращает outProperty
```

<a id="sym-17621"></a>

## ParseInternal

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 640 · method

```
ParseInternal(UhtParsingScope topScope, UhtPropertyParseOptions options, UhtPropertySpecifierContext specifierContext, UhtPropertyDelegate propertyDelegate)
```

AST · строки 640–822

```
642 Объявляет — UhtPropertySettings propertySettings = specifierContext.PropertySettings;
643 Объявляет — IUhtTokenReader tokenReader = topScope.TokenReader;
645 Записывает в propertySettings.LineNumber значение tokenReader.InputLine
647 Если propertySettings.PropertyCategory == UhtPropertyCategory.Member
649   Объявляет — UhtCompilerDirective compilerDirective = topScope.HeaderParser.GetCurrentCompositeCompilerDirective();
650   Если compilerDirective.HasAnyFlags(UhtCompilerDirective.WithEditorOnlyData)
652     Обновляет propertySettings.PropertyFlags операцией |= с EPropertyFlags.EditorOnly
653     Обновляет propertySettings.DefineScope операцией |= с UhtDefineScope.EditorOnlyData
655   Иначе
655     Если compilerDirective.HasAnyFlags(UhtCompilerDirective.WithEditor)
660       Объявляет — UHTManifest.Module module = topScope.Module.Module;
661       Объявляет — bool isEditorModule = module.ModuleType == UHTModuleType.EngineEditor || module.ModuleType == UHTModuleType.GameEditor || module.ModuleType == UHTModuleType.EngineUncooked || module.ModuleType == UHTModuleType.GameUncooked;
666       Если !isEditorModule
668         Вызывает tokenReader.LogError("UProperties should not be wrapped by WITH_EDITOR, use WITH_EDITORONLY_DATA instead.")
671   Обновляет propertySettings.DefineScope операцией |= с (compilerDirective & ~(UhtCompilerDirective.WithEditorOnlyData | UhtCompilerDirective.WithEditor)).GetDefaultDefineScopes()
675 Вызывает PreParseType(specifierContext, false)
678 Если propertySettings.PropertyCategory == UhtPropertyCategory.Return
680   Вызывает tokenReader .Optional("inline") .Optional("FORCENOINLINE") .OptionalStartsWith("FORCEINLINE")
687 Объявляет — bool hasWrapperBrackets = false;
688 Объявляет — UhtPropertyMacroType propertyMacroType = UhtPropertyMacroType.None;
689 Если options.HasAnyFlags(UhtPropertyParseOptions.ParseMacros)
691   Объявляет — ref UhtToken propertyToken = ref tokenReader.PeekToken();
692   Если propertyToken.IsIdentifier()
694     Если s_macroTypes.TryGetValue(propertyToken.Value, out propertyMacroType)
696       Вызывает tokenReader.ConsumeToken()
697       Вызывает tokenReader.Require('(')
698       Записывает в hasWrapperBrackets значение tokenReader.TryOptional('(')
699       Если propertyMacroType.IsEditorOnly()
701         Обновляет propertySettings.PropertyFlags операцией |= с EPropertyFlags.EditorOnly
702         Обновляет propertySettings.DefineScope операцией |= с UhtDefineScope.EditorOnlyData
712   Иначе
713     Вызывает tokenReader.ConsumeToken()
718 Вызывает tokenReader.Optional("mutable")
721 Объявляет — UhtTypeTokens typeTokens = UhtTypeTokens.Gather(tokenReader);
724 Если typeTokens.AllTokens.Length < 1
726   Выбрасывает исключение — throw new UhtException(tokenReader, $"{propertySettings.PropertyCategory.GetHintText()}: Missing variable type or name");
730 Если hasWrapperBrackets
732   Вызывает tokenReader.Require(')')
736 Если propertySettings.PropertyFlags.HasAnyFlags(propertySettings.DisallowPropertyFlags)
738   Объявляет — EPropertyFlags extraFlags = propertySettings.PropertyFlags & propertySettings.DisallowPropertyFlags;
739   Вызывает tokenReader.LogError($"Specified type modifiers not allowed here '{String.Join(" | ", extraFlags.ToStringList())}'")
742 Если options.HasAnyFlags(UhtPropertyParseOptions.AddModuleRelativePath)
744   Вызывает UhtParsingScope.AddModuleRelativePathToMetaData(propertySettings.MetaData, topScope.HeaderFile)
748 Если propertyMacroType != UhtPropertyMacroType.None
750   Вызывает tokenReader.Require(',')
751   Объявляет — UhtToken nameToken = tokenReader.GetIdentifier();
752   Если propertyMacroType.IsArray()
754     Вызывает tokenReader.Require(',')
755     Вызывает RequireArray(tokenReader, propertySettings, ref nameToken, ')')
756     Вызывает tokenReader.Require(')')
758   Иначе
758     Если propertyMacroType.IsBitfield()
760       Вызывает tokenReader.Require(',')
761       Вызывает RequireBitfield(tokenReader, propertySettings, ref nameToken)
762       Вызывает tokenReader.Require(')')
764     Иначе
764       Если propertyMacroType.HasInitializer()
766         Вызывает tokenReader.Require(',')
767         Вызывает tokenReader.SkipBrackets('(', ')', 1)
770       Иначе
771         Вызывает tokenReader.Require(')')
774   Вызывает Finalize(topScope, options, specifierContext, ref nameToken, typeTokens, propertyMacroType, propertyDelegate)
776 Иначе
776   Если options.HasAnyFlags(UhtPropertyParseOptions.List)
778     Объявляет — UhtToken nameToken = typeTokens.ExtractTrailingIdentifier(tokenReader, propertySettings);
779     Вызывает CheckForOptionalParts(tokenReader, propertySettings, ref nameToken)
781     Вызывает Finalize(topScope, options, specifierContext, ref nameToken, typeTokens, propertyMacroType, propertyDelegate)
784     Если tokenReader.TryOptional(',')
786       Выбрасывает исключение — throw new UhtException(tokenReader, $"Comma delimited properties are not supported");
789   Иначе
789     Если options.HasAnyFlags(UhtPropertyParseOptions.CommaSeparatedName)
791       Вызывает tokenReader.Require(',')
792       Объявляет — UhtToken nameToken = tokenReader.GetIdentifier();
793       Вызывает CheckForOptionalParts(tokenReader, propertySettings, ref nameToken)
794       Вызывает Finalize(topScope, options, specifierContext, ref nameToken, typeTokens, propertyMacroType, propertyDelegate)
796     Иначе
796       Если options.HasAnyFlags(UhtPropertyParseOptions.FunctionNameIncluded)
798         Объявляет — UhtToken nameToken = typeTokens.AllTokens.Span[^1];
799         Записывает в nameToken.Value значение new StringView("Function")
800         Если CheckForOptionalParts(tokenReader, propertySettings, ref nameToken)
802           Записывает в nameToken значение tokenReader.GetIdentifier("function name")
805         Иначе
806           Записывает в nameToken значение typeTokens.ExtractTrailingIdentifier(tokenReader, propertySettings)
808         Вызывает Finalize(topScope, options, specifierContext, ref nameToken, typeTokens, propertyMacroType, propertyDelegate)
810       Иначе
810         Если options.HasAnyFlags(UhtPropertyParseOptions.NameIncluded)
812           Объявляет — UhtToken nameToken = typeTokens.ExtractTrailingIdentifier(tokenReader, propertySettings);
813           Вызывает CheckForOptionalParts(tokenReader, propertySettings, ref nameToken)
814           Вызывает Finalize(topScope, options, specifierContext, ref nameToken, typeTokens, propertyMacroType, propertyDelegate)
817         Иначе
818           Объявляет — UhtToken nameToken = new();
819           Вызывает CheckForOptionalParts(tokenReader, propertySettings, ref nameToken)
820           Вызывает Finalize(topScope, options, specifierContext, ref nameToken, typeTokens, propertyMacroType, propertyDelegate)
```

<a id="sym-17622"></a>

## PreParseType

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 831 · method

```
PreParseType(UhtPropertySpecifierContext specifierContext, bool isTemplateArgument)
```

AST · строки 831–914

```
833 Объявляет — UhtPropertySettings propertySettings = specifierContext.PropertySettings;
834 Объявляет — IUhtTokenReader tokenReader = specifierContext.TokenReader;
835 Объявляет — UhtSession session = specifierContext.Type.Session;
841 Объявляет — bool isMember = propertySettings.PropertyCategory == UhtPropertyCategory.Member;
842 Объявляет — bool parseSpecifiers = (isMember && !isTemplateArgument) || tokenReader.TryOptional("UPARAM");
844 Объявляет — UhtSpecifierParser specifiers = UhtSpecifierParser.GetThreadInstance(specifierContext, "Variable", isMember ? session.GetSpecifierTable(UhtTableNames.PropertyMember) : session.GetSpecifierTable(UhtTableNames.PropertyArgument));
846 Если parseSpecifiers
848   Вызывает specifiers.ParseSpecifiers()
851 Если propertySettings.PropertyCategory != UhtPropertyCategory.Member && !isTemplateArgument
854   Если tokenReader.TryOptional("const")
856     Обновляет propertySettings.PropertyFlags операцией |= с EPropertyFlags.ConstParm
857     Вызывает propertySettings.MetaData.Add(UhtNames.NativeConst, "")
862 Если parseSpecifiers
864   Вызывает specifiers.ParseDeferred()
869 Если specifierContext.SeenBlueprintGetterSpecifier && !specifierContext.SeenBlueprintWriteSpecifier
871   Обновляет propertySettings.PropertyFlags операцией |= с EPropertyFlags.BlueprintReadOnly
874 Если propertySettings.MetaData.ContainsKey(UhtNames.ExposeOnSpawn)
876   Обновляет propertySettings.PropertyFlags операцией |= с EPropertyFlags.ExposeOnSpawn
879 Если !isTemplateArgument
881   Объявляет — UhtAccessSpecifier accessSpecifier = specifierContext.AccessSpecifier;
882   Если accessSpecifier == UhtAccessSpecifier.Public || propertySettings.PropertyCategory != UhtPropertyCategory.Member
884     Обновляет propertySettings.PropertyFlags операцией &= с ~EPropertyFlags.Protected
885     Обновляет propertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.Public
886     Обновляет propertySettings.PropertyExportFlags операцией &= с ~(UhtPropertyExportFlags.Private | UhtPropertyExportFlags.Protected)
888     Обновляет propertySettings.PropertyFlags операцией &= с ~EPropertyFlags.NativeAccessSpecifiers
889     Обновляет propertySettings.PropertyFlags операцией |= с EPropertyFlags.NativeAccessSpecifierPublic
891   Иначе
891     Если accessSpecifier == UhtAccessSpecifier.Protected
893       Обновляет propertySettings.PropertyFlags операцией |= с EPropertyFlags.Protected
894       Обновляет propertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.Protected
895       Обновляет propertySettings.PropertyExportFlags операцией &= с ~(UhtPropertyExportFlags.Public | UhtPropertyExportFlags.Private)
897       Обновляет propertySettings.PropertyFlags операцией &= с ~EPropertyFlags.NativeAccessSpecifiers
898       Обновляет propertySettings.PropertyFlags операцией |= с EPropertyFlags.NativeAccessSpecifierProtected
900     Иначе
900       Если accessSpecifier == UhtAccessSpecifier.Private
902         Обновляет propertySettings.PropertyFlags операцией &= с ~EPropertyFlags.Protected
903         Обновляет propertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.Private
904         Обновляет propertySettings.PropertyExportFlags операцией &= с ~(UhtPropertyExportFlags.Public | UhtPropertyExportFlags.Protected)
906         Обновляет propertySettings.PropertyFlags операцией &= с ~EPropertyFlags.NativeAccessSpecifiers
907         Обновляет propertySettings.PropertyFlags операцией |= с EPropertyFlags.NativeAccessSpecifierPrivate
910       Иначе
911         Выбрасывает исключение — throw new UhtIceException("Unknown access level");
```

<a id="sym-17623"></a>

## Finalize

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 927 · method

```
Finalize(UhtParsingScope topScope, UhtPropertyParseOptions options, UhtPropertySpecifierContext specifierContext, ref UhtToken nameToken, UhtTypeTokens typeTokens, UhtPropertyMacroType propertyMacroType, UhtPropertyDelegate propertyDelegate)
```

AST · строки 927–1026

```
930 Объявляет — UhtPropertySettings propertySettings = specifierContext.PropertySettings;
931 Записывает в propertySettings.TypeTokens значение new(typeTokens, 0)
932 Объявляет — IUhtTokenReader tokenReader = specifierContext.TokenReader;
934 Записывает в propertySettings.SourceName значение propertySettings.PropertyCategory == UhtPropertyCategory.Return ? "ReturnValue" : nameToken.Value.ToString()
937 Объявляет — UhtProperty newProperty = ResolveProperty(UhtPropertyResolvePhase.Parsing, propertySettings) ?? new UhtPreResolveProperty(propertySettings);
940 Если newProperty.PropertyCategory == UhtPropertyCategory.Member
942   Если !newProperty.Module.IsPartOfEngine && newProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.Edit | EPropertyFlags.BlueprintVisible) && !newProperty.MetaData.ContainsKey(UhtNames.Category)
946     Вызывает newProperty.MetaData.Add(UhtNames.Category, newProperty.Outer!.EngineName)
952 Объявляет — int deprecatedIndex = newProperty.SourceName.IndexOf("_DEPRECATED", StringComparison.Ordinal);
953 Объявляет — int nativizedPropertyPostfixIndex = newProperty.SourceName.IndexOf("__pf", StringComparison.Ordinal);
954 Объявляет — bool ignoreDeprecatedWord = (nativizedPropertyPostfixIndex != -1) && (nativizedPropertyPostfixIndex > deprecatedIndex);
955 Если (deprecatedIndex != -1) && !ignoreDeprecatedWord
957   Если deprecatedIndex != newProperty.SourceName.Length - 11
959     Вызывает tokenReader.LogError("Deprecated variables must end with _DEPRECATED")
963   Объявляет — bool blueprintVisible = newProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintVisible);
964   Объявляет — bool warnOnGetter = blueprintVisible && !newProperty.MetaData.ContainsKey(UhtNames.BlueprintGetter);
965   Объявляет — bool warnOnSetter = blueprintVisible && !newProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintReadOnly) && !newProperty.MetaData.ContainsKey(UhtNames.BlueprintSetter);
967   Если warnOnGetter
969     Вызывает tokenReader.LogWarning($"{newProperty.PropertyCategory.GetHintText()}: Deprecated property '{newProperty.SourceName}' should not be marked as blueprint visible without having a BlueprintGetter")
972   Если warnOnSetter
974     Вызывает tokenReader.LogWarning($"{newProperty.PropertyCategory.GetHintText()}: Deprecated property '{newProperty.SourceName}' should not be marked as blueprint writable without having a BlueprintSetter")
978   Если newProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.Edit | EPropertyFlags.EditConst) || // Property is marked as editable (!blueprintVisible && newProperty.PropertyFlags.HasAnyFlags(EPropertyFlags.BlueprintReadOnly) && !newProperty.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.ImpliedBlueprintPure))
982     Вызывает tokenReader.LogWarning($"{newProperty.PropertyCategory.GetHintText()}: Deprecated property '{newProperty.SourceName}' should not be marked as visible or editable")
985   Обновляет newProperty.PropertyFlags операцией |= с EPropertyFlags.Deprecated
986   Записывает в newProperty.EngineName значение newProperty.SourceName[..deprecatedIndex]
991 Если newProperty.PropertyCategory == UhtPropertyCategory.Member
993   Объявляет — UhtSpecifierParser specifiers = UhtSpecifierParser.GetThreadInstance(specifierContext, newProperty.SourceName, specifierContext.Type.Session.GetSpecifierTable(UhtTableNames.PropertyMember));
995   Вызывает specifiers.ParseFieldMetaData()
996   Вызывает tokenReader.SkipWhitespaceAndComments()
997   Вызывает tokenReader.CommitPendingComments()
998   Вызывает topScope.AddFormattedCommentsAsTooltipMetaData(newProperty)
1002 Если propertyMacroType.IsVerseField()
1004   Обновляет newProperty.PropertyExportFlags операцией |= с UhtPropertyExportFlags.VerseField
1008 Записывает в (bool wasMangled, string result) значение newProperty.GetMangledEngineName()
1009 Если wasMangled
1011   Если !newProperty.MetaData.ContainsKey(UhtNames.DisplayName)
1013     Вызывает newProperty.MetaData.Add(UhtNames.DisplayName, newProperty.StrippedEngineName.ToString())
1015   Записывает в newProperty.EngineName значение result
1018 Вызывает propertyDelegate(topScope, newProperty, ref nameToken, propertyMacroType)
1021 Если newProperty.PropertyCategory != UhtPropertyCategory.Return || !options.HasAnyFlags(UhtPropertyParseOptions.DontAddReturn)
1023   Вызывает topScope.ScopeType.AddChild(newProperty)
1025 Возвращает newProperty
```

<a id="sym-17624"></a>

## CheckForOptionalParts

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1028 · method

```
CheckForOptionalParts(IUhtTokenReader tokenReader, UhtPropertySettings propertySettings, ref UhtToken nameToken)
```

AST · строки 1028–1045

```
1030 Объявляет — bool gotOptionalParts = false;
1032 Если tokenReader.TryOptional('[')
1034   Вызывает RequireArray(tokenReader, propertySettings, ref nameToken, ']')
1035   Вызывает tokenReader.Require(']')
1036   Записывает в gotOptionalParts значение true
1039 Если tokenReader.TryOptional(':')
1041   Вызывает RequireBitfield(tokenReader, propertySettings, ref nameToken)
1042   Записывает в gotOptionalParts значение true
1044 Возвращает gotOptionalParts
```

<a id="sym-17625"></a>

## RequireBitfield

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1047 · method

```
RequireBitfield(IUhtTokenReader tokenReader, UhtPropertySettings propertySettings, ref UhtToken nameToken)
```

AST · строки 1047–1054

```
1049 Если !tokenReader.TryOptionalConstInt(out int bitfieldSize) || bitfieldSize != 1
1051   Выбрасывает исключение — throw new UhtException(tokenReader, $"Bad or missing bit field size for '{nameToken.Value}', must be 1.");
1053 Записывает в propertySettings.IsBitfield значение true
```

<a id="sym-17626"></a>

## RequireArray

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1056 · method

```
RequireArray(IUhtTokenReader tokenReader, UhtPropertySettings propertySettings, ref UhtToken nameToken, char terminator)
```

AST · строки 1056–1064

```
1059 Записывает в propertySettings.ArrayDimensions значение tokenReader.GetRawString(terminator, UhtRawStringOptions.DontConsumeTerminator).ToString()
1060 Если propertySettings.ArrayDimensions.Length == 0
1062   Выбрасывает исключение — throw new UhtException(tokenReader, $"{propertySettings.PropertyCategory.GetHintText()} {nameToken.Value}: Missing array dimensions or terminating '{terminator}'");
```

<a id="sym-17627"></a>

## UPROPERTYKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1076 · method

```
UPROPERTYKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 1076–1094

```
1078 Объявляет — UhtPropertyParseOptions options = UhtPropertyParseOptions.ParseMacros | UhtPropertyParseOptions.List | UhtPropertyParseOptions.AddModuleRelativePath;
1079 Вызывает UhtPropertyParser.Parse(topScope, EPropertyFlags.ParmFlags, options, UhtPropertyCategory.Member, s_propertyDelegate)
1080 Вызывает topScope.TokenReader.Require(';')
1084 Цикл с условием — while (true)
1086   Объявляет — UhtToken nextToken = topScope.TokenReader.PeekToken();
1087   Если !nextToken.IsSymbol(';')
1089     Выходит из ближайшего цикла или switch — break;
1091   Вызывает topScope.TokenReader.ConsumeToken()
1093 Возвращает UhtParseResult.Handled
```

<a id="sym-17628"></a>

## PropertyParsed

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1099 · method

```
PropertyParsed(UhtParsingScope topScope, UhtProperty property, ref UhtToken nameToken, UhtPropertyMacroType propertyMacroType)
```

AST · строки 1099–1112

```
1101 Объявляет — IUhtTokenReader tokenReader = topScope.TokenReader;
1104 Если tokenReader.TryOptional('=')
1106   Вызывает tokenReader.SkipUntil(';')
1108 Иначе
1108   Если tokenReader.TryOptional('{')
1110     Вызывает tokenReader.SkipBrackets('{', '}', 1)
```

<a id="sym-17629"></a>

## TValType

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1121 · method

```
TValType(UhtPropertyResolveArgs args)
```

AST · строки 1121–1124

```
1123 Возвращает args.ParseWrappedType(EPropertyFlags.None, UhtPropertyExportFlags.TVal)
```

<a id="sym-17630"></a>

## VerseTPtrType

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1129 · method

```
VerseTPtrType(UhtPropertyResolveArgs args)
```

AST · строки 1129–1132

```
1131 Возвращает args.ParseWrappedType(EPropertyFlags.None, UhtPropertyExportFlags.TPtr)
```

<a id="sym-17631"></a>

## VerseTaskType

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1137 · method

```
VerseTaskType(UhtPropertyResolveArgs args)
```

AST · строки 1137–1140

```
1139 Возвращает args.ParseWrappedType(EPropertyFlags.None, UhtPropertyExportFlags.TVerseTask)
```

<a id="sym-17632"></a>

## VerseTaskCall

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1145 · method

```
VerseTaskCall(UhtPropertyResolveArgs args)
```

AST · строки 1145–1148

```
1147 Возвращает args.ParseWrappedType(EPropertyFlags.None, UhtPropertyExportFlags.TVerseCall)
```

<a id="sym-17633"></a>

## DefaultProperty

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtPropertyParser.cs, строка 1157 · method

```
DefaultProperty(UhtPropertyResolveArgs args)
```

AST · строки 1157–1290

```
1159 Объявляет — UhtProperty? property;
1160 Объявляет — UhtPropertySettings propertySettings = args.PropertySettings;
1161 Объявляет — IUhtTokenReader tokenReader = args.TokenReader;
1162 Объявляет — int typeStartPos = tokenReader.PeekToken().InputStartPos;
1164 Объявляет — bool gotConst = tokenReader.TryOptional("const");
1166 Объявляет — UhtFindOptions findOptions = UhtFindOptions.DelegateFunction | UhtFindOptions.Enum | UhtFindOptions.Class | UhtFindOptions.ScriptStruct;
1167 Если tokenReader.TryOptional("enum")
1169   Если propertySettings.PropertyCategory == UhtPropertyCategory.Member
1171     Вызывает tokenReader.LogError($"Cannot declare enum at variable declaration")
1173   Записывает в findOptions значение UhtFindOptions.Enum
1175 Иначе
1175   Если tokenReader.TryOptional("class")
1177     Записывает в findOptions значение UhtFindOptions.Class
1179   Иначе
1179     Если tokenReader.TryOptional("struct")
1181       Записывает в findOptions значение UhtFindOptions.ScriptStruct
1184 Объявляет — UhtTokenList identifiers = tokenReader.GetCppIdentifier();
1185 Объявляет — UhtType? type = propertySettings.Outer.FindType(UhtFindOptions.SourceName | findOptions, identifiers, tokenReader);
1186 Если type == null
1188   Возвращает null
1190 Вызывает UhtTokenListCache.Return(identifiers)
1192 Если type is UhtEnum enumObj
1194   Если propertySettings.PropertyCategory == UhtPropertyCategory.Member
1196     Если enumObj.CppForm != UhtEnumCppForm.EnumClass
1198       Вызывает tokenReader.LogError("You cannot use the raw enum name as a type for member variables, instead use TEnumAsByte or a C++11 enum class with an explicit underlying type.")
1202   Записывает в property значение new UhtEnumProperty(propertySettings, enumObj)
1204 Иначе
1204   Если type is UhtScriptStruct scriptStruct
1206     Записывает в property значение new UhtStructProperty(propertySettings, scriptStruct)
1208   Иначе
1208     Если type is UhtFunction function
1210       Если !function.FunctionFlags.HasAnyFlags(EFunctionFlags.MulticastDelegate)
1212         Записывает в property значение new UhtDelegateProperty(propertySettings, function)
1214       Иначе
1214         Если function.FunctionType == UhtFunctionType.SparseDelegate
1216           Записывает в property значение new UhtMulticastSparseDelegateProperty(propertySettings, function)
1219         Иначе
1220           Записывает в property значение new UhtMulticastInlineDelegateProperty(propertySettings, function)
1223     Иначе
1223       Если type is UhtClass classObj
1225         Если gotConst
1227           Вызывает propertySettings.MetaData.Add(UhtNames.NativeConst, "")
1228           Записывает в gotConst значение false
1232         Если tokenReader.TryOptional("const")
1234           Вызывает propertySettings.MetaData.Add(UhtNames.NativeConst, "")
1238         Если !propertySettings.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TNonNullPtr)
1240           Вызывает tokenReader.Require('*')
1247         Если !propertySettings.PropertyExportFlags.HasAnyFlags(UhtPropertyExportFlags.TNonNullPtr)
1249           Вызывает args.ConditionalLogPointerUsage(args.Config.NativePointerMemberBehavior, "Native pointer", typeStartPos, "TObjectPtr")
1252         Если propertySettings.PropertyCategory == UhtPropertyCategory.Member
1254           Вызывает tokenReader.TryOptional("const")
1257         Записывает в propertySettings.PointerType значение UhtPointerType.Native
1259         Если classObj.ClassFlags.HasAnyFlags(EClassFlags.Interface)
1261           Записывает в property значение new UhtInterfaceProperty(propertySettings, classObj)
1263         Иначе
1263           Если classObj.IsChildOf(args.Session.UClass)
1265             Записывает в property значение new UhtClassProperty(propertySettings, UhtObjectCppForm.NativeClass, classObj)
1268           Иначе
1269             Записывает в property значение new UhtObjectProperty(propertySettings, UhtObjectCppForm.NativeObject, classObj)
1273       Иначе
1274         Выбрасывает исключение — throw new UhtIceException("Unexpected type found");
1277 Если gotConst
1279   Если propertySettings.PropertyCategory == UhtPropertyCategory.Member
1281     Вызывает tokenReader.LogError("Const properties are not supported.")
1284   Иначе
1285     Вызывает tokenReader.LogError($"Inappropriate keyword 'const' on variable of type {type.SourceName}")
1289 Возвращает property
```

<a id="sym-17634"></a>

## USTRUCTKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtScriptStructParser.cs, строка 24 · method

```
USTRUCTKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 24–27

```
26 Возвращает ParseUScriptStruct(topScope, token)
```

<a id="sym-17635"></a>

## GENERATED_USTRUCT_BODYKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtScriptStructParser.cs, строка 33 · method

```
GENERATED_USTRUCT_BODYKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 33–53

```
35 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)topScope.ScopeType;
37 Если topScope.AccessSpecifier != UhtAccessSpecifier.Public
39   Вызывает topScope.TokenReader.LogError($"{token.Value} must be in the public scope of '{scriptStruct.SourceName}', not private or protected.")
42 Если scriptStruct.MacroDeclaredLineNumber != -1
44   Вызывает topScope.TokenReader.LogError($"Multiple {token.Value} declarations found in '{scriptStruct.SourceName}'")
47 Записывает в scriptStruct.MacroDeclaredLineNumber значение topScope.TokenReader.InputLine
49 Вызывает UhtParserHelpers.ParseCompileVersionDeclaration(topScope.TokenReader, topScope.Session.Config!, scriptStruct)
51 Вызывает topScope.TokenReader.Optional(';')
52 Возвращает UhtParseResult.Handled
```

<a id="sym-17636"></a>

## RIGVM_METHODKeyword

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtScriptStructParser.cs, строка 58 · method

```
RIGVM_METHODKeyword(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

AST · строки 58–62

```
60 Вызывает ParseRigVM(topScope)
61 Возвращает UhtParseResult.Handled
```

<a id="sym-17637"></a>

## ParseUScriptStruct

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtScriptStructParser.cs, строка 65 · method

```
ParseUScriptStruct(UhtParsingScope parentScope, UhtToken keywordToken)
```

AST · строки 65–160

```
67 Объявляет — UhtScriptStruct scriptStruct = new(parentScope.HeaderFile, parentScope.HeaderParser.GetNamespace(), parentScope.ScopeType, keywordToken.InputLine);
69 Объявляет — using UhtParsingScope topScope = new(parentScope, scriptStruct, parentScope.Session.GetKeywordTable(UhtTableNames.ScriptStruct), UhtAccessSpecifier.Public);
72 Объявляет — const string ScopeName = "struct";
73 Объявляет — using UhtMessageContext tokenContext = new(ScopeName);
76 Объявляет — UhtSpecifierContext specifierContext = new(topScope, topScope.TokenReader, scriptStruct.MetaData);
77 Объявляет — UhtSpecifierParser specifiers = UhtSpecifierParser.GetThreadInstance(specifierContext, ScopeName, parentScope.Session.GetSpecifierTable(UhtTableNames.ScriptStruct));
78 Вызывает specifiers.ParseSpecifiers()
81 Вызывает topScope.TokenReader.OptionalAttributes(false)
82 Вызывает topScope.TokenReader.Require("struct")
83 Вызывает topScope.TokenReader.OptionalAttributes(true)
86 Вызывает topScope.TokenReader.TryOptionalAPIMacro(out UhtToken apiMacroToken)
87 Записывает в scriptStruct.SourceName значение topScope.TokenReader.GetIdentifier().Value.ToString()
89 Вызывает topScope.AddModuleRelativePathToMetaData()
92 Если scriptStruct.SourceName[0] == 'T' || scriptStruct.SourceName[0] == 'F'
94   Записывает в scriptStruct.EngineName значение scriptStruct.SourceName[1..]
97 Иначе
99   Записывает в scriptStruct.EngineName значение scriptStruct.SourceName
103 Если scriptStruct.EngineName.Length == 0
105   Вызывает topScope.TokenReader.LogError($"When compiling struct definition for '{scriptStruct.SourceName}', attempting to strip prefix results in an empty name. Did you leave off a prefix?")
109 Вызывает topScope.TokenReader.Optional("final")
112 Вызывает UhtParserHelpers.ParseInheritance(parentScope.HeaderParser, topScope.Session.Config!, out UhtInheritance inheritance)
113 Записывает в scriptStruct.SuperIdentifier значение inheritance.SuperIdentifier
114 Записывает в scriptStruct.BaseIdentifiers значение inheritance.BaseIdentifiers
115 Если inheritance.VerseInterfacesLine != 0
117   Вызывает topScope.TokenReader.LogError("VINTERFACES() isn't allowed on USTRUCT definitions")
122 Вызывает topScope.TokenReader.PeekToken()
123 Вызывает topScope.TokenReader.CommitPendingComments()
124 Вызывает topScope.AddFormattedCommentsAsTooltipMetaData()
127 Обновляет scriptStruct.ScriptStructFlags операцией |= с EStructFlags.Native
130 Если apiMacroToken
132   Обновляет scriptStruct.ScriptStructFlags операцией |= с EStructFlags.RequiredAPI
136 Вызывает specifiers.ParseDeferred()
138 Если scriptStruct.IsVerseField
140   Вызывает scriptStruct.MetaData.Add(UhtNames.IsBlueprintBase, "false")
141   Вызывает scriptStruct.MetaData.Add(UhtNames.DisplayName, scriptStruct.VerseName!)
144 Объявляет — UhtCompilerDirective compilerDirective = topScope.HeaderParser.GetCurrentCompositeCompilerDirective();
145 Обновляет scriptStruct.DefineScope операцией |= с compilerDirective.GetDefaultDefineScopes()
147 Вызывает scriptStruct.Outer?.AddChild(scriptStruct)
149 Вызывает topScope.HeaderParser.ParseStatements('{', '}', true)
151 Вызывает topScope.TokenReader.Require(';')
153 Если scriptStruct.MacroDeclaredLineNumber == -1 && scriptStruct.ScriptStructFlags.HasAnyFlags(EStructFlags.Native)
155   Вызывает topScope.TokenReader.LogError("Expected a GENERATED_BODY() at the start of the struct")
158 Возвращает UhtParseResult.Handled
```

<a id="sym-17638"></a>

## ParseRigVM

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtScriptStructParser.cs, строка 162 · method

```
ParseRigVM(UhtParsingScope topScope)
```

AST · строки 162–269

```
164 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)topScope.ScopeType;
167 Объявляет — using UhtMessageContext tokenContext = new("RIGVM_METHOD");
170 Объявляет — UhtRigVMStructInfo? structInfo = scriptStruct.RigVMStructInfo;
171 Если structInfo == null
173   Записывает в structInfo значение new()
174   Записывает в structInfo.Name значение scriptStruct.EngineName
175   Записывает в structInfo.IsPure значение scriptStruct.MetaData.ContainsKey("Pure")
176   Записывает в scriptStruct.RigVMStructInfo значение structInfo
180 Объявляет — UhtRigVMMethodInfo methodInfo = new();
182 Вызывает topScope.TokenReader .Require('(')
184 Если topScope.TokenReader.PeekToken().IsValue("meta")
186   Вызывает topScope.TokenReader .RequireIdentifier("meta") .Require('=') .RequireList('(', ')', ',', false, tokens => { foreach (UhtToken token in tokens) { if (token.IsIdentifier("Predicate")) { methodInfo.IsPredicate = true; } } }) .Require(')')
202 Иначе
203   Вызывает topScope.TokenReader.Require(')')
206 Если methodInfo.IsPredicate
208   Вызывает topScope.TokenReader.RequireIdentifier("static")
212 Вызывает topScope.TokenReader .OptionalEndsWith("_API", (api) => { methodInfo.DllStorage = api + " "; }) .Optional("virtual") .RequireIdentifier((ref UhtToken identifier) => methodInfo.ReturnType = identifier.Value.ToString()) .RequireIdentifier((ref UhtToken identifier) => methodInfo.Name = identifier.Value.ToString())
218 Объявляет — bool isGetUpgradeInfo = false;
219 Объявляет — bool isGetNextAggregateName = false;
220 Если methodInfo.ReturnType == "FRigVMStructUpgradeInfo" && methodInfo.Name == "GetUpgradeInfo"
222   Записывает в structInfo.HasGetUpgradeInfoMethod значение true
223   Записывает в isGetUpgradeInfo значение true
225 Если methodInfo.Name == "GetNextAggregateName"
227   Записывает в structInfo.HasGetNextAggregateNameMethod значение true
228   Записывает в isGetNextAggregateName значение true
231 Вызывает topScope.TokenReader .RequireList('(', ')', ',', false, tokens => { if (!isGetUpgradeInfo && !isGetNextAggregateName) { StringViewBuilder builder = new(); UhtToken lastToken = new(); foreach (UhtToken token in tokens) { if (token.IsSymbol('=')) { break; } if (lastToken) { if (builder.Length != 0) { builder.Append(' '); } builder.Append(lastToken.Value); } lastToken = token; } methodInfo.Parameters.Add(new UhtRigVMParameter(lastToken.Value.ToString(), builder.ToString())); } }) .ConsumeUntil(';')
259 Если !isGetUpgradeInfo && !isGetNextAggregateName
261   Если methodInfo.Parameters.Count > 0 && !methodInfo.IsPredicate
263     Вызывает topScope.TokenReader.LogError($"RIGVM_METHOD {scriptStruct.SourceName}::{methodInfo.Name} has {methodInfo.Parameters.Count} parameters. Since 5.2 parameters are no longer allowed for RIGVM_METHOD functions.")
264     Вызывает methodInfo.Parameters.Clear()
266   Вызывает structInfo.Methods.Add(methodInfo)
```

<a id="sym-17639"></a>

## GetThreadInstance

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 58 · method

```
GetThreadInstance(UhtSpecifierContext specifierContext, StringView context, UhtSpecifierTable table)
```

AST · строки 58–69

```
60 Если s_tls.Value == null
62   Записывает в s_tls.Value значение new UhtSpecifierParser(specifierContext, context, table)
65 Иначе
66   Вызывает s_tls.Value.Reset(specifierContext, context, table)
68 Возвращает s_tls.Value
```

<a id="sym-17640"></a>

## UhtSpecifierParser

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 77 · method

```
UhtSpecifierParser(UhtSpecifierContext specifierContext, StringView context, UhtSpecifierTable table)
```

Границы Ctags · строки 77–88

```
79 Записывает в _specifierContext значение specifierContext
80 Записывает в _tokenReader значение specifierContext.TokenReader
81 Записывает в _context значение context
82 Записывает в _table значение table
84 Записывает в _parseAction значение ParseInternal
85 Записывает в _parseFieldMetaDataAction значение ParseFieldMetaDataInternal
86 Записывает в _parseKVPValueAction значение ParseKVPValueInternal
87 Записывает в _parseStringViewListAction значение ParseStringViewListInternal
```

<a id="sym-17641"></a>

## Reset

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 96 · method

```
Reset(UhtSpecifierContext specifierContext, StringView context, UhtSpecifierTable table)
```

AST · строки 96–103

```
98 Записывает в _specifierContext значение specifierContext
99 Записывает в _tokenReader значение specifierContext.TokenReader
100 Записывает в _context значение context
101 Записывает в _table значение table
102 Вызывает _deferredSpecifiers.Clear()
```

<a id="sym-17642"></a>

## ParseSpecifiers

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 109 · method

```
ParseSpecifiers()
```

AST · строки 109–117

```
111 Записывает в _isParsingFieldMetaData значение false
112 Записывает в _specifierContext.MetaData.LineNumber значение _tokenReader.InputLine
114 Объявляет — using UhtMessageContext tokenContext = new(this);
115 Вызывает _tokenReader.RequireList('(', ')', ',', false, _parseAction)
116 Возвращает this
```

<a id="sym-17643"></a>

## ParseFieldMetaData

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 123 · method

```
ParseFieldMetaData()
```

AST · строки 123–139

```
125 Записывает в _tokenReader значение _specifierContext.TokenReader
126 Записывает в _isParsingFieldMetaData значение true
128 Объявляет — using UhtMessageContext tokenContext = new(this);
129 Если _tokenReader.TryOptional("UMETA")
131   Записывает в _umetaElementsParsed значение 0
132   Вызывает _tokenReader.RequireList('(', ')', ',', false, _parseFieldMetaDataAction)
133   Если _umetaElementsParsed == 0
135     Вызывает _tokenReader.LogError($"No metadata specified while parsing {UhtMessage.FormatContext(this)}")
138 Возвращает this
```

<a id="sym-17644"></a>

## ParseDeferred

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 144 · method

```
ParseDeferred()
```

AST · строки 144–151

```
146 Перебор — foreach (DeferredSpecifier deferred in _deferredSpecifiers)
148   Вызывает Dispatch(deferred._specifier, deferred._value)
150 Вызывает _deferredSpecifiers.Clear()
```

<a id="sym-17645"></a>

## ParseInternal

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 175 · method

```
ParseInternal()
```

AST · строки 175–199

```
177 Объявляет — UhtToken identifier = _tokenReader.GetIdentifier();
179 Записывает в _currentSpecifier значение identifier.Value
180 Если _table.TryGetValue(_currentSpecifier, out UhtSpecifier? specifier)
182   Если TryParseValue(specifier.ValueType, out object? value)
184     Если specifier.When == UhtSpecifierWhen.Deferred
186       Обновляет _deferredSpecifiers операцией ??= с []
187       Вызывает _deferredSpecifiers.Add(new DeferredSpecifier { _specifier = specifier, _value = value })
190     Иначе
191       Вызывает Dispatch(specifier, value)
196 Иначе
197   Вызывает _tokenReader.LogError($"Unknown specifier '{_currentSpecifier}' found while parsing {UhtMessage.FormatContext(this)}")
```

<a id="sym-17646"></a>

## ParseFieldMetaDataInternal

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 201 · method

```
ParseFieldMetaDataInternal()
```

AST · строки 201–219

```
203 Если !_tokenReader.TryOptionalIdentifier(out UhtToken key)
205   Выбрасывает исключение — throw new UhtException(_tokenReader, $"UMETA expects a key and optional value", this);
208 Объявляет — StringViewBuilder builder = new();
209 Если _tokenReader.TryOptional('=')
211   Если !ReadValue(_tokenReader, builder, true)
213     Выбрасывает исключение — throw new UhtException(_tokenReader, $"UMETA key '{key.Value}' expects a value", this);
217 Операция — ++_umetaElementsParsed
218 Вызывает _specifierContext.MetaData.CheckedAdd(key.Value.ToString(), _specifierContext.MetaNameIndex, builder.ToString())
```

<a id="sym-17647"></a>

## ParseKVPValueInternal

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 221 · method

```
ParseKVPValueInternal()
```

AST · строки 221–225

```
223 Обновляет _currentKVPValues операцией ??= с []
224 Вызывает _currentKVPValues.Add(ReadKVP())
```

<a id="sym-17648"></a>

## ParseStringViewListInternal

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 227 · method

```
ParseStringViewListInternal()
```

AST · строки 227–231

```
229 Обновляет _currentStringValues операцией ??= с []
230 Вызывает _currentStringValues.Add(ReadValue())
```

<a id="sym-17649"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 233 · method

```
Dispatch(UhtSpecifier specifier, object? value)
```

AST · строки 233–240

```
235 Объявляет — UhtSpecifierDispatchResults results = specifier.Dispatch(_specifierContext, value);
236 Если results == UhtSpecifierDispatchResults.Unknown
238   Вызывает _tokenReader.LogError($"Unknown specifier '{specifier.Name}' found while parsing {UhtMessage.FormatContext(this)}")
```

<a id="sym-17650"></a>

## TryParseValue

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 242 · method

```
TryParseValue(UhtSpecifierValueType valueType, out object? value)
```

AST · строки 242–351

```
244 Записывает в value значение null
246 Операция — #pragma warning disable CS0618 // Type or member is obsolete
247 Выбор ветви — switch (valueType)
248   Операция — { case UhtSpecifierValueType.NotSet: throw new UhtIceException("NotSet is an invalid value for value types"); case UhtSpecifierValueType.None: if (_tokenReader.TryOptional('=')) { ReadValue(); // consume the value; _tokenReader.LogError($"The specifier '{_currentSpecifier}' found a value when none was expected", this); return false; } return true; case UhtSpecifierValueType.String: if (!_tokenReader.TryOptional('=')) { _tokenReader.LogError($"The specifier '{_currentSpecifier}' expects a value", this); return false; } value = ReadValue(); return true; case UhtSpecifierValueType.OptionalString: { List<StringView>? stringList = ReadValueList(); if (stringList != null && stringList.Count > 0) { value = stringList[0]; } return true; } case UhtSpecifierValueType.SingleString: { List<StringView>? stringList = ReadValueList(); if (stringList == null || stringList.Count != 1) { _tokenReader.LogError($"The specifier '{_currentSpecifier}' expects a single value", this); return false; } value = stringList[0]; return true; } case UhtSpecifierValueType.StringList: value = ReadValueList(); return true; #pragma warning disable CS0618 // Type or member is obsolete case UhtSpecifierValueType.Legacy: #pragma warning restore CS0618 // Type or member is obsolete value = ReadValueList(); return true; case UhtSpecifierValueType.NonEmptyStringList: { List<StringView>? stringList = ReadValueList(); if (stringList == null || stringList.Count == 0) { _tokenReader.LogError($"The specifier '{_currentSpecifier}' expects at list one value", this); return false; } value = stringList; return true; } case UhtSpecifierValueType.KeyValuePairList: { _currentKVPValues = null; _tokenReader .Require('=') .RequireList('(', ')', ',', false, _parseKVPValueAction); List<KeyValuePair<StringView, StringView>> kvps = _currentKVPValues ?? s_emptyKVPValues; _currentKVPValues = null; value = kvps; return true; } case UhtSpecifierValueType.OptionalEqualsKeyValuePairList: { _currentKVPValues = null; // This parser isn't as strict as the other parsers...
						if (_tokenReader.TryOptional('='))
						{
							if (!_tokenReader.TryOptionalList('(', ')', ',', false, _parseKVPValueAction))
							{
								_parseKVPValueAction();
							}
						}
						else
						{
							_tokenReader.TryOptionalList('(', ')', ',', false, _parseKVPValueAction); } List<KeyValuePair<StringView, StringView>> kvps = _currentKVPValues ?? s_emptyKVPValues; _currentKVPValues = null; value = kvps; return true; } default: throw new UhtIceException("Unknown value type"); }
350 Операция — #pragma warning restore CS0618 // Type or member is obsolete
```

<a id="sym-17651"></a>

## ReadKVP

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 353 · method

```
ReadKVP()
```

AST · строки 353–366

```
355 Если !_tokenReader.TryOptionalIdentifier(out UhtToken key)
357   Выбрасывает исключение — throw new UhtException(_tokenReader, $"The specifier '{_currentSpecifier}' expects a key and optional value", this);
360 Объявляет — StringView value = "";
361 Если _tokenReader.TryOptional('=')
363   Записывает в value значение ReadValue()
365 Возвращает new KeyValuePair<StringView, StringView>(key.Value, value)
```

<a id="sym-17652"></a>

## ReadValueList

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 368 · method

```
ReadValueList()
```

AST · строки 368–387

```
370 Записывает в _currentStringValues значение null
373 Если _tokenReader.TryOptional('=')
375   Если !_tokenReader.TryOptionalList('(', ')', ',', false, _parseStringViewListAction)
377     Вызывает _parseStringViewListAction()
381 Иначе
382   Вызывает _tokenReader.TryOptionalList('(', ')', ',', false, _parseStringViewListAction)
384 Объявляет — List<StringView>? stringValues = _currentStringValues;
385 Записывает в _currentStringValues значение null
386 Возвращает stringValues
```

<a id="sym-17653"></a>

## ReadValue

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 389 · method

```
ReadValue()
```

AST · строки 389–397

```
391 Объявляет — StringViewBuilder builder = new();
392 Если !ReadValue(_tokenReader, builder, false)
394   Выбрасывает исключение — throw new UhtException(_tokenReader, $"The specifier '{_currentSpecifier}' expects a value", this);
396 Возвращает builder.ToStringView()
```

<a id="sym-17654"></a>

## ReadValue

Source/Programs/Shared/EpicGames.UHT/Parsers/UhtSpecifierParser.cs, строка 406 · method

```
ReadValue(IUhtTokenReader tokenReader, StringViewBuilder builder, bool respectQuotes)
```

AST · строки 406–468

```
408 Объявляет — UhtToken token = tokenReader.GetToken();
409 Выбор ветви — switch (token.TokenType)
410   Операция — { case UhtTokenType.EndOfFile: case UhtTokenType.EndOfDefault: case UhtTokenType.EndOfType: case UhtTokenType.EndOfDeclaration: return false; case UhtTokenType.Identifier: // We handle true/false differently for compatibility with old UHT if (token.IsValue("true", true)) { builder.Append("TRUE"); } else if (token.IsValue("false", true)) { builder.Append("FALSE"); } else { builder.Append(token.Value); } if (tokenReader.TryOptional('=')) { builder.Append('='); if (!ReadValue(tokenReader, builder, respectQuotes)) { return false; } } break; case UhtTokenType.Symbol: builder.Append(token.Value); if (tokenReader.TryOptional('=')) { builder.Append('='); if (!ReadValue(tokenReader, builder, respectQuotes)) { return false; } } break; case UhtTokenType.FloatConst: // TODO: C++ UHT compat if (token.Value.Span.Contains('e') || token.Value.Span.Contains('E')) { tokenReader.LogError($"Metadata and specifier values can not contain exponential notion at this time"); } builder.Append(token.GetConstantValue(respectQuotes)); break; default: builder.Append(token.GetConstantValue(respectQuotes)); break; }
467 Возвращает true
```

<a id="sym-17655"></a>

## NoExportSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 20 · method

```
NoExportSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 20–24

```
22 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
23 Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.NoExport
```

<a id="sym-17656"></a>

## IntrinsicSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 27 · method

```
IntrinsicSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 27–31

```
29 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
30 Вызывает classObj.AddClassFlags(EClassFlags.Intrinsic)
```

<a id="sym-17657"></a>

## ComponentWrapperClassSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 34 · method

```
ComponentWrapperClassSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 34–37

```
36 Вызывает specifierContext.MetaData.Add(UhtNames.IgnoreCategoryKeywordsInSubclasses, true)
```

<a id="sym-17658"></a>

## WithinSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 40 · method

```
WithinSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 40–44

```
42 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
43 Записывает в classObj.ClassWithinIdentifier значение value.ToString()
```

<a id="sym-17659"></a>

## EditInlineNewSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 47 · method

```
EditInlineNewSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 47–51

```
49 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
50 Вызывает classObj.AddClassFlags(EClassFlags.EditInlineNew)
```

<a id="sym-17660"></a>

## NotEditInlineNewSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 54 · method

```
NotEditInlineNewSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 54–58

```
56 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
57 Вызывает classObj.RemoveClassFlags(EClassFlags.EditInlineNew)
```

<a id="sym-17661"></a>

## PlaceableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 61 · method

```
PlaceableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 61–65

```
63 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
64 Вызывает classObj.RemoveClassFlags(EClassFlags.NotPlaceable)
```

<a id="sym-17662"></a>

## NotPlaceableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 68 · method

```
NotPlaceableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 68–72

```
70 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
71 Вызывает classObj.AddClassFlags(EClassFlags.NotPlaceable)
```

<a id="sym-17663"></a>

## DefaultToInstancedSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 75 · method

```
DefaultToInstancedSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 75–79

```
77 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
78 Вызывает classObj.AddClassFlags(EClassFlags.DefaultToInstanced)
```

<a id="sym-17664"></a>

## HideDropdownSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 82 · method

```
HideDropdownSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 82–86

```
84 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
85 Вызывает classObj.AddClassFlags(EClassFlags.HideDropDown)
```

<a id="sym-17665"></a>

## HiddenSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 89 · method

```
HiddenSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 89–94

```
92 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
93 Вызывает classObj.AddClassFlags(EClassFlags.Hidden)
```

<a id="sym-17666"></a>

## DependsOnSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 97 · method

```
DependsOnSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 97–100

```
99 Вызывает specifierContext.MessageSite.LogError("The dependsOn specifier is deprecated. Please use #include \"ClassHeaderFilename.h\" instead.")
```

<a id="sym-17667"></a>

## MinimalAPISpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 103 · method

```
MinimalAPISpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 103–107

```
105 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
106 Вызывает classObj.AddClassFlags(EClassFlags.MinimalAPI)
```

<a id="sym-17668"></a>

## ConstSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 110 · method

```
ConstSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 110–114

```
112 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
113 Вызывает classObj.AddClassFlags(EClassFlags.Const)
```

<a id="sym-17669"></a>

## PartialSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 117 · method

```
PartialSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 117–121

```
119 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
120 Вызывает classObj.AddClassFlags(EClassFlags.Partial)
```

<a id="sym-17670"></a>

## PerObjectConfigSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 124 · method

```
PerObjectConfigSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 124–128

```
126 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
127 Вызывает classObj.AddClassFlags(EClassFlags.PerObjectConfig)
```

<a id="sym-17671"></a>

## PerPlatformConfigSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 131 · method

```
PerPlatformConfigSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 131–135

```
133 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
134 Вызывает classObj.AddClassFlags(EClassFlags.PerPlatformConfig)
```

<a id="sym-17672"></a>

## ConfigDoNotCheckDefaultsSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 138 · method

```
ConfigDoNotCheckDefaultsSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 138–142

```
140 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
141 Вызывает classObj.AddClassFlags(EClassFlags.ConfigDoNotCheckDefaults)
```

<a id="sym-17673"></a>

## AbstractSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 145 · method

```
AbstractSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 145–149

```
147 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
148 Вызывает classObj.AddClassFlags(EClassFlags.Abstract)
```

<a id="sym-17674"></a>

## DeprecatedSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 152 · method

```
DeprecatedSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 152–156

```
154 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
155 Вызывает classObj.AddClassFlags(EClassFlags.Deprecated | EClassFlags.NotPlaceable)
```

<a id="sym-17675"></a>

## TransientSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 159 · method

```
TransientSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 159–163

```
161 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
162 Вызывает classObj.AddClassFlags(EClassFlags.Transient)
```

<a id="sym-17676"></a>

## NonTransientSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 166 · method

```
NonTransientSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 166–170

```
168 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
169 Вызывает classObj.RemoveClassFlags(EClassFlags.Transient)
```

<a id="sym-17677"></a>

## OptionalSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 173 · method

```
OptionalSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 173–178

```
176 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
177 Вызывает classObj.AddClassFlags(EClassFlags.Optional)
```

<a id="sym-17678"></a>

## CustomConstructorSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 181 · method

```
CustomConstructorSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 181–186

```
184 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
185 Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.HasCustomConstructor
```

<a id="sym-17679"></a>

## ConfigSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 189 · method

```
ConfigSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 189–193

```
191 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
192 Записывает в classObj.Config значение value.ToString()
```

<a id="sym-17680"></a>

## DefaultConfigSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 196 · method

```
DefaultConfigSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 196–201

```
199 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
200 Вызывает classObj.AddClassFlags(EClassFlags.DefaultConfig)
```

<a id="sym-17681"></a>

## GlobalUserConfigSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 204 · method

```
GlobalUserConfigSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 204–209

```
207 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
208 Вызывает classObj.AddClassFlags(EClassFlags.GlobalUserConfig)
```

<a id="sym-17682"></a>

## ProjectUserConfigSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 212 · method

```
ProjectUserConfigSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 212–217

```
215 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
216 Вызывает classObj.AddClassFlags(EClassFlags.ProjectUserConfig)
```

<a id="sym-17683"></a>

## EditorConfigSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 220 · method

```
EditorConfigSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 220–223

```
222 Вызывает specifierContext.MetaData.Add(UhtNames.EditorConfig, value.ToString())
```

<a id="sym-17684"></a>

## ShowCategoriesSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 226 · method

```
ShowCategoriesSpecifier(UhtSpecifierContext specifierContext, List<StringView> value)
```

AST · строки 226–230

```
228 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
229 Вызывает classObj.ShowCategories.AddUniqueRange(value)
```

<a id="sym-17685"></a>

## HideCategoriesSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 233 · method

```
HideCategoriesSpecifier(UhtSpecifierContext specifierContext, List<StringView> value)
```

AST · строки 233–237

```
235 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
236 Вызывает classObj.HideCategories.AddUniqueRange(value)
```

<a id="sym-17686"></a>

## ShowFunctionsSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 240 · method

```
ShowFunctionsSpecifier(UhtSpecifierContext specifierContext, List<StringView> value)
```

AST · строки 240–244

```
242 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
243 Вызывает classObj.ShowFunctions.AddUniqueRange(value)
```

<a id="sym-17687"></a>

## HideFunctionsSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 247 · method

```
HideFunctionsSpecifier(UhtSpecifierContext specifierContext, List<StringView> value)
```

AST · строки 247–251

```
249 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
250 Вызывает classObj.HideFunctions.AddUniqueRange(value)
```

<a id="sym-17688"></a>

## SparseClassDataTypesSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 254 · method

```
SparseClassDataTypesSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 254–258

```
256 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
257 Вызывает classObj.SparseClassDataTypes.AddUnique(value.ToString())
```

<a id="sym-17689"></a>

## ClassGroupSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 261 · method

```
ClassGroupSpecifier(UhtSpecifierContext specifierContext, List<StringView> value)
```

AST · строки 261–268

```
263 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
264 Перебор — foreach (StringView element in value)
266   Вызывает classObj.ClassGroupNames.Add(element.ToString())
```

<a id="sym-17690"></a>

## AutoExpandCategoriesSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 271 · method

```
AutoExpandCategoriesSpecifier(UhtSpecifierContext specifierContext, List<StringView> value)
```

AST · строки 271–276

```
273 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
274 Вызывает classObj.AutoExpandCategories.AddUniqueRange(value)
275 Вызывает classObj.AutoCollapseCategories.RemoveSwapRange(value)
```

<a id="sym-17691"></a>

## AutoCollapseCategoriesSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 279 · method

```
AutoCollapseCategoriesSpecifier(UhtSpecifierContext specifierContext, List<StringView> value)
```

AST · строки 279–284

```
281 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
282 Вызывает classObj.AutoCollapseCategories.AddUniqueRange(value)
283 Вызывает classObj.AutoExpandCategories.RemoveSwapRange(value)
```

<a id="sym-17692"></a>

## PrioritizeCategoriesSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 287 · method

```
PrioritizeCategoriesSpecifier(UhtSpecifierContext specifierContext, List<StringView> value)
```

AST · строки 287–291

```
289 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
290 Вызывает classObj.PrioritizeCategories.AddUniqueRange(value)
```

<a id="sym-17693"></a>

## DontAutoCollapseCategoriesSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 294 · method

```
DontAutoCollapseCategoriesSpecifier(UhtSpecifierContext specifierContext, List<StringView> value)
```

AST · строки 294–298

```
296 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
297 Вызывает classObj.AutoCollapseCategories.RemoveSwapRange(value)
```

<a id="sym-17694"></a>

## CollapseCategoriesSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 301 · method

```
CollapseCategoriesSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 301–306

```
304 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
305 Вызывает classObj.AddClassFlags(EClassFlags.CollapseCategories)
```

<a id="sym-17695"></a>

## DontCollapseCategoriesSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 309 · method

```
DontCollapseCategoriesSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 309–314

```
312 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
313 Вызывает classObj.RemoveClassFlags(EClassFlags.CollapseCategories)
```

<a id="sym-17696"></a>

## AdvancedClassDisplaySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 317 · method

```
AdvancedClassDisplaySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 317–322

```
320 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
321 Вызывает classObj.MetaData.Add(UhtNames.AdvancedClassDisplay, "true")
```

<a id="sym-17697"></a>

## ConversionRootSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 325 · method

```
ConversionRootSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 325–329

```
327 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
328 Вызывает classObj.MetaData.Add(UhtNames.IsConversionRoot, "true")
```

<a id="sym-17698"></a>

## NeedsDeferredDependencyLoadingSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 332 · method

```
NeedsDeferredDependencyLoadingSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 332–336

```
334 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
335 Вызывает classObj.AddClassFlags(EClassFlags.NeedsDeferredDependencyLoading)
```

<a id="sym-17699"></a>

## MatchedSerializersSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 339 · method

```
MatchedSerializersSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 339–347

```
341 Если !specifierContext.Type.HeaderFile.IsNoExportTypes
343   Вызывает specifierContext.MessageSite.LogError("The 'MatchedSerializers' class specifier is only valid in the NoExportTypes.h file")
345 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
346 Вызывает classObj.AddClassFlags(EClassFlags.MatchedSerializers)
```

<a id="sym-17700"></a>

## InterfaceSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 350 · method

```
InterfaceSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 350–358

```
352 Если !specifierContext.Type.HeaderFile.IsNoExportTypes
354   Вызывает specifierContext.MessageSite.LogError("The 'Interface' class specifier is only valid in the NoExportTypes.h file")
356 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
357 Вызывает classObj.AddClassFlags(EClassFlags.Interface)
```

<a id="sym-17701"></a>

## CustomFieldNotifySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtClassSpecifiers.cs, строка 361 · method

```
CustomFieldNotifySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 361–365

```
363 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
364 Обновляет classObj.ClassExportFlags операцией |= с UhtClassExportFlags.HasCustomFieldNotify
```

<a id="sym-17702"></a>

## SetMetaData

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 22 · method

```
SetMetaData(UhtSpecifierContext specifierContext, StringView key, StringView value)
```

AST · строки 22–65

```
24 Если key.Length == 0
26   Вызывает specifierContext.MessageSite.LogError("Invalid metadata, name can not be blank")
27   Завершает вызов без значения
31 Объявляет — ReadOnlySpan<char> span = value.Span;
32 Объявляет — int start = 0;
33 Объявляет — int end = value.Length;
34 Цикл — for (; start < end; ++start)
36   Если !UhtFCString.IsWhitespace(span[start])
38     Выходит из ближайшего цикла или switch — break;
41 Цикл — for (; start < end; --end)
43   Если !UhtFCString.IsWhitespace(span[end - 1])
45     Выходит из ближайшего цикла или switch — break;
52 Если start < end && span[start] == '"'
54   Операция — ++start
56 Если start < end && span[end - 1] == '"'
58   Операция — --end
62 Записывает в value значение new StringView(value, start, end - start)
64 Вызывает specifierContext.MetaData.CheckedAdd(key.ToString(), specifierContext.MetaNameIndex, value.ToString())
```

<a id="sym-17703"></a>

## SetMetaData

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 67 · method

```
SetMetaData(UhtSpecifierContext specifierContext, StringView key, bool value)
```

AST · строки 67–70

```
69 Вызывает SetMetaData(specifierContext, key, value ? "true" : "false")
```

<a id="sym-17704"></a>

## MetaSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 74 · method

```
MetaSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> value)
```

AST · строки 74–80

```
76 Перебор — foreach (KeyValuePair<StringView, StringView> kvp in (List<KeyValuePair<StringView, StringView>>)value)
78   Вызывает SetMetaData(specifierContext, kvp.Key, kvp.Value)
```

<a id="sym-17705"></a>

## DisplayNameSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 83 · method

```
DisplayNameSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 83–86

```
85 Вызывает SetMetaData(specifierContext, "DisplayName", value)
```

<a id="sym-17706"></a>

## FriendlyNameSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 89 · method

```
FriendlyNameSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 89–92

```
91 Вызывает SetMetaData(specifierContext, "FriendlyName", value)
```

<a id="sym-17707"></a>

## BlueprintInternalUseOnlySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 95 · method

```
BlueprintInternalUseOnlySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 95–99

```
97 Вызывает SetMetaData(specifierContext, "BlueprintInternalUseOnly", true)
98 Вызывает SetMetaData(specifierContext, "BlueprintType", true)
```

<a id="sym-17708"></a>

## BlueprintInternalUseOnlyHierarchicalSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 102 · method

```
BlueprintInternalUseOnlyHierarchicalSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 102–107

```
104 Вызывает SetMetaData(specifierContext, "BlueprintInternalUseOnlyHierarchical", true)
105 Вызывает SetMetaData(specifierContext, "BlueprintInternalUseOnly", true)
106 Вызывает SetMetaData(specifierContext, "BlueprintType", true)
```

<a id="sym-17709"></a>

## BlueprintTypeSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 110 · method

```
BlueprintTypeSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 110–113

```
112 Вызывает SetMetaData(specifierContext, "BlueprintType", true)
```

<a id="sym-17710"></a>

## NotBlueprintTypeSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 116 · method

```
NotBlueprintTypeSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 116–120

```
118 Вызывает SetMetaData(specifierContext, "NotBlueprintType", true)
119 Вызывает specifierContext.MetaData.Remove("BlueprintType", specifierContext.MetaNameIndex)
```

<a id="sym-17711"></a>

## BlueprintableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 123 · method

```
BlueprintableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 123–127

```
125 Вызывает SetMetaData(specifierContext, UhtNames.IsBlueprintBase, true)
126 Вызывает SetMetaData(specifierContext, "BlueprintType", true)
```

<a id="sym-17712"></a>

## CallInEditorSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 130 · method

```
CallInEditorSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 130–133

```
132 Вызывает SetMetaData(specifierContext, "CallInEditor", true)
```

<a id="sym-17713"></a>

## NotBlueprintableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 136 · method

```
NotBlueprintableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 136–140

```
138 Вызывает SetMetaData(specifierContext, UhtNames.IsBlueprintBase, false)
139 Вызывает specifierContext.MetaData.Remove("BlueprintType", specifierContext.MetaNameIndex)
```

<a id="sym-17714"></a>

## CategorySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 143 · method

```
CategorySpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 143–146

```
145 Вызывает SetMetaData(specifierContext, "Category", value)
```

<a id="sym-17715"></a>

## ExperimentalSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 149 · method

```
ExperimentalSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 149–152

```
151 Вызывает SetMetaData(specifierContext, "DevelopmentStatus", "Experimental")
```

<a id="sym-17716"></a>

## EarlyAccessPreviewSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 155 · method

```
EarlyAccessPreviewSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 155–158

```
157 Вызывает SetMetaData(specifierContext, "DevelopmentStatus", "EarlyAccess")
```

<a id="sym-17717"></a>

## DocumentationPolicySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 161 · method

```
DocumentationPolicySpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 161–164

```
163 Вызывает SetMetaData(specifierContext, UhtNames.DocumentationPolicy, value)
```

<a id="sym-17718"></a>

## SparseClassDataTypeSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 167 · method

```
SparseClassDataTypeSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 167–170

```
169 Вызывает SetMetaData(specifierContext, "SparseClassDataType", value)
```

<a id="sym-17719"></a>

## StateStreamStaticStateSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 173 · method

```
StateStreamStaticStateSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 173–176

```
175 Вызывает SetMetaData(specifierContext, "StateStreamStaticState", true)
```

<a id="sym-17720"></a>

## StateStreamDynamicStateSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 179 · method

```
StateStreamDynamicStateSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 179–182

```
181 Вызывает SetMetaData(specifierContext, "StateStreamDynamicState", true)
```

<a id="sym-17721"></a>

## StateStreamHandleSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 185 · method

```
StateStreamHandleSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 185–188

```
187 Вызывает SetMetaData(specifierContext, "StateStreamHandle", true)
```

<a id="sym-17722"></a>

## ValidateNumeric

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 196 · method

```
ValidateNumeric(UhtType type, UhtMetaData metaData, UhtMetaDataKey key, StringView value)
```

AST · строки 196–202

```
198 Если !UhtFCString.IsNumeric(value.Span)
200   Вызывает type.LogError($"Metadata value for '{key}' is non-numeric : '{value}'")
```

<a id="sym-17723"></a>

## DevelopmentStatusSpecifierValidator

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 205 · method

```
DevelopmentStatusSpecifierValidator(UhtType type, UhtMetaData metaData, UhtMetaDataKey key, StringView value)
```

AST · строки 205–216

```
207 Объявляет — string[] allowedValues = ["EarlyAccess", "Experimental"];
208 Перебор — foreach (string allowedValue in allowedValues)
210   Если value.Equals(allowedValue, StringComparison.OrdinalIgnoreCase)
212     Завершает вызов без значения
215 Вызывает type.LogError($"'{key.Name}' metadata was '{value}' but it must be {UhtUtilities.MergeTypeNames(allowedValues, "or", false)}")
```

<a id="sym-17724"></a>

## DocumentationPolicySpecifierValidator

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 219 · method

```
DocumentationPolicySpecifierValidator(UhtType type, UhtMetaData metaData, UhtMetaDataKey key, StringView value)
```

AST · строки 219–228

```
221 Объявляет — const string StrictValue = "Strict";
222 Объявляет — const string NoneValue = "None";
223 Если !value.Span.Equals(StrictValue, StringComparison.OrdinalIgnoreCase) && !value.Span.Equals(NoneValue, StringComparison.OrdinalIgnoreCase)
226   Вызывает type.LogError(metaData.LineNumber, $"'{key}' metadata was '{value}' but it must be '{StrictValue}' or '{NoneValue}'")
```

<a id="sym-17725"></a>

## UnitsSpecifierValidator

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 231 · method

```
UnitsSpecifierValidator(UhtType type, UhtMetaData metaData, UhtMetaDataKey key, StringView value)
```

AST · строки 231–246

```
234 Если type is UhtProperty
236   Если type is not UhtNumericProperty && type is not UhtStructProperty
238     Вызывает type.LogError("'Units' meta data can only be applied to numeric and struct properties")
242 Если !type.Session.Config!.IsValidUnits(value)
244   Вызывает type.LogError($"Unrecognized units '{value}' specified for '{type.FullName}'")
```

<a id="sym-17726"></a>

## LongPathNameMetaDataSpecifierValidator

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtDefaultSpecifiers.cs, строка 264 · method

```
LongPathNameMetaDataSpecifierValidator(UhtType type, UhtMetaData metaData, UhtMetaDataKey key, StringView value)
```

AST · строки 264–277

```
266 Перебор — foreach (string element in value.ToString().Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries))
268   Если !UhtUtilities.IsValidLongPathName(element)
270     Объявляет — UhtType? found = type.FindType(UhtFindOptions.TypesMask | UhtFindOptions.EngineName | UhtFindOptions.NoSelf, element);
271     Объявляет — string message = found is not null ? $"MetaData {key} on {type.EngineName} has value '{element}' which is not a valid long path name. Did you mean '{found.PathName}' ?" : $"MetaData {key} on {type.EngineName} has value '{element}' which is not a valid long path name. Replace it with a full path name specifying the package containing the type.";
274     Вызывает type.LogError(message)
```

<a id="sym-17727"></a>

## FlagsSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtEnumSpecifiers.cs, строка 20 · method

```
FlagsSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 20–24

```
22 Объявляет — UhtEnum enumObj = (UhtEnum)specifierContext.Type;
23 Обновляет enumObj.EnumFlags операцией |= с EEnumFlags.Flags
```

<a id="sym-17728"></a>

## MinimalAPISpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtEnumSpecifiers.cs, строка 27 · method

```
MinimalAPISpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 27–31

```
29 Объявляет — UhtEnum enumObj = (UhtEnum)specifierContext.Type;
30 Обновляет enumObj.EnumExportFlags операцией |= с UhtEnumExportFlags.MinimalAPI
```

<a id="sym-17729"></a>

## VerseCommonFieldKeys

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFieldSpecifiers.cs, строка 21 · method

```
VerseCommonFieldKeys(UhtField fieldObj, StringView key, StringView value)
```

AST · строки 21–39

```
23 Если key.Equals("name", StringComparison.OrdinalIgnoreCase)
25   Записывает в fieldObj.VerseName значение value.ToString()
26   Возвращает true
28 Иначе
28   Если key.Equals("module", StringComparison.OrdinalIgnoreCase)
30     Записывает в fieldObj.VerseModule значение value.ToString()
31     Возвращает true
33   Иначе
33     Если key.Equals("noalias", StringComparison.OrdinalIgnoreCase)
35       Обновляет fieldObj.FieldExportFlags операцией |= с UhtFieldExportFlags.NoVerseAlias
36       Возвращает true
38 Возвращает false
```

<a id="sym-17730"></a>

## VerseCommonSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFieldSpecifiers.cs, строка 41 · method

```
VerseCommonSpecifier(UhtField fieldObj, string what, List<KeyValuePair<StringView, StringView>> values, Func<StringView, StringView, bool> keyAndValueFunc)
```

AST · строки 41–74

```
44 Перебор — foreach (KeyValuePair<StringView, StringView> kvp in values)
46   Если !keyAndValueFunc(kvp.Key, kvp.Value)
48     Вызывает fieldObj.LogError($"Verse specifier option '{kvp.Key}' is unknown or not valid on a {what}")
52 Если String.IsNullOrEmpty(fieldObj.VerseName)
54   Вызывает fieldObj.LogError($"A verse name must be specified containing the name of the verse type")
55   Завершает вызов без значения
59 Объявляет — string engineName = fieldObj is UhtEnum ? $"E{fieldObj.VerseName!}" : fieldObj.VerseName!;
60 Если !String.IsNullOrEmpty(fieldObj.VerseModule)
62   Записывает в engineName значение $"{fieldObj.VerseModule}_{engineName}"
64 Если fieldObj is UhtClass classObj && classObj.ClassExportFlags.HasAnyFlags(UhtClassExportFlags.VerseIsRootModule)
66   Обновляет engineName операцией += с "_Root"
68 Записывает в fieldObj.EngineName значение engineName
71 Объявляет — using BorrowStringBuilder borrowBuilder = new(StringBuilderCache.Small);
72 Вызывает borrowBuilder.StringBuilder.AppendVerseUEVNIPackageName(fieldObj)
73 Записывает в fieldObj.Outer значение fieldObj.Module.CreatePackage(borrowBuilder.StringBuilder.ToString())
```

<a id="sym-17731"></a>

## VerseEnumSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFieldSpecifiers.cs, строка 77 · method

```
VerseEnumSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> values)
```

AST · строки 77–88

```
79 Объявляет — UhtEnum enumObj = (UhtEnum)specifierContext.Type;
80 Вызывает VerseCommonSpecifier(enumObj, "enum", values, (key, value) => { if (VerseCommonFieldKeys(enumObj, key, value)) { return true; } return false; })
```

<a id="sym-17732"></a>

## VerseScriptStructSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFieldSpecifiers.cs, строка 91 · method

```
VerseScriptStructSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> values)
```

AST · строки 91–112

```
93 Объявляет — UhtScriptStruct scriptStructObj = (UhtScriptStruct)specifierContext.Type;
94 Вызывает VerseCommonSpecifier(scriptStructObj, "script struct", values, (key, value) => { if (VerseCommonFieldKeys(scriptStructObj, key, value)) { return true; } else if (key.Equals("parametric", StringComparison.OrdinalIgnoreCase)) { scriptStructObj.ScriptStructExportFlags |= UhtScriptStructExportFlags.IsVerseParametric; return true; } else if (key.Equals("persona_constructible", StringComparison.OrdinalIgnoreCase)) { scriptStructObj.ScriptStructExportFlags |= UhtScriptStructExportFlags.IsVersePersonaConstructible; return true; } return false; })
```

<a id="sym-17733"></a>

## VerseClassSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFieldSpecifiers.cs, строка 115 · method

```
VerseClassSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> values)
```

AST · строки 115–136

```
117 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
118 Вызывает VerseCommonSpecifier(classObj, "class", values, (key, value) => { if (VerseCommonFieldKeys(classObj, key, value)) { return true; } else if (key.Equals("experimental", StringComparison.OrdinalIgnoreCase)) { classObj.MetaData.Add(classObj.Session.Config!.ValkyrieDevelopmentStatusKey, classObj.Session.Config!.ValkyrieDevelopmentStatusValueExperimental); return true; } else if (key.Equals("deprecated", StringComparison.OrdinalIgnoreCase)) { classObj.MetaData.Add(classObj.Session.Config!.ValkyrieDeprecationStatusKey, classObj.Session.Config!.ValkyrieDeprecationStatusValueDeprecated); return true; } return false; })
```

<a id="sym-17734"></a>

## VerseInterfaceSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFieldSpecifiers.cs, строка 139 · method

```
VerseInterfaceSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> values)
```

AST · строки 139–150

```
141 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
142 Вызывает VerseCommonSpecifier(classObj, "interface", values, (key, value) => { if (VerseCommonFieldKeys(classObj, key, value)) { return true; } return false; })
```

<a id="sym-17735"></a>

## VerseNativeInterfaceSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFieldSpecifiers.cs, строка 153 · method

```
VerseNativeInterfaceSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> values)
```

AST · строки 153–164

```
155 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
156 Вызывает VerseCommonSpecifier(classObj, "native interface", values, (key, value) => { if (VerseCommonFieldKeys(classObj, key, value)) { return true; } return false; })
```

<a id="sym-17736"></a>

## VerseVModuleSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFieldSpecifiers.cs, строка 167 · method

```
VerseVModuleSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> values)
```

AST · строки 167–183

```
169 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
170 Вызывает VerseCommonSpecifier(classObj, "verse module", values, (key, value) => { if (VerseCommonFieldKeys(classObj, key, value)) { return true; } else if (key.Equals("is_root", StringComparison.OrdinalIgnoreCase)) { classObj.ClassExportFlags |= UhtClassExportFlags.VerseIsRootModule; return true; } return false; })
```

<a id="sym-17737"></a>

## BlueprintAuthorityOnlySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 23 · method

```
BlueprintAuthorityOnlySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 23–27

```
25 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
26 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintAuthorityOnly
```

<a id="sym-17738"></a>

## BlueprintCallableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 30 · method

```
BlueprintCallableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 30–34

```
32 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
33 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintCallable
```

<a id="sym-17739"></a>

## BlueprintCosmeticSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 37 · method

```
BlueprintCosmeticSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 37–41

```
39 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
40 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintCosmetic
```

<a id="sym-17740"></a>

## BlueprintGetterSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 44 · method

```
BlueprintGetterSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 44–57

```
46 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
48 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Event)
50   Вызывает specifierContext.MessageSite.LogError("Function cannot be a blueprint event and a blueprint getter.")
53 Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.SawPropertyAccessor
54 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintCallable
55 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintPure
56 Вызывает function.MetaData.Add(UhtNames.BlueprintGetter, "")
```

<a id="sym-17741"></a>

## BlueprintImplementableEventSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 60 · method

```
BlueprintImplementableEventSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 60–85

```
62 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
64 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
66   Вызывает specifierContext.MessageSite.LogError("BlueprintImplementableEvent functions cannot be replicated!")
68 Иначе
68   Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent) && function.FunctionFlags.HasAnyFlags(EFunctionFlags.Native)
71     Вызывает specifierContext.MessageSite.LogError("A function cannot be both BlueprintNativeEvent and BlueprintImplementableEvent!")
73   Иначе
73     Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.SawPropertyAccessor)
75       Вызывает specifierContext.MessageSite.LogError("A function cannot be both BlueprintImplementableEvent and a Blueprint Property accessor!")
77     Иначе
77       Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Private)
79         Вызывает specifierContext.MessageSite.LogError("A Private function cannot be a BlueprintImplementableEvent!")
82 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Event
83 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintEvent
84 Обновляет function.FunctionFlags операцией &= с ~EFunctionFlags.Native
```

<a id="sym-17742"></a>

## BlueprintNativeEventSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 88 · method

```
BlueprintNativeEventSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 88–112

```
90 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
92 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
94   Вызывает specifierContext.MessageSite.LogError("BlueprintNativeEvent functions cannot be replicated!")
96 Иначе
96   Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent) && !function.FunctionFlags.HasAnyFlags(EFunctionFlags.Native)
99     Вызывает specifierContext.MessageSite.LogError("A function cannot be both BlueprintNativeEvent and BlueprintImplementableEvent!")
101   Иначе
101     Если function.FunctionExportFlags.HasAnyFlags(UhtFunctionExportFlags.SawPropertyAccessor)
103       Вызывает specifierContext.MessageSite.LogError("A function cannot be both BlueprintNativeEvent and a Blueprint Property accessor!")
105     Иначе
105       Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Private)
107         Вызывает specifierContext.MessageSite.LogError("A Private function cannot be a BlueprintNativeEvent!")
110 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Event
111 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintEvent
```

<a id="sym-17743"></a>

## BlueprintPureSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 115 · method

```
BlueprintPureSpecifier(UhtSpecifierContext specifierContext, StringView? value)
```

AST · строки 115–130

```
117 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
120 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintCallable
122 Если value == null || UhtFCString.ToBool((StringView)value)
124   Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintPure
127 Иначе
128   Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.ForceBlueprintImpure
```

<a id="sym-17744"></a>

## BlueprintSetterSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 133 · method

```
BlueprintSetterSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 133–145

```
135 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
137 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Event)
139   Вызывает specifierContext.MessageSite.LogError("Function cannot be a blueprint event and a blueprint setter.")
142 Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.SawPropertyAccessor
143 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.BlueprintCallable
144 Вызывает function.MetaData.Add(UhtNames.BlueprintSetter, "")
```

<a id="sym-17745"></a>

## ClientSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 148 · method

```
ClientSpecifier(UhtSpecifierContext specifierContext, StringView? value)
```

AST · строки 148–169

```
150 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
152 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
154   Вызывает specifierContext.MessageSite.LogError("BlueprintImplementableEvent or BlueprintNativeEvent functions cannot be declared as Client or Server")
157 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Exec)
159   Вызывает specifierContext.MessageSite.LogError("Exec functions cannot be replicated!")
162 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Net
163 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.NetClient
165 Если value != null
167   Записывает в function.CppImplName значение ((StringView)value).ToString()
```

<a id="sym-17746"></a>

## CustomThunkSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 172 · method

```
CustomThunkSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 172–176

```
174 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
175 Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.CustomThunk
```

<a id="sym-17747"></a>

## ExecSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 179 · method

```
ExecSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 179–187

```
181 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
182 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Exec
183 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Net)
185   Вызывает specifierContext.MessageSite.LogError("Exec functions cannot be replicated!")
```

<a id="sym-17748"></a>

## NetMulticastSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 190 · method

```
NetMulticastSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 190–200

```
192 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
193 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
195   Вызывает specifierContext.MessageSite.LogError("BlueprintImplementableEvent or BlueprintNativeEvent functions cannot be declared as Multicast")
198 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Net
199 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.NetMulticast
```

<a id="sym-17749"></a>

## ReliableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 203 · method

```
ReliableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 203–207

```
205 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
206 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.NetReliable
```

<a id="sym-17750"></a>

## SealedEventSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 210 · method

```
SealedEventSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 210–214

```
212 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
213 Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.SealedEvent
```

<a id="sym-17751"></a>

## ServerSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 217 · method

```
ServerSpecifier(UhtSpecifierContext specifierContext, StringView? value)
```

AST · строки 217–238

```
219 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
221 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
223   Вызывает specifierContext.MessageSite.LogError("BlueprintImplementableEvent or BlueprintNativeEvent functions cannot be declared as Client or Server")
226 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Exec)
228   Вызывает specifierContext.MessageSite.LogError("Exec functions cannot be replicated!")
231 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Net
232 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.NetServer
234 Если value != null
236   Записывает в function.CppImplName значение ((StringView)value).ToString()
```

<a id="sym-17752"></a>

## RemoteSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 241 · method

```
RemoteSpecifier(UhtSpecifierContext specifierContext, StringView? value)
```

AST · строки 241–261

```
243 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
245 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
247   Вызывает specifierContext.MessageSite.LogError("BlueprintImplementableEvent or BlueprintNativeEvent functions cannot be declared as Client, Server, or Remote")
250 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Exec)
252   Вызывает specifierContext.MessageSite.LogError("Exec functions cannot be replicated!")
255 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Net
257 Если value != null
259   Записывает в function.CppImplName значение ((StringView)value).ToString()
```

<a id="sym-17753"></a>

## ServiceRequestSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 264 · method

```
ServiceRequestSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> value)
```

AST · строки 264–284

```
266 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
268 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
270   Вызывает specifierContext.MessageSite.LogError("BlueprintImplementableEvent or BlueprintNativeEvent functions cannot be declared as a ServiceRequest")
273 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Net
274 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.NetReliable
275 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.NetRequest
276 Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.CustomThunk
278 Вызывает ParseNetServiceIdentifiers(specifierContext, value)
280 Если String.IsNullOrEmpty(function.EndpointName)
282   Вызывает specifierContext.MessageSite.LogError("ServiceRequest needs to specify an endpoint name")
```

<a id="sym-17754"></a>

## ServiceResponseSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 287 · method

```
ServiceResponseSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> value)
```

AST · строки 287–307

```
289 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
291 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.BlueprintEvent)
293   Вызывает specifierContext.MessageSite.LogError("BlueprintImplementableEvent or BlueprintNativeEvent functions cannot be declared as a ServiceResponse")
296 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.Net
297 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.NetReliable
298 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.NetResponse
301 Вызывает ParseNetServiceIdentifiers(specifierContext, value)
303 Если String.IsNullOrEmpty(function.EndpointName)
305   Вызывает specifierContext.MessageSite.LogError("ServiceResponse needs to specify an endpoint name")
```

<a id="sym-17755"></a>

## UnreliableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 310 · method

```
UnreliableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 310–314

```
312 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
313 Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.Unreliable
```

<a id="sym-17756"></a>

## WithValidationSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 317 · method

```
WithValidationSpecifier(UhtSpecifierContext specifierContext, List<StringView>? value)
```

AST · строки 317–326

```
319 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
320 Обновляет function.FunctionFlags операцией |= с EFunctionFlags.NetValidate
322 Если value != null && value.Count > 0
324   Записывает в function.CppValidationImplName значение value[0].ToString()
```

<a id="sym-17757"></a>

## FieldNotifySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 329 · method

```
FieldNotifySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 329–333

```
331 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
332 Обновляет function.FunctionExportFlags операцией |= с UhtFunctionExportFlags.FieldNotify
```

<a id="sym-17758"></a>

## BlueprintProtectedSpecifierValidator

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 336 · method

```
BlueprintProtectedSpecifierValidator(UhtType type, UhtMetaData metaData, UhtMetaDataKey key, StringView value)
```

AST · строки 336–360

```
338 Объявляет — UhtFunction function = (UhtFunction)type;
339 Если function.FunctionFlags.HasAnyFlags(EFunctionFlags.Static)
342   Если function.Outer is UhtClass outerClass
344     Объявляет — UhtClass? classPriorToUObject = outerClass;
345     Цикл — for (; classPriorToUObject != null; classPriorToUObject = classPriorToUObject.SuperClass)
348       Если classPriorToUObject.Super == type.Session.UObject
350         Выходит из ближайшего цикла или switch — break;
354     Если classPriorToUObject != null && classPriorToUObject.SourceName == "UBlueprintFunctionLibrary"
356       Вызывает type.LogError(metaData.LineNumber, $"'{key.Name}' doesn't make sense on static method '{type.SourceName}' in a blueprint function library")
```

<a id="sym-17759"></a>

## CommutativeAssociativeBinaryOperatorSpecifierValidator

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 363 · method

```
CommutativeAssociativeBinaryOperatorSpecifierValidator(UhtType type, UhtMetaData metaData, UhtMetaDataKey key, StringView value)
```

AST · строки 363–373

```
365 Объявляет — UhtFunction function = (UhtFunction)type;
366 Объявляет — UhtProperty? returnProperty = function.ReturnProperty;
367 Объявляет — ReadOnlyMemory<UhtType> parameterProperties = function.ParameterProperties;
369 Если returnProperty == null || parameterProperties.Length != 2 || !((UhtProperty)parameterProperties.Span[0]).IsSameType((UhtProperty)parameterProperties.Span[1])
371   Вызывает function.LogError("Commutative associative binary operators must have exactly 2 parameters of the same type and a return value.")
```

<a id="sym-17760"></a>

## ExpandsSpecifierValidator

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 377 · method

```
ExpandsSpecifierValidator(UhtType type, UhtMetaData metaData, UhtMetaDataKey key, StringView value)
```

AST · строки 377–411

```
380 Объявляет — UhtType? firstInput = null;
381 Перебор — foreach (string rawGroup in value.ToString().Split(','))
383   Перебор — foreach (string entry in rawGroup.Split('|'))
385     Объявляет — string trimmed = entry.Trim();
386     Если String.IsNullOrEmpty(trimmed)
388       Переходит к следующей итерации — continue;
391     Объявляет — UhtType? foundField = type.FindType(UhtFindOptions.SourceName | UhtFindOptions.SelfOnly | UhtFindOptions.Property, trimmed, type);
392     Если foundField != null
394       Объявляет — UhtProperty property = (UhtProperty)foundField;
395       Если !property.PropertyFlags.HasAnyFlags(EPropertyFlags.ReturnParm) && (!property.PropertyFlags.HasAnyFlags(EPropertyFlags.OutParm) || property.PropertyFlags.HasAnyFlags(EPropertyFlags.ReferenceParm))
399         Если firstInput == null
401           Записывает в firstInput значение foundField
404         Иначе
405           Вызывает type.LogError($"Function already specified an ExpandEnumAsExec input '{firstInput.SourceName}', but '{trimmed}' is also an input parameter. Only one is permitted.")
```

<a id="sym-17761"></a>

## VerseSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 414 · method

```
VerseSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> values)
```

AST · строки 414–460

```
416 Объявляет — UhtFunction functionObj = (UhtFunction)specifierContext.Type;
419 Перебор — foreach (KeyValuePair<StringView, StringView> kvp in values)
421   Объявляет — ReadOnlySpan<char> key = kvp.Key.Span;
422   Если key.Equals("native_callable", StringComparison.OrdinalIgnoreCase)
424     Обновляет functionObj.FunctionExportFlags операцией |= с UhtFunctionExportFlags.VerseNativeCallable
426   Иначе
426     Если key.Equals("verse_callable", StringComparison.OrdinalIgnoreCase)
428       Обновляет functionObj.FunctionExportFlags операцией |= с UhtFunctionExportFlags.VerseCallable
430     Иначе
430       Если key.Equals("decides", StringComparison.OrdinalIgnoreCase)
432         Обновляет functionObj.FunctionExportFlags операцией |= с UhtFunctionExportFlags.VerseDecides
434       Иначе
434         Если key.Equals("no_rollback", StringComparison.OrdinalIgnoreCase)
436           Обновляет functionObj.FunctionExportFlags операцией |= с UhtFunctionExportFlags.VerseNoRollback
438         Иначе
438           Если key.Equals("rtfm_always_open", StringComparison.OrdinalIgnoreCase)
440             Обновляет functionObj.FunctionExportFlags операцией |= с UhtFunctionExportFlags.VerseRTFMAlwaysOpen
442           Иначе
442             Если key.Equals("extension_method", StringComparison.OrdinalIgnoreCase)
444               Обновляет functionObj.FunctionExportFlags операцией |= с UhtFunctionExportFlags.VerseExtensionMethod
446             Иначе
446               Если key.Equals("name", StringComparison.OrdinalIgnoreCase)
448                 Записывает в functionObj.VerseName значение kvp.Value.ToString()
451               Иначе
452                 Вызывает functionObj.LogError($"Verse specifier option '{key}' is unknown")
456 Если String.IsNullOrEmpty(functionObj.VerseName)
458   Записывает в functionObj.VerseName значение functionObj.SourceName
```

<a id="sym-17762"></a>

## ParseNetServiceIdentifiers

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtFunctionSpecifiers.cs, строка 462 · method

```
ParseNetServiceIdentifiers(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> identifiers)
```

AST · строки 462–512

```
464 Объявляет — IUhtTokenReader tokenReader = specifierContext.TokenReader;
465 Объявляет — UhtFunction function = (UhtFunction)specifierContext.Type;
467 Перебор — foreach (KeyValuePair<StringView, StringView> kvp in identifiers)
469   Если kvp.Value.Span.Length > 0
471     Если kvp.Key.Span.StartsWith("Id", StringComparison.OrdinalIgnoreCase)
473       Если !Int32.TryParse(kvp.Value.Span, out int id) || id <= 0 || id > UInt16.MaxValue
475         Вызывает tokenReader.LogError($"Invalid network identifier {kvp.Key} for function")
478       Иначе
479         Записывает в function.RPCId значение (ushort)id
482     Иначе
482       Если kvp.Key.Span.StartsWith("ResponseId", StringComparison.OrdinalIgnoreCase) || kvp.Key.Span.StartsWith("Priority", StringComparison.OrdinalIgnoreCase)
484         Если !Int32.TryParse(kvp.Value.Span, out int id) || id <= 0 || id > UInt16.MaxValue
486           Вызывает tokenReader.LogError($"Invalid network identifier {kvp.Key} for function")
489         Иначе
490           Записывает в function.RPCResponseId значение (ushort)id
494       Иначе
501   Иначе
502     Если !String.IsNullOrEmpty(function.EndpointName)
504       Вызывает tokenReader.LogError($"Function should not specify multiple endpoints - '{kvp.Key}' found but already using '{function.EndpointName}'")
507     Иначе
508       Записывает в function.EndpointName значение kvp.Key.ToString()
```

<a id="sym-17763"></a>

## DependsOnSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtInterfaceClassSpecifiers.cs, строка 16 · method

```
DependsOnSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 16–19

```
18 Выбрасывает исключение — throw new UhtException(specifierContext.MessageSite, $"The dependsOn specifier is deprecated. Please use #include \"ClassHeaderFilename.h\" instead.");
```

<a id="sym-17764"></a>

## MinimalAPISpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtInterfaceClassSpecifiers.cs, строка 22 · method

```
MinimalAPISpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 22–26

```
24 Объявляет — UhtClass clasObj = (UhtClass)specifierContext.Type;
25 Обновляет clasObj.ClassFlags операцией |= с EClassFlags.MinimalAPI
```

<a id="sym-17765"></a>

## ConversionRootSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtInterfaceClassSpecifiers.cs, строка 29 · method

```
ConversionRootSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 29–33

```
31 Объявляет — UhtClass classObj = (UhtClass)specifierContext.Type;
32 Вызывает classObj.MetaData.Add(UhtNames.IsConversionRoot, "true")
```

<a id="sym-17766"></a>

## ConstSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyArgumentSpecifiers.cs, строка 23 · method

```
ConstSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 23–27

```
25 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
26 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.ConstParm
```

<a id="sym-17767"></a>

## RefSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyArgumentSpecifiers.cs, строка 30 · method

```
RefSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 30–34

```
32 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
33 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.OutParm | EPropertyFlags.ReferenceParm
```

<a id="sym-17768"></a>

## NotReplicatedSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyArgumentSpecifiers.cs, строка 37 · method

```
NotReplicatedSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 37–49

```
39 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
40 Если context.PropertySettings.PropertyCategory == UhtPropertyCategory.ReplicatedParameter
42   Записывает в context.PropertySettings.PropertyCategory значение UhtPropertyCategory.RegularParameter
43   Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.RepSkip
46 Иначе
47   Вызывает context.MessageSite.LogError("Only parameters in service request functions can be marked NotReplicated")
```

<a id="sym-17769"></a>

## RequiredSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyArgumentSpecifiers.cs, строка 52 · method

```
RequiredSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 52–56

```
54 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
55 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.RequiredParm
```

<a id="sym-17770"></a>

## VerseSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyArgumentSpecifiers.cs, строка 59 · method

```
VerseSpecifier(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> values)
```

AST · строки 59–80

```
61 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
64 Перебор — foreach (KeyValuePair<StringView, StringView> kvp in values)
66   Объявляет — ReadOnlySpan<char> key = kvp.Key.Span;
67   Если key.Equals("name", StringComparison.OrdinalIgnoreCase)
69     Записывает в context.PropertySettings.VerseName значение kvp.Value.ToString()
71   Иначе
71     Если key.Equals("named", StringComparison.OrdinalIgnoreCase)
73       Обновляет context.PropertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.VerseNamed
75     Иначе
75       Если key.Equals("hasdefault", StringComparison.OrdinalIgnoreCase)
77         Обновляет context.PropertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.VerseDefaultValue
```

<a id="sym-17771"></a>

## EditAnywhereSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 21 · method

```
EditAnywhereSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 21–30

```
23 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
24 Если context.SeenEditSpecifier
26   Вызывает context.MessageSite.LogError("Found more than one edit/visibility specifier (EditAnywhere), only one is allowed")
28 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Edit
29 Записывает в context.SeenEditSpecifier значение true
```

<a id="sym-17772"></a>

## EditInstanceOnlySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 33 · method

```
EditInstanceOnlySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 33–42

```
35 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
36 Если context.SeenEditSpecifier
38   Вызывает context.MessageSite.LogError("Found more than one edit/visibility specifier (EditInstanceOnly), only one is allowed")
40 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Edit | EPropertyFlags.DisableEditOnTemplate
41 Записывает в context.SeenEditSpecifier значение true
```

<a id="sym-17773"></a>

## EditDefaultsOnlySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 45 · method

```
EditDefaultsOnlySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 45–54

```
47 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
48 Если context.SeenEditSpecifier
50   Вызывает context.MessageSite.LogError("Found more than one edit/visibility specifier (EditDefaultsOnly), only one is allowed")
52 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Edit | EPropertyFlags.DisableEditOnInstance
53 Записывает в context.SeenEditSpecifier значение true
```

<a id="sym-17774"></a>

## VisibleAnywhereSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 57 · method

```
VisibleAnywhereSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 57–66

```
59 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
60 Если context.SeenEditSpecifier
62   Вызывает context.MessageSite.LogError("Found more than one edit/visibility specifier (VisibleAnywhere), only one is allowed")
64 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Edit | EPropertyFlags.EditConst
65 Записывает в context.SeenEditSpecifier значение true
```

<a id="sym-17775"></a>

## VisibleInstanceOnlySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 69 · method

```
VisibleInstanceOnlySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 69–78

```
71 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
72 Если context.SeenEditSpecifier
74   Вызывает context.MessageSite.LogError("Found more than one edit/visibility specifier (VisibleInstanceOnly), only one is allowed")
76 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Edit | EPropertyFlags.EditConst | EPropertyFlags.DisableEditOnTemplate
77 Записывает в context.SeenEditSpecifier значение true
```

<a id="sym-17776"></a>

## VisibleDefaultsOnlySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 81 · method

```
VisibleDefaultsOnlySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 81–90

```
83 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
84 Если context.SeenEditSpecifier
86   Вызывает context.MessageSite.LogError("Found more than one edit/visibility specifier (VisibleDefaultsOnly), only one is allowed")
88 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Edit | EPropertyFlags.EditConst | EPropertyFlags.DisableEditOnInstance
89 Записывает в context.SeenEditSpecifier значение true
```

<a id="sym-17777"></a>

## BlueprintReadWriteSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 93 · method

```
BlueprintReadWriteSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 93–114

```
95 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
96 Если context.SeenBlueprintReadOnlySpecifier
98   Вызывает context.MessageSite.LogError("Cannot specify a property as being both BlueprintReadOnly and BlueprintReadWrite.")
101 Объявляет — bool allowPrivateAccess = context.MetaData.TryGetValue(UhtNames.AllowPrivateAccess, out string? privateAccessMD) && !privateAccessMD.Equals("false", StringComparison.OrdinalIgnoreCase);
102 Если specifierContext.AccessSpecifier == UhtAccessSpecifier.Private && !allowPrivateAccess
104   Вызывает context.MessageSite.LogError("BlueprintReadWrite should not be used on private members")
107 Если context.PropertySettings.PropertyFlags.HasAnyFlags(EPropertyFlags.EditorOnly) && context.PropertySettings.Outer is UhtScriptStruct
109   Вызывает context.MessageSite.LogError("Blueprint exposed struct members cannot be editor only")
112 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.BlueprintVisible
113 Записывает в context.SeenBlueprintWriteSpecifier значение true
```

<a id="sym-17778"></a>

## BlueprintReadOnlySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 117 · method

```
BlueprintReadOnlySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 117–138

```
119 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
120 Если context.SeenBlueprintWriteSpecifier
122   Вызывает context.MessageSite.LogError("Cannot specify both BlueprintReadOnly and BlueprintReadWrite or BlueprintSetter.")
125 Объявляет — bool allowPrivateAccess = context.MetaData.TryGetValue(UhtNames.AllowPrivateAccess, out string? privateAccessMD) && !privateAccessMD.Equals("false", StringComparison.OrdinalIgnoreCase);
126 Если specifierContext.AccessSpecifier == UhtAccessSpecifier.Private && !allowPrivateAccess
128   Вызывает context.MessageSite.LogError("BlueprintReadOnly should not be used on private members")
131 Если context.PropertySettings.PropertyFlags.HasAnyFlags(EPropertyFlags.EditorOnly) && context.PropertySettings.Outer is UhtScriptStruct
133   Вызывает context.MessageSite.LogError("Blueprint exposed struct members cannot be editor only")
136 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.BlueprintVisible | EPropertyFlags.BlueprintReadOnly
137 Записывает в context.SeenBlueprintReadOnlySpecifier значение true
```

<a id="sym-17779"></a>

## BlueprintSetterSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 141 · method

```
BlueprintSetterSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 141–158

```
143 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
144 Если context.SeenBlueprintReadOnlySpecifier
146   Вызывает context.MessageSite.LogError("Cannot specify a property as being both BlueprintReadOnly and having a BlueprintSetter.")
149 Если context.PropertySettings.Outer is UhtScriptStruct
151   Вызывает context.MessageSite.LogError("Cannot specify BlueprintSetter for a struct member.")
154 Вызывает context.MetaData.Add(UhtNames.BlueprintSetter, value.ToString())
156 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.BlueprintVisible
157 Записывает в context.SeenBlueprintWriteSpecifier значение true
```

<a id="sym-17780"></a>

## BlueprintGetterSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 161 · method

```
BlueprintGetterSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 161–173

```
163 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
164 Если context.PropertySettings.Outer is UhtScriptStruct
166   Вызывает context.MessageSite.LogError("Cannot specify BlueprintGetter for a struct member.")
169 Вызывает context.MetaData.Add(UhtNames.BlueprintGetter, value.ToString())
171 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.BlueprintVisible
172 Записывает в context.SeenBlueprintGetterSpecifier значение true
```

<a id="sym-17781"></a>

## ConfigSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 176 · method

```
ConfigSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 176–180

```
178 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
179 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Config
```

<a id="sym-17782"></a>

## GlobalConfigSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 183 · method

```
GlobalConfigSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 183–187

```
185 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
186 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.GlobalConfig | EPropertyFlags.Config
```

<a id="sym-17783"></a>

## LocalizedSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 190 · method

```
LocalizedSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 190–194

```
192 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
193 Вызывает context.MessageSite.LogError("The Localized specifier is deprecated")
```

<a id="sym-17784"></a>

## TransientSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 197 · method

```
TransientSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 197–201

```
199 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
200 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Transient
```

<a id="sym-17785"></a>

## DuplicateTransientSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 204 · method

```
DuplicateTransientSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 204–208

```
206 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
207 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.DuplicateTransient
```

<a id="sym-17786"></a>

## TextExportTransientSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 211 · method

```
TextExportTransientSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 211–215

```
213 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
214 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.TextExportTransient
```

<a id="sym-17787"></a>

## NonPIETransientSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 218 · method

```
NonPIETransientSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 218–223

```
220 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
221 Вызывает context.MessageSite.LogWarning("NonPIETransient is deprecated - NonPIEDuplicateTransient should be used instead")
222 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.NonPIEDuplicateTransient
```

<a id="sym-17788"></a>

## NonPIEDuplicateTransientSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 226 · method

```
NonPIEDuplicateTransientSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 226–230

```
228 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
229 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.NonPIEDuplicateTransient
```

<a id="sym-17789"></a>

## ExportSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 233 · method

```
ExportSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 233–237

```
235 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
236 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.ExportObject
```

<a id="sym-17790"></a>

## EditInlineSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 240 · method

```
EditInlineSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 240–244

```
242 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
243 Вызывает context.MessageSite.LogError("EditInline is deprecated. Remove it, or use Instanced instead.")
```

<a id="sym-17791"></a>

## NoClearSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 247 · method

```
NoClearSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 247–251

```
249 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
250 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.NoClear
```

<a id="sym-17792"></a>

## EditFixedSizeSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 254 · method

```
EditFixedSizeSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 254–258

```
256 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
257 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.EditFixedSize
```

<a id="sym-17793"></a>

## ReplicatedSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 261 · method

```
ReplicatedSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 261–269

```
263 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
264 Если context.PropertySettings.Outer is UhtScriptStruct
266   Вызывает context.MessageSite.LogError("Struct members cannot be replicated")
268 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Net
```

<a id="sym-17794"></a>

## ReplicatedUsingSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 272 · method

```
ReplicatedUsingSpecifier(UhtSpecifierContext specifierContext, StringView value)
```

AST · строки 272–287

```
274 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
275 Если context.PropertySettings.Outer is UhtScriptStruct
277   Вызывает context.MessageSite.LogError("Struct members cannot be replicated")
279 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Net
281 Если value.Span.Length == 0
283   Вызывает context.MessageSite.LogError("Must specify a valid function name for replication notifications")
285 Записывает в context.PropertySettings.RepNotifyName значение value.ToString()
286 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.RepNotify
```

<a id="sym-17795"></a>

## NotReplicatedSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 290 · method

```
NotReplicatedSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 290–298

```
292 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
293 Если context.PropertySettings.Outer is not UhtScriptStruct
295   Вызывает context.MessageSite.LogError("Only Struct members can be marked NotReplicated")
297 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.RepSkip
```

<a id="sym-17796"></a>

## RepRetrySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 301 · method

```
RepRetrySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 301–305

```
303 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
304 Вызывает context.MessageSite.LogError("'RepRetry' is deprecated.")
```

<a id="sym-17797"></a>

## InterpSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 308 · method

```
InterpSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 308–312

```
310 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
311 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.Edit | EPropertyFlags.BlueprintVisible | EPropertyFlags.Interp
```

<a id="sym-17798"></a>

## NonTransactionalSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 315 · method

```
NonTransactionalSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 315–319

```
317 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
318 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.NonTransactional
```

<a id="sym-17799"></a>

## InstancedSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 322 · method

```
InstancedSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 322–327

```
324 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
325 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.PersistentInstance | EPropertyFlags.ExportObject | EPropertyFlags.InstancedReference
326 Вызывает context.MetaData.Add(UhtNames.EditInline, true)
```

<a id="sym-17800"></a>

## BlueprintAssignableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 330 · method

```
BlueprintAssignableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 330–334

```
332 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
333 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.BlueprintAssignable
```

<a id="sym-17801"></a>

## BlueprintCallableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 337 · method

```
BlueprintCallableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 337–341

```
339 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
340 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.BlueprintCallable
```

<a id="sym-17802"></a>

## BlueprintAuthorityOnlySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 344 · method

```
BlueprintAuthorityOnlySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 344–348

```
346 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
347 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.BlueprintAuthorityOnly
```

<a id="sym-17803"></a>

## AssetRegistrySearchableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 351 · method

```
AssetRegistrySearchableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 351–355

```
353 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
354 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.AssetRegistrySearchable
```

<a id="sym-17804"></a>

## SimpleDisplaySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 358 · method

```
SimpleDisplaySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 358–362

```
360 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
361 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.SimpleDisplay
```

<a id="sym-17805"></a>

## AdvancedDisplaySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 365 · method

```
AdvancedDisplaySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 365–369

```
367 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
368 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.AdvancedDisplay
```

<a id="sym-17806"></a>

## SaveGameSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 372 · method

```
SaveGameSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 372–376

```
374 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
375 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.SaveGame
```

<a id="sym-17807"></a>

## SkipSerializationSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 379 · method

```
SkipSerializationSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 379–383

```
381 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
382 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.SkipSerialization
```

<a id="sym-17808"></a>

## ExperimentalOverridableLogicSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 386 · method

```
ExperimentalOverridableLogicSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 386–390

```
388 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
389 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.ExperimentalOverridableLogic
```

<a id="sym-17809"></a>

## ExperimentalAlwaysOverridenSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 393 · method

```
ExperimentalAlwaysOverridenSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 393–397

```
395 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
396 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.ExperimentalAlwaysOverriden
```

<a id="sym-17810"></a>

## ExperimentalNeverOverridenSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 400 · method

```
ExperimentalNeverOverridenSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 400–404

```
402 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
403 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.ExperimentalNeverOverriden
```

<a id="sym-17811"></a>

## ExperimentalExternalObjectsSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 407 · method

```
ExperimentalExternalObjectsSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 407–415

```
409 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
410 Если (context.PropertySettings.PropertyFlags & EPropertyFlags.ExperimentalOverridableLogic) == 0
412   Вызывает context.MessageSite.LogError("ExperimentalExternalObjects can only be used with ExperimentalOverridableLogic")
414 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.ExperimentalExternalObjects
```

<a id="sym-17812"></a>

## ForcePostConstructLinkSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 418 · method

```
ForcePostConstructLinkSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 418–422

```
420 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
421 Обновляет context.PropertySettings.PropertyFlags операцией |= с EPropertyFlags.ForcePostConstructLink
```

<a id="sym-17813"></a>

## GetterSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 425 · method

```
GetterSpecifier(UhtSpecifierContext specifierContext, StringView? value)
```

AST · строки 425–452

```
427 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
428 Если context.PropertySettings.Outer is not UhtClass
430   Вызывает context.MessageSite.LogError("Only class members can have Setters")
432 Обновляет context.PropertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.GetterSpecified
433 Если value != null
435   Объявляет — StringView temp = (StringView)value;
436   Если temp.Length > 0
438     Если temp.Equals("None", StringComparison.OrdinalIgnoreCase)
440       Обновляет context.PropertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.GetterSpecifiedNone
442     Иначе
442       Если temp.Equals("Auto", StringComparison.OrdinalIgnoreCase)
444         Обновляет context.PropertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.GetterSpecifiedAuto
447       Иначе
448         Записывает в context.PropertySettings.Getter значение value.ToString()
```

<a id="sym-17814"></a>

## SetterSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 455 · method

```
SetterSpecifier(UhtSpecifierContext specifierContext, StringView? value)
```

AST · строки 455–482

```
457 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
458 Если context.PropertySettings.Outer is not UhtClass
460   Вызывает context.MessageSite.LogError("Only class members can have Getters")
462 Обновляет context.PropertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.SetterSpecified
463 Если value != null
465   Объявляет — StringView temp = (StringView)value;
466   Если temp.Length > 0
468     Если temp.Equals("None", StringComparison.OrdinalIgnoreCase)
470       Обновляет context.PropertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.SetterSpecifiedNone
472     Иначе
472       Если temp.Equals("Auto", StringComparison.OrdinalIgnoreCase)
474         Обновляет context.PropertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.SetterSpecifiedAuto
477       Иначе
478         Записывает в context.PropertySettings.Setter значение value.ToString()
```

<a id="sym-17815"></a>

## FieldNotifySpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtPropertyMemberSpecifiers.cs, строка 485 · method

```
FieldNotifySpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 485–489

```
487 Объявляет — UhtPropertySpecifierContext context = (UhtPropertySpecifierContext)specifierContext;
488 Обновляет context.PropertySettings.PropertyExportFlags операцией |= с UhtPropertyExportFlags.FieldNotify
```

<a id="sym-17816"></a>

## NoExportSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtScriptStructSpecifiers.cs, строка 19 · method

```
NoExportSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 19–24

```
21 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)specifierContext.Type;
22 Обновляет scriptStruct.ScriptStructFlags операцией |= с EStructFlags.NoExport
23 Обновляет scriptStruct.ScriptStructFlags операцией &= с ~EStructFlags.Native
```

<a id="sym-17817"></a>

## AtomicSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtScriptStructSpecifiers.cs, строка 27 · method

```
AtomicSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 27–31

```
29 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)specifierContext.Type;
30 Обновляет scriptStruct.ScriptStructFlags операцией |= с EStructFlags.Atomic
```

<a id="sym-17818"></a>

## ImmutableSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtScriptStructSpecifiers.cs, строка 35 · method

```
ImmutableSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 35–39

```
37 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)specifierContext.Type;
38 Обновляет scriptStruct.ScriptStructFlags операцией |= с EStructFlags.Atomic | EStructFlags.Immutable
```

<a id="sym-17819"></a>

## HasDefaultsSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtScriptStructSpecifiers.cs, строка 42 · method

```
HasDefaultsSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 42–50

```
44 Если !specifierContext.Type.HeaderFile.IsNoExportTypes
46   Вызывает specifierContext.MessageSite.LogError("The 'HasDefaults' struct specifier is only valid in the NoExportTypes.h file")
48 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)specifierContext.Type;
49 Обновляет scriptStruct.ScriptStructExportFlags операцией |= с UhtScriptStructExportFlags.HasDefaults
```

<a id="sym-17820"></a>

## HasNoOpConstructorSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtScriptStructSpecifiers.cs, строка 53 · method

```
HasNoOpConstructorSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 53–61

```
55 Если !specifierContext.Type.HeaderFile.IsNoExportTypes
57   Вызывает specifierContext.MessageSite.LogError("The 'HasNoOpConstructor' struct specifier is only valid in the NoExportTypes.h file")
59 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)specifierContext.Type;
60 Обновляет scriptStruct.ScriptStructExportFlags операцией |= с UhtScriptStructExportFlags.HasNoOpConstructor
```

<a id="sym-17821"></a>

## IsAlwaysAccessibleSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtScriptStructSpecifiers.cs, строка 64 · method

```
IsAlwaysAccessibleSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 64–72

```
66 Если !specifierContext.Type.HeaderFile.IsNoExportTypes
68   Вызывает specifierContext.MessageSite.LogError("The 'IsAlwaysAccessible' struct specifier is only valid in the NoExportTypes.h file")
70 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)specifierContext.Type;
71 Обновляет scriptStruct.ScriptStructExportFlags операцией |= с UhtScriptStructExportFlags.IsAlwaysAccessible
```

<a id="sym-17822"></a>

## IsCoreTypeSpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtScriptStructSpecifiers.cs, строка 75 · method

```
IsCoreTypeSpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 75–83

```
77 Если !specifierContext.Type.HeaderFile.IsNoExportTypes
79   Вызывает specifierContext.MessageSite.LogError("The 'IsCoreType' struct specifier is only valid in the NoExportTypes.h file")
81 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)specifierContext.Type;
82 Обновляет scriptStruct.ScriptStructExportFlags операцией |= с UhtScriptStructExportFlags.IsCoreType
```

<a id="sym-17823"></a>

## MinimalAPISpecifier

Source/Programs/Shared/EpicGames.UHT/Specifiers/UhtScriptStructSpecifiers.cs, строка 86 · method

```
MinimalAPISpecifier(UhtSpecifierContext specifierContext)
```

AST · строки 86–90

```
88 Объявляет — UhtScriptStruct scriptStruct = (UhtScriptStruct)specifierContext.Type;
89 Обновляет scriptStruct.ScriptStructExportFlags операцией |= с UhtScriptStructExportFlags.MinimalAPI
```

<a id="sym-17824"></a>

## UhtCodeGeneratorInjectorDesire

Source/Programs/Shared/EpicGames.UHT/Tables/UhtCodeGeneratorInjectorTable.cs, строка 42 · method

```
UhtCodeGeneratorInjectorDesire(Type UhtType, UhtCodeGeneratorInjectionLocation Location)
```

Явное объявление · строки 42–42

```
42 Первичный конструктор типа UhtCodeGeneratorInjectorDesire. При создании экземпляра передаются параметры (Type UhtType, UhtCodeGeneratorInjectionLocation Location). Вид объявления — record_declaration.
```

<a id="sym-17825"></a>

## UhtCodeGeneratorInjectorDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtCodeGeneratorInjectorTable.cs, строка 47 · method

```
UhtCodeGeneratorInjectorDelegate(StringBuilder builder, UhtType type, int leadingTabs, string eolSequence)
```

Явное объявление · строки 47–47

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17826"></a>

## UhtCodeGeneratorInjectorTable

Source/Programs/Shared/EpicGames.UHT/Tables/UhtCodeGeneratorInjectorTable.cs, строка 60 · method

```
UhtCodeGeneratorInjectorTable()
```

Границы Ctags · строки 60–67

```
62 Записывает в _supportedLeafTypes значение [ typeof(UhtClass), typeof(UhtScriptStruct), ]
```

<a id="sym-17827"></a>

## Inject

Source/Programs/Shared/EpicGames.UHT/Tables/UhtCodeGeneratorInjectorTable.cs, строка 69 · method

```
Inject(StringBuilder builder, UhtType type, UhtCodeGeneratorInjectionLocation location)
```

AST · строки 69–95

```
71 Объявляет — string eolSequence;
72 Объявляет — int leadingTabs;
73 Выбор ветви — switch (location)
74   Операция — { case UhtCodeGeneratorInjectionLocation.Header: eolSequence = "\r\n"; leadingTabs = 0; break; case UhtCodeGeneratorInjectionLocation.GeneratedMacro: eolSequence = " \\\r\n"; leadingTabs = 1; break; default: throw new ArgumentOutOfRangeException(nameof(location), location, "Unhandled injection location"); }
87 Объявляет — UhtCodeGeneratorInjectorDesire desire = new(type.GetType(), location);
88 Если _injectorsTable.TryGetValue(desire, out List<UhtCodeGeneratorInjectorDelegate>? injectors)
90   Перебор — foreach (UhtCodeGeneratorInjectorDelegate injector in injectors!)
92     Вызывает injector.Invoke(builder, type, leadingTabs, eolSequence)
```

<a id="sym-17828"></a>

## OnUhtCodeGeneratorInjectorAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtCodeGeneratorInjectorTable.cs, строка 97 · method

```
OnUhtCodeGeneratorInjectorAttribute(MethodInfo method, UhtCodeGeneratorInjectorAttribute attribute)
```

AST · строки 97–115

```
102 Перебор — foreach (Type supportedLeafType in _supportedLeafTypes)
104   Если attribute.UhtType.IsAssignableFrom(supportedLeafType)
106     Объявляет — UhtCodeGeneratorInjectorDesire desire = new(supportedLeafType, attribute.Location);
107     Если !_injectorsTable.TryGetValue(desire, out List<UhtCodeGeneratorInjectorDelegate>? injectors)
109       Записывает в injectors значение []
110       Вызывает _injectorsTable.Add(desire, injectors)
112     Вызывает injectors!.Add((UhtCodeGeneratorInjectorDelegate)Delegate.CreateDelegate(typeof(UhtCodeGeneratorInjectorDelegate), method))
```

<a id="sym-17829"></a>

## Sort

Source/Programs/Shared/EpicGames.UHT/Tables/UhtCodeGeneratorInjectorTable.cs, строка 117 · method

```
Sort()
```

AST · строки 117–149

```
120 Перебор — foreach (List<UhtCodeGeneratorInjectorDelegate>? injectors in _injectorsTable.Values)
122   Если injectors == null
124     Переходит к следующей итерации — continue;
126   Вызывает injectors.Sort((lhs, rhs) => { MethodInfo methodLhs = lhs.Method; MethodInfo methodRhs = rhs.Method; // Sort by module int moduleComparison = String.Compare(methodLhs.Module.Name, methodRhs.Module.Name, StringComparison.Ordinal); if (moduleComparison != 0) { return moduleComparison; } // Sort by declaring class int declaredClassComparison = String.Compare(methodLhs.DeclaringType!.Name, methodRhs.DeclaringType!.Name, StringComparison.Ordinal); if (declaredClassComparison != 0) { return declaredClassComparison; } // Sort by method name return String.Compare(methodLhs.Name, methodRhs.Name, StringComparison.Ordinal); })
```

<a id="sym-17830"></a>

## IsValidPropertyTypeName

Source/Programs/Shared/EpicGames.UHT/Tables/UhtEngineClassTable.cs, строка 60 · method

```
IsValidPropertyTypeName(StringView name)
```

AST · строки 60–67

```
62 Если _engineClasses.TryGetValue(name, out UhtEngineClass engineClass)
64   Возвращает engineClass.IsProperty
66 Возвращает false
```

<a id="sym-17831"></a>

## OnEngineClassAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtEngineClassTable.cs, строка 73 · method

```
OnEngineClassAttribute(UhtEngineClassAttribute engineClassAttribute)
```

AST · строки 73–80

```
75 Если String.IsNullOrEmpty(engineClassAttribute.Name)
77   Выбрасывает исключение — throw new UhtIceException("EngineClassNames must have a name specified");
79 Вызывает _engineClasses.Add(engineClassAttribute.Name, new UhtEngineClass { Name = engineClassAttribute.Name, IsProperty = engineClassAttribute.IsProperty })
```

<a id="sym-17832"></a>

## UhtExporterDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtExporterTable.cs, строка 16 · method

```
UhtExporterDelegate(IUhtExportFactory factory)
```

Явное объявление · строки 16–16

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17833"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Tables/UhtExporterTable.cs, строка 57 · method

```
HasAnyFlags(this UhtExporterOptions inFlags, UhtExporterOptions testFlags)
```

AST · строки 57–60

```
59 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-17834"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Tables/UhtExporterTable.cs, строка 68 · method

```
HasAllFlags(this UhtExporterOptions inFlags, UhtExporterOptions testFlags)
```

AST · строки 68–71

```
70 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-17835"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Tables/UhtExporterTable.cs, строка 80 · method

```
HasExactFlags(this UhtExporterOptions inFlags, UhtExporterOptions testFlags, UhtExporterOptions matchFlags)
```

AST · строки 80–83

```
82 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-17836"></a>

## UhtExporter

Source/Programs/Shared/EpicGames.UHT/Tables/UhtExporterTable.cs, строка 180 · method

```
UhtExporter(UhtExporterAttribute attribute, UhtExporterDelegate exporterDelegate)
```

Границы Ctags · строки 180–190

```
182 Записывает в Name значение attribute.Name
183 Записывает в Description значение attribute.Description
184 Записывает в ModuleName значение attribute.ModuleName
185 Записывает в Options значение attribute.Options
186 Записывает в Delegate значение exporterDelegate
187 Записывает в CppFilters значение attribute.CppFilters != null ? [.. attribute.CppFilters] : new List<string>()
188 Записывает в HeaderFilters значение attribute.HeaderFilters != null ? [.. attribute.HeaderFilters] : new List<string>()
189 Записывает в OtherFilters значение attribute.OtherFilters != null ? [.. attribute.OtherFilters] : new List<string>()
```

<a id="sym-17837"></a>

## TryGet

Source/Programs/Shared/EpicGames.UHT/Tables/UhtExporterTable.cs, строка 207 · method

```
TryGet(string name, out UhtExporter value)
```

AST · строки 207–210

```
209 Возвращает _exporterValues.TryGetValue(name, out value)
```

<a id="sym-17838"></a>

## OnExporterAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtExporterTable.cs, строка 219 · method

```
OnExporterAttribute(Type type, MethodInfo methodInfo, UhtExporterAttribute exporterAttribute)
```

AST · строки 219–236

```
221 Если String.IsNullOrEmpty(exporterAttribute.Name)
223   Выбрасывает исключение — throw new UhtIceException("An exporter must have a name");
226 Если Assembly.GetExecutingAssembly() != type.Assembly
228   Если String.IsNullOrEmpty(exporterAttribute.ModuleName)
230     Выбрасывает исключение — throw new UhtIceException("An exporter in a UBT plugin must specify a ModuleName");
234 Объявляет — UhtExporter exporterValue = new(exporterAttribute, (UhtExporterDelegate)Delegate.CreateDelegate(typeof(UhtExporterDelegate), methodInfo));
235 Вызывает _exporterValues.Add(exporterAttribute.Name, exporterValue)
```

<a id="sym-17839"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.UHT/Tables/UhtExporterTable.cs, строка 242 · method

```
GetEnumerator()
```

AST · строки 242–248

```
244 Перебор — foreach (KeyValuePair<string, UhtExporter> kvp in _exporterValues)
246   Передаёт управление итератору — yield return kvp.Value;
```

<a id="sym-17840"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.UHT/Tables/UhtExporterTable.cs, строка 254 · method

```
IEnumerable.GetEnumerator()
```

Границы Ctags · строки 254–260

```
256 Перебор — foreach (KeyValuePair<string, UhtExporter> kvp in _exporterValues)
258   Передаёт управление итератору — yield return kvp.Value;
```

<a id="sym-17841"></a>

## UhtKeywordDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 72 · method

```
UhtKeywordDelegate(UhtParsingScope topScope, UhtParsingScope actionScope, ref UhtToken token)
```

Явное объявление · строки 72–72

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17842"></a>

## UhtKeywordCatchAllDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 80 · method

```
UhtKeywordCatchAllDelegate(UhtParsingScope topScope, ref UhtToken token)
```

Явное объявление · строки 80–80

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17843"></a>

## UhtKeyword

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 124 · method

```
UhtKeyword(string name, UhtKeywordDelegate keywordDelegate, UhtKeywordAttribute? attribute)
```

Границы Ctags · строки 124–142

```
126 Записывает в Name значение name
127 Записывает в Delegate значение keywordDelegate
128 Если attribute != null
130   Записывает в AllowText значение attribute.AllowText
131   Записывает в AllScopes значение attribute.AllScopes
132   Записывает в DisableUsageError значение attribute.DisableUsageError
133   Записывает в AllowedCompilerDirectives значение attribute.AllowedCompilerDirectives
136 Иначе
137   Записывает в AllowText значение null
138   Записывает в AllScopes значение false
139   Записывает в DisableUsageError значение false
140   Записывает в AllowedCompilerDirectives значение UhtCompilerDirective.DefaultAllowedCheck
```

<a id="sym-17844"></a>

## UhtKeywordTable

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 159 · method

```
UhtKeywordTable()
```

Границы Ctags · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-17845"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 167 · method

```
Add(UhtKeyword value)
```

AST · строки 167–171

```
169 Вызывает Add(value.Name, value)
170 Возвращает this
```

<a id="sym-17846"></a>

## AddCatchAll

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 177 · method

```
AddCatchAll(UhtKeywordCatchAllDelegate catchAll)
```

AST · строки 177–181

```
179 Вызывает CatchAlls.Add(catchAll)
180 Возвращает this
```

<a id="sym-17847"></a>

## Merge

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 187 · method

```
Merge(UhtLookupTableBase baseTable)
```

AST · строки 187–191

```
189 Вызывает base.Merge(baseTable)
190 Вызывает CatchAlls.AddRange(((UhtKeywordTable)baseTable).CatchAlls)
```

<a id="sym-17848"></a>

## UhtKeywordTables

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 203 · method

```
UhtKeywordTables()
```

Границы Ctags · строки 203–205

```
204 Пустое тело функции.
```

<a id="sym-17849"></a>

## OnKeywordCatchAllAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 214 · method

```
OnKeywordCatchAllAttribute(Type type, MethodInfo methodInfo, UhtKeywordCatchAllAttribute keywordCatchAllAttribute)
```

AST · строки 214–223

```
216 Если String.IsNullOrEmpty(keywordCatchAllAttribute.Extends)
218   Выбрасывает исключение — throw new UhtIceException($"The 'KeywordCatchAlll' attribute on the {type.Name}.{methodInfo.Name} method doesn't have a table specified.");
221 Объявляет — UhtKeywordTable table = Get(keywordCatchAllAttribute.Extends);
222 Вызывает table.AddCatchAll((UhtKeywordCatchAllDelegate)Delegate.CreateDelegate(typeof(UhtKeywordCatchAllDelegate), methodInfo))
```

<a id="sym-17850"></a>

## OnKeywordAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 232 · method

```
OnKeywordAttribute(Type type, MethodInfo methodInfo, UhtKeywordAttribute keywordAttribute)
```

AST · строки 232–243

```
234 Объявляет — string name = UhtLookupTableBase.GetSuffixedName(type, methodInfo, keywordAttribute.Keyword, "Keyword");
236 Если String.IsNullOrEmpty(keywordAttribute.Extends)
238   Выбрасывает исключение — throw new UhtIceException($"The 'Keyword' attribute on the {type.Name}.{methodInfo.Name} method doesn't have a table specified.");
241 Объявляет — UhtKeywordTable table = Get(keywordAttribute.Extends);
242 Вызывает table.Add(new UhtKeyword(name, (UhtKeywordDelegate)Delegate.CreateDelegate(typeof(UhtKeywordDelegate), methodInfo), keywordAttribute))
```

<a id="sym-17851"></a>

## LogUnhandledError

Source/Programs/Shared/EpicGames.UHT/Tables/UhtKeywordTable.cs, строка 250 · method

```
LogUnhandledError(IUhtMessageSite messageSite, UhtToken token)
```

AST · строки 250–286

```
252 Объявляет — List<string>? tables = null;
253 Перебор — foreach (KeyValuePair<string, UhtKeywordTable> kvp in Tables)
255   Объявляет — UhtKeywordTable keywordTable = kvp.Value;
256   Если keywordTable.Internal
258     Переходит к следующей итерации — continue;
260   Если keywordTable.TryGetValue(token.Value, out UhtKeyword info)
262     Если info.DisableUsageError
267     Иначе
268       Обновляет tables операцией ??= с []
269       Если info.AllowText != null
271         Вызывает tables.Add($"{keywordTable.UserName} {info.AllowText}")
274       Иначе
275         Вызывает tables.Add(keywordTable.UserName)
281 Если tables != null
283   Объявляет — string text = UhtUtilities.MergeTypeNames(tables, "and");
284   Вызывает messageSite.LogError(token.InputLine, $"Invalid use of keyword '{token.Value}'.  It may only appear in {text} scopes")
```

<a id="sym-17852"></a>

## UhtLocTextDefaultValueDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtLocTextDefaultValueTable.cs, строка 23 · method

```
UhtLocTextDefaultValueDelegate(UhtTextProperty property, IUhtTokenReader defaultValueReader, ref UhtToken macroToken, StringBuilder innerDefaultValue)
```

Явное объявление · строки 23–23

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17853"></a>

## TryGet

Source/Programs/Shared/EpicGames.UHT/Tables/UhtLocTextDefaultValueTable.cs, строка 63 · method

```
TryGet(StringView name, out UhtLocTextDefaultValue locTextDefaultValue)
```

AST · строки 63–66

```
65 Возвращает _locTextDefaultValues.TryGetValue(name, out locTextDefaultValue)
```

<a id="sym-17854"></a>

## OnLocTextDefaultValueAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtLocTextDefaultValueTable.cs, строка 74 · method

```
OnLocTextDefaultValueAttribute(MethodInfo methodInfo, UhtLocTextDefaultValueAttribute locTextDefaultValueAttribute)
```

AST · строки 74–87

```
76 Если String.IsNullOrEmpty(locTextDefaultValueAttribute.Name)
78   Выбрасывает исключение — throw new UhtIceException("A loc text default value attribute must have a name");
81 Объявляет — UhtLocTextDefaultValue locTextDefaultValue = new() { Delegate = (UhtLocTextDefaultValueDelegate)Delegate.CreateDelegate(typeof(UhtLocTextDefaultValueDelegate), methodInfo) };
86 Вызывает _locTextDefaultValues.Add(new StringView(locTextDefaultValueAttribute.Name), locTextDefaultValue)
```

<a id="sym-17855"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Tables/UhtPropertyTypeTable.cs, строка 60 · method

```
HasAnyFlags(this UhtPropertyTypeOptions inFlags, UhtPropertyTypeOptions testFlags)
```

AST · строки 60–63

```
62 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-17856"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Tables/UhtPropertyTypeTable.cs, строка 71 · method

```
HasAllFlags(this UhtPropertyTypeOptions inFlags, UhtPropertyTypeOptions testFlags)
```

AST · строки 71–74

```
73 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-17857"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Tables/UhtPropertyTypeTable.cs, строка 83 · method

```
HasExactFlags(this UhtPropertyTypeOptions inFlags, UhtPropertyTypeOptions testFlags, UhtPropertyTypeOptions matchFlags)
```

AST · строки 83–86

```
85 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-17858"></a>

## UhtResolvePropertyDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtPropertyTypeTable.cs, строка 94 · method

```
UhtResolvePropertyDelegate(UhtPropertyResolveArgs args)
```

Явное объявление · строки 94–94

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17859"></a>

## TryGet

Source/Programs/Shared/EpicGames.UHT/Tables/UhtPropertyTypeTable.cs, строка 161 · method

```
TryGet(StringView name, out UhtPropertyType propertyType)
```

AST · строки 161–166

```
163 Возвращает _caseSensitive.TryGetValue(name, out propertyType) || _caseInsensitive.TryGetValue(name, out propertyType)
```

<a id="sym-17860"></a>

## OnPropertyTypeAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtPropertyTypeTable.cs, строка 174 · method

```
OnPropertyTypeAttribute(MethodInfo methodInfo, UhtPropertyTypeAttribute propertyTypeAttribute)
```

AST · строки 174–206

```
176 Если String.IsNullOrEmpty(propertyTypeAttribute.Keyword) && !propertyTypeAttribute.Options.HasAnyFlags(UhtPropertyTypeOptions.Default)
178   Выбрасывает исключение — throw new UhtIceException("A property type must have a keyword or be marked as default");
181 Объявляет — UhtPropertyType propertyType = new() { Delegate = (UhtResolvePropertyDelegate)Delegate.CreateDelegate(typeof(UhtResolvePropertyDelegate), methodInfo), Options = propertyTypeAttribute.Options, };
187 Если propertyTypeAttribute.Options.HasAnyFlags(UhtPropertyTypeOptions.Default)
189   Если _default != null
191     Выбрасывает исключение — throw new UhtIceException("Only one property type dispatcher can be marked as default");
193   Записывает в _default значение propertyType
195 Иначе
195   Если !String.IsNullOrEmpty(propertyTypeAttribute.Keyword)
197     Если propertyTypeAttribute.Options.HasAnyFlags(UhtPropertyTypeOptions.CaseInsensitive)
199       Вызывает _caseInsensitive.Add(propertyTypeAttribute.Keyword, propertyType)
202     Иначе
203       Вызывает _caseSensitive.Add(propertyTypeAttribute.Keyword, propertyType)
```

<a id="sym-17861"></a>

## UhtSpecifierContext

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 137 · method

```
UhtSpecifierContext(UhtParsingScope scope, IUhtMessageSite messageSite, UhtMetaData metaData, int metaNameIndex = UhtMetaData.IndexNone)
```

Границы Ctags · строки 137–145

```
139 Записывает в Type значение scope.ScopeType
140 Записывает в TokenReader значение scope.TokenReader
141 Записывает в AccessSpecifier значение scope.AccessSpecifier
142 Записывает в MessageSite значение messageSite
143 Записывает в MetaData значение metaData
144 Записывает в MetaNameIndex значение metaNameIndex
```

<a id="sym-17862"></a>

## UhtSpecifierContext

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 150 · method

```
UhtSpecifierContext()
```

Границы Ctags · строки 150–152

```
151 Пустое тело функции.
```

<a id="sym-17863"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 199 · method

```
Dispatch(UhtSpecifierContext specifierContext, object? value)
```

Явное объявление · строки 199–199

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-17864"></a>

## UhtSpecifierNoneDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 206 · method

```
UhtSpecifierNoneDelegate(UhtSpecifierContext specifierContext)
```

Явное объявление · строки 206–206

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17865"></a>

## UhtSpecifierNone

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 221 · method

```
UhtSpecifierNone(string name, UhtSpecifierWhen when, UhtSpecifierNoneDelegate specifierDelegate)
```

Границы Ctags · строки 221–227

```
223 Записывает в Name значение name
224 Записывает в ValueType значение UhtSpecifierValueType.None
225 Записывает в When значение when
226 Записывает в _delegate значение specifierDelegate
```

<a id="sym-17866"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 230 · method

```
Dispatch(UhtSpecifierContext specifierContext, object? value)
```

AST · строки 230–234

```
232 Вызывает _delegate(specifierContext)
233 Возвращает UhtSpecifierDispatchResults.Known
```

<a id="sym-17867"></a>

## UhtSpecifierStringDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 242 · method

```
UhtSpecifierStringDelegate(UhtSpecifierContext specifierContext, StringView value)
```

Явное объявление · строки 242–242

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17868"></a>

## UhtSpecifierString

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 257 · method

```
UhtSpecifierString(string name, UhtSpecifierWhen when, UhtSpecifierStringDelegate specifierDelegate)
```

Границы Ctags · строки 257–263

```
259 Записывает в Name значение name
260 Записывает в ValueType значение UhtSpecifierValueType.String
261 Записывает в When значение when
262 Записывает в _delegate значение specifierDelegate
```

<a id="sym-17869"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 266 · method

```
Dispatch(UhtSpecifierContext specifierContext, object? value)
```

AST · строки 266–274

```
268 Если value == null
270   Выбрасывает исключение — throw new UhtIceException("Required value is null");
272 Вызывает _delegate(specifierContext, (StringView)value)
273 Возвращает UhtSpecifierDispatchResults.Known
```

<a id="sym-17870"></a>

## UhtSpecifierOptionalStringDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 282 · method

```
UhtSpecifierOptionalStringDelegate(UhtSpecifierContext specifierContext, StringView? value)
```

Явное объявление · строки 282–282

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17871"></a>

## UhtSpecifierOptionalString

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 297 · method

```
UhtSpecifierOptionalString(string name, UhtSpecifierWhen when, UhtSpecifierOptionalStringDelegate specifierDelegate)
```

Границы Ctags · строки 297–303

```
299 Записывает в Name значение name
300 Записывает в ValueType значение UhtSpecifierValueType.OptionalString
301 Записывает в When значение when
302 Записывает в _delegate значение specifierDelegate
```

<a id="sym-17872"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 306 · method

```
Dispatch(UhtSpecifierContext specifierContext, object? value)
```

AST · строки 306–310

```
308 Вызывает _delegate(specifierContext, (StringView?)value)
309 Возвращает UhtSpecifierDispatchResults.Known
```

<a id="sym-17873"></a>

## UhtSpecifierSingleStringDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 318 · method

```
UhtSpecifierSingleStringDelegate(UhtSpecifierContext specifierContext, StringView value)
```

Явное объявление · строки 318–318

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17874"></a>

## UhtSpecifierSingleString

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 333 · method

```
UhtSpecifierSingleString(string name, UhtSpecifierWhen when, UhtSpecifierSingleStringDelegate specifierDelegate)
```

Границы Ctags · строки 333–339

```
335 Записывает в Name значение name
336 Записывает в ValueType значение UhtSpecifierValueType.SingleString
337 Записывает в When значение when
338 Записывает в _delegate значение specifierDelegate
```

<a id="sym-17875"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 342 · method

```
Dispatch(UhtSpecifierContext specifierContext, object? value)
```

AST · строки 342–350

```
344 Если value == null
346   Выбрасывает исключение — throw new UhtIceException("Required value is null");
348 Вызывает _delegate(specifierContext, (StringView)value)
349 Возвращает UhtSpecifierDispatchResults.Known
```

<a id="sym-17876"></a>

## UhtSpecifierKeyValuePairListDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 358 · method

```
UhtSpecifierKeyValuePairListDelegate(UhtSpecifierContext specifierContext, List<KeyValuePair<StringView, StringView>> value)
```

Явное объявление · строки 358–358

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17877"></a>

## UhtSpecifierKeyValuePairList

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 374 · method

```
UhtSpecifierKeyValuePairList(string name, UhtSpecifierWhen when, bool equalsOptional, UhtSpecifierKeyValuePairListDelegate specifierDelegate)
```

Границы Ctags · строки 374–380

```
376 Записывает в Name значение name
377 Записывает в ValueType значение equalsOptional ? UhtSpecifierValueType.OptionalEqualsKeyValuePairList : UhtSpecifierValueType.KeyValuePairList
378 Записывает в When значение when
379 Записывает в _delegate значение specifierDelegate
```

<a id="sym-17878"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 383 · method

```
Dispatch(UhtSpecifierContext specifierContext, object? value)
```

AST · строки 383–391

```
385 Если value == null
387   Выбрасывает исключение — throw new UhtIceException("Required value is null");
389 Вызывает _delegate(specifierContext, (List<KeyValuePair<StringView, StringView>>)value)
390 Возвращает UhtSpecifierDispatchResults.Known
```

<a id="sym-17879"></a>

## UhtSpecifierLegacyDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 398 · method

```
UhtSpecifierLegacyDelegate(UhtSpecifierContext specifierContext)
```

Явное объявление · строки 398–398

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17880"></a>

## UhtSpecifierLegacy

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 413 · method

```
UhtSpecifierLegacy(string name, UhtSpecifierLegacyDelegate specifierDelegate)
```

Границы Ctags · строки 413–419

```
415 Записывает в Name значение name
416 Записывает в ValueType значение UhtSpecifierValueType.StringList
417 Записывает в When значение UhtSpecifierWhen.Deferred
418 Записывает в _delegate значение specifierDelegate
```

<a id="sym-17881"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 422 · method

```
Dispatch(UhtSpecifierContext specifierContext, object? value)
```

AST · строки 422–430

```
424 Если value != null
426   Вызывает specifierContext.TokenReader.LogDeprecation($"Specifier '{Name}' has a value which is unused, future versions of UnrealHeaderTool will flag this as an error.")
428 Вызывает _delegate(specifierContext)
429 Возвращает UhtSpecifierDispatchResults.Known
```

<a id="sym-17882"></a>

## UhtSpecifierStringListDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 438 · method

```
UhtSpecifierStringListDelegate(UhtSpecifierContext specifierContext, List<StringView>? value)
```

Явное объявление · строки 438–438

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17883"></a>

## UhtSpecifierStringList

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 453 · method

```
UhtSpecifierStringList(string name, UhtSpecifierWhen when, UhtSpecifierStringListDelegate specifierDelegate)
```

Границы Ctags · строки 453–459

```
455 Записывает в Name значение name
456 Записывает в ValueType значение UhtSpecifierValueType.StringList
457 Записывает в When значение when
458 Записывает в _delegate значение specifierDelegate
```

<a id="sym-17884"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 462 · method

```
Dispatch(UhtSpecifierContext specifierContext, object? value)
```

AST · строки 462–466

```
464 Вызывает _delegate(specifierContext, (List<StringView>?)value)
465 Возвращает UhtSpecifierDispatchResults.Known
```

<a id="sym-17885"></a>

## UhtSpecifierNonEmptyStringListDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 474 · method

```
UhtSpecifierNonEmptyStringListDelegate(UhtSpecifierContext specifierContext, List<StringView> value)
```

Явное объявление · строки 474–474

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17886"></a>

## UhtSpecifierNonEmptyStringList

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 489 · method

```
UhtSpecifierNonEmptyStringList(string name, UhtSpecifierWhen when, UhtSpecifierNonEmptyStringListDelegate specifierDelegate)
```

Границы Ctags · строки 489–495

```
491 Записывает в Name значение name
492 Записывает в ValueType значение UhtSpecifierValueType.NonEmptyStringList
493 Записывает в When значение when
494 Записывает в _delegate значение specifierDelegate
```

<a id="sym-17887"></a>

## Dispatch

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 498 · method

```
Dispatch(UhtSpecifierContext specifierContext, object? value)
```

AST · строки 498–506

```
500 Если value == null
502   Выбрасывает исключение — throw new UhtIceException("Required value is null");
504 Вызывает _delegate(specifierContext, (List<StringView>)value)
505 Возвращает UhtSpecifierDispatchResults.Known
```

<a id="sym-17888"></a>

## UhtSpecifierTable

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 545 · method

```
UhtSpecifierTable()
```

Границы Ctags · строки 545–547

```
546 Пустое тело функции.
```

<a id="sym-17889"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 553 · method

```
Add(UhtSpecifier specifier)
```

AST · строки 553–557

```
555 Вызывает Add(specifier.Name, specifier)
556 Возвращает this
```

<a id="sym-17890"></a>

## UhtSpecifierTables

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 569 · method

```
UhtSpecifierTables()
```

Границы Ctags · строки 569–571

```
570 Пустое тело функции.
```

<a id="sym-17891"></a>

## OnSpecifierAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierTable.cs, строка 580 · method

```
OnSpecifierAttribute(Type type, MethodInfo methodInfo, UhtSpecifierAttribute specifierAttribute)
```

AST · строки 580–630

```
582 Объявляет — string name = UhtLookupTableBase.GetSuffixedName(type, methodInfo, specifierAttribute.Name, "Specifier");
584 Если String.IsNullOrEmpty(specifierAttribute.Extends)
586   Выбрасывает исключение — throw new UhtIceException($"The 'Specifier' attribute on the {type.Name}.{methodInfo.Name} method doesn't have a table specified.");
589 Иначе
592 Если specifierAttribute.ValueType == UhtSpecifierValueType.NotSet
594   Выбрасывает исключение — throw new UhtIceException($"The 'Specifier' attribute on the {type.Name}.{methodInfo.Name} method doesn't have a value type specified.");
597 Объявляет — UhtSpecifierTable table = Get(specifierAttribute.Extends);
598 Выбор ветви — switch (specifierAttribute.ValueType)
599   Операция — { case UhtSpecifierValueType.None: table.Add(new UhtSpecifierNone(name, specifierAttribute.When, (UhtSpecifierNoneDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierNoneDelegate), methodInfo))); break; case UhtSpecifierValueType.String: table.Add(new UhtSpecifierString(name, specifierAttribute.When, (UhtSpecifierStringDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierStringDelegate), methodInfo))); break; case UhtSpecifierValueType.OptionalString: table.Add(new UhtSpecifierOptionalString(name, specifierAttribute.When, (UhtSpecifierOptionalStringDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierOptionalStringDelegate), methodInfo))); break; case UhtSpecifierValueType.SingleString: table.Add(new UhtSpecifierSingleString(name, specifierAttribute.When, (UhtSpecifierSingleStringDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierSingleStringDelegate), methodInfo))); break; case UhtSpecifierValueType.KeyValuePairList: table.Add(new UhtSpecifierKeyValuePairList(name, specifierAttribute.When, false, (UhtSpecifierKeyValuePairListDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierKeyValuePairListDelegate), methodInfo))); break; case UhtSpecifierValueType.OptionalEqualsKeyValuePairList: table.Add(new UhtSpecifierKeyValuePairList(name, specifierAttribute.When, true, (UhtSpecifierKeyValuePairListDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierKeyValuePairListDelegate), methodInfo))); break; case UhtSpecifierValueType.StringList: table.Add(new UhtSpecifierStringList(name, specifierAttribute.When, (UhtSpecifierStringListDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierStringListDelegate), methodInfo))); break; case UhtSpecifierValueType.NonEmptyStringList: table.Add(new UhtSpecifierNonEmptyStringList(name, specifierAttribute.When, (UhtSpecifierNonEmptyStringListDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierNonEmptyStringListDelegate), methodInfo))); break; #pragma warning disable CS0618 // Type or member is obsolete case UhtSpecifierValueType.Legacy: #pragma warning restore CS0618 // Type or member is obsolete table.Add(new UhtSpecifierLegacy(name, (UhtSpecifierLegacyDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierLegacyDelegate), methodInfo))); break; }
```

<a id="sym-17892"></a>

## UhtSpecifierValidatorDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierValidatorTable.cs, строка 19 · method

```
UhtSpecifierValidatorDelegate(UhtType type, UhtMetaData metaData, UhtMetaDataKey key, StringView value)
```

Явное объявление · строки 19–19

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17893"></a>

## UhtSpecifierValidator

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierValidatorTable.cs, строка 42 · method

```
UhtSpecifierValidator(string name, UhtSpecifierValidatorDelegate specifierValidatorDelegate)
```

Границы Ctags · строки 42–46

```
44 Записывает в Name значение name
45 Записывает в Delegate значение specifierValidatorDelegate
```

<a id="sym-17894"></a>

## UhtSpecifierValidatorTable

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierValidatorTable.cs, строка 76 · method

```
UhtSpecifierValidatorTable()
```

Границы Ctags · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-17895"></a>

## Add

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierValidatorTable.cs, строка 84 · method

```
Add(UhtSpecifierValidator specifier)
```

AST · строки 84–88

```
86 Вызывает Add(specifier.Name, specifier)
87 Возвращает this
```

<a id="sym-17896"></a>

## UhtSpecifierValidatorTables

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierValidatorTable.cs, строка 100 · method

```
UhtSpecifierValidatorTables()
```

Границы Ctags · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-17897"></a>

## OnSpecifierValidatorAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtSpecifierValidatorTable.cs, строка 111 · method

```
OnSpecifierValidatorAttribute(Type type, MethodInfo methodInfo, UhtSpecifierValidatorAttribute specifierValidatorAttribute)
```

AST · строки 111–121

```
113 Объявляет — string name = UhtLookupTableBase.GetSuffixedName(type, methodInfo, specifierValidatorAttribute.Name, "SpecifierValidator");
115 Если String.IsNullOrEmpty(specifierValidatorAttribute.Extends)
117   Выбрасывает исключение — throw new UhtIceException($"The 'SpecifierValidator' attribute on the {type.Name}.{methodInfo.Name} method doesn't have a table specified.");
119 Объявляет — UhtSpecifierValidatorTable table = Get(specifierValidatorAttribute.Extends);
120 Вызывает table.Add(new UhtSpecifierValidator(name, (UhtSpecifierValidatorDelegate)Delegate.CreateDelegate(typeof(UhtSpecifierValidatorDelegate), methodInfo)))
```

<a id="sym-17898"></a>

## UhtStructDefaultValueDelegate

Source/Programs/Shared/EpicGames.UHT/Tables/UhtStructDefaultValueTable.cs, строка 22 · method

```
UhtStructDefaultValueDelegate(UhtStructProperty property, IUhtTokenReader defaultValueReader, StringBuilder innerDefaultValue)
```

Явное объявление · строки 22–22

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-17899"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Tables/UhtStructDefaultValueTable.cs, строка 55 · method

```
HasAnyFlags(this UhtStructDefaultValueOptions inFlags, UhtStructDefaultValueOptions testFlags)
```

AST · строки 55–58

```
57 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-17900"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Tables/UhtStructDefaultValueTable.cs, строка 66 · method

```
HasAllFlags(this UhtStructDefaultValueOptions inFlags, UhtStructDefaultValueOptions testFlags)
```

AST · строки 66–69

```
68 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-17901"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Tables/UhtStructDefaultValueTable.cs, строка 78 · method

```
HasExactFlags(this UhtStructDefaultValueOptions inFlags, UhtStructDefaultValueOptions testFlags, UhtStructDefaultValueOptions matchFlags)
```

AST · строки 78–81

```
80 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-17902"></a>

## TryGet

Source/Programs/Shared/EpicGames.UHT/Tables/UhtStructDefaultValueTable.cs, строка 143 · method

```
TryGet(StringView name, out UhtStructDefaultValue structDefaultValue)
```

AST · строки 143–146

```
145 Возвращает _structDefaultValues.TryGetValue(name, out structDefaultValue)
```

<a id="sym-17903"></a>

## OnStructDefaultValueAttribute

Source/Programs/Shared/EpicGames.UHT/Tables/UhtStructDefaultValueTable.cs, строка 154 · method

```
OnStructDefaultValueAttribute(MethodInfo methodInfo, UhtStructDefaultValueAttribute structDefaultValueAttribute)
```

AST · строки 154–178

```
156 Если String.IsNullOrEmpty(structDefaultValueAttribute.Name) && !structDefaultValueAttribute.Options.HasAnyFlags(UhtStructDefaultValueOptions.Default)
158   Выбрасывает исключение — throw new UhtIceException("A struct default value attribute must have a name or be marked as default");
161 Объявляет — UhtStructDefaultValue structDefaultValue = new() { Delegate = (UhtStructDefaultValueDelegate)Delegate.CreateDelegate(typeof(UhtStructDefaultValueDelegate), methodInfo) };
166 Если structDefaultValueAttribute.Options.HasAnyFlags(UhtStructDefaultValueOptions.Default)
168   Если _default != null
170     Выбрасывает исключение — throw new UhtIceException("Only one struct default value attribute dispatcher can be marked as default");
172   Записывает в _default значение structDefaultValue
174 Иначе
174   Если !String.IsNullOrEmpty(structDefaultValueAttribute.Name)
176     Вызывает _structDefaultValues.Add(new StringView(structDefaultValueAttribute.Name), structDefaultValue)
```

<a id="sym-17904"></a>

## IsEndType

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 91 · method

```
IsEndType(this UhtTokenType tokenType)
```

AST · строки 91–103

```
93 Выбор ветви — switch (tokenType)
94   Операция — { case UhtTokenType.EndOfFile: case UhtTokenType.EndOfDefault: case UhtTokenType.EndOfType: case UhtTokenType.EndOfDeclaration: return true; default: return false; }
```

<a id="sym-17905"></a>

## UhtToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 166 · method

```
UhtToken(UhtTokenType tokenType)
```

Границы Ctags · строки 166–175

```
168 Записывает в TokenType значение tokenType
169 Записывает в UngetPos значение 0
170 Записывает в UngetLine значение 0
171 Записывает в InputStartPos значение 0
172 Записывает в InputLine значение 0
173 Записывает в Value значение new StringView()
174 Записывает в IsInHeader значение false
```

<a id="sym-17906"></a>

## UhtToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 187 · method

```
UhtToken(UhtTokenType tokenType, int ungetPos, int ungetLine, int inputStartPos, int inputLine, StringView value, bool isInHeader = true)
```

Границы Ctags · строки 187–196

```
189 Записывает в TokenType значение tokenType
190 Записывает в UngetPos значение ungetPos
191 Записывает в UngetLine значение ungetLine
192 Записывает в InputStartPos значение inputStartPos
193 Записывает в InputLine значение inputLine
194 Записывает в Value значение value
195 Записывает в IsInHeader значение isInHeader
```

<a id="sym-17907"></a>

## UhtToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 202 · method

```
UhtToken(UhtInputCacheReader reader)
```

Границы Ctags · строки 202–219

```
204 Записывает в TokenType значение (UhtTokenType)reader.ReadInt32()
205 Записывает в UngetPos значение 0
206 Записывает в UngetLine значение 0
207 Записывает в InputStartPos значение reader.ReadInt32()
208 Записывает в InputLine значение reader.ReadInt32()
209 Записывает в IsInHeader значение reader.ReadBoolean()
210 Если IsInHeader
212   Объявляет — int length = reader.ReadInt32();
213   Записывает в Value значение new(reader.Header.Data.Memory.Slice(InputStartPos, length))
216 Иначе
217   Записывает в Value значение reader.ReadString()
```

<a id="sym-17908"></a>

## Write

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 225 · method

```
Write(UhtInputCacheWriter writer)
```

AST · строки 225–239

```
227 Вызывает writer.WriteInt32((int)TokenType)
228 Вызывает writer.WriteInt32((int)InputStartPos)
229 Вызывает writer.WriteInt32((int)InputLine)
230 Вызывает writer.WriteBoolean(IsInHeader)
231 Если IsInHeader
233   Вызывает writer.WriteInt32((int)Value.Length)
236 Иначе
237   Вызывает writer.WriteString(Value.Span)
```

<a id="sym-17909"></a>

## operator bool

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 245 · method

```
operator bool(UhtToken token)
```

Границы Ctags · строки 245–248

```
247 Возвращает !token.IsEndType()
```

<a id="sym-17910"></a>

## IsEndType

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 254 · method

```
IsEndType()
```

AST · строки 254–257

```
256 Возвращает TokenType.IsEndType()
```

<a id="sym-17911"></a>

## IsValue

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 264 · method

```
IsValue(char value)
```

AST · строки 264–267

```
266 Возвращает Value.Span.Length == 1 && Value.Span[0] == value
```

<a id="sym-17912"></a>

## IsValue

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 275 · method

```
IsValue(string value, bool ignoreCase = false)
```

AST · строки 275–278

```
277 Возвращает Value.Span.Equals(value, ignoreCase ? StringComparison.OrdinalIgnoreCase : StringComparison.Ordinal)
```

<a id="sym-17913"></a>

## IsValue

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 286 · method

```
IsValue(StringView value, bool ignoreCase = false)
```

AST · строки 286–289

```
288 Возвращает Value.Span.Equals(value.Span, ignoreCase ? StringComparison.OrdinalIgnoreCase : StringComparison.Ordinal)
```

<a id="sym-17914"></a>

## ValueStartsWith

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 297 · method

```
ValueStartsWith(string value, bool ignoreCase = false)
```

AST · строки 297–300

```
299 Возвращает Value.Span.StartsWith(value, ignoreCase ? StringComparison.OrdinalIgnoreCase : StringComparison.Ordinal)
```

<a id="sym-17915"></a>

## IsIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 306 · method

```
IsIdentifier()
```

AST · строки 306–309

```
308 Возвращает TokenType == UhtTokenType.Identifier
```

<a id="sym-17916"></a>

## IsIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 317 · method

```
IsIdentifier(string identifier, bool ignoreCase = false)
```

AST · строки 317–320

```
319 Возвращает IsIdentifier() && IsValue(identifier, ignoreCase)
```

<a id="sym-17917"></a>

## IsIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 328 · method

```
IsIdentifier(StringView identifier, bool ignoreCase = false)
```

AST · строки 328–331

```
330 Возвращает IsIdentifier() && IsValue(identifier, ignoreCase)
```

<a id="sym-17918"></a>

## IsSymbol

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 337 · method

```
IsSymbol()
```

AST · строки 337–340

```
339 Возвращает TokenType == UhtTokenType.Symbol
```

<a id="sym-17919"></a>

## IsSymbol

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 347 · method

```
IsSymbol(char symbol)
```

AST · строки 347–350

```
349 Возвращает IsSymbol() && IsValue(symbol)
```

<a id="sym-17920"></a>

## IsSymbol

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 357 · method

```
IsSymbol(string symbol)
```

AST · строки 357–360

```
359 Возвращает IsSymbol() && IsValue(symbol)
```

<a id="sym-17921"></a>

## IsSymbol

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 367 · method

```
IsSymbol(StringView symbol)
```

AST · строки 367–370

```
369 Возвращает IsSymbol() && IsValue(symbol)
```

<a id="sym-17922"></a>

## IsConstInt

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 376 · method

```
IsConstInt()
```

AST · строки 376–379

```
378 Возвращает TokenType == UhtTokenType.DecimalConst || TokenType == UhtTokenType.HexConst
```

<a id="sym-17923"></a>

## IsConstFloat

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 385 · method

```
IsConstFloat()
```

AST · строки 385–388

```
387 Возвращает TokenType == UhtTokenType.FloatConst
```

<a id="sym-17924"></a>

## GetConstInt

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 395 · method

```
GetConstInt(out int value)
```

AST · строки 395–415

```
397 Выбор ветви — switch (TokenType)
398   Операция — { case UhtTokenType.DecimalConst: value = (int)GetDecimalValue(); return true; case UhtTokenType.HexConst: value = (int)GetHexValue(); return true; case UhtTokenType.FloatConst: { float floatValue = GetFloatValue(); value = (int)floatValue; return floatValue == value; } default: value = 0; return false; }
```

<a id="sym-17925"></a>

## GetConstLong

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 422 · method

```
GetConstLong(out long value)
```

AST · строки 422–442

```
424 Выбор ветви — switch (TokenType)
425   Операция — { case UhtTokenType.DecimalConst: value = GetDecimalValue(); return true; case UhtTokenType.HexConst: value = GetHexValue(); return true; case UhtTokenType.FloatConst: { float floatValue = GetFloatValue(); value = (long)floatValue; return floatValue == value; } default: value = 0; return false; }
```

<a id="sym-17926"></a>

## GetConstFloat

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 449 · method

```
GetConstFloat(out float value)
```

AST · строки 449–466

```
451 Выбор ветви — switch (TokenType)
452   Операция — { case UhtTokenType.DecimalConst: value = (float)GetDecimalValue(); return true; case UhtTokenType.HexConst: value = (float)GetHexValue(); return true; case UhtTokenType.FloatConst: value = GetFloatValue(); return true; default: value = 0; return false; }
```

<a id="sym-17927"></a>

## GetConstDouble

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 473 · method

```
GetConstDouble(out double value)
```

AST · строки 473–490

```
475 Выбор ветви — switch (TokenType)
476   Операция — { case UhtTokenType.DecimalConst: value = (double)GetDecimalValue(); return true; case UhtTokenType.HexConst: value = (double)GetHexValue(); return true; case UhtTokenType.FloatConst: value = GetDoubleValue(); return true; default: value = 0; return false; }
```

<a id="sym-17928"></a>

## IsConstString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 496 · method

```
IsConstString()
```

AST · строки 496–499

```
498 Возвращает TokenType == UhtTokenType.StringConst || TokenType == UhtTokenType.CharConst
```

<a id="sym-17929"></a>

## GetUnescapedString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 509 · method

```
GetUnescapedString(IUhtMessageSite messageSite)
```

AST · строки 509–559

```
511 Выбор ветви — switch (TokenType)
512   Операция — { case UhtTokenType.StringConst: ReadOnlySpan<char> span = Value.Span[1..^1]; int index = span.IndexOf('\\'); if (index == -1) { return new StringView(Value, 1, span.Length); } else { StringBuilder builder = new(); while (index >= 0) { builder.Append(span[..index]); if (span[index + 1] == 'n') { builder.Append('\n'); } span = span[(index + 1)..]; index = span.IndexOf('\\'); } builder.Append(span); return new StringView(builder.ToString()); } case UhtTokenType.CharConst: if (Value.Span[1] == '\\') { switch (Value.Span[2]) { case 't': return new StringView("\t"); case 'n': return new StringView("\n"); case 'r': return new StringView("\r"); default: return new StringView(Value, 2, 1); } } else { return new StringView(Value, 1, 1); } }
558 Выбрасывает исключение — throw new UhtException(messageSite, InputLine, "Call to GetUnescapedString on token that isn't a string or char constant");
```

<a id="sym-17930"></a>

## GetConstantValue

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 566 · method

```
GetConstantValue(bool respectQuotes = false)
```

AST · строки 566–582

```
568 Выбор ветви — switch (TokenType)
569   Операция — { case UhtTokenType.DecimalConst: return new StringView(GetDecimalValue().ToString(NumberFormatInfo.InvariantInfo)); case UhtTokenType.HexConst: return new StringView(GetHexValue().ToString(NumberFormatInfo.InvariantInfo)); case UhtTokenType.FloatConst: return new StringView(GetFloatValue().ToString("F6", NumberFormatInfo.InvariantInfo)); case UhtTokenType.CharConst: case UhtTokenType.StringConst: return GetTokenString(respectQuotes); default: return "NotConstant"; }
```

<a id="sym-17931"></a>

## GetTokenString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 589 · method

```
GetTokenString(bool respectQuotes = false)
```

AST · строки 589–655

```
591 Объявляет — StringViewBuilder builder = new();
592 Выбор ветви — switch (TokenType)
593   Операция — { case UhtTokenType.StringConst: StringView subValue = new(Value, 1, Value.Span.Length - 2); while (subValue.Span.Length > 0) { int slashIndex = subValue.Span.IndexOf('\\'); if (slashIndex == -1) { builder.Append(subValue); break; } if (slashIndex > 0) { builder.Append(new StringView(subValue, 0, slashIndex)); } if (slashIndex + 1 == subValue.Span.Length) { break; } if (slashIndex + 1 < subValue.Span.Length) { char c = subValue.Span[slashIndex + 1]; if (c == 'n') { c = '\n'; } else if (respectQuotes && c == '"') { builder.Append('\\'); } builder.Append(c); subValue = new StringView(subValue, slashIndex + 2); } } break; case UhtTokenType.CharConst: char charConst = Value.Span[1]; if (charConst == '\\') { charConst = Value.Span[2]; switch (charConst) { case 't': charConst = '\t'; break; case 'n': charConst = '\n'; break; case 'r': charConst = '\r'; break; } } builder.Append(charConst); break; default: throw new UhtIceException("Call to GetTokenString on a token that isn't a string or char constant"); }
654 Возвращает builder.ToStringView()
```

<a id="sym-17932"></a>

## Join

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 662 · method

```
Join(IEnumerable<UhtToken> tokens)
```

AST · строки 662–670

```
664 Объявляет — StringBuilder builder = new();
665 Перебор — foreach (UhtToken token in tokens)
667   Вызывает builder.Append(token.Value.ToString())
669 Возвращает builder.ToString()
```

<a id="sym-17933"></a>

## Join

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 678 · method

```
Join(char separator, IEnumerable<UhtToken> tokens)
```

AST · строки 678–695

```
680 Объявляет — StringBuilder builder = new();
681 Объявляет — bool includeSeparator = false;
682 Перебор — foreach (UhtToken token in tokens)
684   Если !includeSeparator
686     Записывает в includeSeparator значение true
689   Иначе
690     Вызывает builder.Append(separator)
692   Вызывает builder.Append(token.Value.ToString())
694 Возвращает builder.ToString()
```

<a id="sym-17934"></a>

## Join

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 703 · method

```
Join(string separator, IEnumerable<UhtToken> tokens)
```

AST · строки 703–720

```
705 Объявляет — StringBuilder builder = new();
706 Объявляет — bool includeSeparator = false;
707 Перебор — foreach (UhtToken token in tokens)
709   Если !includeSeparator
711     Записывает в includeSeparator значение true
714   Иначе
715     Вызывает builder.Append(separator)
717   Вызывает builder.Append(token.Value.ToString())
719 Возвращает builder.ToString()
```

<a id="sym-17935"></a>

## ToString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 726 · method

```
ToString()
```

AST · строки 726–736

```
728 Если IsEndType()
730   Возвращает "<none>"
733 Иначе
734   Возвращает Value.Span.ToString()
```

<a id="sym-17936"></a>

## GetFloatValue

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 741 · method

```
GetFloatValue()
```

AST · строки 741–751

```
743 Если Value.Span.Length > 0
745   Если UhtFCString.IsFloatMarker(Value.Span[^1])
747     Возвращает Single.Parse(Value.Span[0..^1], DefaultNumberStyles, CultureInfo.InvariantCulture)
750 Возвращает Single.Parse(Value.Span, DefaultNumberStyles, CultureInfo.InvariantCulture)
```

<a id="sym-17937"></a>

## GetDoubleValue

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 753 · method

```
GetDoubleValue()
```

AST · строки 753–763

```
755 Если Value.Span.Length > 0
757   Если UhtFCString.IsFloatMarker(Value.Span[^1])
759     Возвращает Double.Parse(Value.Span[0..^1], DefaultNumberStyles, CultureInfo.InvariantCulture)
762 Возвращает Double.Parse(Value.Span, DefaultNumberStyles, CultureInfo.InvariantCulture)
```

<a id="sym-17938"></a>

## GetDecimalValue

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 765 · method

```
GetDecimalValue()
```

AST · строки 765–787

```
767 Объявляет — ReadOnlySpan<char> span = Value.Span;
768 Объявляет — bool isUnsigned = false;
769 Цикл с условием — while (span.Length > 0)
771   Объявляет — char c = span[^1];
772   Если UhtFCString.IsLongMarker(c)
774     Записывает в span значение span[0..^1]
776   Иначе
776     Если UhtFCString.IsUnsignedMarker(c)
778       Записывает в isUnsigned значение true
779       Записывает в span значение span[0..^1]
782     Иначе
783       Выходит из ближайшего цикла или switch — break;
786 Возвращает isUnsigned ? (long)Convert.ToUInt64(span.ToString(), 10) : Convert.ToInt64(span.ToString(), 10)
```

<a id="sym-17939"></a>

## GetHexValue

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtToken.cs, строка 789 · method

```
GetHexValue()
```

AST · строки 789–792

```
791 Возвращает Convert.ToInt64(Value.ToString(), 16)
```

<a id="sym-17940"></a>

## UhtTokenBufferReader

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 45 · method

```
UhtTokenBufferReader(IUhtMessageSite messageSite, ReadOnlyMemory<char> input)
```

Границы Ctags · строки 45–49

```
47 Записывает в _messageSite значение messageSite
48 Записывает в _data значение input
```

<a id="sym-17941"></a>

## PeekToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 112 · method

```
PeekToken()
```

AST · строки 112–120

```
114 Если !_hasToken
116   Записывает в _currentToken значение GetTokenInternal(true)
117   Записывает в _hasToken значение true
119 Возвращает ref _currentToken
```

<a id="sym-17942"></a>

## SkipWhitespaceAndComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 123 · method

```
SkipWhitespaceAndComments()
```

AST · строки 123–130

```
125 Если !_hasToken
127   Объявляет — bool gotInlineComment = false;
128   Вызывает SkipWhitespaceAndCommentsInternal(ref gotInlineComment, true)
```

<a id="sym-17943"></a>

## ConsumeToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 133 · method

```
ConsumeToken()
```

AST · строки 133–153

```
135 Если _recordTokens && !_currentToken.IsEndType()
137   Вызывает _recordedTokens.Add(_currentToken)
139 Записывает в _hasToken значение false
142 Если _commentsDisableCount == 0
144   Если _comments != null
146     Записывает в _committedComments значение _comments.Count
150 Иначе
151   Вызывает ClearPendingComments()
```

<a id="sym-17944"></a>

## GetToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 156 · method

```
GetToken()
```

AST · строки 156–161

```
158 Объявляет — UhtToken token = PeekToken();
159 Вызывает ConsumeToken()
160 Возвращает token
```

<a id="sym-17945"></a>

## GetReplayTokenIndex

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 164 · method

```
GetReplayTokenIndex()
```

AST · строки 164–167

```
166 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-17946"></a>

## GetRawString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 170 · method

```
GetRawString(char terminator, UhtRawStringOptions options)
```

AST · строки 170–247

```
172 Объявляет — ReadOnlySpan<char> span = _data.Span;
174 Вызывает ClearToken()
175 Вызывает SkipWhitespaceAndComments()
177 Объявляет — int startPos = InputPos;
178 Объявляет — bool inQuotes = false;
179 Цикл с условием — while (true)
181   Объявляет — char c = InternalGetChar(span);
184   Если c == 0
186     Выходит из ближайшего цикла или switch — break;
190   Если c == '\r' || c == '\n'
192     Операция — --_inputPos
193     Выходит из ближайшего цикла или switch — break;
197   Если c == terminator && !inQuotes
199     Если options.HasAnyFlags(UhtRawStringOptions.DontConsumeTerminator)
201       Операция — --_inputPos
203     Выходит из ближайшего цикла или switch — break;
207   Если !inQuotes && c == '/'
209     Объявляет — char p = InternalPeekChar(span);
210     Если p == '*' || p == '/'
212       Операция — --_inputPos
213       Выходит из ближайшего цикла или switch — break;
218   Если c == '"' && options.HasAnyFlags(UhtRawStringOptions.RespectQuotes)
220     Записывает в inQuotes значение !inQuotes
225 Если inQuotes
227   Выбрасывает исключение — throw new UhtException(this, "Unterminated quoted string");
231 Объявляет — int endPos = InputPos;
232 Цикл — for (; endPos > startPos; --endPos)
234   Объявляет — char c = span[endPos - 1];
235   Если c != ' ' && c != '\t'
237     Выходит из ближайшего цикла или switch — break;
242 Если endPos - startPos >= UhtToken.MaxStringLength
244   Выбрасывает исключение — throw new UhtException(this, $"String exceeds maximum of {UhtToken.MaxStringLength} characters");
246 Возвращает new StringView(_data, startPos, endPos - startPos)
```

<a id="sym-17947"></a>

## GetLine

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 250 · method

```
GetLine()
```

AST · строки 250–286

```
252 Объявляет — ReadOnlySpan<char> span = _data.Span;
254 Вызывает ClearToken()
255 Записывает в _prevPos значение _inputPos
256 Записывает в _prevLine значение _inputLine
258 Если _prevPos == span.Length
260   Возвращает new UhtToken(UhtTokenType.EndOfFile, _prevPos, _prevLine, _prevPos, _prevLine, new StringView(_data.Slice(_prevPos, 0)))
263 Объявляет — int lastPos = _inputPos;
264 Цикл с условием — while (true)
266   Объявляет — char c = InternalGetChar(span);
267   Если c == 0
269     Выходит из ближайшего цикла или switch — break;
271   Иначе
271     Если c == '\r'
274     Иначе
274       Если c == '\n'
276         Операция — ++_inputLine
277         Выходит из ближайшего цикла или switch — break;
280       Иначе
281         Записывает в lastPos значение _inputPos
285 Возвращает new UhtToken(UhtTokenType.Line, _prevPos, _prevLine, _prevPos, _prevLine, new StringView(_data[_prevPos..lastPos]))
```

<a id="sym-17948"></a>

## GetStringView

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 289 · method

```
GetStringView(int startPos, int count)
```

AST · строки 289–292

```
291 Возвращает new StringView(_data, startPos, count)
```

<a id="sym-17949"></a>

## ClearComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 295 · method

```
ClearComments()
```

AST · строки 295–304

```
297 Если _comments != null
301   Вызывает _comments.RemoveRange(0, _committedComments)
302   Записывает в _committedComments значение 0
```

<a id="sym-17950"></a>

## DisableComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 307 · method

```
DisableComments()
```

AST · строки 307–310

```
309 Операция — ++_commentsDisableCount
```

<a id="sym-17951"></a>

## EnableComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 313 · method

```
EnableComments()
```

AST · строки 313–316

```
315 Операция — --_commentsDisableCount
```

<a id="sym-17952"></a>

## CommitPendingComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 319 · method

```
CommitPendingComments()
```

AST · строки 319–325

```
321 Если _comments != null
323   Записывает в _committedComments значение _comments.Count
```

<a id="sym-17953"></a>

## IsFirstTokenInLine

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 328 · method

```
IsFirstTokenInLine(ref UhtToken token)
```

AST · строки 328–331

```
330 Возвращает IsFirstTokenInLine(_data.Span, token.InputStartPos)
```

<a id="sym-17954"></a>

## SaveState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 334 · method

```
SaveState()
```

AST · строки 334–350

```
336 Если _hasSavedState
338   Выбрасывает исключение — throw new UhtIceException("Can not save more than one state");
340 Записывает в _hasSavedState значение true
341 Записывает в _savedInputLine значение InputLine
342 Записывает в _savedInputPos значение InputPos
343 Если _comments != null
345   Обновляет _savedComments операцией ??= с []
346   Вызывает _savedComments.Clear()
347   Вызывает _savedComments.AddRange(_comments)
349 Вызывает _tokenPreprocessor?.SaveState()
```

<a id="sym-17955"></a>

## RestoreState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 353 · method

```
RestoreState()
```

AST · строки 353–369

```
355 Если !_hasSavedState
357   Выбрасывает исключение — throw new UhtIceException("Can not restore state when none have been saved");
359 Записывает в _hasSavedState значение false
360 Вызывает ClearToken()
361 Записывает в _inputPos значение _savedInputPos
362 Записывает в _inputLine значение _savedInputLine
363 Если _savedComments != null && _comments != null
365   Вызывает _comments.Clear()
366   Вызывает _comments.AddRange(_savedComments)
368 Вызывает _tokenPreprocessor?.RestoreState()
```

<a id="sym-17956"></a>

## AbandonState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 372 · method

```
AbandonState()
```

AST · строки 372–380

```
374 Если !_hasSavedState
376   Выбрасывает исключение — throw new UhtIceException("Can not abandon state when none have been saved");
378 Записывает в _hasSavedState значение false
379 Вызывает ClearToken()
```

<a id="sym-17957"></a>

## EnableRecording

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 383 · method

```
EnableRecording()
```

AST · строки 383–390

```
385 Если _recordTokens
387   Выбрасывает исключение — throw new UhtIceException("Can not nest token recording");
389 Записывает в _recordTokens значение true
```

<a id="sym-17958"></a>

## RecordToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 393 · method

```
RecordToken(ref UhtToken token)
```

AST · строки 393–400

```
395 Если !_recordTokens
397   Выбрасывает исключение — throw new UhtIceException("Attempt to disable token recording when it isn't enabled");
399 Вызывает _recordedTokens.Add(token)
```

<a id="sym-17959"></a>

## DisableRecording

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 403 · method

```
DisableRecording()
```

AST · строки 403–411

```
405 Если !_recordTokens
407   Выбрасывает исключение — throw new UhtIceException("Attempt to disable token recording when it isn't enabled");
409 Вызывает _recordedTokens.Clear()
410 Записывает в _recordTokens значение false
```

<a id="sym-17960"></a>

## ClearAllComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 428 · method

```
ClearAllComments()
```

AST · строки 428–435

```
430 Если _comments != null
432   Вызывает _comments.Clear()
433   Записывает в _committedComments значение 0
```

<a id="sym-17961"></a>

## ClearPendingComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 437 · method

```
ClearPendingComments()
```

AST · строки 437–444

```
439 Если _comments != null
441   Объявляет — int startingComment = _committedComments + _preprocessorPendingCommentsCount;
442   Вызывает _comments.RemoveRange(startingComment, _comments.Count - startingComment)
```

<a id="sym-17962"></a>

## IsFirstTokenInLine

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 446 · method

```
IsFirstTokenInLine(ReadOnlySpan<char> span, int startPos)
```

AST · строки 446–463

```
448 Цикл — for (int pos = startPos; --pos > 0;)
450   Выбор ветви — switch (span[pos])
451     Операция — { case '\r': case '\n': return true; case ' ': case '\t': break; default: return false; }
462 Возвращает true
```

<a id="sym-17963"></a>

## GetTokenInternal

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 469 · method

```
GetTokenInternal(bool enablePreprocessor)
```

AST · строки 469–830

```
471 Объявляет — ReadOnlySpan<char> span = _data.Span;
472 Объявляет — bool gotInlineComment = false;
473 Операция — Restart: _preCurrentTokenInputLine = _inputLine;
475 Записывает в _preCurrentTokenInputPos значение _inputPos
476 Вызывает SkipWhitespaceAndCommentsInternal(ref gotInlineComment, enablePreprocessor)
477 Записывает в _prevPos значение _inputPos
478 Записывает в _prevLine значение _inputLine
480 Объявляет — UhtTokenType tokenType = UhtTokenType.EndOfFile;
481 Объявляет — int startPos = _inputPos;
482 Объявляет — int startLine = _inputLine;
484 Объявляет — char c = InternalGetChar(span);
485 Если c == 0
489 Иначе
489   Если UhtFCString.IsAlpha(c) || c == '_'
492     Цикл — for (; _inputPos < span.Length; ++_inputPos)
494       Записывает в c значение span[_inputPos]
495       Если !(UhtFCString.IsAlpha(c) || UhtFCString.IsDigit(c) || c == '_')
497         Выходит из ближайшего цикла или switch — break;
501     Если _inputPos - startPos >= UhtToken.MaxNameLength
503       Выбрасывает исключение — throw new UhtException(this, $"Identifier length exceeds maximum of {UhtToken.MaxNameLength}");
506     Записывает в tokenType значение UhtTokenType.Identifier
510   Иначе
510     Если IsNumeric(span, c)
514       Объявляет — bool isFloat = c == '.';
515       Объявляет — bool isHex = false;
518       Если UhtFCString.IsSign(c)
520         Записывает в c значение InternalGetChar(span)
524       Если c == '0'
526         Записывает в isHex значение UhtFCString.IsHexMarker(InternalPeekChar(span))
527         Если isHex
529           Вызывает InternalGetChar(span)
534       Если isHex
536         Цикл — for (; _inputPos < span.Length && UhtFCString.IsHexDigit(span[_inputPos]); ++_inputPos)
543       Иначе
546         Цикл — for (; _inputPos < span.Length && UhtFCString.IsDigit(span[_inputPos]); ++_inputPos)
551         Если _inputPos < span.Length && span[_inputPos] == '.'
553           Записывает в isFloat значение true
554           Операция — ++_inputPos
557           Цикл — for (; _inputPos < span.Length && UhtFCString.IsDigit(span[_inputPos]); ++_inputPos)
563         Если _inputPos < span.Length && UhtFCString.IsExponentMarker(span[_inputPos])
565           Записывает в isFloat значение true
566           Операция — ++_inputPos
569           Если _inputPos < span.Length && UhtFCString.IsSign(span[_inputPos])
571             Операция — ++_inputPos
575           Цикл — for (; _inputPos < span.Length && UhtFCString.IsDigit(span[_inputPos]); ++_inputPos)
581         Если _inputPos < span.Length && UhtFCString.IsFloatMarker(span[_inputPos])
583           Записывает в isFloat значение true
584           Операция — ++_inputPos
588         Цикл с условием — while (_inputPos < span.Length && (UhtFCString.IsUnsignedMarker(span[_inputPos]) || UhtFCString.IsLongMarker(span[_inputPos])))
591           Операция — ++_inputPos
595       Если _inputPos - startPos >= UhtToken.MaxNameLength
597         Выбрасывает исключение — throw new UhtException(this, $"Number length exceeds maximum of {UhtToken.MaxNameLength}");
600       Записывает в tokenType значение isFloat ? UhtTokenType.FloatConst : (isHex ? UhtTokenType.HexConst : UhtTokenType.DecimalConst)
604     Иначе
604       Если c == '\''
608         Если InternalGetChar(span) == '\\'
610           Вызывает InternalGetChar(span)
613         Объявляет — char nextChar = InternalGetChar(span);
614         Если nextChar != '\''
616           Выбрасывает исключение — throw new UhtException(this, "Unterminated character constant");
619         Записывает в tokenType значение UhtTokenType.CharConst
623       Иначе
623         Если c == '"'
625           Цикл — for (; ; )
627             Объявляет — char nextChar = InternalGetChar(span);
628             Если nextChar == '\r' || nextChar == '\n' || nextChar == 0
630               Выбрасывает исключение — throw new UhtException(this, "Unterminated character constant");
633             Иначе
633               Если nextChar == '\\'
635                 Записывает в nextChar значение InternalGetChar(span)
636                 Если nextChar == '\r' || nextChar == '\n' || nextChar == 0
638                   Выбрасывает исключение — throw new UhtException(this, "Unterminated character constant");
642               Иначе
642                 Если nextChar == '"'
644                   Выходит из ближайшего цикла или switch — break;
648           Если _inputPos - startPos >= UhtToken.MaxStringLength
650             Выбрасывает исключение — throw new UhtException(this, $"String constant exceeds maximum of {UhtToken.MaxStringLength} characters");
653           Записывает в tokenType значение UhtTokenType.StringConst
659         Иначе
661           Если _inputPos < span.Length
663             Объявляет — char d = span[_inputPos];
664             Если (c == '<' && d == '<') || (c == '!' && d == '=') || (c == '<' && d == '=') || (c == '>' && d == '=') || (c == '+' && d == '+') || (c == '-' && d == '-') || (c == '+' && d == '=') || (c == '-' && d == '=') || (c == '*' && d == '=') || (c == '/' && d == '=') || (c == '&' && d == '&') || (c == '|' && d == '|') || (c == '^' && d == '^') || (c == '=' && d == '=') || (c == '*' && d == '*') || (c == '~' && d == '=') || (c == ':' && d == ':') || (c == '[' && d == '[')
683               Операция — ++_inputPos
694           Если c == '#' && enablePreprocessor && _tokenPreprocessor != null && IsFirstTokenInLine(span, startPos)
696             Записывает в _preprocessorPendingCommentsCount значение _comments != null ? _comments.Count - _committedComments : 0
697             Объявляет — UhtToken temp = new(tokenType, startPos, startLine, startPos, _inputLine, new StringView(_data[startPos.._inputPos]));
698             Объявляет — bool include = _tokenPreprocessor.ParsePreprocessorDirective(ref temp, true, out bool clearComments, out bool illegalContentsCheck);
699             Если !include
701               Операция — ++_commentsDisableCount
702               Объявляет — int checkStateMachine = 0;
703               Цикл с условием — while (true)
705                 Если IsEOF
707                   Выходит из ближайшего цикла или switch — break;
709                 Объявляет — UhtToken localToken = GetTokenInternal(false);
710                 Объявляет — ReadOnlySpan<char> localValueSpan = localToken.Value.Span;
711                 Если localToken.IsSymbol('#') && localValueSpan.Length == 1 && localValueSpan[0] == '#' && IsFirstTokenInLine(span, localToken.InputStartPos)
713                   Если _tokenPreprocessor.ParsePreprocessorDirective(ref temp, false, out bool _, out bool scratchIllegalContentsCheck)
715                     Выходит из ближайшего цикла или switch — break;
717                   Записывает в illegalContentsCheck значение scratchIllegalContentsCheck
719                 Иначе
719                   Если illegalContentsCheck
721                     Выбор ветви — switch (checkStateMachine)
722                       Операция — { case 0: ResetStateMachineCheck: if (localValueSpan.CompareTo("UPROPERTY", StringComparison.Ordinal) == 0 || localValueSpan.CompareTo("UCLASS", StringComparison.Ordinal) == 0 || localValueSpan.CompareTo("USTRUCT", StringComparison.Ordinal) == 0 || localValueSpan.CompareTo("UENUM", StringComparison.Ordinal) == 0 || localValueSpan.CompareTo("UINTERFACE", StringComparison.Ordinal) == 0 || localValueSpan.CompareTo("UDELEGATE", StringComparison.Ordinal) == 0 || localValueSpan.CompareTo("UFUNCTION", StringComparison.Ordinal) == 0) { this.LogError($"'{localValueSpan}' must not be inside preprocessor blocks, except for WITH_EDITORONLY_DATA"); } else if (localValueSpan.CompareTo("void", StringComparison.Ordinal) == 0) { checkStateMachine = 1; } break; case 1: if (localValueSpan.CompareTo("Serialize", StringComparison.Ordinal) == 0) { checkStateMachine = 2; } else { checkStateMachine = 0; goto ResetStateMachineCheck; } break; case 2: if (localValueSpan.CompareTo("(", StringComparison.Ordinal) == 0) { checkStateMachine = 3; } else { checkStateMachine = 0; goto ResetStateMachineCheck; } break; case 3: if (localValueSpan.CompareTo("FArchive", StringComparison.Ordinal) == 0 || localValueSpan.CompareTo("FStructuredArchiveRecord", StringComparison.Ordinal) == 0) { this.LogError($"Engine serialization functions must not be inside preprocessor blocks, except for WITH_EDITORONLY_DATA"); checkStateMachine = 0; } else if (localValueSpan.CompareTo("FStructuredArchive", StringComparison.Ordinal) == 0) { checkStateMachine = 4; } else { checkStateMachine = 0; goto ResetStateMachineCheck; } break; case 4: if (localValueSpan.CompareTo("::", StringComparison.Ordinal) == 0) { checkStateMachine = 5; } else { checkStateMachine = 0; goto ResetStateMachineCheck; } break; case 5: if (localValueSpan.CompareTo("FRecord", StringComparison.Ordinal) == 0) { this.LogError($"Engine serialization functions must not be inside preprocessor blocks, except for WITH_EDITORONLY_DATA"); checkStateMachine = 0; } else { checkStateMachine = 0; goto ResetStateMachineCheck; } break; }
810               Операция — --_commentsDisableCount
813               Вызывает ClearPendingComments()
815             Записывает в _preprocessorPendingCommentsCount значение 0
818             Если clearComments
820               Вызывает ClearPendingComments()
821               Записывает в gotInlineComment значение false
823             Переходит к метке — goto Restart;
826           Записывает в tokenType значение UhtTokenType.Symbol
829 Возвращает new UhtToken(tokenType, startPos, startLine, startPos, _inputLine, new StringView(_data[startPos.._inputPos]))
```

<a id="sym-17964"></a>

## SkipWhitespaceAndCommentsInternal

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 835 · method

```
SkipWhitespaceAndCommentsInternal(ref bool persistGotInlineComment, bool enablePreprocessor)
```

AST · строки 835–944

```
837 Объявляет — ReadOnlySpan<char> span = _data.Span;
839 Объявляет — bool gotNewlineBetweenComments = false;
840 Объявляет — bool gotInlineComment = persistGotInlineComment;
841 Цикл — for (; ; )
843   Объявляет — uint c = InternalGetChar(span);
844   Если c == 0
846     Выходит из ближайшего цикла или switch — break;
848   Иначе
848     Если c == '\n'
850       Обновляет gotNewlineBetweenComments операцией |= с gotInlineComment
851       Операция — ++_inputLine
853     Иначе
853       Если c == '\r' || c == '\t' || c == ' '
856       Иначе
856         Если c == '/'
858           Объявляет — uint nextChar = InternalPeekChar(span);
859           Если nextChar == '*'
861             Если enablePreprocessor
863               Вызывает ClearAllComments()
865             Объявляет — int commentStart = _inputPos - 1;
866             Операция — ++_inputPos
867             Цикл — for (; ; )
869               Объявляет — char commentChar = InternalGetChar(span);
870               Если commentChar == 0
872                 Если enablePreprocessor
874                   Вызывает ClearAllComments()
876                 Выбрасывает исключение — throw new UhtException(this, "End of header encountered inside comment");
878               Иначе
878                 Если commentChar == '\n'
880                   Операция — ++_inputLine
882                 Иначе
882                   Если commentChar == '*' && InternalPeekChar(span) == '/'
884                     Операция — ++_inputPos
885                     Выходит из ближайшего цикла или switch — break;
888             Если enablePreprocessor
890               Вызывает AddComment(new StringView(_data[commentStart.._inputPos]))
893           Иначе
893             Если nextChar == '/'
895               Если gotNewlineBetweenComments
897                 Записывает в gotNewlineBetweenComments значение false
898                 Если enablePreprocessor
900                   Вызывает ClearAllComments()
903               Записывает в gotInlineComment значение true
904               Объявляет — int commentStart = _inputPos - 1;
905               Операция — ++_inputPos
908               Цикл — for (; ; )
910                 Объявляет — char commentChar = InternalGetChar(span);
911                 Если commentChar == 0
914                   Выходит из ближайшего цикла или switch — break;
916                 Если commentChar == '\r'
919                 Иначе
919                   Если commentChar == '\n'
921                     Операция — ++_inputLine
922                     Выходит из ближайшего цикла или switch — break;
925               Если enablePreprocessor
927                 Вызывает AddComment(new StringView(_data[commentStart.._inputPos]))
931             Иначе
932               Операция — --_inputPos
933               Выходит из ближайшего цикла или switch — break;
937         Иначе
938           Операция — --_inputPos
939           Выходит из ближайшего цикла или switch — break;
942 Записывает в persistGotInlineComment значение gotInlineComment
943 Завершает вызов без значения
```

<a id="sym-17965"></a>

## IsNumeric

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 946 · method

```
IsNumeric(ReadOnlySpan<char> span, char c)
```

AST · строки 946–1000

```
949 Если UhtFCString.IsDigit(c)
951   Возвращает true
955 Если UhtFCString.IsSign(c)
957   Если _inputPos == span.Length
959     Возвращает false
963   Если UhtFCString.IsDigit(span[_inputPos])
965     Возвращает true
969   Если span[_inputPos] != '.'
971     Возвращает false
974   Если _inputPos + 1 == span.Length
976     Возвращает false
979   Если UhtFCString.IsDigit(span[_inputPos + 1])
981     Возвращает true
983   Возвращает false
986 Если c == '.'
988   Если _inputPos == span.Length
990     Возвращает false
994   Если UhtFCString.IsDigit(span[_inputPos])
996     Возвращает true
999 Возвращает false
```

<a id="sym-17966"></a>

## InternalPeekChar

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 1008 · method

```
InternalPeekChar(ReadOnlySpan<char> span)
```

AST · строки 1008–1011

```
1010 Возвращает _inputPos < span.Length ? span[_inputPos] : '\0'
```

<a id="sym-17967"></a>

## InternalGetChar

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 1019 · method

```
InternalGetChar(ReadOnlySpan<char> span)
```

AST · строки 1019–1022

```
1021 Возвращает _inputPos < span.Length ? span[_inputPos++] : '\0'
```

<a id="sym-17968"></a>

## ClearToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 1027 · method

```
ClearToken()
```

AST · строки 1027–1039

```
1029 Если _hasToken
1031   Записывает в _hasToken значение false
1032   Если _comments != null && _comments.Count > _committedComments
1034     Вызывает _comments.RemoveRange(_committedComments, _comments.Count - _committedComments)
1036   Записывает в _inputPos значение _currentToken.UngetPos
1037   Записывает в _inputLine значение _currentToken.UngetLine
```

<a id="sym-17969"></a>

## AddComment

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenBufferReader.cs, строка 1041 · method

```
AddComment(StringView comment)
```

AST · строки 1041–1045

```
1043 Обновляет _comments операцией ??= с new List<StringView>(4)
1044 Вызывает _comments.Add(comment)
```

<a id="sym-17970"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 49 · method

```
HasAnyFlags(this UhtRawStringOptions inFlags, UhtRawStringOptions testFlags)
```

AST · строки 49–52

```
51 Возвращает (inFlags & testFlags) != 0
```

<a id="sym-17971"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 60 · method

```
HasAllFlags(this UhtRawStringOptions inFlags, UhtRawStringOptions testFlags)
```

AST · строки 60–63

```
62 Возвращает (inFlags & testFlags) == testFlags
```

<a id="sym-17972"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 72 · method

```
HasExactFlags(this UhtRawStringOptions inFlags, UhtRawStringOptions testFlags, UhtRawStringOptions matchFlags)
```

AST · строки 72–75

```
74 Возвращает (inFlags & testFlags) == matchFlags
```

<a id="sym-17973"></a>

## ParsePreprocessorDirective

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 92 · method

```
ParsePreprocessorDirective(ref UhtToken token, bool isBeingIncluded, out bool clearComments, out bool illegalContentsCheck)
```

Комментарий исходника

```
<summary>
Parse a preprocessor directive
</summary>
<param name="token">Token starting the directive.  Will be only the '#'</param>
<param name="isBeingIncluded">If true, the directive the source is being included.  Otherwise it is being skipped as part of an #if block</param>
<param name="clearComments">If true, comments should be cleared</param>
<param name="illegalContentsCheck">If true, excluded contents should be checked for unparsed UE macros (i.e. UCLASS) </param>
<returns>True if the source should continue to be included</returns>
```

<a id="sym-17974"></a>

## SaveState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 97 · method

```
SaveState()
```

Комментарий исходника

```
<summary>
Save the current preprocessor state
</summary>
```

<a id="sym-17975"></a>

## RestoreState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 102 · method

```
RestoreState()
```

Комментарий исходника

```
<summary>
Restore the current preprocessor state
</summary>
```

<a id="sym-17976"></a>

## PeekToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 135 · method

```
PeekToken()
```

Комментарий исходника

```
<summary>
If the reader doesn't have a current token, then read the next token and return a reference to it.
Otherwise return a reference to the current token.
</summary>
<returns>The current token.  Will be invalidated by other calls to ITokenReader</returns>
```

<a id="sym-17977"></a>

## ConsumeToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 140 · method

```
ConsumeToken()
```

Комментарий исходника

```
<summary>
Mark the current token as being consumed.  Any call to PeekToken or GetToken will read another token.
</summary>
```

<a id="sym-17978"></a>

## GetToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 146 · method

```
GetToken()
```

Комментарий исходника

```
<summary>
Get the next token in the data.  If there is a current token, then that token is returned and marked as consumed.
</summary>
<returns></returns>
```

<a id="sym-17979"></a>

## GetReplayTokenIndex

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 152 · method

```
GetReplayTokenIndex()
```

Комментарий исходника

```
<summary>
Method only implemented by the replay reader that returns the current token index
</summary>
<returns>Current token index</returns>
```

<a id="sym-17980"></a>

## IsFirstTokenInLine

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 159 · method

```
IsFirstTokenInLine(ref UhtToken token)
```

Комментарий исходника

```
<summary>
Tests to see if the given token is the first token of a line
</summary>
<param name="token">The token to test</param>
<returns>True if the token is the first token on the line</returns>
```

<a id="sym-17981"></a>

## SkipWhitespaceAndComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 164 · method

```
SkipWhitespaceAndComments()
```

Комментарий исходника

```
<summary>
Skip any whitespace and comments at the current buffer position
</summary>
```

<a id="sym-17982"></a>

## GetLine

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 170 · method

```
GetLine()
```

Комментарий исходника

```
<summary>
Read the entire next line in the buffer
</summary>
<returns></returns>
```

<a id="sym-17983"></a>

## GetStringView

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 178 · method

```
GetStringView(int startPos, int count)
```

Комментарий исходника

```
<summary>
Get a view of the buffer being read
</summary>
<param name="startPos">Starting character offset in the buffer.</param>
<param name="count">Length of the span</param>
<returns>The string view into the buffer</returns>
```

<a id="sym-17984"></a>

## GetRawString

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 186 · method

```
GetRawString(char terminator, UhtRawStringOptions options)
```

Комментарий исходника

```
<summary>
Return a string terminated by the given character.
</summary>
<param name="terminator">The character to stop at.</param>
<param name="options">Options</param>
<returns>The parsed string</returns>
```

<a id="sym-17985"></a>

## ClearComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 198 · method

```
ClearComments()
```

Комментарий исходника

```
<summary>
Clear the current collection of comments.  Any comments parsed by PeekToken prior to calling ConsomeToken will
not be cleared.
</summary>
```

<a id="sym-17986"></a>

## DisableComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 204 · method

```
DisableComments()
```

Комментарий исходника

```
<summary>
Disable the processing of comments.  This is often done when skipping a bulk of the buffer.
</summary>
<returns></returns>
```

<a id="sym-17987"></a>

## EnableComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 209 · method

```
EnableComments()
```

Комментарий исходника

```
<summary>
Enable comment collection.
</summary>
```

<a id="sym-17988"></a>

## CommitPendingComments

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 215 · method

```
CommitPendingComments()
```

Комментарий исходника

```
<summary>
If there are any pending comments (due to a PeekToken), commit then so they will be return as current comments
</summary>
COMPATIBILITY-TODO - Remove once the struct adding of tooltips is fixed
```

<a id="sym-17989"></a>

## SaveState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 221 · method

```
SaveState()
```

Комментарий исходника

```
<summary>
Save the current parsing state.  There is a limited number of states that can be saved.
Invoke either RestoreState or AbandonState after calling SaveState.
</summary>
```

<a id="sym-17990"></a>

## RestoreState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 226 · method

```
RestoreState()
```

Комментарий исходника

```
<summary>
Restore a previously saved state.
</summary>
```

<a id="sym-17991"></a>

## AbandonState

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 231 · method

```
AbandonState()
```

Комментарий исходника

```
<summary>
Abandon a previously saved state
</summary>
```

<a id="sym-17992"></a>

## EnableRecording

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 236 · method

```
EnableRecording()
```

Комментарий исходника

```
<summary>
Enable the recording of tokens
</summary>
```

<a id="sym-17993"></a>

## DisableRecording

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 241 · method

```
DisableRecording()
```

Комментарий исходника

```
<summary>
Disable the recording of tokens.  Any currently recorded tokens will be removed
</summary>
```

<a id="sym-17994"></a>

## RecordToken

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 247 · method

```
RecordToken(ref UhtToken token)
```

Комментарий исходника

```
<summary>
Record the given token to the list of recorded tokens
</summary>
<param name="token">Token to record</param>
```

<a id="sym-17995"></a>

## Join

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 293 · method

```
Join(StringBuilder builder, string separator = "")
```

AST · строки 293–303

```
295 Вызывает builder.Append(Token.Value.ToString())
296 Объявляет — UhtTokenList list = this;
297 Цикл с условием — while (list.Next != null)
299   Записывает в list значение list.Next
300   Вызывает builder.Append(separator)
301   Вызывает builder.Append(list.Token.Value.ToString())
```

<a id="sym-17996"></a>

## Join

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 310 · method

```
Join(string separator = "")
```

AST · строки 310–319

```
312 Если Next == null
314   Возвращает Token.Value.ToString()
316 Объявляет — StringBuilder builder = new();
317 Вызывает Join(builder, separator)
318 Возвращает builder.ToString()
```

<a id="sym-17997"></a>

## RedirectTypeIdentifier

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 325 · method

```
RedirectTypeIdentifier(IUhtConfig config)
```

AST · строки 325–331

```
327 Объявляет — UhtTokenList last = Last;
328 Объявляет — UhtToken scratch = last.Token;
329 Вызывает config.RedirectTypeIdentifier(ref scratch)
330 Записывает в last.Token значение scratch
```

<a id="sym-17998"></a>

## ToArray

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 337 · method

```
ToArray()
```

AST · строки 337–353

```
339 Объявляет — int count = 1;
340 Цикл — for (UhtTokenList temp = this; temp.Next != null; temp = temp.Next)
342   Операция — ++count
344 Объявляет — UhtToken[] outTokens = new UhtToken[count];
345 Записывает в outTokens[0] значение Token
346 Записывает в count значение 1
347 Цикл — for (UhtTokenList temp = this; temp.Next != null; temp = temp.Next)
349   Записывает в outTokens[count] значение temp.Next.Token
350   Операция — ++count
352 Возвращает outTokens
```

<a id="sym-17999"></a>

## Borrow

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 368 · method

```
Borrow(UhtToken token)
```

AST · строки 368–382

```
370 Объявляет — UhtTokenList? identifier = s_tls.Value;
371 Если identifier != null
373   Записывает в s_tls.Value значение identifier.Next
376 Иначе
377   Записывает в identifier значение new UhtTokenList()
379 Записывает в identifier.Token значение token
380 Записывает в identifier.Next значение null
381 Возвращает identifier
```

<a id="sym-18000"></a>

## Return

Source/Programs/Shared/EpicGames.UHT/Tokenizer/UhtTokenReader.cs, строка 388 · method

```
Return(UhtTokenList identifier)
```

AST · строки 388–401

```
390 Объявляет — UhtTokenList? tail = s_tls.Value;
391 Если tail != null
393   Записывает в tail.Next значение identifier
396 Цикл — for (; identifier.Next != null; identifier = identifier.Next)
400 Записывает в s_tls.Value значение identifier
```

