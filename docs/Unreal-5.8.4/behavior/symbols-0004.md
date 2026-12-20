# Записи 3001–4000

[По модулям](README.md) · [Предыдущий том](symbols-0003.md) · [Следующий том](symbols-0005.md)

<a id="sym-3001"></a>

## StructViewer

Source/Editor/StructViewer/StructViewer.Build.cs, строка 8 · method

```
StructViewer(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "EditorWidgets", "WorkspaceMenuStructure", } )
18 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "ContentBrowserData", "Settings", "ApplicationCore", } )
34 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "EditorWidgets", } )
```

<a id="sym-3002"></a>

## SubobjectDataInterface

Source/Editor/SubobjectDataInterface/SubobjectDataInterface.Build.cs, строка 9 · method

```
SubobjectDataInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–39

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "TypedElementFramework" } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Engine", } )
28 Если Target.bBuildEditor == true
30   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", // ComponentEditorUtils, AssetBrokerage "GameProjectGeneration", "TypedElementFramework" } )
```

<a id="sym-3003"></a>

## SubobjectEditor

Source/Editor/SubobjectEditor/SubobjectEditor.Build.cs, строка 9 · method

```
SubobjectEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–45

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "SubobjectDataInterface", "Kismet", } )
21 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "BlueprintGraph", "Engine", "Slate", "SlateCore", "UnrealEd", "InputCore", "KismetWidgets", "EditorWidgets", "GameProjectGeneration", "EditorFramework", "GraphEditor", "ToolMenus", "ToolWidgets", "TypedElementFramework" } )
41 Если Target.bWithLiveCoding
43   Вызывает PrivateIncludePathModuleNames.Add("LiveCoding")
```

<a id="sym-3004"></a>

## Write

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 24 · method

```
Write(string msg)
```

AST · строки 24–27

```
26 Вызывает Console.WriteLine(msg)
```

<a id="sym-3005"></a>

## PerfTiming

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 43 · method

```
PerfTiming(String InName, bool InAccumulate)
```

Границы Ctags · строки 43–50

```
45 Записывает в Name значение InName
46 Записывает в StopWatchTimer значение new Stopwatch()
47 Записывает в Count значение 0
48 Записывает в Accumulate значение InAccumulate
49 Записывает в Counter значение 0
```

<a id="sym-3006"></a>

## Start

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 52 · method

```
Start()
```

AST · строки 52–55

```
54 Вызывает StopWatchTimer.Start()
```

<a id="sym-3007"></a>

## Stop

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 57 · method

```
Stop()
```

AST · строки 57–61

```
59 Операция — Count++
60 Вызывает StopWatchTimer.Stop()
```

<a id="sym-3008"></a>

## IncrementCounter

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 63 · method

```
IncrementCounter(Int64 Adder)
```

AST · строки 63–66

```
65 Обновляет Counter операцией += с Adder
```

<a id="sym-3009"></a>

## PerfTimer

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 79 · method

```
PerfTimer()
```

Границы Ctags · строки 79–83

```
81 Записывает в Timings значение new ReaderWriterDictionary<String, PerfTiming>()
82 Записывает в LastTimers значение new Stack<PerfTiming>()
```

<a id="sym-3010"></a>

## Start

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 85 · method

```
Start(String Name, bool Accum, Int64 Adder)
```

AST · строки 85–102

```
87 Вызывает Monitor.Enter(LastTimers)
89 Объявляет — PerfTiming Timing = null;
90 Если !Timings.TryGetValue(Name, out Timing)
92   Записывает в Timing значение new PerfTiming(Name, Accum)
93   Вызывает Timings.Add(Name, Timing)
96 Вызывает LastTimers.Push(Timing)
98 Вызывает Timing.IncrementCounter(Adder)
99 Вызывает Timing.Start()
101 Вызывает Monitor.Exit(LastTimers)
```

<a id="sym-3011"></a>

## Stop

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 104 · method

```
Stop()
```

AST · строки 104–112

```
106 Вызывает Monitor.Enter(LastTimers)
108 Объявляет — PerfTiming Timing = LastTimers.Pop();
109 Вызывает Timing.Stop()
111 Вызывает Monitor.Exit(LastTimers)
```

<a id="sym-3012"></a>

## DumpTimings

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 114 · method

```
DumpTimings()
```

AST · строки 114–143

```
116 Объявляет — String Output = "";
118 Объявляет — double TotalTime = 0.0;
119 Перебор — foreach (PerfTiming Timing in Timings.Values)
121   Если Timing.Count > 0
123     Объявляет — double Elapsed = Timing.StopWatchTimer.Elapsed.TotalSeconds;
124     Объявляет — double Average = (Elapsed * 1000000.0) / Timing.Count;
125     Обновляет Output операцией += с Timing.Name.PadLeft(30) + " : " + Elapsed.ToString("F3") + "s in " + Timing.Count + " calls (" + Average.ToString("F0") + "us per call)"
127     Если Timing.Counter > 0
129       Обновляет Output операцией += с " (" + (Timing.Counter / 1024) + "k)"
132     Обновляет Output операцией += с "\n"
133     Если Timing.Accumulate
135       Обновляет TotalTime операцией += с Elapsed
140 Обновляет Output операцией += с "\nTotal time inside Swarm: " + TotalTime.ToString("F3") + "s\n"
142 Возвращает Output
```

<a id="sym-3013"></a>

## AgentConfiguration

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 153 · method

```
AgentConfiguration()
```

Границы Ctags · строки 153–159

```
155 Записывает в AgentProcessID значение -1
156 Записывает в AgentCachePath значение null
157 Записывает в AgentJobGuid значение null
158 Записывает в IsPureLocalConnection значение false
```

<a id="sym-3014"></a>

## IAgentInterfaceWrapper

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 184 · method

```
IAgentInterfaceWrapper()
```

Границы Ctags · строки 184–189

```
187 Записывает в Connection значение (IAgentInterface)Activator.GetObject(typeof(IAgentInterface), "tcp://127.0.0.1:8008/SwarmAgent")
188 Записывает в ConnectionDroppedEvent значение new ManualResetEvent(false)
```

<a id="sym-3015"></a>

## SignalConnectionDropped

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 191 · method

```
SignalConnectionDropped()
```

AST · строки 191–194

```
193 Вызывает ConnectionDroppedEvent.Set()
```

<a id="sym-3016"></a>

## OpenConnection

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 199 · method

```
OpenConnection(Process AgentProcess, bool AgentProcessOwner, Int32 LocalProcessID, ELogFlags LoggingFlags, out AgentConfiguration NewConfiguration)
```

AST · строки 199–251

```
201 Объявляет — OpenConnectionDelegate DOpenConnection = Connection.OpenConnection;
204 Объявляет — Hashtable InParameters = new Hashtable();
205 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
206 Записывает в InParameters["ProcessID"] значение LocalProcessID
207 Записывает в InParameters["ProcessIsOwner"] значение (AgentProcessOwner == true ? true : false)
208 Записывает в InParameters["LoggingFlags"] значение LoggingFlags
210 Объявляет — Hashtable OutParameters = null;
211 Объявляет — IAsyncResult Result = DOpenConnection.BeginInvoke(InParameters, ref OutParameters, null, null);
216 Объявляет — Int32 StartupSleep = 1000;
217 Цикл с условием — while ((Result.AsyncWaitHandle.WaitOne(StartupSleep) == false) && (AgentProcess.HasExited == false) && (AgentProcess.Responding == true))
222   Вызывает DebugLog.Write("[OpenConnection] Waiting for agent to respond ...")
225 Если Result.IsCompleted
228   Объявляет — Int32 ReturnValue = DOpenConnection.EndInvoke(ref OutParameters, Result);
229   Если OutParameters != null
231     Если (ESwarmVersionValue)OutParameters["Version"] == ESwarmVersionValue.VER_1_0
233       Записывает в NewConfiguration значение new AgentConfiguration()
234       Записывает в NewConfiguration.AgentProcessID значение (Int32 )OutParameters["AgentProcessID"]
235       Записывает в NewConfiguration.AgentCachePath значение (String )OutParameters["AgentCachePath"]
236       Записывает в NewConfiguration.AgentJobGuid значение (AgentGuid )OutParameters["AgentJobGuid"]
238       Если OutParameters.ContainsKey("IsPureLocalConnection")
240         Записывает в NewConfiguration.IsPureLocalConnection значение (bool)OutParameters["IsPureLocalConnection"]
244       Возвращает ReturnValue
249 Записывает в NewConfiguration значение null
250 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3017"></a>

## CloseConnection

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 255 · method

```
CloseConnection(Int32 ConnectionHandle)
```

AST · строки 255–273

```
257 Объявляет — CloseConnectionDelegate DCloseConnection = Connection.CloseConnection;
260 Объявляет — Hashtable InParameters = null;
261 Объявляет — Hashtable OutParameters = null;
262 Объявляет — IAsyncResult Result = DCloseConnection.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
263 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
266 Если Result.IsCompleted
269   Возвращает DCloseConnection.EndInvoke(ref OutParameters, Result)
272 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3018"></a>

## SendMessage

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 277 · method

```
SendMessage(Int32 ConnectionHandle, AgentMessage NewMessage)
```

AST · строки 277–299

```
279 Объявляет — SendMessageDelegate DSendMessage = Connection.SendMessage;
282 Объявляет — Hashtable InParameters = new Hashtable();
283 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
284 Записывает в InParameters["Message"] значение NewMessage
287 Объявляет — Hashtable OutParameters = null;
288 Объявляет — IAsyncResult Result = DSendMessage.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
289 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
292 Если Result.IsCompleted
295   Возвращает DSendMessage.EndInvoke(ref OutParameters, Result)
298 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3019"></a>

## GetMessage

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 303 · method

```
GetMessage(Int32 ConnectionHandle, out AgentMessage NextMessage, Int32 Timeout)
```

AST · строки 303–336

```
305 Объявляет — GetMessageDelegate DGetMessage = Connection.GetMessage;
308 Объявляет — Hashtable InParameters = new Hashtable();
309 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
310 Записывает в InParameters["Timeout"] значение (Int32)Timeout
313 Объявляет — Hashtable OutParameters = null;
314 Объявляет — IAsyncResult Result = DGetMessage.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
315 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
318 Если Result.IsCompleted
321   Объявляет — Int32 ReturnValue = DGetMessage.EndInvoke(ref OutParameters, Result);
322   Если OutParameters != null
324     Если (ESwarmVersionValue)OutParameters["Version"] == ESwarmVersionValue.VER_1_0
326       Записывает в NextMessage значение (AgentMessage )OutParameters["Message"]
329       Возвращает ReturnValue
334 Записывает в NextMessage значение null
335 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3020"></a>

## AddChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 340 · method

```
AddChannel(Int32 ConnectionHandle, String FullPath, String ChannelName)
```

AST · строки 340–363

```
342 Объявляет — AddChannelDelegate DAddChannel = Connection.AddChannel;
345 Объявляет — Hashtable InParameters = new Hashtable();
346 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
347 Записывает в InParameters["FullPath"] значение FullPath
348 Записывает в InParameters["ChannelName"] значение ChannelName
351 Объявляет — Hashtable OutParameters = null;
352 Объявляет — IAsyncResult Result = DAddChannel.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
353 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
356 Если Result.IsCompleted
359   Возвращает DAddChannel.EndInvoke(ref OutParameters, Result)
362 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3021"></a>

## TestChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 367 · method

```
TestChannel(Int32 ConnectionHandle, String ChannelName)
```

AST · строки 367–389

```
369 Объявляет — TestChannelDelegate DTestChannel = Connection.TestChannel;
372 Объявляет — Hashtable InParameters = new Hashtable();
373 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
374 Записывает в InParameters["ChannelName"] значение ChannelName
377 Объявляет — Hashtable OutParameters = null;
378 Объявляет — IAsyncResult Result = DTestChannel.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
379 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
382 Если Result.IsCompleted
385   Возвращает DTestChannel.EndInvoke(ref OutParameters, Result)
388 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3022"></a>

## OpenChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 393 · method

```
OpenChannel(Int32 ConnectionHandle, String ChannelName, EChannelFlags ChannelFlags)
```

AST · строки 393–416

```
395 Объявляет — OpenChannelDelegate DOpenChannel = Connection.OpenChannel;
398 Объявляет — Hashtable InParameters = new Hashtable();
399 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
400 Записывает в InParameters["ChannelName"] значение ChannelName
401 Записывает в InParameters["ChannelFlags"] значение ChannelFlags
404 Объявляет — Hashtable OutParameters = null;
405 Объявляет — IAsyncResult Result = DOpenChannel.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
406 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
409 Если Result.IsCompleted
412   Возвращает DOpenChannel.EndInvoke(ref OutParameters, Result)
415 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3023"></a>

## CloseChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 420 · method

```
CloseChannel(Int32 ConnectionHandle, Int32 ChannelHandle)
```

AST · строки 420–442

```
422 Объявляет — CloseChannelDelegate DCloseChannel = Connection.CloseChannel;
425 Объявляет — Hashtable InParameters = new Hashtable();
426 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
427 Записывает в InParameters["ChannelHandle"] значение ChannelHandle
430 Объявляет — Hashtable OutParameters = null;
431 Объявляет — IAsyncResult Result = DCloseChannel.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
432 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
435 Если Result.IsCompleted
438   Возвращает DCloseChannel.EndInvoke(ref OutParameters, Result)
441 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3024"></a>

## OpenJob

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 446 · method

```
OpenJob(Int32 ConnectionHandle, AgentGuid JobGuid )
```

AST · строки 446–468

```
448 Объявляет — OpenJobDelegate DOpenJob = Connection.OpenJob;
451 Объявляет — Hashtable InParameters = new Hashtable();
452 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
453 Записывает в InParameters["JobGuid"] значение JobGuid
456 Объявляет — Hashtable OutParameters = null;
457 Объявляет — IAsyncResult Result = DOpenJob.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
458 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
461 Если Result.IsCompleted
464   Возвращает DOpenJob.EndInvoke(ref OutParameters, Result)
467 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3025"></a>

## BeginJobSpecification

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 472 · method

```
BeginJobSpecification(Int32 ConnectionHandle, AgentJobSpecification Specification32, Hashtable Description32, AgentJobSpecification Specification64, Hashtable Description64)
```

AST · строки 472–497

```
474 Объявляет — BeginJobSpecificationDelegate DBeginJobSpecification = Connection.BeginJobSpecification;
477 Объявляет — Hashtable InParameters = new Hashtable();
478 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
479 Записывает в InParameters["Specification32"] значение Specification32
480 Записывает в InParameters["Specification64"] значение Specification64
481 Записывает в InParameters["Description32"] значение Description32
482 Записывает в InParameters["Description64"] значение Description64
485 Объявляет — Hashtable OutParameters = null;
486 Объявляет — IAsyncResult Result = DBeginJobSpecification.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
487 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
490 Если Result.IsCompleted
493   Возвращает DBeginJobSpecification.EndInvoke(ref OutParameters, Result)
496 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3026"></a>

## AddTask

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 501 · method

```
AddTask(Int32 ConnectionHandle, List<AgentTaskSpecification> Specifications)
```

AST · строки 501–523

```
503 Объявляет — AddTaskDelegate DAddTask = Connection.AddTask;
506 Объявляет — Hashtable InParameters = new Hashtable();
507 Записывает в InParameters["Version"] значение ESwarmVersionValue.VER_1_0
508 Записывает в InParameters["Specifications"] значение Specifications
511 Объявляет — Hashtable OutParameters = null;
512 Объявляет — IAsyncResult Result = DAddTask.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
513 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
516 Если Result.IsCompleted
519   Возвращает DAddTask.EndInvoke(ref OutParameters, Result)
522 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3027"></a>

## EndJobSpecification

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 527 · method

```
EndJobSpecification(Int32 ConnectionHandle)
```

AST · строки 527–545

```
529 Объявляет — EndJobSpecificationDelegate DEndJobSpecification = Connection.EndJobSpecification;
532 Объявляет — Hashtable InParameters = null;
533 Объявляет — Hashtable OutParameters = null;
534 Объявляет — IAsyncResult Result = DEndJobSpecification.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
535 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
538 Если Result.IsCompleted
541   Возвращает DEndJobSpecification.EndInvoke(ref OutParameters, Result)
544 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3028"></a>

## CloseJob

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 549 · method

```
CloseJob(Int32 ConnectionHandle)
```

AST · строки 549–567

```
551 Объявляет — CloseJobDelegate DCloseJob = Connection.CloseJob;
554 Объявляет — Hashtable InParameters = null;
555 Объявляет — Hashtable OutParameters = null;
556 Объявляет — IAsyncResult Result = DCloseJob.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
557 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
560 Если Result.IsCompleted
563   Возвращает DCloseJob.EndInvoke(ref OutParameters, Result)
566 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3029"></a>

## Method

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 571 · method

```
Method(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

AST · строки 571–587

```
573 Объявляет — MethodDelegate DMethod = Connection.Method;
576 Объявляет — IAsyncResult Result = DMethod.BeginInvoke(ConnectionHandle, InParameters, ref OutParameters, null, null);
577 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
580 Если Result.IsCompleted
583   Возвращает DMethod.EndInvoke(ref OutParameters, Result)
586 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3030"></a>

## Log

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 591 · method

```
Log(EVerbosityLevel Verbosity, ELogColour TextColour, String Line)
```

AST · строки 591–607

```
593 Объявляет — LogDelegate DLog = Connection.Log;
596 Объявляет — IAsyncResult Result = DLog.BeginInvoke(Verbosity, TextColour, Line, null, null);
597 Вызывает WaitHandle.WaitAny(new WaitHandle[]{ Result.AsyncWaitHandle, ConnectionDroppedEvent })
600 Если Result.IsCompleted
603   Возвращает DLog.EndInvoke(Result)
606 Возвращает Constants.ERROR_CONNECTION_DISCONNECTED
```

<a id="sym-3031"></a>

## OpenConnectionDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 616 · method

```
OpenConnectionDelegate(Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 616–616

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3032"></a>

## CloseConnectionDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 617 · method

```
CloseConnectionDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 617–617

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3033"></a>

## SendMessageDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 618 · method

```
SendMessageDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 618–618

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3034"></a>

## GetMessageDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 619 · method

```
GetMessageDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 619–619

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3035"></a>

## AddChannelDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 620 · method

```
AddChannelDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 620–620

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3036"></a>

## TestChannelDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 621 · method

```
TestChannelDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 621–621

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3037"></a>

## OpenChannelDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 622 · method

```
OpenChannelDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 622–622

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3038"></a>

## CloseChannelDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 623 · method

```
CloseChannelDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 623–623

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3039"></a>

## OpenJobDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 624 · method

```
OpenJobDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 624–624

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3040"></a>

## BeginJobSpecificationDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 625 · method

```
BeginJobSpecificationDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 625–625

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3041"></a>

## AddTaskDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 626 · method

```
AddTaskDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 626–626

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3042"></a>

## EndJobSpecificationDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 627 · method

```
EndJobSpecificationDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 627–627

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3043"></a>

## CloseJobDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 628 · method

```
CloseJobDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 628–628

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3044"></a>

## MethodDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 629 · method

```
MethodDelegate(Int32 ConnectionHandle, Hashtable InParameters, ref Hashtable OutParameters)
```

Явное объявление · строки 629–629

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3045"></a>

## LogDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 630 · method

```
LogDelegate(EVerbosityLevel Verbosity, ELogColour TextColour, String Line)
```

Явное объявление · строки 630–630

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3046"></a>

## FConnectionCallback

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 635 · method

```
FConnectionCallback(IntPtr CallbackMessage, IntPtr CallbackData)
```

Явное объявление · строки 635–635

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3047"></a>

## FSwarmInterface

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 655 · method

```
FSwarmInterface()
```

Границы Ctags · строки 655–675

```
657 Записывает в AgentProcess значение null
658 Записывает в AgentProcessOwner значение false
659 Записывает в Connection значение null
660 Записывает в ConnectionHandle значение Constants.INVALID
661 Записывает в ConnectionMessageThread значение null
662 Записывает в ConnectionMonitorThread значение null
663 Записывает в ConnectionConfiguration значение null
664 Записывает в ConnectionCallback значение null
665 Записывает в BaseChannelHandle значение 0
666 Записывает в PendingTasks значение null
667 Записывает в NetworkChannel значение null
668 Записывает в PerfTimerInstance значение null
670 Записывает в OpenChannels значение new ReaderWriterDictionary<Int32, ChannelInfo>()
671 Записывает в FreeChannelWriteBuffers значение new Stack<byte[]>()
672 Записывает в CleanupClosedConnectionLock значение new Object()
```

<a id="sym-3048"></a>

## SwarmOpenConnectionProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 677 · method

```
SwarmOpenConnectionProc(FConnectionCallback CallbackFunc, IntPtr CallbackData, ELogFlags LoggingFlags, IntPtr OptionsFolder)
```

Явное объявление · строки 677–677

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3049"></a>

## SwarmCloseConnectionProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 678 · method

```
SwarmCloseConnectionProc()
```

Явное объявление · строки 678–678

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3050"></a>

## SwarmSendMessageProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 679 · method

```
SwarmSendMessageProc(IntPtr Message)
```

Явное объявление · строки 679–679

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3051"></a>

## SwarmAddChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 680 · method

```
SwarmAddChannelProc(IntPtr FullPath, IntPtr ChannelName)
```

Явное объявление · строки 680–680

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3052"></a>

## SwarmTestChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 681 · method

```
SwarmTestChannelProc(IntPtr ChannelName)
```

Явное объявление · строки 681–681

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3053"></a>

## SwarmOpenChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 682 · method

```
SwarmOpenChannelProc(IntPtr ChannelName, EChannelFlags ChannelFlags)
```

Явное объявление · строки 682–682

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3054"></a>

## SwarmCloseChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 683 · method

```
SwarmCloseChannelProc(int Channel)
```

Явное объявление · строки 683–683

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3055"></a>

## SwarmWriteChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 684 · method

```
SwarmWriteChannelProc(int Channel, IntPtr Data, int DataSize)
```

Явное объявление · строки 684–684

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3056"></a>

## SwarmReadChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 685 · method

```
SwarmReadChannelProc(int Channel, IntPtr Data, int DataSize)
```

Явное объявление · строки 685–685

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3057"></a>

## SwarmOpenJobProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 686 · method

```
SwarmOpenJobProc(IntPtr JobGuid)
```

Явное объявление · строки 686–686

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3058"></a>

## SwarmBeginJobSpecificationProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 687 · method

```
SwarmBeginJobSpecificationProc(IntPtr Specification32, IntPtr Specification64)
```

Явное объявление · строки 687–687

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3059"></a>

## SwarmAddTaskProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 688 · method

```
SwarmAddTaskProc(IntPtr Specification)
```

Явное объявление · строки 688–688

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3060"></a>

## SwarmEndJobSpecificationProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 689 · method

```
SwarmEndJobSpecificationProc()
```

Явное объявление · строки 689–689

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3061"></a>

## SwarmCloseJobProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 690 · method

```
SwarmCloseJobProc()
```

Явное объявление · строки 690–690

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3062"></a>

## SwarmLogProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 691 · method

```
SwarmLogProc(EVerbosityLevel Verbosity, ELogColour TextColour, IntPtr Message)
```

Явное объявление · строки 691–691

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3063"></a>

## SwarmInterfaceLogDelegate

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 692 · method

```
SwarmInterfaceLogDelegate(EVerbosityLevel Verbosity, IntPtr Message)
```

Явное объявление · строки 692–692

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3064"></a>

## RegisterSwarmOpenConnectionProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 696 · method

```
RegisterSwarmOpenConnectionProc(SwarmOpenConnectionProc Proc)
```

Явное объявление · строки 696–696

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3065"></a>

## RegisterSwarmCloseConnectionProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 697 · method

```
RegisterSwarmCloseConnectionProc(SwarmCloseConnectionProc Proc)
```

Явное объявление · строки 697–697

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3066"></a>

## RegisterSwarmSendMessageProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 698 · method

```
RegisterSwarmSendMessageProc(SwarmSendMessageProc Proc)
```

Явное объявление · строки 698–698

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3067"></a>

## RegisterSwarmAddChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 699 · method

```
RegisterSwarmAddChannelProc(SwarmAddChannelProc Proc)
```

Явное объявление · строки 699–699

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3068"></a>

## RegisterSwarmTestChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 700 · method

```
RegisterSwarmTestChannelProc(SwarmTestChannelProc Proc)
```

Явное объявление · строки 700–700

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3069"></a>

## RegisterSwarmOpenChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 701 · method

```
RegisterSwarmOpenChannelProc(SwarmOpenChannelProc Proc)
```

Явное объявление · строки 701–701

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3070"></a>

## RegisterSwarmCloseChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 702 · method

```
RegisterSwarmCloseChannelProc(SwarmCloseChannelProc Proc)
```

Явное объявление · строки 702–702

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3071"></a>

## RegisterSwarmWriteChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 703 · method

```
RegisterSwarmWriteChannelProc(SwarmWriteChannelProc Proc)
```

Явное объявление · строки 703–703

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3072"></a>

## RegisterSwarmReadChannelProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 704 · method

```
RegisterSwarmReadChannelProc(SwarmReadChannelProc Proc)
```

Явное объявление · строки 704–704

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3073"></a>

## RegisterSwarmOpenJobProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 705 · method

```
RegisterSwarmOpenJobProc(SwarmOpenJobProc Proc)
```

Явное объявление · строки 705–705

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3074"></a>

## RegisterSwarmBeginJobSpecificationProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 706 · method

```
RegisterSwarmBeginJobSpecificationProc(SwarmBeginJobSpecificationProc Proc)
```

Явное объявление · строки 706–706

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3075"></a>

## RegisterSwarmAddTaskProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 707 · method

```
RegisterSwarmAddTaskProc(SwarmAddTaskProc Proc)
```

Явное объявление · строки 707–707

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3076"></a>

## RegisterSwarmEndJobSpecificationProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 708 · method

```
RegisterSwarmEndJobSpecificationProc(SwarmEndJobSpecificationProc Proc)
```

Явное объявление · строки 708–708

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3077"></a>

## RegisterSwarmCloseJobProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 709 · method

```
RegisterSwarmCloseJobProc(SwarmCloseJobProc Proc)
```

Явное объявление · строки 709–709

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3078"></a>

## RegisterSwarmLogProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 710 · method

```
RegisterSwarmLogProc(SwarmLogProc Proc)
```

Явное объявление · строки 710–710

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3079"></a>

## SwarmOpenConnection

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 712 · method

```
SwarmOpenConnection(FConnectionCallback CallbackFunc, IntPtr CallbackData, ELogFlags LoggingFlags, IntPtr OptionsFolder)
```

AST · строки 712–723

```
714 Защищённый блок — try
716   Возвращает GInstance.OpenConnection(CallbackFunc, CallbackData, (ELogFlags)LoggingFlags, FStringMarshaler.MarshalNativeToManaged(OptionsFolder))
718   Обработчик исключения — catch(Exception Ex)
720     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
721     Возвращает 0
```

<a id="sym-3080"></a>

## SwarmCloseConnection

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 725 · method

```
SwarmCloseConnection()
```

AST · строки 725–736

```
727 Защищённый блок — try
729   Возвращает GInstance.CloseConnection()
731   Обработчик исключения — catch(Exception Ex)
733     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
734     Возвращает 0
```

<a id="sym-3081"></a>

## SwarmSendMessage

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 738 · method

```
SwarmSendMessage(IntPtr Message)
```

AST · строки 738–749

```
740 Защищённый блок — try
742   Возвращает GInstance.SendMessage(Message)
744   Обработчик исключения — catch(Exception Ex)
746     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
747     Возвращает 0
```

<a id="sym-3082"></a>

## SwarmAddChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 751 · method

```
SwarmAddChannel(IntPtr FullPath, IntPtr ChannelName)
```

AST · строки 751–762

```
753 Защищённый блок — try
755   Возвращает GInstance.AddChannel(FStringMarshaler.MarshalNativeToManaged(FullPath), FStringMarshaler.MarshalNativeToManaged(ChannelName))
757   Обработчик исключения — catch(Exception Ex)
759     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
760     Возвращает 0
```

<a id="sym-3083"></a>

## SwarmTestChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 764 · method

```
SwarmTestChannel(IntPtr ChannelName)
```

AST · строки 764–775

```
766 Защищённый блок — try
768   Возвращает GInstance.TestChannel(FStringMarshaler.MarshalNativeToManaged(ChannelName))
770   Обработчик исключения — catch(Exception Ex)
772     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
773     Возвращает 0
```

<a id="sym-3084"></a>

## SwarmOpenChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 777 · method

```
SwarmOpenChannel(IntPtr ChannelName, EChannelFlags ChannelFlags)
```

AST · строки 777–788

```
779 Защищённый блок — try
781   Возвращает GInstance.OpenChannel(FStringMarshaler.MarshalNativeToManaged(ChannelName), ChannelFlags)
783   Обработчик исключения — catch(Exception Ex)
785     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
786     Возвращает 0
```

<a id="sym-3085"></a>

## SwarmCloseChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 790 · method

```
SwarmCloseChannel(int Channel)
```

AST · строки 790–801

```
792 Защищённый блок — try
794   Возвращает GInstance.CloseChannel(Channel)
796   Обработчик исключения — catch(Exception Ex)
798     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
799     Возвращает 0
```

<a id="sym-3086"></a>

## SwarmWriteChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 803 · method

```
SwarmWriteChannel(int Channel, IntPtr Data, int DataSize)
```

AST · строки 803–814

```
805 Защищённый блок — try
807   Возвращает GInstance.WriteChannel(Channel, Data, DataSize)
809   Обработчик исключения — catch(Exception Ex)
811     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
812     Возвращает 0
```

<a id="sym-3087"></a>

## SwarmReadChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 816 · method

```
SwarmReadChannel(int Channel, IntPtr Data, int DataSize)
```

AST · строки 816–827

```
818 Защищённый блок — try
820   Возвращает GInstance.ReadChannel(Channel, Data, DataSize)
822   Обработчик исключения — catch(Exception Ex)
824     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
825     Возвращает 0
```

<a id="sym-3088"></a>

## SwarmOpenJob

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 829 · method

```
SwarmOpenJob(IntPtr JobGuid)
```

AST · строки 829–840

```
831 Защищённый блок — try
833   Возвращает GInstance.OpenJob((FGuid)Marshal.PtrToStructure(JobGuid, typeof(FGuid)))
835   Обработчик исключения — catch(Exception Ex)
837     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
838     Возвращает 0
```

<a id="sym-3089"></a>

## MarshalJobSpecification

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 842 · method

```
MarshalJobSpecification(IntPtr SpecificationPtr)
```

AST · строки 842–875

```
844 Объявляет — FJobSpecificationMarshalHelper Helper = (FJobSpecificationMarshalHelper)Marshal.PtrToStructure(SpecificationPtr, typeof(FJobSpecificationMarshalHelper));
846 Объявляет — FJobSpecification Specification = new FJobSpecification();
847 Записывает в Specification.ExecutableName значение FStringMarshaler.MarshalNativeToManaged(Helper.ExecutableName)
848 Записывает в Specification.Parameters значение FStringMarshaler.MarshalNativeToManaged(Helper.Parameters)
849 Записывает в Specification.Flags значение Helper.Flags
851 Записывает в Specification.RequiredDependencyCount значение Helper.RequiredDependencyCount
852 Записывает в Specification.RequiredDependencies значение new String[Specification.RequiredDependencyCount]
853 Цикл — for (UInt32 Index = 0; Index < Specification.RequiredDependencyCount; Index++)
855   Записывает в Specification.RequiredDependencies[Index] значение FStringMarshaler.MarshalNativeToManaged(Marshal.ReadIntPtr(Helper.RequiredDependencies, (Int32)Index * 8))
858 Записывает в Specification.OptionalDependencyCount значение Helper.OptionalDependencyCount
859 Записывает в Specification.OptionalDependencies значение new String[Specification.OptionalDependencyCount]
860 Цикл — for (UInt32 Index = 0; Index < Specification.OptionalDependencyCount; Index++)
862   Записывает в Specification.OptionalDependencies[Index] значение FStringMarshaler.MarshalNativeToManaged(Marshal.ReadIntPtr(Helper.OptionalDependencies, (Int32)Index * 8))
865 Записывает в Specification.DescriptionCount значение Helper.DescriptionCount
866 Записывает в Specification.DescriptionKeys значение new String[Specification.DescriptionCount]
867 Записывает в Specification.DescriptionValues значение new String[Specification.DescriptionCount]
868 Цикл — for (UInt32 Index = 0; Index < Specification.DescriptionCount; Index++)
870   Записывает в Specification.DescriptionKeys[Index] значение FStringMarshaler.MarshalNativeToManaged(Marshal.ReadIntPtr(Helper.DescriptionKeys, (Int32)Index * 8))
871   Записывает в Specification.DescriptionValues[Index] значение FStringMarshaler.MarshalNativeToManaged(Marshal.ReadIntPtr(Helper.DescriptionValues, (Int32)Index * 8))
874 Возвращает Specification
```

<a id="sym-3090"></a>

## SwarmBeginJobSpecification

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 877 · method

```
SwarmBeginJobSpecification(IntPtr Specification32, IntPtr Specification64)
```

AST · строки 877–888

```
879 Защищённый блок — try
881   Возвращает GInstance.BeginJobSpecification(MarshalJobSpecification(Specification32), MarshalJobSpecification(Specification64))
883   Обработчик исключения — catch(Exception Ex)
885     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
886     Возвращает 0
```

<a id="sym-3091"></a>

## MarshalTaskSpecification

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 890 · method

```
MarshalTaskSpecification(IntPtr SpecificationPtr)
```

AST · строки 890–902

```
892 Объявляет — FTaskSpecificationMarshalHelper Helper = (FTaskSpecificationMarshalHelper)Marshal.PtrToStructure(SpecificationPtr, typeof(FTaskSpecificationMarshalHelper));
893 Объявляет — FTaskSpecification Specification = new FTaskSpecification(Helper.TaskGuid, FStringMarshaler.MarshalNativeToManaged(Helper.Parameters), Helper.Flags);
894 Записывает в Specification.Cost значение Helper.Cost
895 Записывает в Specification.DependencyCount значение Helper.DependencyCount
896 Записывает в Specification.Dependencies значение new String[Specification.DependencyCount]
897 Цикл — for (UInt32 Index = 0; Index < Specification.DependencyCount; Index++)
899   Записывает в Specification.Dependencies[Index] значение FStringMarshaler.MarshalNativeToManaged(Marshal.ReadIntPtr(Helper.Dependencies, (Int32)Index * 8))
901 Возвращает Specification
```

<a id="sym-3092"></a>

## SwarmAddTask

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 904 · method

```
SwarmAddTask(IntPtr Specification)
```

AST · строки 904–915

```
906 Защищённый блок — try
908   Возвращает GInstance.AddTask(MarshalTaskSpecification(Specification))
910   Обработчик исключения — catch(Exception Ex)
912     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
913     Возвращает 0
```

<a id="sym-3093"></a>

## SwarmEndJobSpecification

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 917 · method

```
SwarmEndJobSpecification()
```

AST · строки 917–928

```
919 Защищённый блок — try
921   Возвращает GInstance.EndJobSpecification()
923   Обработчик исключения — catch(Exception Ex)
925     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
926     Возвращает 0
```

<a id="sym-3094"></a>

## SwarmCloseJob

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 930 · method

```
SwarmCloseJob()
```

AST · строки 930–941

```
932 Защищённый блок — try
934   Возвращает GInstance.CloseJob()
936   Обработчик исключения — catch(Exception Ex)
938     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
939     Возвращает 0
```

<a id="sym-3095"></a>

## SwarmLog

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 943 · method

```
SwarmLog(EVerbosityLevel Verbosity, ELogColour TextColour, IntPtr Message)
```

AST · строки 943–954

```
945 Защищённый блок — try
947   Возвращает GInstance.Log((EVerbosityLevel)Verbosity, (ELogColour)TextColour, FStringMarshaler.MarshalNativeToManaged(Message))
949   Обработчик исключения — catch(Exception Ex)
951     Вызывает DebugLog.Write(Ex.Message + "\n" + Ex.ToString())
952     Возвращает 0
```

<a id="sym-3096"></a>

## LoadLibrary

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 976 · method

```
LoadLibrary(string name)
```

Явное объявление · строки 976–976

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-3097"></a>

## GetProcAddress

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 978 · method

```
GetProcAddress(IntPtr hModule, string name)
```

Явное объявление · строки 978–978

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-3098"></a>

## dlopen

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 981 · method

```
dlopen(string name, int flag)
```

Явное объявление · строки 981–981

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-3099"></a>

## dlsym

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 983 · method

```
dlsym(int handle, string name)
```

Явное объявление · строки 983–983

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-3100"></a>

## InitCppBridgeCallbacks

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 988 · method

```
InitCppBridgeCallbacks(String SwarmInterfaceDllName)
```

AST · строки 988–1195

```
990 Ветка препроцессора — #if !__MonoCS__
991   Объявляет — IntPtr DllHandle = LoadLibrary(SwarmInterfaceDllName);
992   Если DllHandle == IntPtr.Zero
994     Возвращает Constants.ERROR_FILE_FOUND_NOT
998   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmOpenConnectionProc");
999   Объявляет — var Proc = (RegisterSwarmOpenConnectionProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmOpenConnectionProc));
1000   Вызывает Proc(OpenConnectionProc)
1004   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmCloseConnectionProc");
1005   Объявляет — var Proc = (RegisterSwarmCloseConnectionProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmCloseConnectionProc));
1006   Вызывает Proc(CloseConnectionProc)
1010   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmSendMessageProc");
1011   Объявляет — var Proc = (RegisterSwarmSendMessageProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmSendMessageProc));
1012   Вызывает Proc(SendMessageProc)
1016   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmAddChannelProc");
1017   Объявляет — var Proc = (RegisterSwarmAddChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmAddChannelProc));
1018   Вызывает Proc(AddChannelProc)
1022   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmTestChannelProc");
1023   Объявляет — var Proc = (RegisterSwarmTestChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmTestChannelProc));
1024   Вызывает Proc(TestChannelProc)
1028   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmOpenChannelProc");
1029   Объявляет — var Proc = (RegisterSwarmOpenChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmOpenChannelProc));
1030   Вызывает Proc(OpenChannelProc)
1034   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmCloseChannelProc");
1035   Объявляет — var Proc = (RegisterSwarmCloseChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmCloseChannelProc));
1036   Вызывает Proc(CloseChannelProc)
1040   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmWriteChannelProc");
1041   Объявляет — var Proc = (RegisterSwarmWriteChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmWriteChannelProc));
1042   Вызывает Proc(WriteChannelProc)
1046   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmReadChannelProc");
1047   Объявляет — var Proc = (RegisterSwarmReadChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmReadChannelProc));
1048   Вызывает Proc(ReadChannelProc)
1052   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmOpenJobProc");
1053   Объявляет — var Proc = (RegisterSwarmOpenJobProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmOpenJobProc));
1054   Вызывает Proc(OpenJobProc)
1058   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmBeginJobSpecificationProc");
1059   Объявляет — var Proc = (RegisterSwarmBeginJobSpecificationProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmBeginJobSpecificationProc));
1060   Вызывает Proc(BeginJobSpecificationProc)
1064   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmAddTaskProc");
1065   Объявляет — var Proc = (RegisterSwarmAddTaskProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmAddTaskProc));
1066   Вызывает Proc(AddTaskProc)
1070   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmEndJobSpecificationProc");
1071   Объявляет — var Proc = (RegisterSwarmEndJobSpecificationProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmEndJobSpecificationProc));
1072   Вызывает Proc(EndJobSpecificationProc)
1076   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmCloseJobProc");
1077   Объявляет — var Proc = (RegisterSwarmCloseJobProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmCloseJobProc));
1078   Вызывает Proc(CloseJobProc)
1082   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "RegisterSwarmLogProc");
1083   Объявляет — var Proc = (RegisterSwarmLogProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmLogProc));
1084   Вызывает Proc(LogProc)
1088   Объявляет — IntPtr ProcAddress = GetProcAddress(DllHandle, "SwarmInterfaceLog");
1089   Записывает в SwarmInterfaceLogCppProc значение (SwarmInterfaceLogDelegate)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(SwarmInterfaceLogDelegate))
1091   Ветка препроцессора — #else
1092     Объявляет — IntPtr DllHandle = dlopen(SwarmInterfaceDllName, 9 /* RTLD_LAZY | RTLD_GLOBAL */);
1093     Если DllHandle == IntPtr.Zero
1095       Возвращает Constants.ERROR_FILE_FOUND_NOT
1099     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmOpenConnectionProc");
1100     Объявляет — var Proc = (RegisterSwarmOpenConnectionProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmOpenConnectionProc));
1101     Вызывает Proc(SwarmOpenConnection)
1105     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmCloseConnectionProc");
1106     Объявляет — var Proc = (RegisterSwarmCloseConnectionProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmCloseConnectionProc));
1107     Вызывает Proc(SwarmCloseConnection)
1111     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmSendMessageProc");
1112     Объявляет — var Proc = (RegisterSwarmSendMessageProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmSendMessageProc));
1113     Вызывает Proc(SwarmSendMessage)
1117     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmAddChannelProc");
1118     Объявляет — var Proc = (RegisterSwarmAddChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmAddChannelProc));
1119     Вызывает Proc(SwarmAddChannel)
1123     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmTestChannelProc");
1124     Объявляет — var Proc = (RegisterSwarmTestChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmTestChannelProc));
1125     Вызывает Proc(SwarmTestChannel)
1129     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmOpenChannelProc");
1130     Объявляет — var Proc = (RegisterSwarmOpenChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmOpenChannelProc));
1131     Вызывает Proc(SwarmOpenChannel)
1135     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmCloseChannelProc");
1136     Объявляет — var Proc = (RegisterSwarmCloseChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmCloseChannelProc));
1137     Вызывает Proc(SwarmCloseChannel)
1141     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmWriteChannelProc");
1142     Объявляет — var Proc = (RegisterSwarmWriteChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmWriteChannelProc));
1143     Вызывает Proc(SwarmWriteChannel)
1147     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmReadChannelProc");
1148     Объявляет — var Proc = (RegisterSwarmReadChannelProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmReadChannelProc));
1149     Вызывает Proc(SwarmReadChannel)
1153     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmOpenJobProc");
1154     Объявляет — var Proc = (RegisterSwarmOpenJobProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmOpenJobProc));
1155     Вызывает Proc(SwarmOpenJob)
1159     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmBeginJobSpecificationProc");
1160     Объявляет — var Proc = (RegisterSwarmBeginJobSpecificationProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmBeginJobSpecificationProc));
1161     Вызывает Proc(SwarmBeginJobSpecification)
1165     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmAddTaskProc");
1166     Объявляет — var Proc = (RegisterSwarmAddTaskProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmAddTaskProc));
1167     Вызывает Proc(SwarmAddTask)
1171     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmEndJobSpecificationProc");
1172     Объявляет — var Proc = (RegisterSwarmEndJobSpecificationProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmEndJobSpecificationProc));
1173     Вызывает Proc(SwarmEndJobSpecification)
1177     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmCloseJobProc");
1178     Объявляет — var Proc = (RegisterSwarmCloseJobProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmCloseJobProc));
1179     Вызывает Proc(SwarmCloseJob)
1183     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "RegisterSwarmLogProc");
1184     Объявляет — var Proc = (RegisterSwarmLogProc)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(RegisterSwarmLogProc));
1185     Вызывает Proc(SwarmLog)
1189     Объявляет — IntPtr ProcAddress = dlsym(-2 /* RTLD_DEFAULT */, "SwarmInterfaceLog");
1190     Записывает в SwarmInterfaceLogCppProc значение (SwarmInterfaceLogDelegate)Marshal.GetDelegateForFunctionPointer(ProcAddress, typeof(SwarmInterfaceLogDelegate))
1194 Возвращает Constants.SUCCESS
```

<a id="sym-3101"></a>

## OpenConnection

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 1204 · method

```
OpenConnection(FConnectionCallback CallbackFunc, IntPtr CallbackData, ELogFlags LoggingFlags, string OptionsFolder)
```

AST · строки 1204–1267

```
1207 Если (LoggingFlags & ELogFlags.LOG_TIMINGS) == ELogFlags.LOG_TIMINGS
1209   Записывает в PerfTimerInstance значение new PerfTimer()
1212 Вызывает StartTiming("OpenConnection-Managed", true)
1215 Записывает в ConnectionHandle значение Constants.INVALID
1216 Объявляет — Int32 ReturnValue = Constants.INVALID;
1217 Защищённый блок — try
1219   Вызывает EditorLog(EVerbosityLevel.Informative, "[OpenConnection] Registering TCP channel ...")
1222   Записывает в NetworkChannel значение new TcpClientChannel()
1223   Вызывает ChannelServices.RegisterChannel(NetworkChannel, false)
1226   Вызывает EnsureAgentIsRunning(OptionsFolder)
1227   Если AgentProcess != null
1229     Вызывает EditorLog(EVerbosityLevel.Informative, "[OpenConnection] Connecting to agent ...")
1230     Записывает в ReturnValue значение TryOpenConnection(CallbackFunc, CallbackData, LoggingFlags)
1231     Если ReturnValue >= 0
1233       Записывает в AgentCacheFolder значение ConnectionConfiguration.AgentCachePath
1234       Если AgentCacheFolder.Length == 0
1236         Вызывает EditorLog(EVerbosityLevel.Critical, "[OpenConnection] Agent cache folder with 0 length.")
1237         Вызывает CloseConnection()
1238         Записывает в ReturnValue значение Constants.ERROR_FILE_FOUND_NOT
1243   Иначе
1244     Вызывает EditorLog(EVerbosityLevel.Critical, "[OpenConnection] Failed to find Swarm Agent")
1245     Записывает в ReturnValue значение Constants.ERROR_FILE_FOUND_NOT
1248   Обработчик исключения — catch (Exception Ex)
1250     Вызывает EditorLog(EVerbosityLevel.Critical, "[OpenConnection] Error: " + Ex.Message)
1251     Записывает в ReturnValue значение Constants.ERROR_EXCEPTION
1255 Если ReturnValue >= 0
1257   Записывает в ConnectionHandle значение ReturnValue
1260 Иначе
1262   Вызывает CleanupClosedConnection()
1265 Вызывает StopTiming()
1266 Возвращает ReturnValue
```

<a id="sym-3102"></a>

## CloseConnection

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 1274 · method

```
CloseConnection()
```

AST · строки 1274–1325

```
1277 Вызывает DumpTimings()
1280 Вызывает StartTiming("CloseConnection-Managed", true)
1282 Объявляет — Int32 ConnectionState = Constants.INVALID;
1283 Если Connection != null
1285   Защищённый блок — try
1287     Вызывает StartTiming("CloseConnection-Remote", false)
1288     Вызывает Connection.CloseConnection(ConnectionHandle)
1289     Вызывает StopTiming()
1291     Записывает в ConnectionState значение Constants.SUCCESS
1293     Обработчик исключения — catch (Exception Ex)
1295       Записывает в ConnectionState значение Constants.ERROR_EXCEPTION
1296       Вызывает DebugLog.Write("[CloseConnection] Error: " + Ex.Message)
1300   Вызывает CleanupClosedConnection()
1303   Если ConnectionMessageThread.Join(1000) == false
1306     Вызывает Debug.WriteLineIf( Debugger.IsAttached, "[CloseConnection] Error: Message queue thread failed to quit before timeout, killing.")
1307     Вызывает ConnectionMessageThread.Abort()
1309   Записывает в ConnectionMessageThread значение null
1310   Записывает в KillMonitorThread значение true
1311   Если ConnectionMonitorThread.Join(1000) == false
1314     Вызывает ConnectionMonitorThread.Abort()
1316   Записывает в ConnectionMonitorThread значение null
1319 Иначе
1320   Записывает в ConnectionState значение Constants.ERROR_CONNECTION_NOT_FOUND
1323 Вызывает StopTiming()
1324 Возвращает ( ConnectionState )
```

<a id="sym-3103"></a>

## SendMessage

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 1334 · method

```
SendMessage(IntPtr NativeMessagePtr)
```

AST · строки 1334–1459

```
1336 Вызывает StartTiming("SendMessage-Managed", true)
1338 Объявляет — FMessage NativeMessage = (FMessage)Marshal.PtrToStructure(NativeMessagePtr, typeof(FMessage));
1340 Объявляет — Int32 ReturnValue = Constants.INVALID;
1341 Если Connection != null
1343   Объявляет — AgentMessage ManagedMessage = null;
1348   Если NativeMessage.Version == ESwarmVersionValue.VER_1_0
1350     Выбор ветви — switch (NativeMessage.Type)
1351       Операция — { case EMessageType.TASK_REQUEST_RESPONSE: // Swallow this message, since it should not be sent along to a local connection // since all Job and Task information is contained within the Agent itself break; case EMessageType.TASK_STATE: { FTaskState NativeTaskStateMessage = (FTaskState)Marshal.PtrToStructure(NativeMessagePtr, typeof(FTaskState)); AgentGuid ManagedTaskGuid = new AgentGuid(NativeTaskStateMessage.TaskGuid.A, NativeTaskStateMessage.TaskGuid.B, NativeTaskStateMessage.TaskGuid.C, NativeTaskStateMessage.TaskGuid.D); EJobTaskState TaskState = (EJobTaskState)NativeTaskStateMessage.TaskState; AgentTaskState ManagedTaskStateMessage = new AgentTaskState(null, ManagedTaskGuid, TaskState); ManagedTaskStateMessage.TaskExitCode = NativeTaskStateMessage.TaskExitCode; ManagedTaskStateMessage.TaskRunningTime = NativeTaskStateMessage.TaskRunningTime; // If there is a message, be sure copy and pass it on if (NativeTaskStateMessage.TaskMessage != IntPtr.Zero) { ManagedTaskStateMessage.TaskMessage = FStringMarshaler.MarshalNativeToManaged(NativeTaskStateMessage.TaskMessage); } ManagedMessage = ManagedTaskStateMessage; } break; case EMessageType.INFO: { // Create the managed version of the info message FInfoMessage NativeInfoMessage = (FInfoMessage)Marshal.PtrToStructure(NativeMessagePtr, typeof(FInfoMessage)); AgentInfoMessage ManagedInfoMessage = new AgentInfoMessage(); if (NativeInfoMessage.TextMessage != IntPtr.Zero) { ManagedInfoMessage.TextMessage = FStringMarshaler.MarshalNativeToManaged(NativeInfoMessage.TextMessage); } ManagedMessage = ManagedInfoMessage; } break; case EMessageType.ALERT: { // Create the managed version of the alert message FAlertMessage NativeAlertMessage = (FAlertMessage)Marshal.PtrToStructure(NativeMessagePtr, typeof(FAlertMessage)); AgentGuid JobGuid = new AgentGuid(NativeAlertMessage.JobGuid.A, NativeAlertMessage.JobGuid.B, NativeAlertMessage.JobGuid.C, NativeAlertMessage.JobGuid.D); AgentAlertMessage ManagedAlertMessage = new AgentAlertMessage(JobGuid); ManagedAlertMessage.AlertLevel = (EAlertLevel)(NativeAlertMessage.AlertLevel); AgentGuid ObjectGuid = new AgentGuid(NativeAlertMessage.ObjectGuid.A, NativeAlertMessage.ObjectGuid.B, NativeAlertMessage.ObjectGuid.C, NativeAlertMessage.ObjectGuid.D); ManagedAlertMessage.ObjectGuid = ObjectGuid; ManagedAlertMessage.TypeId = NativeAlertMessage.TypeId; if (NativeAlertMessage.TextMessage != IntPtr.Zero) { ManagedAlertMessage.TextMessage = FStringMarshaler.MarshalNativeToManaged(NativeAlertMessage.TextMessage); } ManagedMessage = ManagedAlertMessage; } break; case EMessageType.TIMING: { // Create the managed version of the info message FTimingMessage NativeTimingMessage = (FTimingMessage)Marshal.PtrToStructure(NativeMessagePtr, typeof(FTimingMessage)); AgentTimingMessage ManagedTimingMessage = new AgentTimingMessage((EProgressionState)NativeTimingMessage.State, NativeTimingMessage.ThreadNum); ManagedMessage = ManagedTimingMessage; } break; default: // By default, just pass the message version and type through, but // any additional payload of a specialized type will be lost ManagedMessage = new AgentMessage((EMessageType)NativeMessage.Type); break; }
1434   Если ManagedMessage != null
1436     Защищённый блок — try
1439       Вызывает StartTiming("SendMessage-Remote", false)
1440       Вызывает Connection.SendMessage(ConnectionHandle, ManagedMessage)
1441       Вызывает StopTiming()
1442       Записывает в ReturnValue значение Constants.SUCCESS
1444       Обработчик исключения — catch (Exception Ex)
1446         Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:SendMessage] Error: " + Ex.Message)
1447         Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
1448         Вызывает CleanupClosedConnection()
1453 Иначе
1454   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
1457 Вызывает StopTiming()
1458 Возвращает ( ReturnValue )
```

<a id="sym-3104"></a>

## AddChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 1470 · method

```
AddChannel(String FullPath, String ChannelName)
```

AST · строки 1470–1497

```
1472 Вызывает StartTiming("AddChannel-Managed", true)
1474 Объявляет — Int32 ReturnValue = Constants.INVALID;
1475 Если Connection != null
1477   Защищённый блок — try
1479     Вызывает StartTiming("AddChannel-Remote", false)
1480     Записывает в ReturnValue значение Connection.AddChannel(ConnectionHandle, FullPath, ChannelName)
1481     Вызывает StopTiming()
1483     Обработчик исключения — catch (Exception Ex)
1485       Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:AddChannel] Error: " + Ex.Message)
1486       Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
1487       Вызывает CleanupClosedConnection()
1491 Иначе
1492   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
1495 Вызывает StopTiming()
1496 Возвращает ( ReturnValue )
```

<a id="sym-3105"></a>

## TestChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 1506 · method

```
TestChannel(String ChannelName)
```

AST · строки 1506–1551

```
1508 Вызывает StartTiming("TestChannel-Managed", true)
1510 Объявляет — Int32 ReturnValue = Constants.INVALID;
1511 Если Connection != null
1513   Защищённый блок — try
1515     Если !ConnectionConfiguration.IsPureLocalConnection
1517       Вызывает StartTiming("TestChannel-Remote", false)
1518       Записывает в ReturnValue значение Connection.TestChannel(ConnectionHandle, ChannelName)
1519       Вызывает StopTiming()
1522     Иначе
1524       Объявляет — EChannelFlags ChannelFlags = (EChannelFlags)(EChannelFlags.TYPE_PERSISTENT | EChannelFlags.ACCESS_READ);
1525       Объявляет — String FullManagedName = GenerateFullChannelName(ChannelName, ChannelFlags);
1527       Если File.Exists(FullManagedName)
1529         Записывает в ReturnValue значение Constants.SUCCESS
1532       Иначе
1533         Записывает в ReturnValue значение Constants.ERROR_FILE_FOUND_NOT
1537     Обработчик исключения — catch (Exception Ex)
1539       Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:TestChannel] Error: " + Ex.Message)
1540       Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
1541       Вызывает CleanupClosedConnection()
1545 Иначе
1546   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
1549 Вызывает StopTiming()
1550 Возвращает ( ReturnValue )
```

<a id="sym-3106"></a>

## OpenChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 1561 · method

```
OpenChannel(String ChannelName, EChannelFlags ChannelFlags)
```

AST · строки 1561–1712

```
1563 Вызывает StartTiming("OpenChannel-Managed", true)
1565 Объявляет — Int32 ChannelHandle = Constants.INVALID;
1566 Объявляет — bool NewChannelSuccessfullyCreated = false;
1567 Если Connection != null
1569   Защищённый блок — try
1572     Если !ConnectionConfiguration.IsPureLocalConnection
1574       Вызывает StartTiming("OpenChannel-Remote", false)
1575       Записывает в ChannelHandle значение Connection.OpenChannel(ConnectionHandle, ChannelName, (EChannelFlags)ChannelFlags)
1576       Вызывает StopTiming()
1579     Иначе
1582       Записывает в ChannelHandle значение Interlocked.Increment(ref BaseChannelHandle)
1586     Если ChannelHandle >= 0
1589       Объявляет — ChannelInfo NewChannelInfo = new ChannelInfo();
1590       Записывает в NewChannelInfo.ChannelName значение ChannelName
1591       Записывает в NewChannelInfo.ChannelFlags значение ChannelFlags
1592       Записывает в NewChannelInfo.ChannelHandle значение ChannelHandle
1593       Записывает в NewChannelInfo.ChannelFileStream значение null
1594       Записывает в NewChannelInfo.ChannelData значение null
1595       Записывает в NewChannelInfo.ChannelOffset значение 0
1598       Объявляет — String FullManagedName = GenerateFullChannelName(ChannelName, ChannelFlags);
1601       Если (ChannelFlags & EChannelFlags.ACCESS_WRITE) != 0
1604         Записывает в NewChannelInfo.ChannelFileStream значение new FileStream(FullManagedName, FileMode.Create, FileAccess.Write, FileShare.None)
1607         Если (ChannelFlags & EChannelFlags.MISC_ENABLE_COMPRESSION) != 0
1609           Объявляет — Stream NewChannelStream = NewChannelInfo.ChannelFileStream;
1610           Записывает в NewChannelInfo.ChannelFileStream значение new GZipStream(NewChannelStream, CompressionMode.Compress, false)
1614         Вызывает Monitor.Enter(FreeChannelWriteBuffers)
1615         Защищённый блок — try
1618           Если FreeChannelWriteBuffers.Count > 0
1620             Записывает в NewChannelInfo.ChannelData значение FreeChannelWriteBuffers.Pop()
1623           Иначе
1625             Записывает в NewChannelInfo.ChannelData значение new byte[1024 * 1024]
1628         finally
1630           Вызывает Monitor.Exit( FreeChannelWriteBuffers )
1634         Вызывает OpenChannels.Add(ChannelHandle, NewChannelInfo)
1635         Записывает в NewChannelSuccessfullyCreated значение true
1637       Иначе
1637         Если (ChannelFlags & EChannelFlags.ACCESS_READ) != 0
1639           Если File.Exists(FullManagedName)
1642             Если (ChannelFlags & EChannelFlags.MISC_ENABLE_COMPRESSION) != 0
1645               Объявляет — byte[] RawCompressedData = File.ReadAllBytes(FullManagedName);
1650               Объявляет — Int32 UncompressedSize = BitConverter.ToInt32(RawCompressedData, RawCompressedData.Length - 4);
1651               Записывает в NewChannelInfo.ChannelData значение new byte[UncompressedSize]
1654               Объявляет — Stream DecompressionChannelStream = new GZipStream(new MemoryStream(RawCompressedData), CompressionMode.Decompress, false);
1655               Вызывает DecompressionChannelStream.Read(NewChannelInfo.ChannelData, 0, UncompressedSize)
1656               Вызывает DecompressionChannelStream.Close()
1659             Иначе
1661               Записывает в NewChannelInfo.ChannelData значение File.ReadAllBytes(FullManagedName)
1665             Вызывает OpenChannels.Add(ChannelHandle, NewChannelInfo)
1666             Записывает в NewChannelSuccessfullyCreated значение true
1669           Иначе
1671             Записывает в ChannelHandle значение Constants.ERROR_CHANNEL_NOT_FOUND
1676     Обработчик исключения — catch (Exception Ex)
1678       Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:OpenChannel] Error: " + Ex.ToString())
1679       Записывает в ChannelHandle значение Constants.ERROR_CONNECTION_DISCONNECTED
1680       Вызывает CleanupClosedConnection()
1685   Если (ChannelHandle >= 0) && (NewChannelSuccessfullyCreated == false)
1688     Если !ConnectionConfiguration.IsPureLocalConnection
1690       Вызывает StartTiming("CloseChannel-Remote", false)
1691       Защищённый блок — try
1693         Вызывает Connection.CloseChannel(ConnectionHandle, ChannelHandle)
1695         Обработчик исключения — catch (Exception Ex)
1697           Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:OpenChannel] Cleanup error: " + Ex.Message)
1698           Вызывает CleanupClosedConnection()
1700       Вызывает StopTiming()
1702     Записывает в ChannelHandle значение Constants.ERROR_CHANNEL_IO_FAILED
1706 Иначе
1707   Записывает в ChannelHandle значение Constants.ERROR_CONNECTION_NOT_FOUND
1710 Вызывает StopTiming()
1711 Возвращает ChannelHandle
```

<a id="sym-3107"></a>

## CloseChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 1721 · method

```
CloseChannel(Int32 Channel)
```

AST · строки 1721–1826

```
1723 Вызывает StartTiming("CloseChannel-Managed", true)
1725 Объявляет — Int32 ReturnValue = Constants.INVALID;
1726 Если Connection != null
1729   Объявляет — ChannelInfo ChannelToClose = null;
1730   Если OpenChannels.TryGetValue(Channel, out ChannelToClose)
1732     Защищённый блок — try
1735       Если (ChannelToClose.ChannelFlags & EChannelFlags.ACCESS_WRITE) != 0
1737         Вызывает FlushChannel(ChannelToClose)
1741         Вызывает Monitor.Enter(FreeChannelWriteBuffers)
1742         Защищённый блок — try
1744           Вызывает FreeChannelWriteBuffers.Push(ChannelToClose.ChannelData)
1746         finally
1748           Вызывает Monitor.Exit(FreeChannelWriteBuffers)
1753       Вызывает OpenChannels.Remove(Channel)
1756       Если ChannelToClose.ChannelFileStream != null
1758         Вызывает ChannelToClose.ChannelFileStream.Close()
1759         Записывает в ChannelToClose.ChannelFileStream значение null
1763       Если !ConnectionConfiguration.IsPureLocalConnection
1765         Вызывает StartTiming("CloseChannel-Remote", false)
1766         Вызывает Connection.CloseChannel(ConnectionHandle, ChannelToClose.ChannelHandle)
1767         Вызывает StopTiming()
1770       Иначе
1774         Если (ChannelToClose.ChannelFlags & EChannelFlags.TYPE_PERSISTENT) != 0
1776           Если (ChannelToClose.ChannelFlags & EChannelFlags.ACCESS_WRITE) != 0
1779             Объявляет — EChannelFlags WriteChannelFlags = (EChannelFlags)(EChannelFlags.TYPE_PERSISTENT | EChannelFlags.ACCESS_WRITE);
1780             Объявляет — String SrcChannelName = GenerateFullChannelName(ChannelToClose.ChannelName, WriteChannelFlags);
1781             Объявляет — EChannelFlags ReadChannelFlags = (EChannelFlags)(EChannelFlags.TYPE_PERSISTENT | EChannelFlags.ACCESS_READ);
1782             Объявляет — String DstChannelName = GenerateFullChannelName(ChannelToClose.ChannelName, ReadChannelFlags);
1785             Объявляет — FileInfo DstChannel = new FileInfo(DstChannelName);
1786             Если DstChannel.Exists
1788               Записывает в DstChannel.IsReadOnly значение false
1789               Вызывает DstChannel.Delete()
1793             Если (ChannelToClose.ChannelFlags & EChannelFlags.MISC_ENABLE_PAPER_TRAIL) != 0
1795               Вызывает File.Copy(SrcChannelName, DstChannelName)
1798             Иначе
1799               Вызывает File.Move(SrcChannelName, DstChannelName)
1805       Записывает в ReturnValue значение Constants.SUCCESS
1807       Обработчик исключения — catch (Exception Ex)
1809         Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:CloseChannel] Error: " + Ex.Message)
1810         Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
1811         Вызывает CleanupClosedConnection()
1815   Иначе
1816     Записывает в ReturnValue значение Constants.ERROR_CHANNEL_NOT_FOUND
1820 Иначе
1821   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
1824 Вызывает StopTiming()
1825 Возвращает ReturnValue
```

<a id="sym-3108"></a>

## WriteChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 1837 · method

```
WriteChannel(Int32 Channel, IntPtr Data, Int32 DataSize)
```

AST · строки 1837–1931

```
1839 Вызывает StartTiming("WriteChannel-Managed", true, DataSize)
1841 Объявляет — Int32 ReturnValue = Constants.INVALID;
1842 Если Connection != null
1844   Объявляет — ChannelInfo ChannelToWrite = null;
1845   Если (OpenChannels.TryGetValue(Channel, out ChannelToWrite)) && (ChannelToWrite.ChannelFileStream != null)
1848     Защищённый блок — try
1850       Объявляет — bool WriteBuffered = false;
1851       Если ChannelToWrite.ChannelData != null
1854         Если (ChannelToWrite.ChannelOffset + DataSize) <= ChannelToWrite.ChannelData.Length
1856           Вызывает Marshal.Copy(Data, ChannelToWrite.ChannelData, ChannelToWrite.ChannelOffset, DataSize)
1857           Обновляет ChannelToWrite.ChannelOffset операцией += с DataSize
1858           Записывает в ReturnValue значение DataSize
1859           Записывает в WriteBuffered значение true
1862         Иначе
1864           Вызывает FlushChannel(ChannelToWrite)
1865           Если DataSize <= ChannelToWrite.ChannelData.Length
1867             Вызывает Marshal.Copy(Data, ChannelToWrite.ChannelData, 0, DataSize)
1868             Записывает в ChannelToWrite.ChannelOffset значение DataSize
1869             Записывает в ReturnValue значение DataSize
1870             Записывает в WriteBuffered значение true
1876       Если !WriteBuffered
1878         Защищённый блок — try
1881           Объявляет — byte[] TempChannelData = new byte[DataSize];
1882           Вызывает Marshal.Copy(Data, TempChannelData, 0, DataSize)
1883           Вызывает ChannelToWrite.ChannelFileStream.Write(TempChannelData, 0, DataSize)
1884           Записывает в ReturnValue значение DataSize
1886           Обработчик исключения — catch (Exception Ex)
1888             Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:WriteChannel] Error: " + Ex.Message)
1889             Записывает в ReturnValue значение Constants.ERROR_CHANNEL_IO_FAILED
1893       Обработчик исключения — catch (Exception Ex)
1895         Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:WriteChannel] Error: " + Ex.Message)
1896         Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
1897         Вызывает CleanupClosedConnection()
1902     Если ReturnValue < 0
1904       Вызывает OpenChannels.Remove(Channel)
1906       Защищённый блок — try
1908         Вызывает ChannelToWrite.ChannelFileStream.Close()
1909         Записывает в ChannelToWrite.ChannelFileStream значение null
1911         Обработчик исключения — catch (Exception Ex)
1913           Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:WriteChannel] Error: " + Ex.Message)
1914           Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
1915           Вызывает CleanupClosedConnection()
1920   Иначе
1921     Записывает в ReturnValue значение Constants.ERROR_CHANNEL_NOT_FOUND
1925 Иначе
1926   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
1929 Вызывает StopTiming()
1930 Возвращает ReturnValue
```

<a id="sym-3109"></a>

## ReadChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 1942 · method

```
ReadChannel(Int32 Channel, IntPtr Data, Int32 DataSize)
```

AST · строки 1942–1998

```
1944 Вызывает StartTiming("ReadChannel-Managed", true, DataSize)
1946 Объявляет — Int32 ReturnValue = Constants.INVALID;
1947 Если Connection != null
1949   Объявляет — ChannelInfo ChannelToRead = null;
1950   Если (OpenChannels.TryGetValue(Channel, out ChannelToRead)) && (ChannelToRead.ChannelData != null)
1953     Защищённый блок — try
1956       Объявляет — Int32 DataRemaining = ChannelToRead.ChannelData.Length - ChannelToRead.ChannelOffset;
1957       Если DataRemaining >= 0
1959         Объявляет — Int32 SizeToRead = DataRemaining < DataSize ? DataRemaining : DataSize;
1960         Если SizeToRead > 0
1962           Вызывает Marshal.Copy(ChannelToRead.ChannelData, ChannelToRead.ChannelOffset, Data, SizeToRead)
1963           Обновляет ChannelToRead.ChannelOffset операцией += с SizeToRead
1965         Записывает в ReturnValue значение SizeToRead
1968       Иначе
1969         Записывает в ReturnValue значение Constants.ERROR_CHANNEL_IO_FAILED
1972       Обработчик исключения — catch (Exception Ex)
1974         Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:ReadChannel] Error: " + Ex.Message)
1975         Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
1976         Вызывает CleanupClosedConnection()
1981     Если ReturnValue < 0
1983       Вызывает OpenChannels.Remove(Channel)
1987   Иначе
1988     Записывает в ReturnValue значение Constants.ERROR_CHANNEL_NOT_FOUND
1992 Иначе
1993   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
1996 Вызывает StopTiming()
1997 Возвращает ReturnValue
```

<a id="sym-3110"></a>

## OpenJob

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2009 · method

```
OpenJob(FGuid JobGuid)
```

AST · строки 2009–2045

```
2011 Вызывает StartTiming("OpenJob-Managed", true)
2013 Объявляет — Int32 ReturnValue = Constants.INVALID;
2014 Если Connection != null
2016   Вызывает StartTiming("OpenJob-Remote", false)
2017   Защищённый блок — try
2019     Объявляет — AgentGuid ManagedJobGuid = new AgentGuid(JobGuid.A, JobGuid.B, JobGuid.C, JobGuid.D);
2020     Записывает в ReturnValue значение Connection.OpenJob(ConnectionHandle, ManagedJobGuid)
2021     Если ReturnValue >= 0
2024       Записывает в ConnectionConfiguration.AgentJobGuid значение ManagedJobGuid
2027       Записывает в PendingTasks значение new List<AgentTaskSpecification>()
2030     Обработчик исключения — catch (Exception Ex)
2032       Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:OpenJob] Error: " + Ex.Message)
2033       Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
2034       Вызывает CleanupClosedConnection()
2036   Вызывает StopTiming()
2039 Иначе
2040   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
2043 Вызывает StopTiming()
2044 Возвращает ReturnValue
```

<a id="sym-3111"></a>

## BeginJobSpecification

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2062 · method

```
BeginJobSpecification(FJobSpecification Specification32, FJobSpecification Specification64)
```

AST · строки 2062–2160

```
2064 Вызывает StartTiming("BeginJobSpecification-Managed", true )
2066 Объявляет — Int32 ReturnValue = Constants.INVALID;
2067 Если Connection != null
2069   Если ConnectionConfiguration.AgentJobGuid != null
2072     Объявляет — AgentJobSpecification NewSpecification32 = ConvertJobSpecification(ref Specification32, false);
2073     Объявляет — AgentJobSpecification NewSpecification64 = ConvertJobSpecification(ref Specification64, true);
2076     Если NewSpecification32 != null
2078       Записывает в ReturnValue значение CacheAllFiles(NewSpecification32)
2080     Если NewSpecification64 != null && (NewSpecification32 == null || ReturnValue < 0)
2082       Записывает в ReturnValue значение CacheAllFiles(NewSpecification64)
2085     Если ReturnValue >= 0
2088       Объявляет — UInt32 DescriptionIndex;
2089       Объявляет — Hashtable NewDescription32 = null;
2090       Объявляет — Hashtable NewDescription64 = null;
2092       Если Specification32.DescriptionCount > 0
2094         Защищённый блок — try
2096           Записывает в NewDescription32 значение new Hashtable()
2097           Записывает в NewDescription32["Version"] значение ESwarmVersionValue.VER_1_0
2098           Цикл — for (DescriptionIndex = 0; DescriptionIndex < Specification32.DescriptionCount; DescriptionIndex++)
2100             Объявляет — String NewKey = Specification32.DescriptionKeys[DescriptionIndex];
2101             Объявляет — String NewValue = Specification32.DescriptionValues[DescriptionIndex];
2102             Записывает в NewDescription32[NewKey] значение NewValue
2105           Обработчик исключения — catch (Exception Ex)
2108             Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:BeginJobSpecification] Error with Specification32 Description: " + Ex.Message)
2109             Записывает в NewDescription32 значение null
2113       Если Specification64.DescriptionCount > 0
2115         Защищённый блок — try
2117           Записывает в NewDescription64 значение new Hashtable()
2118           Записывает в NewDescription64["Version"] значение ESwarmVersionValue.VER_1_0
2119           Цикл — for (DescriptionIndex = 0; DescriptionIndex < Specification64.DescriptionCount; DescriptionIndex++)
2121             Объявляет — String NewKey = Specification64.DescriptionKeys[DescriptionIndex];
2122             Объявляет — String NewValue = Specification64.DescriptionValues[DescriptionIndex];
2123             Записывает в NewDescription64[NewKey] значение NewValue
2126           Обработчик исключения — catch (Exception Ex)
2129             Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:BeginJobSpecification] Error with Specification64 Description: " + Ex.Message)
2130             Записывает в NewDescription64 значение null
2134       Вызывает StartTiming("BeginJobSpecification-Remote", false)
2135       Защищённый блок — try
2137         Записывает в ReturnValue значение Connection.BeginJobSpecification(ConnectionHandle, NewSpecification32, NewDescription32, NewSpecification64, NewDescription64)
2139         Обработчик исключения — catch (Exception Ex)
2141           Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:BeginJobSpecification] Error: " + Ex.Message)
2142           Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
2143           Вызывает CleanupClosedConnection()
2145       Вызывает StopTiming()
2149   Иначе
2150     Записывает в ReturnValue значение Constants.ERROR_JOB_NOT_FOUND
2154 Иначе
2155   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
2158 Вызывает StopTiming()
2159 Возвращает ReturnValue
```

<a id="sym-3112"></a>

## AddTask

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2169 · method

```
AddTask(FTaskSpecification Specification)
```

AST · строки 2169–2219

```
2171 Вызывает StartTiming("AddTask-Managed", true)
2173 Объявляет — Int32 ReturnValue = Constants.INVALID;
2174 Если Connection != null
2176   Если ConnectionConfiguration.AgentJobGuid != null
2179     Объявляет — AgentGuid TaskGuid = new AgentGuid(Specification.TaskGuid.A, Specification.TaskGuid.B, Specification.TaskGuid.C, Specification.TaskGuid.D);
2184     Объявляет — String Parameters = Specification.Parameters;
2186     Объявляет — List<String> Dependencies = null;
2187     Если Specification.DependencyCount > 0
2189       Записывает в Dependencies значение new List<String>()
2190       Цикл — for (UInt32 i = 0; i < Specification.DependencyCount; i++)
2192         Вызывает Dependencies.Add(Specification.Dependencies[i])
2196     Объявляет — AgentTaskSpecification NewSpecification = new AgentTaskSpecification(ConnectionConfiguration.AgentJobGuid, TaskGuid, (Int32)Specification.Flags, Parameters, (Int32)Specification.Cost, Dependencies);
2200     Записывает в ReturnValue значение CacheAllFiles(NewSpecification)
2201     Если ReturnValue >= 0
2204       Вызывает PendingTasks.Add(NewSpecification)
2208   Иначе
2209     Записывает в ReturnValue значение Constants.ERROR_JOB_NOT_FOUND
2213 Иначе
2214   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
2217 Вызывает StopTiming()
2218 Возвращает ReturnValue
```

<a id="sym-3113"></a>

## EndJobSpecification

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2228 · method

```
EndJobSpecification()
```

AST · строки 2228–2269

```
2230 Вызывает StartTiming("EndJobSpecification-Managed", true)
2232 Объявляет — Int32 ReturnValue = Constants.INVALID;
2233 Если Connection != null
2235   Если ConnectionConfiguration.AgentJobGuid != null
2237     Вызывает StartTiming("EndJobSpecification-Remote", false)
2238     Защищённый блок — try
2241       Записывает в ReturnValue значение Connection.AddTask(ConnectionHandle, PendingTasks)
2242       Если ReturnValue >= 0
2245         Записывает в ReturnValue значение Connection.EndJobSpecification(ConnectionHandle)
2248       Обработчик исключения — catch (Exception Ex)
2250         Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:EndJobSpecification] Error: " + Ex.Message + " " + Ex.ToString())
2251         Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
2252         Вызывает CleanupClosedConnection()
2254     Записывает в PendingTasks значение null
2255     Вызывает StopTiming()
2258   Иначе
2259     Записывает в ReturnValue значение Constants.ERROR_JOB_NOT_FOUND
2263 Иначе
2264   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
2267 Вызывает StopTiming()
2268 Возвращает ReturnValue
```

<a id="sym-3114"></a>

## CloseJob

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2276 · method

```
CloseJob()
```

AST · строки 2276–2321

```
2278 Вызывает StartTiming("CloseJob-Managed", true)
2280 Объявляет — Int32 ReturnValue = Constants.INVALID;
2281 Если Connection != null
2283   Если ConnectionConfiguration.AgentJobGuid != null
2285     Вызывает StartTiming("CloseJob-Remote", false)
2286     Защищённый блок — try
2288       Записывает в ReturnValue значение Connection.CloseJob(ConnectionHandle)
2290       Обработчик исключения — catch (Exception Ex)
2292         Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:CloseJob] Error: " + Ex.Message)
2293         Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
2294         Вызывает CleanupClosedConnection()
2296     Вызывает StopTiming()
2299     Защищённый блок — try
2301       Записывает в ConnectionConfiguration.AgentJobGuid значение null
2303       Обработчик исключения — catch (Exception)
2310   Иначе
2311     Записывает в ReturnValue значение Constants.ERROR_JOB_NOT_FOUND
2315 Иначе
2316   Записывает в ReturnValue значение Constants.ERROR_CONNECTION_NOT_FOUND
2319 Вызывает StopTiming()
2320 Возвращает ReturnValue
```

<a id="sym-3115"></a>

## Log

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2330 · method

```
Log(EVerbosityLevel Verbosity, ELogColour TextColour, String Message)
```

AST · строки 2330–2341

```
2332 Защищённый блок — try
2334   Вызывает Connection.Log(Verbosity, TextColour, Message)
2336   Обработчик исключения — catch (Exception)
2340 Возвращает Constants.SUCCESS
```

<a id="sym-3116"></a>

## MessageThreadProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2347 · method

```
MessageThreadProc(Object ThreadParameters)
```

AST · строки 2347–2580

```
2349 Объявляет — MessageThreadData ThreadData = (MessageThreadData)ThreadParameters;
2350 Объявляет — IAgentInterfaceWrapper Connection = ThreadData.Connection;
2352 Защищённый блок — try
2355   Объявляет — AgentMessage ManagedMessage = null;
2356   Цикл с условием — while (Connection.GetMessage(ThreadData.ConnectionHandle, out ManagedMessage, -1) >= 0)
2361     Если ManagedMessage.Version == ESwarmVersionValue.VER_1_0
2363       Объявляет — IntPtr NativeMessage = IntPtr.Zero;
2364       Объявляет — String PinnedStringData = null;
2366       Выбор ветви — switch (ManagedMessage.Type)
2367         Операция — { case EMessageType.JOB_STATE: { AgentJobState JobStateMessage = (AgentJobState)ManagedMessage; FGuid JobGuid = new FGuid(JobStateMessage.JobGuid.A, JobStateMessage.JobGuid.B, JobStateMessage.JobGuid.C, JobStateMessage.JobGuid.D); FJobState NativeJobStateMessage = new FJobState(JobGuid, (EJobTaskState)JobStateMessage.JobState); NativeJobStateMessage.JobExitCode = JobStateMessage.JobExitCode; NativeJobStateMessage.JobRunningTime = JobStateMessage.JobRunningTime; // If there is a message, be sure to pin and pass it on if (JobStateMessage.JobMessage != null) { Char[] RawJobMessageData = JobStateMessage.JobMessage.ToCharArray(); if (RawJobMessageData.Length > 0) { // Pin the string data for the message PinnedStringData = new String(RawJobMessageData); NativeJobStateMessage.JobMessage = FStringMarshaler.MarshalManagedToNative(PinnedStringData); } } NativeMessage = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(FJobState))); Marshal.StructureToPtr(NativeJobStateMessage, NativeMessage, false); } break; case EMessageType.TASK_REQUEST: // Swallow this message, since it should not be sent along to a local connection // since all Job and Task information is contained within the Agent itself break; case EMessageType.TASK_REQUEST_RESPONSE: { AgentTaskRequestResponse TaskRequestResponseMessage = (AgentTaskRequestResponse)ManagedMessage; // Switch again on the response type ETaskRequestResponseType ResponseType = (ETaskRequestResponseType)TaskRequestResponseMessage.ResponseType; switch (ResponseType) { case ETaskRequestResponseType.RELEASE: case ETaskRequestResponseType.RESERVATION: { NativeMessage = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(FTaskRequestResponse))); Marshal.StructureToPtr(new FTaskRequestResponse((ETaskRequestResponseType)ResponseType), NativeMessage, false); } break; case ETaskRequestResponseType.SPECIFICATION: { AgentTaskSpecification TaskSpecificationMessage = (AgentTaskSpecification)TaskRequestResponseMessage; FGuid TaskGuid = new FGuid(TaskSpecificationMessage.TaskGuid.A, TaskSpecificationMessage.TaskGuid.B, TaskSpecificationMessage.TaskGuid.C, TaskSpecificationMessage.TaskGuid.D); EJobTaskFlags TaskFlags = (EJobTaskFlags)TaskSpecificationMessage.TaskFlags; Char[] RawParametersData = TaskSpecificationMessage.Parameters.ToCharArray(); if (RawParametersData.Length > 0) { // Pin the string data for the message PinnedStringData = new String(RawParametersData); } FTaskSpecificationMarshalHelper MarshalHelper = new FTaskSpecificationMarshalHelper(); MarshalHelper.TaskGuid = TaskGuid; MarshalHelper.Parameters = FStringMarshaler.MarshalManagedToNative(PinnedStringData); MarshalHelper.Flags = TaskFlags; MarshalHelper.Cost = 0; MarshalHelper.DependencyCount = 0; MarshalHelper.Dependencies = IntPtr.Zero; NativeMessage = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(FTaskSpecificationMarshalHelper))); Marshal.StructureToPtr(MarshalHelper, NativeMessage, false); } break; } } break; case EMessageType.TASK_STATE: { AgentTaskState TaskStateMessage = (AgentTaskState)ManagedMessage; // TODO: Assert that we have a valid Job GUID, since this must be the Instigator // TODO: Assert that the Job GUID of the message matches the ConnectionConfiguration.AgentJobGuid FGuid TaskGuid = new FGuid(TaskStateMessage.TaskGuid.A, TaskStateMessage.TaskGuid.B, TaskStateMessage.TaskGuid.C, TaskStateMessage.TaskGuid.D); FTaskState NativeTaskStateMessage = new FTaskState(TaskGuid, (EJobTaskState)TaskStateMessage.TaskState); // If there is a message, be sure to pin and pass it if (TaskStateMessage.TaskMessage != null) { Char[] RawTaskMessageData = TaskStateMessage.TaskMessage.ToCharArray(); if (RawTaskMessageData.Length > 0) { // Pin the string data for the message PinnedStringData = new String(RawTaskMessageData); NativeTaskStateMessage.TaskMessage = FStringMarshaler.MarshalManagedToNative(PinnedStringData); } } NativeMessage = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(FTaskState))); Marshal.StructureToPtr(NativeTaskStateMessage, NativeMessage, false); } break; case EMessageType.INFO: { // Create the managed version of the info message AgentInfoMessage ManagedInfoMessage = (AgentInfoMessage)ManagedMessage; FInfoMessage NativeInfoMessage = new FInfoMessage(""); if (ManagedInfoMessage.TextMessage != null) { Char[] RawTaskMessageData = ManagedInfoMessage.TextMessage.ToCharArray(); if (RawTaskMessageData.Length > 0) { // Pin the string data for the message PinnedStringData = new String(RawTaskMessageData); NativeInfoMessage.TextMessage = FStringMarshaler.MarshalManagedToNative(PinnedStringData); } } NativeMessage = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(FInfoMessage))); Marshal.StructureToPtr(NativeInfoMessage, NativeMessage, false); } break; case EMessageType.ALERT: { // Create the managed version of the info message AgentAlertMessage ManagedAlertMessage = (AgentAlertMessage)ManagedMessage; FGuid JobGuid = new FGuid(ManagedAlertMessage.JobGuid.A, ManagedAlertMessage.JobGuid.B, ManagedAlertMessage.JobGuid.C, ManagedAlertMessage.JobGuid.D); FGuid ObjectGuid = new FGuid(ManagedAlertMessage.ObjectGuid.A, ManagedAlertMessage.ObjectGuid.B, ManagedAlertMessage.ObjectGuid.C, ManagedAlertMessage.ObjectGuid.D); FAlertMessage NativeAlertMessage = new FAlertMessage( JobGuid, ManagedAlertMessage.AlertLevel, ObjectGuid, ManagedAlertMessage.TypeId); if (ManagedAlertMessage.TextMessage != null) { Char[] RawTaskMessageData = ManagedAlertMessage.TextMessage.ToCharArray(); if (RawTaskMessageData.Length > 0) { // Pin the string data for the message PinnedStringData = new String(RawTaskMessageData); NativeAlertMessage.TextMessage = FStringMarshaler.MarshalManagedToNative(PinnedStringData); } } NativeMessage = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(FAlertMessage))); Marshal.StructureToPtr(NativeAlertMessage, NativeMessage, false); } break; default: // By default, just pass the message version and type through, but // any additional payload of a specialized type will be lost NativeMessage = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(FMessage))); Marshal.StructureToPtr(new FMessage(ESwarmVersionValue.VER_1_0, (EMessageType)ManagedMessage.Type), NativeMessage, false); break; }
2543       Если NativeMessage != IntPtr.Zero
2546         Вызывает ThreadData.ConnectionCallback(NativeMessage, ThreadData.ConnectionCallbackData)
2549         Записывает в NativeMessage значение IntPtr.Zero
2552       Если ManagedMessage.Type == EMessageType.QUIT
2555         Вызывает DebugLog.Write("Message queue thread shutting down from a QUIT message")
2556         Завершает вызов без значения
2561     Записывает в ManagedMessage значение null
2564   Обработчик исключения — catch (ThreadAbortException)
2567     Вызывает DebugLog.Write("Message queue thread shutting down normally after being closed by CloseConnection")
2569   Обработчик исключения — catch (Exception Ex)
2571     Вызывает DebugLog.Write("Error: Exception in the message queue thread: " + Ex.Message)
2574     Вызывает DebugLog.Write("MessageThreadProc calling CleanupClosedConnection")
2575     Вызывает ThreadData.Owner.CleanupClosedConnection()
2579 Вызывает DebugLog.Write("Message queue thread shutting down normally")
```

<a id="sym-3117"></a>

## MonitorThreadProc

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2586 · method

```
MonitorThreadProc(Object ThreadParameters)
```

AST · строки 2586–2642

```
2588 Объявляет — MessageThreadData ThreadData = (MessageThreadData)ThreadParameters;
2589 Объявляет — AgentConfiguration ConnectionConfiguration = ThreadData.ConnectionConfiguration;
2590 Объявляет — IAgentInterfaceWrapper Connection = ThreadData.Connection;
2592 Объявляет — bool NeedToCleanupClosedConnection = false;
2593 Защищённый блок — try
2595   Если Connection != null
2598     Объявляет — Int32 ConnectionProcessID = ConnectionConfiguration.AgentProcessID;
2600     Объявляет — Process AgentProcess = Process.GetProcessById(ConnectionProcessID);
2601     Если AgentProcess != null
2604       Объявляет — bool KeepRunning = true;
2605       Цикл с условием — while (KeepRunning && !KillMonitorThread)
2608         Вызывает Thread.Sleep(1000)
2610         Если AgentProcess.HasExited == true
2613           Записывает в NeedToCleanupClosedConnection значение true
2614           Записывает в KeepRunning значение false
2617       Записывает в KillMonitorThread значение false
2621   Обработчик исключения — catch (ThreadAbortException)
2624     Вызывает DebugLog.Write("Agent monitor thread shutting down normally after being closed by CloseConnection")
2626   Обработчик исключения — catch (Exception Ex)
2628     Вызывает DebugLog.Write("Exception in the agent monitor thread: " + Ex.Message)
2631     Записывает в NeedToCleanupClosedConnection значение true
2635 Если NeedToCleanupClosedConnection
2637   Вызывает DebugLog.Write("MonitorThreadProc calling CleanupClosedConnection")
2638   Вызывает ThreadData.Owner.CleanupClosedConnection()
2641 Вызывает DebugLog.Write("Agent monitor thread shutting down normally")
```

<a id="sym-3118"></a>

## StartTiming

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2647 · method

```
StartTiming(String Name, bool Accum, Int64 Adder)
```

AST · строки 2647–2653

```
2649 Если PerfTimerInstance != null
2651   Вызывает PerfTimerInstance.Start(Name, Accum, Adder)
```

<a id="sym-3119"></a>

## StartTiming

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2655 · method

```
StartTiming(String Name, bool Accum)
```

AST · строки 2655–2658

```
2657 Вызывает StartTiming(Name, Accum, 0)
```

<a id="sym-3120"></a>

## StopTiming

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2663 · method

```
StopTiming()
```

AST · строки 2663–2669

```
2665 Если PerfTimerInstance != null
2667   Вызывает PerfTimerInstance.Stop()
```

<a id="sym-3121"></a>

## DumpTimings

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2674 · method

```
DumpTimings()
```

AST · строки 2674–2684

```
2676 Если PerfTimerInstance != null
2678   Объявляет — String PerfMessage = PerfTimerInstance.DumpTimings();
2679   Объявляет — IntPtr PerfMessagePtr = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(FInfoMessage)));
2680   Вызывает Marshal.StructureToPtr(new FInfoMessage(PerfMessage), PerfMessagePtr, true)
2681   Вызывает SendMessage(PerfMessagePtr)
2682   Записывает в PerfTimerInstance значение null
```

<a id="sym-3122"></a>

## CleanupClosedConnection

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2689 · method

```
CleanupClosedConnection()
```

AST · строки 2689–2746

```
2691 Вызывает Monitor.Enter(CleanupClosedConnectionLock)
2696 Вызывает DebugLog.Write("[Interface:CleanupClosedConnection] Closing all connections to the Agent")
2699 Записывает в AgentProcess значение null
2700 Записывает в AgentProcessOwner значение false
2702 Если Connection != null
2705   Вызывает Connection.SignalConnectionDropped()
2706   Записывает в Connection значение null
2708 Записывает в ConnectionHandle значение Constants.INVALID
2709 Записывает в ConnectionConfiguration значение null
2712 Если ConnectionCallback != null
2714   Объявляет — IntPtr QuitMessage = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(FMessage)));
2715   Вызывает Marshal.StructureToPtr(new FMessage(ESwarmVersionValue.VER_1_0, EMessageType.QUIT), QuitMessage, false)
2716   Вызывает ConnectionCallback(QuitMessage, ConnectionCallbackData)
2718 Записывает в ConnectionCallback значение null
2719 Записывает в ConnectionCallbackData значение IntPtr.Zero
2722 Если OpenChannels.Count > 0
2724   Перебор — foreach (ChannelInfo NextChannel in OpenChannels.Values)
2727     Если NextChannel.ChannelFileStream != null
2729       Вызывает NextChannel.ChannelFileStream.Close()
2730       Записывает в NextChannel.ChannelFileStream значение null
2733   Вызывает OpenChannels.Clear()
2737 Если NetworkChannel != null
2739   Вызывает ChannelServices.UnregisterChannel(NetworkChannel)
2740   Записывает в NetworkChannel значение null
2743 Вызывает Monitor.Exit(CleanupClosedConnectionLock)
2745 Возвращает Constants.SUCCESS
```

<a id="sym-3123"></a>

## TryOpenConnection

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2792 · method

```
TryOpenConnection(FConnectionCallback CallbackFunc, IntPtr CallbackData, ELogFlags LoggingFlags)
```

AST · строки 2792–2868

```
2794 Защищённый блок — try
2797   Записывает в Connection значение new IAgentInterfaceWrapper()
2800   Вызывает EditorLog(EVerbosityLevel.Informative, "[TryOpenConnection] Testing the Agent")
2801   Объявляет — Hashtable InParameters = null;
2802   Объявляет — Hashtable OutParameters = null;
2803   Объявляет — bool AgentIsReady = false;
2804   Цикл с условием — while (!AgentIsReady)
2806     Защищённый блок — try
2810       Вызывает Connection.Method(0, InParameters, ref OutParameters)
2811       Записывает в AgentIsReady значение true
2813       Обработчик исключения — catch (Exception ex)
2816         Вызывает EditorLog(EVerbosityLevel.Critical, "[TryOpenConnection] Waiting for the agent to start up ...")
2817         Вызывает EditorLog(EVerbosityLevel.Critical, ex.ToString())
2818         Вызывает Thread.Sleep(5000)
2823   Вызывает EditorLog(EVerbosityLevel.Informative, "[TryOpenConnection] Opening Connection to Agent")
2824   Вызывает EditorLog(EVerbosityLevel.Informative, "[TryOpenConnection] Local Process ID is " + Process.GetCurrentProcess().Id.ToString())
2826   Вызывает StartTiming("OpenConnection-Remote", false)
2827   Записывает в ConnectionHandle значение Connection.OpenConnection(AgentProcess, AgentProcessOwner, Process.GetCurrentProcess().Id, LoggingFlags, out ConnectionConfiguration)
2828   Вызывает StopTiming()
2830   Если ConnectionHandle >= 0
2832     Вызывает Log(EVerbosityLevel.Informative, ELogColour.Green, "[Interface:TryOpenConnection] Local connection established")
2835     Объявляет — MessageThreadData ThreadData = new MessageThreadData();
2836     Записывает в ThreadData.Owner значение this
2837     Записывает в ThreadData.Connection значение Connection
2838     Записывает в ThreadData.ConnectionHandle значение ConnectionHandle
2839     Записывает в ThreadData.ConnectionCallback значение CallbackFunc
2840     Записывает в ThreadData.ConnectionCallbackData значение CallbackData
2841     Записывает в ThreadData.ConnectionConfiguration значение ConnectionConfiguration
2844     Записывает в ConnectionMessageThread значение new Thread(new ParameterizedThreadStart(MessageThreadProc))
2845     Записывает в ConnectionMessageThread.Name значение "ConnectionMessageThread"
2846     Вызывает ConnectionMessageThread.Start( ThreadData )
2849     Записывает в ConnectionMonitorThread значение new Thread(new ParameterizedThreadStart(MonitorThreadProc))
2850     Записывает в ConnectionMonitorThread.Name значение "ConnectionMonitorThread"
2851     Вызывает ConnectionMonitorThread.Start(ThreadData)
2854     Записывает в ConnectionCallback значение CallbackFunc
2855     Записывает в ConnectionCallbackData значение CallbackData
2856     Записывает в ConnectionLoggingFlags значение LoggingFlags
2859   Обработчик исключения — catch (Exception Ex)
2861     Вызывает EditorLog(EVerbosityLevel.Critical, "[TryOpenConnection] Error: " + Ex.Message)
2862     Вызывает EditorLog(EVerbosityLevel.Critical, Ex.ToString())
2863     Записывает в ConnectionHandle значение Constants.INVALID
2864     Записывает в Connection значение null
2867 Возвращает ConnectionHandle
```

<a id="sym-3124"></a>

## EnsureAgentIsRunning

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2870 · method

```
EnsureAgentIsRunning(string OptionsFolder)
```

AST · строки 2870–2943

```
2873 Записывает в AgentProcess значение null
2874 Записывает в AgentProcessOwner значение false
2876 Ветка препроцессора — #if !__MonoCS__
2877   Объявляет — Process[] RunningSwarmAgents = Process.GetProcessesByName("SwarmAgent");
2878   Если RunningSwarmAgents.Length > 0
2881     Записывает в AgentProcess значение RunningSwarmAgents[0]
2883   Ветка препроцессора — #else
2884     Объявляет — Process[] RunningSwarmAgents = Process.GetProcessesByName("mono");
2885     Если RunningSwarmAgents.Length == 0
2887       Записывает в RunningSwarmAgents значение Process.GetProcessesByName("mono-sgen")
2889     Перебор — foreach (Process Iter in RunningSwarmAgents)
2891       Перебор — foreach(ProcessModule m in Iter.Modules)
2893         Если m.ModuleName.Contains("SwarmAgent")
2895           Записывает в AgentProcess значение Iter
2896           Выходит из ближайшего цикла или switch — break;
2899       Если AgentProcess != null
2900         Выходит из ближайшего цикла или switch — break;
2902     Если RunningSwarmAgents.Length > 0
2905       Записывает в AgentProcess значение RunningSwarmAgents[0]
2909 Если AgentProcess == null
2911   Объявляет — String StartupPath = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location);
2912   Ветка препроцессора — #if !__MonoCS__
2913     Обновляет StartupPath операцией += с "/../DotNET/SwarmAgent.exe"
2914     Ветка препроцессора — #else
2915       Обновляет StartupPath операцией += с "/../Mac/SwarmAgent.exe"
2919   Вызывает DebugLog.Write("[OpenConnection] Spawning agent: " + StartupPath)
2920   Если File.Exists(StartupPath)
2922     Объявляет — String Arguments = "IAmSwarmAgent";
2923     Если OptionsFolder.Length > 0
2925       Обновляет Arguments операцией += с " -OptionsFolder=\"" + OptionsFolder + "\""
2927     Записывает в AgentProcess значение Process.Start(StartupPath, Arguments)
2928     Если AgentProcess == null
2930       Вызывает DebugLog.Write("[OpenConnection] Failed to start the Agent executable: " + StartupPath)
2933     Иначе
2935       Записывает в AgentProcessOwner значение true
2939   Иначе
2940     Вызывает DebugLog.Write("[OpenConnection] Failed to find the Agent executable: " + StartupPath)
```

<a id="sym-3125"></a>

## ConvertJobSpecification

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2952 · method

```
ConvertJobSpecification(ref FJobSpecification Specification, bool bIs64bit)
```

AST · строки 2952–2986

```
2954 Если Specification.ExecutableName == null
2956   Возвращает null
2959 Иначе
2961   Объявляет — String ExecutableName = Specification.ExecutableName;
2962   Объявляет — String Parameters = Specification.Parameters;
2963   Объявляет — EJobTaskFlags Flags = (EJobTaskFlags)((Specification.Flags & ~EJobTaskFlags.FLAG_64BIT) | (bIs64bit ? EJobTaskFlags.FLAG_64BIT : 0));
2965   Объявляет — List<String> RequiredDependencies = null;
2966   Если Specification.RequiredDependencyCount > 0
2968     Записывает в RequiredDependencies значение new List<String>()
2969     Цикл — for (UInt32 i = 0; i < Specification.RequiredDependencyCount; i++)
2971       Вызывает RequiredDependencies.Add(Specification.RequiredDependencies[i])
2974   Объявляет — List<String> OptionalDependencies = null;
2975   Если Specification.OptionalDependencyCount > 0
2977     Записывает в OptionalDependencies значение new List<String>()
2978     Цикл — for (UInt32 i = 0; i < Specification.OptionalDependencyCount; i++)
2980       Вызывает OptionalDependencies.Add(Specification.OptionalDependencies[i])
2984   Возвращает new AgentJobSpecification(ConnectionConfiguration.AgentJobGuid, (EJobTaskFlags)Flags, ExecutableName, Parameters, RequiredDependencies, OptionalDependencies)
```

<a id="sym-3126"></a>

## GenerateFullChannelName

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 2991 · method

```
GenerateFullChannelName(String ManagedChannelName, EChannelFlags ChannelFlags)
```

AST · строки 2991–3024

```
2993 Если (ChannelFlags & EChannelFlags.TYPE_PERSISTENT) != 0
2995   Если (ChannelFlags & EChannelFlags.ACCESS_WRITE) != 0
2998     Объявляет — String StagingAreaName = Path.Combine(AgentCacheFolder, "AgentStagingArea");
2999     Возвращает Path.Combine(StagingAreaName, ManagedChannelName)
3001   Иначе
3001     Если (ChannelFlags & EChannelFlags.ACCESS_READ) != 0
3004       Возвращает Path.Combine(AgentCacheFolder, ManagedChannelName)
3007 Иначе
3007   Если (ChannelFlags & EChannelFlags.TYPE_JOB_ONLY) != 0
3009     Объявляет — AgentGuid JobGuid = ConnectionConfiguration.AgentJobGuid;
3010     Если JobGuid == null
3014       Записывает в JobGuid значение new AgentGuid(0x00000123, 0x00004567, 0x000089ab, 0x0000cdef)
3018     Объявляет — String JobsFolder = Path.Combine(AgentCacheFolder, "Jobs");
3019     Объявляет — String JobFolderName = Path.Combine(JobsFolder, "Job-" + JobGuid.ToString());
3020     Возвращает Path.Combine(JobFolderName, ManagedChannelName)
3023 Возвращает ""
```

<a id="sym-3127"></a>

## CacheFileAndConvertName

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 3032 · method

```
CacheFileAndConvertName(String FullPathName, out String CachedFileName, bool bUse64bitNamingConvention)
```

AST · строки 3032–3077

```
3034 Объявляет — Int32 ReturnValue = Constants.INVALID;
3035 Записывает в CachedFileName значение ""
3038 Если File.Exists(FullPathName)
3041   Объявляет — FileInfo FullPathFileInfo = new FileInfo(FullPathName);
3044   Объявляет — String LastModifiedTimeUTCString = FullPathFileInfo.LastWriteTimeUtc.ToString("yyyy-MM-dd_HH-mm-ss");
3047   Объявляет — String FileSizeInBytesString = FullPathFileInfo.Length.ToString();
3049   Объявляет — String Suffix64bit = bUse64bitNamingConvention ? "-64bit" : "";
3052   Записывает в CachedFileName значение String.Format("{0}_{1}_{2}{3}{4}", Path.GetFileNameWithoutExtension(FullPathName), LastModifiedTimeUTCString, FileSizeInBytesString, Suffix64bit, FullPathFileInfo.Extension)
3060   Если Connection.TestChannel(ConnectionHandle, CachedFileName) < 0
3063     Записывает в ReturnValue значение Connection.AddChannel(ConnectionHandle, FullPathName, CachedFileName)
3066   Иначе
3067     Записывает в ReturnValue значение Constants.SUCCESS
3071 Иначе
3072   Записывает в ReturnValue значение Constants.ERROR_FILE_FOUND_NOT
3076 Возвращает ReturnValue
```

<a id="sym-3128"></a>

## CacheAllFiles

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 3084 · method

```
CacheAllFiles(AgentJobSpecification JobSpecification)
```

AST · строки 3084–3168

```
3086 Объявляет — Int32 ReturnValue = Constants.INVALID;
3087 Защищённый блок — try
3090   Объявляет — Dictionary<String, String> DependenciesOriginalNames = new Dictionary<String, String>();
3092   Объявляет — bool bUse64bitNamingConvention = (JobSpecification.JobFlags & EJobTaskFlags.FLAG_64BIT) != 0;
3095   Объявляет — String OriginalExecutableFullPath = Path.GetFullPath(JobSpecification.ExecutableName);
3096   Объявляет — String CachedExecutableName;
3097   Записывает в ReturnValue значение CacheFileAndConvertName(OriginalExecutableFullPath, out CachedExecutableName, bUse64bitNamingConvention)
3098   Если ReturnValue < 0
3101     Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:CacheAllFiles] Failed to cache the executable: " + OriginalExecutableFullPath)
3102     Возвращает ReturnValue
3105   Записывает в JobSpecification.ExecutableName значение CachedExecutableName
3107   Объявляет — String OriginalExecutableName = Path.GetFileName(OriginalExecutableFullPath);
3108   Вызывает DependenciesOriginalNames.Add(CachedExecutableName, OriginalExecutableName)
3111   Если (JobSpecification.RequiredDependencies != null) && (JobSpecification.RequiredDependencies.Count > 0)
3114     Цикл — for (Int32 i = 0; i < JobSpecification.RequiredDependencies.Count; i++)
3116       Объявляет — String OriginalDependencyFullPath = Path.GetFullPath(JobSpecification.RequiredDependencies[i]);
3117       Объявляет — String CachedDependencyName;
3118       Записывает в ReturnValue значение CacheFileAndConvertName(OriginalDependencyFullPath, out CachedDependencyName, bUse64bitNamingConvention)
3119       Если ReturnValue < 0
3122         Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:CacheAllFiles] Failed to cache the required dependency: " + OriginalDependencyFullPath)
3123         Возвращает ReturnValue
3126       Записывает в JobSpecification.RequiredDependencies[i] значение CachedDependencyName
3128       Объявляет — String OriginalDependencyName = Path.GetFileName(OriginalDependencyFullPath);
3129       Вызывает DependenciesOriginalNames.Add(CachedDependencyName, OriginalDependencyName)
3133   Если (JobSpecification.OptionalDependencies != null) && (JobSpecification.OptionalDependencies.Count > 0)
3136     Цикл — for (Int32 i = 0; i < JobSpecification.OptionalDependencies.Count; i++)
3138       Объявляет — String OriginalDependencyFullPath = JobSpecification.OptionalDependencies[i];
3139       Объявляет — String CachedDependencyName;
3140       Записывает в ReturnValue значение CacheFileAndConvertName(OriginalDependencyFullPath, out CachedDependencyName, bUse64bitNamingConvention)
3141       Если ReturnValue < 0
3144         Вызывает Log(EVerbosityLevel.Verbose, ELogColour.Orange, "[Interface:CacheAllFiles] Failed to cache an optional dependency: " + OriginalDependencyFullPath)
3147       Иначе
3148         Записывает в JobSpecification.OptionalDependencies[i] значение CachedDependencyName
3150         Объявляет — String OriginalDependencyName = Path.GetFileName(OriginalDependencyFullPath);
3151         Вызывает DependenciesOriginalNames.Add(CachedDependencyName, OriginalDependencyName)
3157   Записывает в JobSpecification.DependenciesOriginalNames значение DependenciesOriginalNames
3159   Записывает в ReturnValue значение Constants.SUCCESS
3161   Обработчик исключения — catch (Exception Ex)
3163     Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:CacheAllFiles] Error: " + Ex.Message)
3164     Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
3165     Вызывает CleanupClosedConnection()
3167 Возвращает ReturnValue
```

<a id="sym-3129"></a>

## CacheAllFiles

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 3170 · method

```
CacheAllFiles(AgentTaskSpecification TaskSpecification)
```

AST · строки 3170–3213

```
3172 Объявляет — Int32 ReturnValue = Constants.INVALID;
3173 Защищённый блок — try
3175   Записывает в TaskSpecification.DependenciesOriginalNames значение null
3176   Если (TaskSpecification.Dependencies != null) && (TaskSpecification.Dependencies.Count > 0)
3180     Объявляет — Dictionary<String, String> DependenciesOriginalNames = new Dictionary<String, String>();
3183     Цикл — for (Int32 i = 0; i < TaskSpecification.Dependencies.Count; i++)
3185       Объявляет — String OriginalDependencyFullPath = TaskSpecification.Dependencies[i];
3186       Объявляет — String CachedDependencyName;
3187       Записывает в ReturnValue значение CacheFileAndConvertName(OriginalDependencyFullPath, out CachedDependencyName, false)
3188       Если ReturnValue < 0
3191         Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:CacheAllFiles] Failed to cache the dependency: " + OriginalDependencyFullPath)
3192         Возвращает ReturnValue
3195       Записывает в TaskSpecification.Dependencies[i] значение CachedDependencyName
3197       Объявляет — String OriginalDependencyName = Path.GetFileName(OriginalDependencyFullPath);
3198       Вызывает DependenciesOriginalNames.Add(CachedDependencyName, OriginalDependencyName)
3202     Записывает в TaskSpecification.DependenciesOriginalNames значение DependenciesOriginalNames
3204   Записывает в ReturnValue значение Constants.SUCCESS
3206   Обработчик исключения — catch (Exception Ex)
3208     Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:CacheAllFiles] Error: " + Ex.Message)
3209     Записывает в ReturnValue значение Constants.ERROR_CONNECTION_DISCONNECTED
3210     Вызывает CleanupClosedConnection()
3212 Возвращает ReturnValue
```

<a id="sym-3130"></a>

## FlushChannel

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 3218 · method

```
FlushChannel(ChannelInfo ChannelToFlush)
```

AST · строки 3218–3239

```
3220 Объявляет — Int32 ReturnValue = Constants.INVALID;
3221 Если (ChannelToFlush.ChannelFlags & EChannelFlags.ACCESS_WRITE) != 0 && (ChannelToFlush.ChannelOffset > 0) && (ChannelToFlush.ChannelData != null) && (ChannelToFlush.ChannelFileStream != null)
3226   Защищённый блок — try
3228     Вызывает ChannelToFlush.ChannelFileStream.Write(ChannelToFlush.ChannelData, 0, ChannelToFlush.ChannelOffset)
3229     Записывает в ReturnValue значение ChannelToFlush.ChannelOffset
3231     Обработчик исключения — catch (Exception Ex)
3233       Вызывает Log(EVerbosityLevel.Critical, ELogColour.Red, "[Interface:FlushChannel] Error: " + Ex.Message)
3234       Записывает в ReturnValue значение Constants.ERROR_CHANNEL_IO_FAILED
3236   Записывает в ChannelToFlush.ChannelOffset значение 0
3238 Возвращает ReturnValue
```

<a id="sym-3131"></a>

## EditorLog

Source/Editor/SwarmInterface/DotNET/SwarmInterface.cs, строка 3241 · method

```
EditorLog(EVerbosityLevel Verbosity, string Message)
```

AST · строки 3241–3251

```
3243 Если SwarmInterfaceLogCppProc != null
3245   Вызывает SwarmInterfaceLogCppProc(Verbosity, FStringMarshaler.MarshalManagedToNative(Message))
3248 Иначе
3249   Вызывает DebugLog.Write(Message)
```

<a id="sym-3132"></a>

## MarshalManagedToNative

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 21 · method

```
MarshalManagedToNative(String Str)
```

AST · строки 21–37

```
23 Если Str == null
25   Возвращает IntPtr.Zero
28 Объявляет — Byte[] Buffer = new Byte[(Str.Length + 1) * CHAR_SIZE];
29 Ветка препроцессора — #if __MonoCS__
30   Вызывает System.Text.Encoding.UTF32.GetBytes(Str, 0, Str.Length, Buffer, 0)
31   Ветка препроцессора — #else
32     Вызывает System.Text.Encoding.Unicode.GetBytes(Str, 0, Str.Length, Buffer, 0)
34 Объявляет — IntPtr NativeString = Marshal.AllocHGlobal(Buffer.Length);
35 Вызывает Marshal.Copy(Buffer, 0, NativeString, Buffer.Length)
36 Возвращает NativeString
```

<a id="sym-3133"></a>

## MarshalNativeToManaged

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 39 · method

```
MarshalNativeToManaged(IntPtr NativeString)
```

AST с фрагментами · строки 39–63

```
41 Если NativeString == IntPtr.Zero
43   Возвращает null
46 Объявляет — Int32 Length = 0;
47 Ветка препроцессора — #if __MonoCS__
48   Цикл с условием — while (Marshal.ReadInt32(NativeString, Length * CHAR_SIZE) != 0) #else
50     Цикл с условием — while (Marshal.ReadInt16(NativeString, Length * CHAR_SIZE) != 0)
50       Операция — 
53 Операция — Length++
56 Объявляет — Byte[] Buffer = new Byte[Length * CHAR_SIZE];
57 Вызывает Marshal.Copy(NativeString, Buffer, 0, Length * CHAR_SIZE)
58 Ветка препроцессора — #if __MonoCS__
59   Возвращает System.Text.Encoding.UTF32.GetString(Buffer)
60   Ветка препроцессора — #else
61     Возвращает System.Text.Encoding.Unicode.GetString(Buffer)
```

<a id="sym-3134"></a>

## FGuid

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 81 · method

```
FGuid()
```

Границы Ctags · строки 81–87

```
83 Записывает в A значение 0
84 Записывает в B значение 0
85 Записывает в C значение 0
86 Записывает в D значение 0
```

<a id="sym-3135"></a>

## FGuid

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 92 · method

```
FGuid(UInt32 InA, UInt32 InB, UInt32 InC, UInt32 InD)
```

Границы Ctags · строки 92–98

```
94 Записывает в A значение InA
95 Записывает в B значение InB
96 Записывает в C значение InC
97 Записывает в D значение InD
```

<a id="sym-3136"></a>

## Set

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 103 · method

```
Set(UInt32 InA, UInt32 InB, UInt32 InC, UInt32 InD)
```

AST · строки 103–109

```
105 Записывает в A значение InA
106 Записывает в B значение InB
107 Записывает в C значение InC
108 Записывает в D значение InD
```

<a id="sym-3137"></a>

## Equals

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 114 · method

```
Equals(FGuid Other)
```

AST · строки 114–121

```
117 Возвращает (A == Other.A) && (B == Other.B) && (C == Other.C) && (D == Other.D)
```

<a id="sym-3138"></a>

## FMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 144 · method

```
FMessage()
```

Границы Ctags · строки 144–148

```
146 Записывает в Version значение ESwarmVersionValue.VER_1_0
147 Записывает в Type значение EMessageType.NONE
```

<a id="sym-3139"></a>

## FMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 155 · method

```
FMessage(EMessageType NewType)
```

Границы Ctags · строки 155–159

```
157 Записывает в Version значение ESwarmVersionValue.VER_1_0
158 Записывает в Type значение NewType
```

<a id="sym-3140"></a>

## FMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 167 · method

```
FMessage(ESwarmVersionValue NewVersion, EMessageType NewType)
```

Границы Ctags · строки 167–171

```
169 Записывает в Version значение NewVersion
170 Записывает в Type значение NewType
```

<a id="sym-3141"></a>

## FInfoMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 187 · method

```
FInfoMessage()
```

Границы Ctags · строки 187–190

```
189 Пустое тело функции.
```

<a id="sym-3142"></a>

## FInfoMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 195 · method

```
FInfoMessage(String InTextMessage)
```

Границы Ctags · строки 195–199

```
198 Записывает в TextMessage значение FStringMarshaler.MarshalManagedToNative(InTextMessage)
```

<a id="sym-3143"></a>

## FAlertMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 222 · method

```
FAlertMessage()
```

Границы Ctags · строки 222–225

```
224 Пустое тело функции.
```

<a id="sym-3144"></a>

## FAlertMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 230 · method

```
FAlertMessage(FGuid InJobGuid, EAlertLevel InAlertLevel, FGuid InObjectGuid, int InTypeId)
```

Границы Ctags · строки 230–238

```
233 Записывает в JobGuid значение InJobGuid
234 Записывает в AlertLevel значение InAlertLevel
235 Записывает в ObjectGuid значение InObjectGuid
236 Записывает в TypeId значение InTypeId
237 Записывает в TextMessage значение IntPtr.Zero
```

<a id="sym-3145"></a>

## FAlertMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 242 · method

```
FAlertMessage( FGuid InJobGuid, EAlertLevel InAlertLevel, FGuid InObjectGuid, int InTypeId, String InTextMessage )
```

Границы Ctags · строки 242–250

```
245 Записывает в JobGuid значение InJobGuid
246 Записывает в AlertLevel значение InAlertLevel
247 Записывает в ObjectGuid значение InObjectGuid
248 Записывает в TypeId значение InTypeId
249 Записывает в TextMessage значение FStringMarshaler.MarshalManagedToNative(InTextMessage)
```

<a id="sym-3146"></a>

## FTimingMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 272 · method

```
FTimingMessage()
```

Границы Ctags · строки 272–275

```
274 Пустое тело функции.
```

<a id="sym-3147"></a>

## FTimingMessage

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 280 · method

```
FTimingMessage( EProgressionState NewState, int InThreadNum )
```

Границы Ctags · строки 280–285

```
283 Записывает в State значение NewState
284 Записывает в ThreadNum значение InThreadNum
```

<a id="sym-3148"></a>

## FTaskRequestResponse

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 310 · method

```
FTaskRequestResponse()
```

Границы Ctags · строки 310–313

```
312 Пустое тело функции.
```

<a id="sym-3149"></a>

## FTaskRequestResponse

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 318 · method

```
FTaskRequestResponse( ETaskRequestResponseType NewResponseType )
```

Границы Ctags · строки 318–322

```
321 Записывает в ResponseType значение NewResponseType
```

<a id="sym-3150"></a>

## FJobSpecification

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 338 · method

```
FJobSpecification()
```

Границы Ctags · строки 338–350

```
340 Записывает в ExecutableName значение null
341 Записывает в Parameters значение null
342 Записывает в Flags значение EJobTaskFlags.TASK_FLAG_USE_DEFAULTS
343 Записывает в RequiredDependencies значение null
344 Записывает в RequiredDependencyCount значение 0
345 Записывает в OptionalDependencies значение null
346 Записывает в OptionalDependencyCount значение 0
347 Записывает в DescriptionKeys значение null
348 Записывает в DescriptionValues значение null
349 Записывает в DescriptionCount значение 0
```

<a id="sym-3151"></a>

## FJobSpecification

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 355 · method

```
FJobSpecification(String JobExecutableName, String JobParameters, EJobTaskFlags JobFlags)
```

Границы Ctags · строки 355–367

```
357 Записывает в ExecutableName значение JobExecutableName
358 Записывает в Parameters значение JobParameters
359 Записывает в Flags значение JobFlags
360 Записывает в RequiredDependencies значение null
361 Записывает в RequiredDependencyCount значение 0
362 Записывает в OptionalDependencies значение null
363 Записывает в OptionalDependencyCount значение 0
364 Записывает в DescriptionKeys значение null
365 Записывает в DescriptionValues значение null
366 Записывает в DescriptionCount значение 0
```

<a id="sym-3152"></a>

## AddDependencies

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 379 · method

```
AddDependencies(String[] NewRequiredDependencies, UInt32 NewRequiredDependencyCount, String[] NewOptionalDependencies, UInt32 NewOptionalDependencyCount)
```

AST · строки 379–385

```
381 Записывает в RequiredDependencies значение NewRequiredDependencies
382 Записывает в RequiredDependencyCount значение NewRequiredDependencyCount
383 Записывает в OptionalDependencies значение NewOptionalDependencies
384 Записывает в OptionalDependencyCount значение NewOptionalDependencyCount
```

<a id="sym-3153"></a>

## AddDescription

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 387 · method

```
AddDescription(String[] NewDescriptionKeys, String[] NewDescriptionValues, UInt32 NewDescriptionCount )
```

AST · строки 387–392

```
389 Записывает в DescriptionKeys значение NewDescriptionKeys
390 Записывает в DescriptionValues значение NewDescriptionValues
391 Записывает в DescriptionCount значение NewDescriptionCount
```

<a id="sym-3154"></a>

## FTaskSpecification

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 438 · method

```
FTaskSpecification(FGuid TaskTaskGuid, String TaskParameters, EJobTaskFlags TaskFlags)
```

Границы Ctags · строки 438–446

```
441 Записывает в TaskGuid значение TaskTaskGuid
442 Записывает в Parameters значение TaskParameters
443 Записывает в Flags значение TaskFlags
444 Записывает в Dependencies значение null
445 Записывает в DependencyCount значение 0
```

<a id="sym-3155"></a>

## AddDependencies

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 456 · method

```
AddDependencies(String[] NewDependencies, UInt32 NewDependencyCount )
```

AST · строки 456–460

```
458 Записывает в Dependencies значение NewDependencies
459 Записывает в DependencyCount значение NewDependencyCount
```

<a id="sym-3156"></a>

## FTaskSpecificationMarshalHelper

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 482 · method

```
FTaskSpecificationMarshalHelper()
```

Границы Ctags · строки 482–485

```
484 Пустое тело функции.
```

<a id="sym-3157"></a>

## FJobState

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 503 · method

```
FJobState()
```

Границы Ctags · строки 503–506

```
505 Пустое тело функции.
```

<a id="sym-3158"></a>

## FJobState

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 511 · method

```
FJobState(FGuid NewJobGuid, EJobTaskState NewJobState)
```

Границы Ctags · строки 511–519

```
514 Записывает в JobGuid значение NewJobGuid
515 Записывает в JobState значение NewJobState
516 Записывает в JobMessage значение IntPtr.Zero
517 Записывает в JobExitCode значение 0
518 Записывает в JobRunningTime значение 0.0
```

<a id="sym-3159"></a>

## FTaskState

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 542 · method

```
FTaskState()
```

Границы Ctags · строки 542–545

```
544 Пустое тело функции.
```

<a id="sym-3160"></a>

## FTaskState

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 550 · method

```
FTaskState(FGuid NewTaskGuid, EJobTaskState NewTaskState)
```

Границы Ctags · строки 550–558

```
553 Записывает в TaskGuid значение NewTaskGuid
554 Записывает в TaskState значение NewTaskState
555 Записывает в TaskMessage значение IntPtr.Zero
556 Записывает в TaskExitCode значение 0
557 Записывает в TaskRunningTime значение 0.0
```

<a id="sym-3161"></a>

## ReaderWriterDictionary

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 589 · method

```
ReaderWriterDictionary()
```

Границы Ctags · строки 589–593

```
591 Записывает в AccessLock значение new ReaderWriterLock()
592 Записывает в ProtectedDictionary значение new Dictionary<TKey, TValue>()
```

<a id="sym-3162"></a>

## Add

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 598 · method

```
Add(TKey Key, TValue Value)
```

AST · строки 598–610

```
601 Вызывает AccessLock.AcquireWriterLock(Timeout.Infinite)
602 Защищённый блок — try
604   Вызывает ProtectedDictionary.Add(Key, Value)
606 finally
608   Вызывает AccessLock.ReleaseWriterLock()
```

<a id="sym-3163"></a>

## Remove

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 612 · method

```
Remove(TKey Key)
```

AST · строки 612–626

```
615 Вызывает AccessLock.AcquireWriterLock(Timeout.Infinite)
616 Объявляет — bool ReturnValue = false;
617 Защищённый блок — try
619   Записывает в ReturnValue значение ProtectedDictionary.Remove(Key)
621 finally
623   Вызывает AccessLock.ReleaseWriterLock()
625 Возвращает ReturnValue
```

<a id="sym-3164"></a>

## Clear

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 628 · method

```
Clear()
```

AST · строки 628–640

```
631 Вызывает AccessLock.AcquireWriterLock(Timeout.Infinite)
632 Защищённый блок — try
634   Вызывает ProtectedDictionary.Clear()
636 finally
638   Вызывает AccessLock.ReleaseWriterLock()
```

<a id="sym-3165"></a>

## TryGetValue

Source/Editor/SwarmInterface/DotNET/Util.cs, строка 642 · method

```
TryGetValue(TKey Key, out TValue Value)
```

AST · строки 642–656

```
645 Вызывает AccessLock.AcquireReaderLock(Timeout.Infinite)
646 Объявляет — bool ReturnValue = false;
647 Защищённый блок — try
649   Записывает в ReturnValue значение ProtectedDictionary.TryGetValue(Key, out Value)
651 finally
653   Вызывает AccessLock.ReleaseReaderLock()
655 Возвращает ReturnValue
```

<a id="sym-3166"></a>

## SwarmInterface

Source/Editor/SwarmInterface/SwarmInterface.Build.cs, строка 9 · method

```
SwarmInterface(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 9–55

```
11 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", } )
18 Объявляет — bool bHasSwarm = false;
19 Если Target.Platform == UnrealTargetPlatform.Mac || Target.Platform == UnrealTargetPlatform.Linux
21   Вызывает PrivateIncludePathModuleNames.Add("MessagingCommon")
23   Вызывает PublicDependencyModuleNames.Add("Sockets")
24   Вызывает PublicDependencyModuleNames.Add("Networking")
25   Записывает в bHasSwarm значение true
27 Иначе
27   Если Target.Platform == UnrealTargetPlatform.Win64 && Target.Architecture != UnrealArch.Arm64
29     Объявляет — string NetFxSdkDir = Target.WindowsPlatform.NetFxSdkDir;
30     Если NetFxSdkDir == null
32       Выбрасывает исключение — throw new BuildException("Could not find NetFxSDK install dir; this will prevent SwarmInterface from installing.  Install a version of .NET Framework SDK at 4.6.0 or higher.");
35     Записывает в ExtraRootPath значение ("NetFxSdk", NetFxSdkDir)
37     Объявляет — string ArchFolder = Target.WindowsPlatform.Architecture.WindowsLibDir;
39     Вызывает PrivateIncludePaths.Add(Path.Combine(NetFxSdkDir, "include", "um"))
40     Вызывает PublicSystemLibraryPaths.Add(Path.Combine(NetFxSdkDir, "lib", "um", ArchFolder))
41     Записывает в bHasSwarm значение true
44 Если bHasSwarm
47   Вызывает RuntimeDependencies.Add("$(BinaryOutputDir)/AgentInterface.dll", "$(EngineDir)/Binaries/DotNET/AgentInterface.dll", StagedFileType.NonUFS)
50   Если File.Exists(Path.Combine(EngineDirectory, "Binaries", "DotNET", "AgentInterface.pdb"))
52     Вызывает RuntimeDependencies.Add("$(BinaryOutputDir)/AgentInterface.pdb", "$(EngineDir)/Binaries/DotNET/AgentInterface.pdb", StagedFileType.DebugNonUFS)
```

<a id="sym-3167"></a>

## TextureEditor

Source/Editor/TextureEditor/TextureEditor.Build.cs, строка 8 · method

```
TextureEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–47

```
10 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", "WorkspaceMenuStructure" } )
17 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "Settings", } )
23 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ImageCore", "InputCore", "Engine", "Projects", "RenderCore", "RHI", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "PropertyEditor", "EditorWidgets", "MediaAssets", "DerivedDataCache", "DesktopPlatform", "DeveloperToolSettings", "TextureCompressor", "TextureBuildUtilities" } )
```

<a id="sym-3168"></a>

## ToolMenusEditor

Source/Editor/ToolMenusEditor/ToolMenusEditor.Build.cs, строка 8 · method

```
ToolMenusEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–36

```
10 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ToolMenus", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Slate", "SlateCore", "EditorFramework", "UnrealEd", "InputCore", } )
27 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry" })
32 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry" })
```

<a id="sym-3169"></a>

## TurnkeySupport

Source/Editor/TurnkeySupport/TurnkeySupport.Build.cs, строка 8 · method

```
TurnkeySupport(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–60

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "ApplicationCore", "DeveloperToolSettings", "EngineSettings", "InputCore", "RHI", "RenderCore", "Slate", "SlateCore", "TargetPlatform", "DesktopPlatform", "MessageLog", "Projects", "ToolMenus", "LauncherServices", "SourceControl", "TurnkeyIO", "Analytics", } )
34 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "DerivedDataCache", } )
40 Если Target.bCompileAgainstEditor
42   Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "UnrealEd", "UATHelper", "SettingsEditor", "Zen", } )
50   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "GameProjectGeneration", "ProjectTargetPlatformEditor", "LevelEditor", "Settings", "MainFrame", } )
```

<a id="sym-3170"></a>

## UATHelper

Source/Editor/UATHelper/UATHelper.Build.cs, строка 8 · method

```
UATHelper(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–32

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Slate", "SlateCore", "GameProjectGeneration", "EditorFramework", "UnrealEd", "Analytics", "OutputLog", "Json" } )
27 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "MessageLog", } )
```

<a id="sym-3171"></a>

## UMGEditor

Source/Editor/UMGEditor/UMGEditor.Build.cs, строка 8 · method

```
UMGEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–81

```
10 Записывает в OverridePackageType значение PackageOverrideType.EngineDeveloper
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "FieldNotification", "SequencerCore", "Sequencer", })
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AssetRegistry", "ClassViewer", "Core", "CoreUObject", "ContentBrowser", "ContentBrowserData", "ApplicationCore", "InputCore", "Engine", "AssetTools", "EditorConfig", "EditorSubsystem", "EditorFramework", "InteractiveToolsFramework", "UnrealEd", // for Asset Editor Subsystem "KismetWidgets", "EditorWidgets", "KismetCompiler", "BlueprintGraph", "Blutility", "GraphEditor", "Kismet", // for FWorkflowCentricApplication "Projects", "PropertyPath", "PropertyEditor", "UMG", "EditorStyle", "Slate", "SlateCore", "SlateRHIRenderer", "StructViewer", "StructUtilsEditor", "StatusBar", "MessageLog", "MovieScene", "MovieSceneTools", "MovieSceneTracks", "DetailCustomizations", "Settings", "RenderCore", "TargetPlatform", "TimeManagement", "GameProjectGeneration", "PropertyPath", "ToolMenus", "SlateReflector", "DeveloperSettings", "ImageWrapper", "ToolWidgets", "WorkspaceMenuStructure" } )
77 Вызывает CircularlyReferencedDependentModules.AddRange( [ "Blutility", ])
```

<a id="sym-3172"></a>

## UndoHistoryEditor

Source/Editor/UndoHistoryEditor/UndoHistoryEditor.Build.cs, строка 8 · method

```
UndoHistoryEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–30

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Warning
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core" } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "InputCore", "Slate", "SlateCore", "ToolWidgets", "UndoHistory", "UnrealEd", } )
```

<a id="sym-3173"></a>

## UniversalObjectLocatorEditor

Source/Editor/UniversalObjectLocatorEditor/UniversalObjectLocatorEditor.Build.cs, строка 8 · method

```
UniversalObjectLocatorEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–37

```
13 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "PropertyEditor", "SlateCore", } )
20 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "EditorWidgets", "Engine", "MessageLog", "PropertyEditor", "SceneOutliner", "Slate", "SlateCore", "InputCore", "Sequencer", "UniversalObjectLocator", "UnrealEd", } )
```

<a id="sym-3174"></a>

## UnrealEd

Source/Editor/UnrealEd/UnrealEd.Build.cs, строка 8 · method

```
UnrealEd(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–398

```
10 Записывает в bRequiresPlatformSDK значение true
12 Если !Target.bCompileAgainstEditor
14   Выбрасывает исключение — throw new BuildException("Unable to instantiate UnrealEd module for non-editor targets.");
17 Записывает в bEnableExceptions значение !Target.bUseAutoRTFMCompiler
19 Записывает в PrivatePCHHeaderFile значение "Private/UnrealEdPrivatePCH.h"
20 Записывает в SharedPCHHeaderFile значение "Public/UnrealEdSharedPCH.h"
22 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "StructViewer", "MainFrame", "TurnkeySupport", "MessagingCommon", "MovieSceneCapture", "PlacementMode", "Settings", "SettingsEditor", "ViewportSnapping", "SourceCodeAccess", "OutputLog", "PortalServices", "PhysicsAssetEditor", "Media", "VirtualTexturingEditor", "HotReload", "StaticMeshEditor", "WorkspaceMenuStructure", "LandscapeEditor", "Blutility", "SlateReflector", "PackagesDialog", "GraphEditor", "SourceControlWindows", } )
52 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "Core", "CoreUObject", "ApplicationCore", "DirectoryWatcher", "Documentation", "Engine", "Json", "Projects", "SandboxFile", "Slate", "SlateCore", "EditorFramework", "SourceControl", "UncontrolledChangelists", "UnrealEdMessages", "BlueprintGraph", "HTTP", "FunctionalTesting", "AutomationController", "Localization", "AudioEditor", "NetworkFileSystem", "UMG", "NavigationSystem", "MeshDescription", "StaticMeshDescription", "MeshBuilder", "MaterialShaderQualitySettings", "EditorSubsystem", "InteractiveToolsFramework", "TypedElementFramework", "TypedElementRuntime", "ToolMenusEditor", "StatusBar", "InterchangeCore", "InterchangeEngine", "DeveloperToolSettings", "SubobjectDataInterface", "SubobjectEditor", "PhysicsUtilities", "ToolWidgets", "AssetTools", "WidgetRegistration", "GameplayTasks", "TargetPlatform", "CommonMenuExtensions", } )
105 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AutoRTFM", "ImageCore", "AssetRegistry", "AssetTagsEditor", "BSPUtils", "LevelSequence", "AnimGraph", "AppFramework", "CinematicCamera", "CookMetadata", "CurveEditor", "DataLayerEditor", "DerivedDataCache", "Zen", "DesktopPlatform", "LauncherPlatform", "EngineSettings", "IESFile", "ImageWrapper", "ImageWriteQueue", "InputCore", "JsonObjectGraph", "LauncherServices", "MaterialEditor", "MessageLog", "PakFile", "PropertyEditor", "RawMesh", "MeshUtilitiesCommon", "SkeletalMeshUtilitiesCommon", "TextureUtilitiesCommon", "RenderCore", "RHI", "Sockets", "StatsViewer", "SwarmInterface", "TargetPlatform", "TargetDeviceServices", "EditorWidgets", "GraphEditor", "Kismet", "JsonUtilities", "Landscape", "MeshPaint", "Foliage", "FoliageEdit", "MaterialUtilities", "LocalizationService", "LevelEditor", "AddContentDialog", "GameProjectGeneration", "HierarchicalLODUtilities", "Analytics", "AnalyticsET", "PixelInspectorModule", "MovieScene", "MovieSceneTracks", "ViewportInteraction", "VREditor", "ClothingSystemEditor", "ClothingSystemRuntimeInterface", "ClothingSystemRuntimeCommon", "PakFileUtilities", "TimeManagement", "ScriptDisassembler", "ToolMenus", "FreeImage", "UATHelper", "IoStoreUtilities", "EditorInteractiveToolsFramework", "TraceLog", "TraceAnalysis", "TraceServices", "DeveloperSettings", "AnimationBlueprintLibrary", "MaterialBaking", "CookOnTheFly", "CookOnTheFlyNetServer", "Zen", "BuildSettings", "SubobjectEditor", "HeadMountedDisplay", "FieldNotification", "VirtualizationEditor", "GeometryCore", "UniversalObjectLocatorEditor", "Renderer", "AudioMixerCore", } )
199 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "FontEditor", "StaticMeshEditor", "TextureEditor", "UMGEditor", "ClassViewer", "StructViewer", "CollectionManager", "ContentBrowser", "CurveTableEditor", "DataTableEditor", "EditorSettingsViewer", "InputBindingSettingsViewer", "LandscapeEditor", "KismetCompiler", "DetailCustomizations", "ComponentVisualizers", "MainFrame", "TurnkeySupport", "PackagesDialog", "Persona", "PhysicsAssetEditor", "SettingsEditor", "StringTableEditor", "Blutility", "ScriptableEditorWidgets", "WorkspaceMenuStructure", "PlacementMode", "MeshUtilities", "MergeActors", "RenderResourceViewer", "ProjectSettingsViewer", "BehaviorTreeEditor", "ViewportSnapping", "GameplayTasksEditor", "UndoHistory", "SourceCodeAccess", "HotReload", "PortalProxies", "PortalServices", "OverlayEditor", "ClothPainter", "Media", "VirtualTexturingEditor", "WorldBookmark", "WorldPartitionEditor", "CSVtoSVG", "SourceControlWindowExtender", "AnimationSettings", "GameplayDebuggerEditor", "StructUtilsTestSuite" } )
255 Если Target.bBuildTargetDeveloperTools
257   Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "ProjectTargetPlatformEditor", } )
263   Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "SessionFrontend", "LegacyProjectLauncher", "DeviceManager", "ProjectTargetPlatformEditor", "PListEditor", "TraceInsights", } )
275 Вызывает CircularlyReferencedDependentModules.AddRange( new string[] { "Documentation", "GraphEditor", "Kismet", "AudioEditor", "LocalizationService", "ViewportInteraction", "VREditor", "MeshPaint", "PropertyEditor", "ToolMenusEditor", "ClothingSystemEditor", "MaterialShaderQualitySettings", "EditorInteractiveToolsFramework", "AddContentDialog", "AnimationBlueprintLibrary", "AutomationController", "CommonMenuExtensions", "CurveEditor", "HierarchicalLODUtilities", "MaterialUtilities", "StatsViewer", "SubobjectDataInterface", "LevelEditor", "LevelSequence", "MaterialEditor", "GameProjectGeneration", "DataLayerEditor", "VirtualizationEditor", "EditorWidgets", "WidgetRegistration", "StatusBar", "MeshBuilder", "UATHelper", "UncontrolledChangelists", "SubobjectEditor", "FoliageEdit", "UniversalObjectLocatorEditor", "MaterialBaking", "MovieSceneTracks", } )
321 Вызывает PublicIncludePaths.Add("Programs/UnrealLightmass/Public")
323 Вызывает PublicIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTagsEditor", "CollectionManager", "ContentBrowser", "MeshUtilities", "KismetCompiler", "GameplayTasks", "PropertyEditor", "ClassViewer", } )
338 Если Target.Platform == UnrealTargetPlatform.Win64
340   Вызывает PublicDependencyModuleNames.Add("AudioMixerXAudio2")
342   Вызывает PrivateDependencyModuleNames.Add("WindowsPlatformFeatures")
343   Вызывает PrivateDependencyModuleNames.Add("GameplayMediaEncoder")
345   Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "UEOgg", "Vorbis", "VorbisFile", "DX11Audio" )
353 Вызывает AddEngineThirdPartyPrivateStaticDependencies(Target, "FBX", "FreeType2" )
358 Вызывает SetupModulePhysicsSupport(Target)
361 Если Target.bCompileRecast
363   Вызывает PrivateDependencyModuleNames.Add("Navmesh")
364   Вызывает PublicDefinitions.Add("WITH_RECAST=1")
365   Если Target.bCompileNavmeshSegmentLinks
367     Вызывает PublicDefinitions.Add("WITH_NAVMESH_SEGMENT_LINKS=1")
370   Иначе
371     Вызывает PublicDefinitions.Add("WITH_NAVMESH_SEGMENT_LINKS=0")
374   Если Target.bCompileNavmeshClusterLinks
376     Вызывает PublicDefinitions.Add("WITH_NAVMESH_CLUSTER_LINKS=1")
379   Иначе
380     Вызывает PublicDefinitions.Add("WITH_NAVMESH_CLUSTER_LINKS=0")
384 Иначе
385   Вызывает PublicDefinitions.Add("WITH_RECAST=0")
386   Вызывает PublicDefinitions.Add("WITH_NAVMESH_CLUSTER_LINKS=0")
387   Вызывает PublicDefinitions.Add("WITH_NAVMESH_SEGMENT_LINKS=0")
390 Если Target.bWithLiveCoding
392   Вызывает PrivateIncludePathModuleNames.Add("LiveCoding")
397 Записывает в bDisableAutoRTFMInstrumentation значение false
```

<a id="sym-3175"></a>

## UnrealEdMessages

Source/Editor/UnrealEdMessages/UnrealEdMessages.Build.cs, строка 7 · method

```
UnrealEdMessages(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 7–20

```
9 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "CoreUObject", })
15 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", })
```

<a id="sym-3176"></a>

## UserAssetTagsEditor

Source/Editor/UserAssetTagsEditor/UserAssetTagsEditor.Build.cs, строка 8 · method

```
UserAssetTagsEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–57

```
10 Записывает в PCHUsage значение ModuleRules.PCHUsageMode.UseExplicitOrSharedPCHs
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "EditorWidgets", "UnrealEd", "DataHierarchyEditor" // ... add other public dependencies that you statically link with here ... } )
24 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "CoreUObject", "Engine", "Slate", "SlateCore", "EditorConfig", "ContentBrowser", "ContentBrowserData", "ToolMenus", "ToolWidgets", "AssetDefinition", "Slate", "SlateCore", "AdvancedPreviewScene", "InputCore", "ApplicationCore", "Kismet", "DeveloperSettings", "AssetTools" // ... add private dependencies that you statically link with here ... } )
50 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PropertyEditor" // ... add any modules that your module loads dynamically here ... } )
```

<a id="sym-3177"></a>

## VREditor

Source/Editor/VREditor/VREditor.Build.cs, строка 8 · method

```
VREditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–53

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AppFramework", "Core", "CoreUObject", "ApplicationCore", "Engine", "InputCore", "Slate", "SlateCore", "RenderCore", "EditorFramework", "UnrealEd", "UMG", "LevelEditor", "HeadMountedDisplay", "Analytics", "LevelSequence", "Sequencer", "Projects", "ToolMenus", } )
34 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "ViewportInteraction", "HeadMountedDisplay" } )
41 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetTools", "PlacementMode", } )
48 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "PlacementMode" } )
```

<a id="sym-3178"></a>

## ViewportInteraction

Source/Editor/ViewportInteraction/ViewportInteraction.Build.cs, строка 10 · method

```
ViewportInteraction(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 10–32

```
12 Вызывает PublicDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "Engine", "InputCore", "EditorFramework", "UnrealEd", "Slate", "SlateCore", "RenderCore", "RHI" } )
27 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "LevelEditor" } )
```

<a id="sym-3179"></a>

## ViewportSnapping

Source/Editor/ViewportSnapping/ViewportSnapping.Build.cs, строка 8 · method

```
ViewportSnapping(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–27

```
10 Вызывает PrivateIncludePathModuleNames.Add("UnrealEd")
12 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", // "RenderCore", // "RHI", } )
```

<a id="sym-3180"></a>

## VirtualTexturingEditor

Source/Editor/VirtualTexturingEditor/VirtualTexturingEditor.Build.cs, строка 8 · method

```
VirtualTexturingEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–37

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "AssetDefinition", "AppFramework", "AssetRegistry", "ContentBrowser", "Core", "CoreUObject", "EditorFramework", "EditorWidgets", "Engine", "InputCore", "Landscape", "MaterialEditor", "PlacementMode", "PropertyEditor", "RenderCore", "Renderer", "RHI", "Slate", "SlateCore", "ToolMenus", "UnrealEd", } )
36 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-3181"></a>

## VirtualizationEditor

Source/Editor/VirtualizationEditor/VirtualizationEditor.Build.cs, строка 8 · method

```
VirtualizationEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–35

```
11 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
13 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ContentBrowserData", "Core", "CoreUObject", "Engine", "UnrealEd", "ToolMenus", "SourceControl", "Slate", "SlateCore", "Virtualization" })
28 Вызывает PrivateIncludePathModuleNames.AddRange ( new string[] { "WorkspaceMenuStructure", } )
```

<a id="sym-3182"></a>

## WorkspaceMenuStructure

Source/Editor/WorkspaceMenuStructure/WorkspaceMenuStructure.Build.cs, строка 8 · method

```
WorkspaceMenuStructure(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–22

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "SlateCore", "Slate" } )
18 Если Target.bCompileAgainstEditor
20   Вызывает PublicDependencyModuleNames.Add("EditorStyle")
```

<a id="sym-3183"></a>

## WorldBookmark

Source/Editor/WorldBookmark/WorldBookmark.Build.cs, строка 8 · method

```
WorldBookmark(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–41

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AssetDefinition", "AssetRegistry", "AssetTools", "ContentBrowser", "ContentBrowserData", "Core", "CoreUObject", "DeveloperSettings", "EditorSubsystem", "EditorConfig", "Engine", "InputCore", "Json", "JsonUtilities", "LevelEditor", "Projects", "PropertyEditor", "SceneOutliner", "SourceControl", "Slate", "SlateCore", "ToolMenus", "ToolWidgets", "UncontrolledChangelists", "UnrealEd", "WorkspaceMenuStructure" } )
```

<a id="sym-3184"></a>

## WorldBrowser

Source/Editor/WorldBrowser/WorldBrowser.Build.cs, строка 8 · method

```
WorldBrowser(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–70

```
10 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "MeshUtilities", "MeshMergeUtilities", } )
19 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "AppFramework", "Core", "CoreUObject", "EditorConfig", "RenderCore", "ImageCore", "InputCore", "Engine", "Landscape", "Slate", "SlateCore", "EditorWidgets", "ToolWidgets", "EditorFramework", "UnrealEd", "GraphEditor", "LevelEditor", "PropertyEditor", "DesktopPlatform", "MainFrame", "SourceControl", "SourceControlWindows", "MeshDescription", "StaticMeshDescription", "NewLevelDialog", "LandscapeEditor", "FoliageEdit", "ImageWrapper", "Foliage", "MaterialUtilities", "RHI", "Json", "ToolMenus", "TypedElementRuntime", "TypedElementFramework", } )
60 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetRegistry", "AssetTools", "SceneOutliner", "MeshUtilities", "ContentBrowser", "MeshMergeUtilities", } )
```

<a id="sym-3185"></a>

## WorldPartitionEditor

Source/Editor/WorldPartitionEditor/WorldPartitionEditor.Build.cs, строка 8 · method

```
WorldPartitionEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–60

```
10 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "ApplicationCore", "CommonMenuExtensions", "ContentBrowser", "ContentBrowserData", "Core", "CoreUObject", "DataLayerEditor", "DeveloperSettings", "EditorFramework", "EditorSubsystem", "EditorWidgets", "Engine", "ImageCore", "InputCore", "Json", "LevelEditor", "MainFrame", "PropertyEditor", "SceneOutliner", "Slate", "SlateCore", "RenderCore", "Renderer", "RHI", "ToolMenus", "UnrealEd", "WorldBrowser" } )
42 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "AssetTools", } )
48 Вызывает PrivateIncludePathModuleNames.AddRange ( new string[] { "WorkspaceMenuStructure", } )
56 Вызывает PrivateIncludePaths.AddRange( new string[] { } )
```

<a id="sym-3186"></a>

## ZenEditor

Source/Editor/ZenEditor/ZenEditor.Build.cs, строка 8 · method

```
ZenEditor(ReadOnlyTargetRules Target)
```

Границы Ctags · строки 8–44

```
11 Вызывает PrivateDependencyModuleNames.AddRange( new string[] { "Core", "CoreUObject", "DerivedDataCache", "DerivedDataWidgets", "EditorFramework", "EditorSubsystem", "Engine", "InputCore", "MessageLog", "OutputLog", "Slate", "SlateCore", "StorageServerWidgets", "ToolMenus", "ToolWidgets", "UATHelper", "UnrealEd", "WorkspaceMenuStructure", "Zen" })
34 Вызывает DynamicallyLoadedModuleNames.AddRange( new string[] { "MainFrame", })
40 Вызывает PrivateIncludePathModuleNames.AddRange( new string[] { })
43 Записывает в CppCompileWarningSettings.UnsafeTypeCastWarningLevel значение WarningLevel.Error
```

<a id="sym-3187"></a>

## ShellOutputCallbackType

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 20 · method

```
ShellOutputCallbackType(object Data, string Message)
```

Явное объявление · строки 20–20

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3188"></a>

## OptimalADB

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 109 · method

```
OptimalADB(string ADBExecutable = "", int inPort = DefaultPort)
```

Границы Ctags · строки 109–113

```
111 Записывает в Executable значение (ADBExecutable != "") ? ADBExecutable : Environment.ExpandEnvironmentVariables("%ANDROID_HOME%/platform-tools/adb" + (OperatingSystem.IsWindows() ? ".exe" : ""))
112 Записывает в Port значение inPort
```

<a id="sym-3189"></a>

## ~OptimalADB

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 115 · method

```
~OptimalADB()
```

Границы Ctags · строки 115–118

```
117 Вызывает CloseConnection()
```

<a id="sym-3190"></a>

## OpenConnection

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 120 · method

```
OpenConnection()
```

AST · строки 120–152

```
122 Если ClientSocket != null
124   Возвращает true
128 Защищённый блок — try
130   Объявляет — IPAddress ipAddr = IPAddress.Parse("127.0.0.1");
131   Объявляет — IPEndPoint localEndPoint = new IPEndPoint(ipAddr, Port);
134   Записывает в ClientSocket значение new Socket(ipAddr.AddressFamily, SocketType.Stream, ProtocolType.Tcp)
135   Вызывает ClientSocket.Connect(localEndPoint)
137   Обработчик исключения — catch (Exception)
140     Объявляет — IProcessResult Result = CommandUtils.Run(Executable, "start-server", null, CommandUtils.ERunOptions.NoLoggingOfRunCommand);
141     Если Result.ExitCode != 0
143       Вызывает Logger.LogError("Unable to execute adb to start adb server")
144       Возвращает false
148     Возвращает OpenConnection()
151 Возвращает true
```

<a id="sym-3191"></a>

## CloseConnection

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 154 · method

```
CloseConnection()
```

AST · строки 154–177

```
156 Если ClientSocket != null
158   Защищённый блок — try
160     Вызывает ClientSocket.Shutdown(SocketShutdown.Both)
161     Вызывает ClientSocket.Close()
163     Обработчик исключения — catch (SocketException se)
165       Вызывает Logger.LogWarning("SocketException: {Arg0}", se.ToString())
167     Обработчик исключения — catch (Exception e)
169       Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
171   finally
173     Вызывает ClientSocket.Dispose()
175   Записывает в ClientSocket значение null
```

<a id="sym-3192"></a>

## sendData

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 179 · method

```
sendData(string Data)
```

AST · строки 179–190

```
181 Если !OpenConnection()
183   Возвращает false
186 Объявляет — byte[] buffer = Encoding.UTF8.GetBytes(Data.Length.ToString("X4") + Data);
187 Объявляет — int sentBytes = ClientSocket.Send(buffer);
189 Возвращает true
```

<a id="sym-3193"></a>

## receiveData

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 192 · method

```
receiveData(out string Output, bool bOnce = false)
```

AST · строки 192–310

```
194 Записывает в Output значение ""
196 Если ClientSocket == null
198   Возвращает false
201 Объявляет — byte[] buffer = new byte[65536];
203 Объявляет — int bytesRecv = ClientSocket.Receive(buffer);
204 Объявляет — string WorkBuffer = Encoding.UTF8.GetString(buffer, 0, bytesRecv);
206 Если WorkBuffer.Length >= 4
208   Если WorkBuffer.Substring(0, 4) == "OKAY"
210     Записывает в WorkBuffer значение WorkBuffer.Substring(4)
211     Если bOnce
213       Цикл с условием — while (ClientSocket.Available > 0)
215         Записывает в bytesRecv значение ClientSocket.Receive(buffer)
216         Обновляет WorkBuffer операцией += с Encoding.UTF8.GetString(buffer, 0, bytesRecv)
218       Обновляет Output операцией += с WorkBuffer
219       Возвращает true
221     Объявляет — int remaining = 0;
222     Цикл с условием — while (true)
224       Цикл с условием — while (ClientSocket.Available > 0 || WorkBuffer.Length < 4)
226         Записывает в bytesRecv значение ClientSocket.Receive(buffer)
227         Обновляет WorkBuffer операцией += с Encoding.UTF8.GetString(buffer, 0, bytesRecv)
229       Если WorkBuffer.Length >= 4
231         Если WorkBuffer.Substring(0, 4) == "OKAY"
233           Записывает в WorkBuffer значение WorkBuffer.Substring(4)
234           Переходит к следующей итерации — continue;
236         Защищённый блок — try
238           Записывает в remaining значение int.Parse(WorkBuffer.Substring(0, 4), System.Globalization.NumberStyles.HexNumber)
239           Записывает в WorkBuffer значение WorkBuffer.Substring(4)
240           Обновляет remaining операцией -= с WorkBuffer.Length
242           Обработчик исключения — catch (Exception)
244             Цикл с условием — while (ClientSocket.Available > 0)
246               Записывает в bytesRecv значение ClientSocket.Receive(buffer)
247               Обновляет WorkBuffer операцией += с Encoding.UTF8.GetString(buffer, 0, bytesRecv)
249             Записывает в Output значение WorkBuffer
250             Возвращает true
252         Выходит из ближайшего цикла или switch — break;
255     Цикл с условием — while (remaining > 0)
257       Записывает в bytesRecv значение ClientSocket.Receive(buffer)
258       Обновляет WorkBuffer операцией += с Encoding.UTF8.GetString(buffer, 0, bytesRecv)
259       Обновляет remaining операцией -= с bytesRecv
261     Записывает в Output значение WorkBuffer
262     Возвращает true
264   Иначе
264     Если WorkBuffer.Substring(0, 4) == "FAIL"
266       Записывает в WorkBuffer значение WorkBuffer.Substring(4)
267       Объявляет — int remaining = 0;
268       Цикл с условием — while (true)
270         Цикл с условием — while (ClientSocket.Available > 0 || WorkBuffer.Length < 4)
272           Записывает в bytesRecv значение ClientSocket.Receive(buffer)
273           Обновляет WorkBuffer операцией += с Encoding.UTF8.GetString(buffer, 0, bytesRecv)
275         Если WorkBuffer.Length >= 4
277           Защищённый блок — try
279             Записывает в remaining значение int.Parse(WorkBuffer.Substring(0, 4), System.Globalization.NumberStyles.HexNumber)
280             Записывает в WorkBuffer значение WorkBuffer.Substring(4)
281             Обновляет remaining операцией -= с WorkBuffer.Length
283             Обработчик исключения — catch (Exception)
285               Цикл с условием — while (ClientSocket.Available > 0)
287                 Записывает в bytesRecv значение ClientSocket.Receive(buffer)
288                 Обновляет WorkBuffer операцией += с Encoding.UTF8.GetString(buffer, 0, bytesRecv)
290               Записывает в Output значение WorkBuffer
291               Возвращает false
293           Выходит из ближайшего цикла или switch — break;
296       Цикл с условием — while (remaining > 0)
298         Записывает в bytesRecv значение ClientSocket.Receive(buffer)
299         Обновляет WorkBuffer операцией += с Encoding.UTF8.GetString(buffer, 0, bytesRecv)
300         Обновляет remaining операцией -= с bytesRecv
302       Записывает в Output значение WorkBuffer
303       Возвращает false
308 Записывает в Output значение WorkBuffer
309 Возвращает false
```

<a id="sym-3194"></a>

## execute

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 312 · method

```
execute(string Command, out string Output, bool bOnce = false)
```

AST · строки 312–322

```
314 Объявляет — bool Result = true;
315 Записывает в Output значение ""
317 Если sendData(Command)
319   Записывает в Result значение receiveData(out Output, bOnce)
321 Возвращает Result
```

<a id="sym-3195"></a>

## executeDevice

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 324 · method

```
executeDevice(string Device, string Command, out string Output, bool bOnce = false)
```

AST · строки 324–331

```
326 Если !execute("host:transport" + (Device == "" ? "-any" : ":" + Device), out Output, true)
328   Возвращает false
330 Возвращает execute(Command, out Output, bOnce)
```

<a id="sym-3196"></a>

## GetVersion

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 333 · method

```
GetVersion()
```

AST · строки 333–339

```
335 Объявляет — string Result;
336 Вызывает execute("host:version", out Result)
337 Вызывает CloseConnection()
338 Возвращает Result
```

<a id="sym-3197"></a>

## GetDevices

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 341 · method

```
GetDevices()
```

AST · строки 341–347

```
343 Объявляет — string Result;
344 Вызывает execute("host:devices", out Result)
345 Вызывает CloseConnection()
346 Возвращает Result
```

<a id="sym-3198"></a>

## GetFeatures

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 349 · method

```
GetFeatures(string Device)
```

AST · строки 349–356

```
351 Объявляет — string Result;
353 Вызывает executeDevice(Device, "host:features", out Result)
354 Вызывает CloseConnection()
355 Возвращает Result
```

<a id="sym-3199"></a>

## shellEscape

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 358 · method

```
shellEscape(string source)
```

AST · строки 358–362

```
361 Возвращает "'" + source.Replace("'", "'\\''") + "'"
```

<a id="sym-3200"></a>

## Shell

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 364 · method

```
Shell(string Device, string Command, int Timeout = 0, ShellOutputCallbackType OutputCallback = null, object OutputCallbackData = null)
```

AST · строки 364–496

```
366 Объявляет — string Result = "FAIL";
368 Если Device != LastShellDevice
370   Записывает в LastShellFeatures значение GetFeatures(Device)
371   Записывает в LastShellDevice значение Device
374 Если !execute("host:transport" + (Device == "" ? "-any" : ":" + Device), out Result, true)
376   Вызывает CloseConnection()
377   Возвращает Result
380 Объявляет — bool bUseShellv2 = LastShellFeatures.Contains("shell_v2");
381 Объявляет — string ShellCommand = string.Format("shell{0}:{1}", bUseShellv2 ? ",v2" : "", Command);
383 Записывает в Result значение "FAIL"
384 Защищённый блок — try
386   Если !sendData(ShellCommand)
388     Вызывает CloseConnection()
389     Возвращает Result
392   Объявляет — byte[] buffer = new byte[65536];
393   Записывает в Result значение ""
395   Цикл с условием — while (Result.Length < 4)
397     Объявляет — int bytesRecv = ClientSocket.Receive(buffer, 4, SocketFlags.None);
398     Обновляет Result операцией += с Encoding.UTF8.GetString(buffer, 0, bytesRecv)
400   Если Result.Substring(0, 4) != "OKAY"
402     Вызывает CloseConnection()
403     Возвращает Result
405   Записывает в Result значение ""
406   Объявляет — string EncodedData = "";
408   Если bUseShellv2
410     Объявляет — bool bExit = false;
411     Цикл с условием — while (!bExit)
413       Если Timeout > 0 && !ClientSocket.Poll(Timeout * 1000, SelectMode.SelectRead)
415         Если OutputCallback != null
417           Записывает в Result значение "TIMEOUT"
419         Выходит из ближайшего цикла или switch — break;
421       Объявляет — int bytesRecv = ClientSocket.Receive(buffer, kHeaderSize, SocketFlags.None);
422       Если bytesRecv <= 0
424         Выходит из ближайшего цикла или switch — break;
427       Объявляет — int id = buffer[0];
428       Объявляет — int length = buffer[1] + (buffer[2] << 8) + (buffer[3] << 16) + (buffer[4] << 24);
430       Цикл с условием — while (length > 0)
432         Объявляет — int request = length < buffer.Length ? length : buffer.Length;
433         Записывает в bytesRecv значение ClientSocket.Receive(buffer, request, SocketFlags.None)
434         Обновляет length операцией -= с bytesRecv
436         Выбор ветви — switch (id)
437           Операция — { case kIdStdOut: EncodedData = Encoding.UTF8.GetString(buffer, 0, bytesRecv); Result += EncodedData; if (OutputCallback != null && !OutputCallback(OutputCallbackData, EncodedData)) { bExit = true; break; } break; case kIdStdErr: EncodedData = Encoding.UTF8.GetString(buffer, 0, bytesRecv); Result += EncodedData; if (OutputCallback != null && !OutputCallback(OutputCallbackData, EncodedData)) { bExit = true; break; } break; case kIdExit: // exit code is buffer[0] bExit = true; break; }
463     Вызывает CloseConnection()
464     Возвращает Result
467   Цикл с условием — while (true)
469     Если Timeout > 0 && !ClientSocket.Poll(Timeout * 1000, SelectMode.SelectRead)
471       Если OutputCallback != null
473         Записывает в Result значение "TIMEOUT"
475       Выходит из ближайшего цикла или switch — break;
477     Объявляет — int bytesRecv = ClientSocket.Receive(buffer);
478     Если bytesRecv <= 0
480       Выходит из ближайшего цикла или switch — break;
482     Записывает в EncodedData значение Encoding.UTF8.GetString(buffer, 0, bytesRecv)
483     Обновляет Result операцией += с EncodedData
484     Если OutputCallback != null && !OutputCallback(OutputCallbackData, EncodedData)
486       Выходит из ближайшего цикла или switch — break;
490   Обработчик исключения — catch (SocketException)
494 Вызывает CloseConnection()
495 Возвращает Result
```

<a id="sym-3201"></a>

## ListForward

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 498 · method

```
ListForward(string Device)
```

AST · строки 498–505

```
500 Объявляет — string Result;
502 Вызывает executeDevice(Device, "host:list-forward", out Result)
503 Вызывает CloseConnection()
504 Возвращает Result
```

<a id="sym-3202"></a>

## AddForward

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 507 · method

```
AddForward(string Device, string Local, string Remote)
```

AST · строки 507–514

```
509 Объявляет — string Result;
511 Вызывает executeDevice(Device, "host:forward:" + Local + ";" + Remote, out Result)
512 Вызывает CloseConnection()
513 Возвращает Result
```

<a id="sym-3203"></a>

## RemoveForward

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 516 · method

```
RemoveForward(string Device, string Local)
```

AST · строки 516–523

```
518 Объявляет — string Result;
520 Вызывает executeDevice(Device, "host:killforward:" + Local, out Result, true)
521 Вызывает CloseConnection()
522 Возвращает Result
```

<a id="sym-3204"></a>

## GetAdbCommandLine

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 526 · method

```
GetAdbCommandLine(string SerialNumber, string Args)
```

AST · строки 526–534

```
528 Если string.IsNullOrEmpty(SerialNumber) == false
530   Записывает в SerialNumber значение "-s " + SerialNumber
533 Возвращает string.Format("{0} {1}", SerialNumber, Args)
```

<a id="sym-3205"></a>

## ADBSpewFilter

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 538 · method

```
ADBSpewFilter(string Message)
```

AST · строки 538–557

```
540 Если Message.StartsWith("[") && Message.Contains("%]")
542   Объявляет — int LastIndex = Message.IndexOf(":");
543   Записывает в LastIndex значение LastIndex == -1 ? Message.Length : LastIndex
545   Если Message.Length > 7
547     Объявляет — string Filename = Message.Substring(7, LastIndex - 7);
548     Если Filename == LastSpewFilename
550       Возвращает null
552     Записывает в LastSpewFilename значение Filename
554   Возвращает Message
556 Возвращает Message
```

<a id="sym-3206"></a>

## RunAdbCommand

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 559 · method

```
RunAdbCommand(string SerialNumber, string Args, string Input = null, CommandUtils.ERunOptions Options = CommandUtils.ERunOptions.NoLoggingOfRunCommand, bool bShouldLogCommand = false)
```

AST · строки 559–568

```
561 Объявляет — string AdbCommand = Environment.ExpandEnvironmentVariables("%ANDROID_HOME%/platform-tools/adb" + (OperatingSystem.IsWindows() ? ".exe" : ""));
562 Если Options.HasFlag(CommandUtils.ERunOptions.AllowSpew) || Options.HasFlag(CommandUtils.ERunOptions.SpewIsVerbose)
564   Записывает в LastSpewFilename значение ""
565   Возвращает CommandUtils.Run(AdbCommand, GetAdbCommandLine(SerialNumber, Args), Input, Options, SpewFilterCallback: new ProcessResult.SpewFilterCallbackType(ADBSpewFilter))
567 Возвращает CommandUtils.Run(AdbCommand, GetAdbCommandLine(SerialNumber, Args), Input, Options)
```

<a id="sym-3207"></a>

## GetConnectedDevices

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 570 · method

```
GetConnectedDevices(out List<string> Devices)
```

AST · строки 570–599

```
572 Записывает в Devices значение new List<string>()
575 Объявляет — string Result = adb.GetDevices();
576 Если Result.Length > 0
578   Объявляет — string[] LogLines = Result.Split(new char[] { '\n', '\r' });
579   Цикл — for (int i = 0; i < LogLines.Length; ++i)
581     Объявляет — string[] DeviceLine = LogLines[i].Split(new char[] { '\t' });
583     Если DeviceLine.Length == 2
588       Если DeviceLine[1] == "device"
590         Вызывает Devices.Add("@" + DeviceLine[0])
593       Иначе
594         Вызывает Logger.LogWarning("Device attached but in bad state {Arg0}:{Arg1}", DeviceLine[0], DeviceLine[1])
```

<a id="sym-3208"></a>

## ForwardPort_FindOrAdd

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 602 · method

```
ForwardPort_FindOrAdd(string Device, int DevicePort)
```

AST · строки 602–650

```
604 Объявляет — int HostPort = -1;
607 Объявляет — string Result = adb.ListForward(Device);
608 Если Result.Length > 0
610   Объявляет — string[] LogLines = Result.Split(new char[] { '\n', '\r' });
611   Цикл — for (int i = 0; i < LogLines.Length; ++i)
613     Объявляет — string[] DeviceLine = LogLines[i].Split(new char[] { '\t', ' ' });
614     Если DeviceLine.Length == 3
616       Если DeviceLine[1].StartsWith("tcp:") && DeviceLine[2].StartsWith("tcp:")
618         Объявляет — int ListDevicePort = -1;
619         Если int.TryParse(DeviceLine[2].Substring(4), out ListDevicePort)
621           Если ListDevicePort == DevicePort
623             Если int.TryParse(DeviceLine[1].Substring(4), out HostPort)
625               Возвращает HostPort
635 Записывает в Result значение adb.AddForward(Device, "tcp:0", "tcp:" + DevicePort.ToString())
636 Если Result.Length > 0
638   Объявляет — string[] LogLines = Result.Split(new char[] { '\n', '\r' });
639   Цикл — for (int i = 0; i < LogLines.Length; ++i)
641     Если int.TryParse(LogLines[i], out HostPort)
643       Возвращает HostPort
649 Возвращает -1
```

<a id="sym-3209"></a>

## ForwardPort_Add

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 654 · method

```
ForwardPort_Add(string Device, int DevicePort)
```

AST · строки 654–699

```
656 Объявляет — int HostPort = -1;
659 Объявляет — string Result = adb.ListForward(Device);
660 Если Result.Length > 0
662   Объявляет — string[] LogLines = Result.Split(new char[] { '\n', '\r' });
663   Цикл — for (int i = 0; i < LogLines.Length; ++i)
665     Объявляет — string[] DeviceLine = LogLines[i].Split(new char[] { '\t', ' ' });
666     Если DeviceLine.Length == 3
668       Если DeviceLine[1].StartsWith("tcp:") && DeviceLine[2].StartsWith("tcp:")
670         Объявляет — int ListDevicePort = -1;
671         Если int.TryParse(DeviceLine[2].Substring(4), out ListDevicePort)
673           Если ListDevicePort == DevicePort
675             Вызывает adb.RemoveForward(Device, DeviceLine[1])
684 Записывает в Result значение adb.AddForward(Device, "tcp:0", "tcp:" + DevicePort.ToString())
685 Если Result.Length > 0
687   Объявляет — string[] LogLines = Result.Split(new char[] { '\n', '\r' });
688   Цикл — for (int i = 0; i < LogLines.Length; ++i)
690     Если int.TryParse(LogLines[i], out HostPort)
692       Возвращает HostPort
698 Возвращает -1
```

<a id="sym-3210"></a>

## ForwardPort_Remove

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 701 · method

```
ForwardPort_Remove(string Device, int HostPort)
```

AST · строки 701–705

```
704 Вызывает adb.RemoveForward(Device, "tcp:" + HostPort.ToString())
```

<a id="sym-3211"></a>

## ReversePort_Add

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 707 · method

```
ReversePort_Add(string Device, int DevicePort, int HostPort)
```

AST · строки 707–712

```
710 Объявляет — IProcessResult Result = RunAdbCommand(Device, "reverse tcp:" + DevicePort.ToString() + " tcp:" + HostPort.ToString());
711 Вызывает Result.DisposeProcess()
```

<a id="sym-3212"></a>

## ReversePort_Remove

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 714 · method

```
ReversePort_Remove(string Device, int DevicePort)
```

AST · строки 714–719

```
717 Объявляет — IProcessResult Result = RunAdbCommand(Device, "reverse --remove tcp:" + DevicePort.ToString());
718 Вызывает Result.DisposeProcess()
```

<a id="sym-3213"></a>

## Stats_Clear

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 737 · method

```
Stats_Clear(bool bStartTimer = true)
```

AST · строки 737–755

```
739 Записывает в Stats_FilesRead значение 0
740 Записывает в Stats_FilesWrite значение 0
742 Записывает в Stats_TotalBytesReceived значение 0
743 Записывает в Stats_TotalBytesSent значение 0
745 Записывает в Stats_PayloadBytesReceived значение 0
746 Записывает в Stats_PayloadBytesSent значение 0
748 Записывает в Stats_CompressedBytesReceived значение 0
749 Записывает в Stats_CompressedBytesSent значение 0
751 Если bStartTimer
753   Вызывает Stats_StartStopwatch()
```

<a id="sym-3214"></a>

## Stats_StartStopwatch

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 757 · method

```
Stats_StartStopwatch()
```

AST · строки 757–760

```
759 Записывает в Stats_Stopwatch значение System.Diagnostics.Stopwatch.StartNew()
```

<a id="sym-3215"></a>

## Stats_Combine

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 762 · method

```
Stats_Combine(AndroidFileClient client)
```

AST · строки 762–777

```
764 Обновляет Stats_FilesRead операцией += с client.Stats_FilesRead
765 Обновляет Stats_FilesWrite операцией += с client.Stats_FilesWrite
767 Обновляет Stats_TotalBytesReceived операцией += с client.Stats_TotalBytesReceived
768 Обновляет Stats_TotalBytesSent операцией += с client.Stats_TotalBytesSent
770 Обновляет Stats_PayloadBytesReceived операцией += с client.Stats_PayloadBytesReceived
771 Обновляет Stats_PayloadBytesSent операцией += с client.Stats_PayloadBytesSent
773 Обновляет Stats_CompressedBytesReceived операцией += с client.Stats_CompressedBytesReceived
774 Обновляет Stats_CompressedBytesSent операцией += с client.Stats_CompressedBytesSent
776 Вызывает client.Stats_Clear(false)
```

<a id="sym-3216"></a>

## Stats_Report

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 779 · method

```
Stats_Report()
```

AST · строки 779–803

```
781 Вызывает Logger.LogInformation("Total bytes received:    {Stats_TotalBytesReceived}", Stats_TotalBytesReceived)
782 Вызывает Logger.LogInformation("Payload bytes received:  {Stats_PayloadBytesReceived}", Stats_PayloadBytesReceived)
783 Вызывает Logger.LogInformation("Total files read:        {Stats_FilesRead}", Stats_FilesRead)
784 Вызывает Logger.LogInformation(".")
785 Вызывает Logger.LogInformation("Total bytes sent:        {Stats_TotalBytesSent}", Stats_TotalBytesSent)
786 Вызывает Logger.LogInformation("Payload bytes sent:      {Stats_PayloadBytesSent}", Stats_PayloadBytesSent)
787 Вызывает Logger.LogInformation("Total files written:     {Stats_FilesWrite}", Stats_FilesWrite)
788 Вызывает Logger.LogInformation(".")
789 Вызывает Logger.LogInformation("Uncompressed bytes recv: {Stats_CompressedBytesReceived}", Stats_CompressedBytesReceived)
790 Вызывает Logger.LogInformation("Uncompressed bytes sent: {Stats_CompressedBytesSent}", Stats_CompressedBytesSent)
791 Вызывает Logger.LogInformation(".")
793 Если Stats_Stopwatch != null
795   Вызывает Stats_Stopwatch.Stop()
797   Объявляет — var ElapsedMs = Stats_Stopwatch.ElapsedMilliseconds;
798   Объявляет — double MBPerSec = (double)Stats_TotalBytesSent / ((double)ElapsedMs / 1000.0) / 1024.0 / 1024.0;
799   Вызывает Logger.LogInformation("Actual sent:  {0:N1} MB/s ({Stats_TotalBytesSent} in {2:N3}s)", MBPerSec, Stats_TotalBytesSent, (float)(ElapsedMs / 1000.0))
800   Записывает в MBPerSec значение (double)Stats_CompressedBytesSent / ((double)ElapsedMs / 1000.0) / 1024.0 / 1024.0
801   Вызывает Logger.LogInformation("Uncompressed: {0:N1} MB/s ({Stats_CompressedBytesSent} in {2:N3}s)", MBPerSec, Stats_CompressedBytesSent, (float)(ElapsedMs / 1000.0))
```

<a id="sym-3217"></a>

## Record_Stop

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 805 · method

```
Record_Stop()
```

AST · строки 805–820

```
807 Записывает в bBlockSend значение false
808 Если RecordStream != null
810   Вызывает RecordStream.Close()
811   Вызывает RecordStream.Dispose()
812   Записывает в RecordStream значение null
814 Если RecordFile != null
816   Вызывает RecordFile.Close()
817   Вызывает RecordFile.Dispose()
818   Записывает в RecordFile значение null
```

<a id="sym-3218"></a>

## Record_Begin

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 822 · method

```
Record_Begin(string Filename, bool BlockSend = false)
```

AST · строки 822–848

```
824 Записывает в bBlockSend значение BlockSend
825 Вызывает Record_Stop()
827 Защищённый блок — try
829   Записывает в RecordFile значение File.Open(Filename, FileMode.Create, FileAccess.Write)
830   Защищённый блок — try
832     Записывает в RecordStream значение new BufferedStream(RecordFile)
834     Обработчик исключения — catch (Exception)
836       Вызывает RecordFile.Close()
837       Вызывает RecordFile.Dispose()
838       Записывает в RecordFile значение null
839       Возвращает false
842   Обработчик исключения — catch (Exception)
844     Записывает в RecordFile значение null
845     Возвращает false
847 Возвращает true
```

<a id="sym-3219"></a>

## Record_Play

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 850 · method

```
Record_Play(string Filepath)
```

AST · строки 850–884

```
852 Объявляет — Boolean Result = false;
854 Если ClientSocket == null
856   Возвращает Result
858 Если !File.Exists(Filepath)
860   Возвращает Result
863 Область использования — using (FileStream fileStream = File.Open(Filepath, FileMode.Open, FileAccess.Read, FileShare.Read))
865   Защищённый блок — try
867     Объявляет — int bytesRead;
868     Объявляет — byte[] buffer = new byte[FILE_BUFFERSIZE];
870     Цикл с условием — while ((bytesRead = fileStream.Read(buffer, 0, FILE_BUFFERSIZE)) != 0)
872       Вызывает SocketSend(true, buffer, bytesRead)
874     Вызывает fileStream.Close()
875     Записывает в Result значение true
877     Обработчик исключения — catch (Exception e)
879       Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
880       Вызывает CloseConnection()
883 Возвращает Result
```

<a id="sym-3220"></a>

## SocketReceive

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 886 · method

```
SocketReceive(bool bPayload, byte[] packet)
```

AST · строки 886–905

```
888 Объявляет — int received = 0;
889 Защищённый блок — try
891   Записывает в received значение ClientSocket.Receive(packet)
893   Обновляет Stats_TotalBytesReceived операцией += с received
894   Если bPayload
896     Обновляет Stats_PayloadBytesReceived операцией += с received
899   Возвращает received
901   Обработчик исключения — catch (Exception)
904 Возвращает received
```

<a id="sym-3221"></a>

## SocketReceive

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 907 · method

```
SocketReceive(bool bPayload, byte[] packet, int readSize)
```

AST · строки 907–918

```
909 Объявляет — int received = ClientSocket.Receive(packet, readSize, SocketFlags.None);
911 Обновляет Stats_TotalBytesReceived операцией += с received
912 Если bPayload
914   Обновляет Stats_PayloadBytesReceived операцией += с received
917 Возвращает received
```

<a id="sym-3222"></a>

## Batch_Start

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 920 · method

```
Batch_Start()
```

AST · строки 920–931

```
922 Если BatchBuffer != null
924   Возвращает false
927 Записывает в BatchBuffer значение new byte[BATCH_BUFFERSIZE]
928 Записывает в BatchBufferIndex значение 0
930 Возвращает true
```

<a id="sym-3223"></a>

## Batch_Flush

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 933 · method

```
Batch_Flush()
```

AST · строки 933–955

```
935 Если BatchBuffer == null
937   Возвращает false
940 Если BatchBufferIndex > 0
942   Объявляет — int index = 0;
943   Объявляет — int remaining = BatchBufferIndex;
944   Цикл с условием — while (remaining > 0)
946     Объявляет — int chunk = remaining < BATCH_SENDSIZE ? remaining : BATCH_SENDSIZE;
947     Объявляет — int sent = ClientSocket.Send(BatchBuffer, index, chunk, SocketFlags.None);
948     Обновляет remaining операцией -= с sent
949     Обновляет index операцией += с sent
951   Записывает в BatchBufferIndex значение 0
954 Возвращает true
```

<a id="sym-3224"></a>

## Batch_Stop

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 957 · method

```
Batch_Stop()
```

AST · строки 957–963

```
959 Вызывает Batch_Flush()
961 Записывает в BatchBuffer значение null
962 Записывает в BatchBufferIndex значение 0
```

<a id="sym-3225"></a>

## Batch_Append

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 965 · method

```
Batch_Append(byte[] packet, int writeSize)
```

AST · строки 965–982

```
967 Объявляет — int readOffset = 0;
968 Цикл с условием — while (writeSize > 0)
970   Объявляет — int copySize = (BatchBufferIndex + writeSize > BATCH_BUFFERSIZE) ? BATCH_BUFFERSIZE - BatchBufferIndex : writeSize;
971   Вызывает Buffer.BlockCopy(packet, readOffset, BatchBuffer, BatchBufferIndex, copySize)
973   Обновляет BatchBufferIndex операцией += с copySize
974   Обновляет readOffset операцией += с copySize
975   Обновляет writeSize операцией -= с copySize
977   Если BatchBufferIndex == BATCH_BUFFERSIZE
979     Вызывает Batch_Flush()
```

<a id="sym-3226"></a>

## SocketSend

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 984 · method

```
SocketSend(bool bPayload, byte[] packet)
```

AST · строки 984–1015

```
986 Объявляет — int writeSize = packet.Length;
987 Объявляет — int sent = writeSize;
989 Если BatchBuffer != null
991   Вызывает Batch_Append(packet, writeSize)
993 Иначе
993   Если !bBlockSend
995     Записывает в sent значение ClientSocket.Send(packet)
998 Если RecordStream != null
1000   Вызывает RecordStream.Write(packet)
1003 Обновляет Stats_TotalBytesSent операцией += с sent
1004 Если bPayload
1006   Обновляет Stats_PayloadBytesSent операцией += с sent
1009 Если sent < writeSize
1014 Возвращает sent
```

<a id="sym-3227"></a>

## SocketSend

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1017 · method

```
SocketSend(bool bPayload, byte[] packet, int writeSize)
```

AST · строки 1017–1047

```
1019 Объявляет — int sent = writeSize;
1021 Если BatchBuffer != null
1023   Вызывает Batch_Append(packet, writeSize)
1025 Иначе
1025   Если !bBlockSend
1027     Записывает в sent значение ClientSocket.Send(packet, writeSize, SocketFlags.None)
1030 Если RecordStream != null
1032   Вызывает RecordStream.Write(packet, 0, writeSize)
1035 Обновляет Stats_TotalBytesSent операцией += с sent
1036 Если bPayload
1038   Обновляет Stats_PayloadBytesSent операцией += с sent
1041 Если sent < writeSize
1046 Возвращает sent
```

<a id="sym-3228"></a>

## CommandPacket

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1049 · method

```
CommandPacket(int Command, long Size)
```

AST · строки 1049–1060

```
1051 Объявляет — byte[] Result = { (byte)(Command & 255), (byte)((Command >> 8) & 255), (byte)(Size & 255), (byte)((Size >> 8) & 255), (byte)((Size >> 16) & 255), (byte)((Size >> 24) & 255), (byte)((Size >> 32) & 255), (byte)((Size >> 40) & 255) };
1059 Возвращает Result
```

<a id="sym-3229"></a>

## ResultSize

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1062 · method

```
ResultSize()
```

AST · строки 1062–1081

```
1064 Объявляет — long Result = -1;
1065 Защищённый блок — try
1067   Объявляет — byte[] sizePacket = new byte[8];
1068   Объявляет — int byteRecv = SocketReceive(false, sizePacket);
1069   Если byteRecv == 8
1071     Записывает в Result значение (long)sizePacket[0] + ((long)sizePacket[1] << 8) + ((long)sizePacket[2] << 16) + ((long)sizePacket[3] << 24) + ((long)sizePacket[4] << 32) + ((long)sizePacket[5] << 40) + ((long)sizePacket[6] << 48) + ((long)sizePacket[7] << 56)
1075   Обработчик исключения — catch (Exception e)
1077     Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
1078     Вызывает CloseConnection()
1080 Возвращает Result
```

<a id="sym-3230"></a>

## GetStringResult

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1083 · method

```
GetStringResult()
```

AST · строки 1083–1110

```
1085 Объявляет — string Result = null;
1086 Защищённый блок — try
1088   Объявляет — int resultSize = (int)ResultSize();
1089   Если resultSize > 0
1091     Объявляет — byte[] buffer = new byte[resultSize < FILE_BUFFERSIZE ? resultSize : FILE_BUFFERSIZE];
1093     Записывает в Result значение ""
1094     Объявляет — long remaining = resultSize;
1095     Цикл с условием — while (remaining > 0)
1097       Объявляет — int readSize = remaining > FILE_BUFFERSIZE ? FILE_BUFFERSIZE : (int)remaining;
1098       Объявляет — int bytesRecv = SocketReceive(true, buffer, readSize);
1099       Обновляет remaining операцией -= с bytesRecv
1100       Обновляет Result операцией += с Encoding.UTF8.GetString(buffer, 0, bytesRecv)
1104   Обработчик исключения — catch (Exception e)
1106     Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
1107     Вызывает CloseConnection()
1109 Возвращает Result
```

<a id="sym-3231"></a>

## GetStringResult

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1112 · method

```
GetStringResult(int Command, string Params)
```

AST · строки 1112–1137

```
1114 Объявляет — string Result = null;
1116 Если ClientSocket == null
1118   Возвращает Result
1121 Объявляет — byte[] paramMessage = Encoding.UTF8.GetBytes(Params + "\0");
1122 Объявляет — long paramSize = paramMessage.Length;
1123 Объявляет — byte[] commandMessage = CommandPacket(Command, paramSize);
1125 Защищённый блок — try
1127   Объявляет — int bytesSent = SocketSend(false, commandMessage);
1128   Записывает в bytesSent значение SocketSend(false, paramMessage)
1129   Записывает в Result значение GetStringResult()
1131   Обработчик исключения — catch (Exception e)
1133     Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
1134     Вызывает CloseConnection()
1136 Возвращает Result
```

<a id="sym-3232"></a>

## GetBoolResult

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1139 · method

```
GetBoolResult(int Command, string Params)
```

AST · строки 1139–1148

```
1141 Объявляет — string Result = GetStringResult(Command, Params);
1142 Если Result == null
1144   Возвращает false
1147 Возвращает (Result == "true")
```

<a id="sym-3233"></a>

## OptimizePath

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1152 · method

```
OptimizePath(string inPath)
```

AST · строки 1152–1228

```
1154 Объявляет — string inDir = Path.GetDirectoryName(inPath).Replace("\\", "/") + "/";
1155 Объявляет — string inFilename = Path.GetFileName(inPath);
1157 Если inDir == "/"
1159   Возвращает inPath
1162 Если LastBaseDir == ""
1164   Записывает в LastBaseDir значение inDir
1165   Возвращает inPath
1169 Если LastBaseDir == inDir
1171   Возвращает "^^/" + inFilename
1175 Если inDir.StartsWith(LastBaseDir)
1177   Объявляет — int BaseDirLength = LastBaseDir.Length;
1178   Записывает в LastBaseDir значение inDir
1179   Возвращает "^^/" + inDir.Substring(BaseDirLength) + inFilename
1182 Объявляет — int startIndex;
1183 Объявляет — int nextIndex;
1184 Объявляет — int dropCount;
1187 Если LastBaseDir.StartsWith(inDir)
1189   Записывает в startIndex значение inDir.Length
1190   Записывает в dropCount значение 0
1191   Цикл с условием — while ((nextIndex = LastBaseDir.Substring(startIndex).IndexOf('/')) >= 0)
1193     Операция — dropCount++
1194     Обновляет startIndex операцией += с nextIndex + 1
1196   Записывает в LastBaseDir значение LastBaseDir.Substring(0, inDir.Length)
1197   Возвращает "^-" + dropCount + "/" + inFilename
1201 Объявляет — int searchIndex = 0;
1202 Объявляет — int lastSlash = -1;
1203 Объявляет — int maxIndex = inDir.Length < LastBaseDir.Length ? inDir.Length : LastBaseDir.Length;
1204 Цикл с условием — while (searchIndex < maxIndex && inDir[searchIndex] == LastBaseDir[searchIndex])
1206   Если inDir[searchIndex] == '/'
1208     Записывает в lastSlash значение searchIndex
1210   Операция — searchIndex++
1213 Если lastSlash < 1
1215   Записывает в LastBaseDir значение inDir
1216   Возвращает inPath
1219 Записывает в startIndex значение lastSlash + 1
1220 Записывает в dropCount значение 0
1221 Цикл с условием — while ((nextIndex = LastBaseDir.Substring(startIndex).IndexOf('/')) >= 0)
1223   Операция — dropCount++
1224   Обновляет startIndex операцией += с nextIndex + 1
1226 Записывает в LastBaseDir значение inDir
1227 Возвращает "^-" + dropCount + inDir.Substring(lastSlash) + inFilename
```

<a id="sym-3234"></a>

## AndroidFileClient

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1232 · method

```
AndroidFileClient(string inDevice, int inPort = DefaultPort)
```

Границы Ctags · строки 1232–1237

```
1234 Записывает в Device значение inDevice
1235 Записывает в ServerPort значение inPort != 0 ? inPort : DefaultPort
1236 Записывает в HostPort значение -1
```

<a id="sym-3235"></a>

## ~AndroidFileClient

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1239 · method

```
~AndroidFileClient()
```

Границы Ctags · строки 1239–1242

```
1241 Вызывает CloseConnection()
```

<a id="sym-3236"></a>

## GetDefaultPort

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1244 · method

```
GetDefaultPort()
```

AST · строки 1244–1247

```
1246 Возвращает DefaultPort
```

<a id="sym-3237"></a>

## GetDevice

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1249 · method

```
GetDevice()
```

AST · строки 1249–1252

```
1251 Возвращает Device
```

<a id="sym-3238"></a>

## GetServerPort

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1254 · method

```
GetServerPort()
```

AST · строки 1254–1257

```
1256 Возвращает ServerPort
```

<a id="sym-3239"></a>

## SetActive

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1259 · method

```
SetActive(String PackageName, String Token, String Address)
```

AST · строки 1259–1264

```
1261 Записывает в ActivePackageName значение PackageName
1262 Записывает в ActiveToken значение Token
1263 Записывает в ActiveIPAddress значение Address
```

<a id="sym-3240"></a>

## OpenConnection

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1266 · method

```
OpenConnection(String Address = "127.0.0.1")
```

AST · строки 1266–1366

```
1268 Объявляет — int UsePort = ServerPort;
1269 Если Address == null || Address == ""
1271   Записывает в Address значение "127.0.0.1"
1273 Если Address == "127.0.0.1"
1275   Записывает в HostPort значение ForwardPort_Add(Device, ServerPort)
1276   Если HostPort == -1
1278     Возвращает false
1280   Записывает в UsePort значение HostPort
1284 Защищённый блок — try
1286   Объявляет — IPAddress ipAddr = IPAddress.Parse(Address);
1287   Объявляет — IPEndPoint localEndPoint = new IPEndPoint(ipAddr, UsePort);
1290   Записывает в ClientSocket значение new Socket(ipAddr.AddressFamily, SocketType.Stream, ProtocolType.Tcp)
1292   Вызывает ClientSocket.Connect(localEndPoint)
1293   Записывает в ClientSocket.NoDelay значение false
1294   Записывает в ClientSocket.SendBufferSize значение SOCKET_SENDBUFFER
1295   Записывает в ClientSocket.ReceiveBufferSize значение SOCKET_READBUFFER
1297   Вызывает Stats_Clear()
1298   Записывает в LastBaseDir значение ""
1300   Объявляет — int bytesSent = SocketSend(false, CommandPacket(Command_Info, 0));
1302   Объявляет — int defaultTimeout = ClientSocket.ReceiveTimeout;
1303   Записывает в ClientSocket.ReceiveTimeout значение 1000
1305   Объявляет — byte[] sizePacket = new byte[8];
1306   Объявляет — int bytesRecv = SocketReceive(false, sizePacket);
1307   Если bytesRecv == 8
1309     Записывает в ClientSocket.ReceiveTimeout значение defaultTimeout
1311     Объявляет — int resultSize = sizePacket[0] + (sizePacket[1] << 8) + (sizePacket[2] << 8) + (sizePacket[3] << 16) + (sizePacket[4] << 24) + (sizePacket[5] << 32) + (sizePacket[6] << 40) + (sizePacket[7] << 48);
1313     Объявляет — byte[] message = new byte[resultSize];
1314     Записывает в bytesRecv значение SocketReceive(false, message)
1315     Если bytesRecv == resultSize
1317       Объявляет — int version = message[0] + (message[1] << 8);
1318       Если version >= ServerVersion_Min && version <= ServerVersion_Max
1320         Записывает в ActiveVersion значение version
1321         Вызывает Logger.LogInformation("Connected to RemoteFileManager")
1322         Возвращает true
1327   Иначе
1331   Вызывает CloseConnection()
1332   Возвращает false
1334   Обработчик исключения — catch (ArgumentNullException ane)
1336     Вызывает Logger.LogWarning("ArgumentNullException: {Arg0}", ane.ToString())
1338   Обработчик исключения — catch (SocketException se)
1340     Объявляет — string message = se.ToString();
1341     Если message.Contains("No connection could be made because the target machine actively refused it")
1346     Иначе
1347       Вызывает Logger.LogWarning("SocketException: {message}", message)
1350   Обработчик исключения — catch (Exception e)
1352     Вызывает Logger.LogWarning("OpenConnection failed: {Arg0}", e.ToString())
1355 Если ClientSocket != null
1357   Вызывает ClientSocket.Dispose()
1358   Записывает в ClientSocket значение null
1360 Если HostPort != -1
1362   Вызывает ForwardPort_Remove(Device, HostPort)
1363   Записывает в HostPort значение -1
1365 Возвращает false
```

<a id="sym-3241"></a>

## Logcat

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1368 · method

```
Logcat(string Device, string Options, int Timeout = 0, ShellOutputCallbackType InCallback = null, object InCallbackData = null)
```

AST · строки 1368–1371

```
1370 Возвращает adb.Shell(Device, "export ANDROID_LOG_TAGS=; exec logcat " + Options, Timeout, InCallback, InCallbackData)
```

<a id="sym-3242"></a>

## GetLastLogcatTime

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1373 · method

```
GetLastLogcatTime(string Device)
```

AST · строки 1373–1400

```
1375 Объявляет — string LogcatResult = Logcat(Device, "-t 1 -v monotonic");
1376 Объявляет — string Result = "0.000";
1377 Перебор — foreach (string Line in LogcatResult.Split('\n'))
1379   Объявляет — string Trimmed = Line.TrimStart();
1380   Если string.IsNullOrWhiteSpace(Trimmed) || !char.IsDigit(Trimmed[0])
1382     Переходит к следующей итерации — continue;
1384   Объявляет — int SpaceIndex = Trimmed.IndexOf(' ');
1385   Объявляет — int TabIndex = Trimmed.IndexOf('\t');
1386   Если SpaceIndex > 0 && TabIndex > 0
1388     Записывает в Result значение Trimmed.Substring(0, Math.Min(SpaceIndex, TabIndex))
1390   Иначе
1390     Если SpaceIndex > 0
1392       Записывает в Result значение Trimmed.Substring(0, SpaceIndex)
1394     Иначе
1394       Если TabIndex > 0
1396         Записывает в Result значение Trimmed.Substring(0, TabIndex)
1399 Возвращает Result
```

<a id="sym-3243"></a>

## WaitCallbackData

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1408 · method

```
WaitCallbackData(double InAfterTime, string InWaitForLine)
```

Границы Ctags · строки 1408–1413

```
1410 Записывает в AfterTime значение InAfterTime
1411 Записывает в WaitForLine значение InWaitForLine
1412 Записывает в MessageBuffer значение ""
```

<a id="sym-3244"></a>

## CheckForLine

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1415 · method

```
CheckForLine(string InNewData)
```

AST · строки 1415–1496

```
1418 Обновляет MessageBuffer операцией += с InNewData
1421 Цикл с условием — while (true)
1423   Объявляет — int WaitLineIndex = MessageBuffer.IndexOf(WaitForLine);
1424   Если WaitLineIndex < 0
1427     Выходит из ближайшего цикла или switch — break;
1431   Если AfterTime < 0.0
1433     Записывает в MessageBuffer значение ""
1434     Возвращает true
1438   Объявляет — string Trimmed = MessageBuffer.Substring(0, WaitLineIndex);
1439   Объявляет — int EOLIndex = Trimmed.LastIndexOf("\n");
1440   Если EOLIndex >= 0
1442     Записывает в Trimmed значение Trimmed.Substring(EOLIndex + 1)
1446   Записывает в MessageBuffer значение MessageBuffer.Substring(WaitLineIndex + 1)
1447   Объявляет — int FirstLineIndex = MessageBuffer.IndexOf('\n');
1448   Если FirstLineIndex >= 0
1450     Записывает в MessageBuffer значение MessageBuffer.Substring(FirstLineIndex + 1)
1454   Объявляет — string Result = "0.000";
1455   Записывает в Trimmed значение Trimmed.TrimStart()
1456   Если string.IsNullOrWhiteSpace(Trimmed) || !char.IsDigit(Trimmed[0])
1458     Переходит к следующей итерации — continue;
1461   Объявляет — int SpaceIndex = Trimmed.IndexOf(' ');
1462   Объявляет — int TabIndex = Trimmed.IndexOf('\t');
1463   Если SpaceIndex > 0 && TabIndex > 0
1465     Записывает в Result значение Trimmed.Substring(0, Math.Min(SpaceIndex, TabIndex))
1467   Иначе
1467     Если SpaceIndex > 0
1469       Записывает в Result значение Trimmed.Substring(0, SpaceIndex)
1471     Иначе
1471       Если TabIndex > 0
1473         Записывает в Result значение Trimmed.Substring(0, TabIndex)
1476   Объявляет — double LineTime = 0.0;
1477   Если Double.TryParse(Result, out LineTime)
1479     Если LineTime > AfterTime
1482       Записывает в MessageBuffer значение ""
1483       Возвращает true
1489 Объявляет — int LastLineIndex = MessageBuffer.LastIndexOf('\n');
1490 Если LastLineIndex >= 0
1492   Записывает в MessageBuffer значение MessageBuffer.Substring(LastLineIndex + 1)
1495 Возвращает false
```

<a id="sym-3245"></a>

## LogcatWaitCallback

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1499 · method

```
LogcatWaitCallback(object InData, string Message)
```

AST · строки 1499–1503

```
1501 Объявляет — WaitCallbackData WorkData = (WaitCallbackData)InData;
1502 Возвращает WorkData.CheckForLine(Message) ? false : true
```

<a id="sym-3246"></a>

## WaitForLogcat

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1505 · method

```
WaitForLogcat(string Device, string Options, string Line, int Timeout, double AfterTime = -1.0)
```

AST · строки 1505–1511

```
1507 Объявляет — WaitCallbackData WorkData = new WaitCallbackData(AfterTime, Line);
1509 Объявляет — string Result = Logcat(Device, Options, Timeout, LogcatWaitCallback, (object)WorkData);
1510 Возвращает Result != "TIMEOUT"
```

<a id="sym-3247"></a>

## GetInstalledReceivers

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1513 · method

```
GetInstalledReceivers(string Device)
```

AST · строки 1513–1559

```
1515 Объявляет — List<string> Result = new List<string>();
1517 Объявляет — String InstalledResult = adb.Shell(Device, "cmd package query-receivers --components -a com.epicgames.unreal.RemoteFileManager.intent.COMMAND");
1518 Если InstalledResult.Contains("not found") || InstalledResult.Contains("FAIL")
1520   Записывает в InstalledResult значение adb.Shell(Device, "dumpsys package")
1521   Объявляет — bool bFoundReceiver = false;
1522   Перебор — foreach (string Line in InstalledResult.Split('\n'))
1524     Если !bFoundReceiver
1526       Если Line.Contains("com.epicgames.unreal.RemoteFileManager.intent.COMMAND:")
1528         Записывает в bFoundReceiver значение true
1532     Иначе
1533       Объявляет — int SlashIndex = Line.IndexOf("/com.epicgames.unreal.RemoteFileManagerReceiver");
1534       Если SlashIndex > 0
1536         Объявляет — int StartIndex = Line.LastIndexOf(' ');
1537         Если StartIndex >= 0
1539           Вызывает Result.Add(Line.Substring(StartIndex + 1, SlashIndex - StartIndex - 1))
1542       Иначе
1542         Если Line.IndexOf(":") > 0
1544           Выходит из ближайшего цикла или switch — break;
1548   Возвращает Result
1550 Перебор — foreach (string Line in InstalledResult.Split('\n'))
1552   Объявляет — int SlashIndex = Line.IndexOf('/');
1553   Если SlashIndex > 0 && (Line.Substring(SlashIndex + 1) == "com.epicgames.unreal.RemoteFileManagerReceiver")
1555     Вызывает Result.Add(Line.Substring(0, SlashIndex))
1558 Возвращает Result
```

<a id="sym-3248"></a>

## GetInstalledActivities

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1561 · method

```
GetInstalledActivities(string Device)
```

AST · строки 1561–1607

```
1563 Объявляет — List<string> Result = new List<string>();
1565 Объявляет — String InstalledResult = adb.Shell(Device, "cmd package query-activities --components -a com.epicgames.unreal.RemoteFileManager.intent.COMMAND2");
1566 Если InstalledResult.Contains("not found") || InstalledResult.Contains("FAIL")
1568   Записывает в InstalledResult значение adb.Shell(Device, "dumpsys package")
1569   Объявляет — bool bFoundActivity = false;
1570   Перебор — foreach (string Line in InstalledResult.Split('\n'))
1572     Если !bFoundActivity
1574       Если Line.Contains("com.epicgames.unreal.RemoteFileManager.intent.COMMAND2:")
1576         Записывает в bFoundActivity значение true
1580     Иначе
1581       Объявляет — int SlashIndex = Line.IndexOf("/com.epicgames.unreal.RemoteFileManagerActivity");
1582       Если SlashIndex > 0
1584         Объявляет — int StartIndex = Line.LastIndexOf(' ');
1585         Если StartIndex >= 0
1587           Вызывает Result.Add(Line.Substring(StartIndex + 1, SlashIndex - StartIndex - 1))
1590       Иначе
1590         Если Line.IndexOf(":") > 0
1592           Выходит из ближайшего цикла или switch — break;
1596   Возвращает Result
1598 Перебор — foreach (string Line in InstalledResult.Split('\n'))
1600   Объявляет — int SlashIndex = Line.IndexOf('/');
1601   Если SlashIndex > 0 && (Line.Substring(SlashIndex + 1) == "com.epicgames.unreal.RemoteFileManagerActivity")
1603     Вызывает Result.Add(Line.Substring(0, SlashIndex))
1606 Возвращает Result
```

<a id="sym-3249"></a>

## GetListenStatus_netstat

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1609 · method

```
GetListenStatus_netstat(string Device, int Port, out bool bHaveApp, out bool bUSB, out bool bWifi, out string WifiAddress)
```

AST · строки 1609–1645

```
1611 Записывает в bUSB значение false
1612 Записывает в bWifi значение false
1613 Записывает в WifiAddress значение ""
1615 Объявляет — string Search = ":" + Port;
1616 Объявляет — string netstatResult = adb.Shell(Device, "netstat -atn");
1617 Если netstatResult.Contains("not found") || netstatResult.Contains("FAIL")
1619   Записывает в bHaveApp значение false
1620   Возвращает false
1622 Записывает в bHaveApp значение true
1623 Перебор — foreach (string Line in netstatResult.Split('\n'))
1625   Если Line.Contains("LISTEN") && Line.Contains(Search)
1627     Объявляет — String[] parts = Line.Split(new char[0], StringSplitOptions.RemoveEmptyEntries);
1628     Если parts.Length > 3 && parts[3].EndsWith(Search)
1630       Объявляет — int SearchIndex = parts[3].LastIndexOf(Search);
1631       Объявляет — string LineIP = parts[3].Substring(0, SearchIndex);
1632       Если LineIP.Contains("127.0.0.1")
1634         Записывает в bUSB значение true
1637       Иначе
1638         Записывает в bWifi значение true
1644 Возвращает true
```

<a id="sym-3250"></a>

## GetListenStatus_ss

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1647 · method

```
GetListenStatus_ss(string Device, int Port, out bool bHaveApp, out bool bUSB, out bool bWifi, out string WifiAddress)
```

AST · строки 1647–1710

```
1649 Записывает в bUSB значение false
1650 Записывает в bWifi значение false
1651 Записывает в WifiAddress значение ""
1653 Объявляет — string Search = ":" + Port;
1654 Объявляет — string ssResult = adb.Shell(Device, "ss -ta");
1655 Если ssResult.Contains("not found") || ssResult.Contains("FAIL")
1657   Записывает в bHaveApp значение false
1658   Возвращает false
1660 Записывает в bHaveApp значение true
1661 Объявляет — bool bConnectionsPresent = false;
1662 Объявляет — bool bFirstLine = true;
1663 Перебор — foreach (string Line in ssResult.Split('\n', StringSplitOptions.RemoveEmptyEntries))
1665   Если bFirstLine
1667     Записывает в bFirstLine значение false
1668     Переходит к следующей итерации — continue;
1670   Если Line.Contains("Permission denied")
1672     Переходит к следующей итерации — continue;
1674   Записывает в bConnectionsPresent значение true
1675   Если Line.Contains("LISTEN") && Line.Contains(Search)
1677     Объявляет — String[] parts = Line.Split(new char[0], StringSplitOptions.RemoveEmptyEntries);
1678     Если parts.Length > 3 && parts[3].EndsWith(Search)
1681       Объявляет — int SearchIndex = parts[3].LastIndexOf(Search);
1682       Объявляет — string LineIP = parts[3].Substring(0, SearchIndex);
1683       Если LineIP.StartsWith("[")
1686         Записывает в SearchIndex значение LineIP.LastIndexOf(":")
1687         Если SearchIndex > 0
1689           Записывает в LineIP значение LineIP.Substring(SearchIndex + 1, LineIP.Length - SearchIndex - 2)
1692         Иначе
1693           Записывает в LineIP значение LineIP.Substring(1, LineIP.Length - 2)
1696       Если LineIP == "127.0.0.1"
1698         Записывает в bUSB значение true
1701       Иначе
1702         Записывает в WifiAddress значение LineIP
1703         Записывает в bWifi значение true
1709 Возвращает bConnectionsPresent
```

<a id="sym-3251"></a>

## GetListenStatus

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1712 · method

```
GetListenStatus(string Device, int Port, out bool bUSB, out bool bWifi, out string WifiAddress)
```

AST · строки 1712–1746

```
1714 Записывает в bUSB значение false
1715 Записывает в bWifi значение false
1716 Записывает в WifiAddress значение ""
1718 Если LastListenDevice != Device
1721   Записывает в LastListenDevice значение Device
1722   Записывает в bHave_ss значение true
1723   Записывает в bHave_netstat значение true
1727 Если bHave_ss
1729   Если GetListenStatus_ss(Device, Port == 0 ? DefaultPort : Port, out bHave_ss, out bUSB, out bWifi, out WifiAddress)
1731     Возвращает true
1736 Если bHave_netstat
1738   Если GetListenStatus_netstat(Device, Port == 0 ? DefaultPort : Port, out bHave_netstat, out bUSB, out bWifi, out WifiAddress)
1740     Возвращает true
1745 Возвращает false
```

<a id="sym-3252"></a>

## GetDeviceAndroidSDKLevel

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1751 · method

```
GetDeviceAndroidSDKLevel(string Device)
```

AST · строки 1751–1762

```
1753 Если CurrentAndroidSDKLevelDevice != Device || CurrentAndroidSDKLevel == -1
1755   Объявляет — string Result = adb.Shell(Device, "getprop ro.build.version.sdk");
1756   Если int.TryParse(Result.Trim(), out CurrentAndroidSDKLevel)
1758     Записывает в CurrentAndroidSDKLevelDevice значение Device
1761 Возвращает CurrentAndroidSDKLevel
```

<a id="sym-3253"></a>

## ActivityManagerSendAndWait

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1764 · method

```
ActivityManagerSendAndWait(string Device, string PackageName, string Arguments)
```

AST · строки 1764–1786

```
1767 Если GetDeviceAndroidSDKLevel(Device) > 29
1769   Вызывает adb.Shell(Device, "am start -W -a com.epicgames.unreal.RemoteFileManager.intent.COMMAND2 -n " + PackageName + "/com.epicgames.unreal.RemoteFileManagerActivity " + Arguments, 1500)
1770   Возвращает true
1774 Объявляет — string LastTime = GetLastLogcatTime(Device);
1775 Объявляет — double LastTimeValue = 0.0;
1776 Вызывает Double.TryParse(LastTime, out LastTimeValue)
1779 Вызывает adb.Shell(Device, "am start -a com.epicgames.unreal.RemoteFileManager.intent.COMMAND2 -n " + PackageName + "/com.epicgames.unreal.RemoteFileManagerActivity " + Arguments)
1782 Объявляет — bool retval = WaitForLogcat(Device, "-v monotonic -s UEFS", "package = " + PackageName, 2500, LastTimeValue);
1785 Возвращает retval
```

<a id="sym-3254"></a>

## StopAnyServers

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1788 · method

```
StopAnyServers(string Device, int Port, bool bWaitForStop = true)
```

AST · строки 1788–1840

```
1791 Объявляет — List<string> InstalledReceivers = GetInstalledReceivers(Device);
1794 Объявляет — bool bDidSendStops = false;
1795 Перебор — foreach (string Receiver in InstalledReceivers)
1797   Записывает в bDidSendStops значение true
1798   Вызывает adb.Shell(Device, "am broadcast -a com.epicgames.unreal.RemoteFileManager.intent.COMMAND -n " + Receiver + "/com.epicgames.unreal.RemoteFileManagerReceiver -e cmd stop")
1802 Объявляет — List<string> InstalledActivities = GetInstalledActivities(Device);
1803 Перебор — foreach (string Activity in InstalledActivities)
1805   Записывает в bDidSendStops значение true
1806   Вызывает ActivityManagerSendAndWait(Device, Activity, "-e cmd stop")
1810 Если bDidSendStops && bWaitForStop
1813   Объявляет — bool bUSB;
1814   Объявляет — bool bWifi;
1815   Объявляет — string WifiAddress;
1817   Если GetListenStatus(Device, Port, out bUSB, out bWifi, out WifiAddress)
1820     Объявляет — long StartTime = DateTimeOffset.Now.ToUnixTimeSeconds();
1821     Цикл с условием — while (bUSB || bWifi)
1823       Вызывает GetListenStatus(Device, Port, out bUSB, out bWifi, out WifiAddress)
1824       Если DateTimeOffset.Now.ToUnixTimeSeconds() - StartTime > 9
1827         Возвращает false
1829       Вызывает Thread.Sleep(100)
1833   Иначе
1835     Вызывает Thread.Sleep(2000)
1839 Возвращает true
```

<a id="sym-3255"></a>

## StartServer

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 1842 · method

```
StartServer(string PackageName, string Token = "", string IPAddress = "127.0.0.1", bool bStopAnyServers = true)
```

AST · строки 1842–2002

```
1845 Если ClientSocket != null
1847   Возвращает true
1850 Объявляет — bool bIsUSB = (IPAddress == null || IPAddress == "" || IPAddress == "127.0.0.1");
1853 Если bStopAnyServers
1855   Если !StopAnyServers(Device, ServerPort, true)
1858     Возвращает false
1890 Объявляет — int tries = 60;
1891 Объявляет — List<string> InstalledActivities = GetInstalledActivities(Device);
1892 Если !InstalledActivities.Contains(PackageName)
1895   Объявляет — bool bFound = false;
1896   Цикл с условием — while (tries-- > 0)
1898     Вызывает Thread.Sleep(100)
1900     Записывает в InstalledActivities значение GetInstalledActivities(Device)
1901     Если InstalledActivities.Contains(PackageName)
1903       Записывает в bFound значение true
1904       Выходит из ближайшего цикла или switch — break;
1907   Если !bFound
1909     Вызывает Logger.LogInformation("Did not find package with activity")
1910     Возвращает false
1915 Если Token == ""
1918   Вызывает ActivityManagerSendAndWait(Device, PackageName, "-e cmd init")
1921   Объявляет — String CatResult = adb.Shell(Device, "run-as " + PackageName+" cat files/afs.cache");
1922   Если CatResult.Contains("not debuggable")
1924     Вызывает Logger.LogInformation("Package is not debuggable; assuming token not required.")
1926   Иначе
1926     Если !CatResult.Contains("No such file or directory")
1928       Записывает в Token значение CatResult
1931     Иначе
1932       Вызывает Logger.LogInformation("Did not retrieve a token; assuming not required.")
1937 Записывает в tries значение 40
1938 Объявляет — bool bUSB;
1939 Объявляет — bool bWifi;
1940 Объявляет — string WifiAddress;
1943 Объявляет — String StartRequestParams = "-e cmd start" + (Token == "" ? "" : " -e token " + Token) + " -ei port " + ServerPort;
1946 Вызывает ActivityManagerSendAndWait(Device, PackageName, StartRequestParams)
1949 Если GetListenStatus(Device, ServerPort, out bUSB, out bWifi, out WifiAddress)
1951   Цикл с условием — while (tries-- > 0)
1954     Если (bUSB && bIsUSB) || (bWifi && !bIsUSB)
1956       Если OpenConnection(IPAddress)
1959         Записывает в ActivePackageName значение PackageName
1960         Записывает в ActiveToken значение Token
1961         Записывает в ActiveIPAddress значение IPAddress
1963         Возвращает true
1968     Вызывает Thread.Sleep(200)
1971     Вызывает ActivityManagerSendAndWait(Device, PackageName, StartRequestParams)
1973     Вызывает GetListenStatus(Device, ServerPort, out bUSB, out bWifi, out WifiAddress)
1976   Вызывает Logger.LogInformation("Did not find a bind listener")
1977   Возвращает false
1981 Цикл с условием — while (tries-- > 0)
1984   Вызывает Thread.Sleep(250)
1986   Если OpenConnection(IPAddress)
1989     Записывает в ActivePackageName значение PackageName
1990     Записывает в ActiveToken значение Token
1991     Записывает в ActiveIPAddress значение IPAddress
1993     Возвращает true
1997   Вызывает ActivityManagerSendAndWait(Device, PackageName, StartRequestParams)
2000 Вызывает Logger.LogInformation("Timed out on connection attempts")
2001 Возвращает false
```

<a id="sym-3256"></a>

## TerminateServer

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2004 · method

```
TerminateServer()
```

AST · строки 2004–2040

```
2007 Если ClientSocket == null
2009   Если !OpenConnection()
2011     Завершает вызов без значения
2015 Если ClientSocket != null
2017   Защищённый блок — try
2019     Объявляет — int bytesSent = SocketSend(false, CommandPacket(Command_Terminate, 0));
2022     Вызывает ClientSocket.Shutdown(SocketShutdown.Both)
2023     Вызывает ClientSocket.Close()
2024     Вызывает ClientSocket.Dispose()
2025     Записывает в ClientSocket значение null
2027     Обработчик исключения — catch (SocketException se)
2029       Вызывает Logger.LogWarning("SocketException: {Arg0}", se.ToString())
2031     Обработчик исключения — catch (ObjectDisposedException)
2035     Обработчик исключения — catch (Exception e)
2037       Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
```

<a id="sym-3257"></a>

## CloseConnection

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2042 · method

```
CloseConnection()
```

AST · строки 2042–2081

```
2044 Записывает в Stats_Stopwatch значение null
2045 Если ClientSocket != null
2047   Если !ClientSocket.Connected
2049     Завершает вызов без значения
2052   Защищённый блок — try
2054     Объявляет — int bytesSent = SocketSend(false, CommandPacket(Command_Close, 0));
2057     Вызывает ClientSocket.Shutdown(SocketShutdown.Both)
2058     Вызывает ClientSocket.Close()
2059     Вызывает ClientSocket.Dispose()
2060     Записывает в ClientSocket значение null
2062     Обработчик исключения — catch (SocketException se)
2064       Вызывает Logger.LogWarning("SocketException: {Arg0}", se.ToString())
2066     Обработчик исключения — catch (ObjectDisposedException)
2070     Обработчик исключения — catch (Exception e)
2072       Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
2076 Если HostPort != -1
2078   Вызывает ForwardPort_Remove(Device, HostPort)
2079   Записывает в HostPort значение -1
```

<a id="sym-3258"></a>

## Query

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2083 · method

```
Query(string Filepath, bool bStripEndingSlash = false)
```

AST · строки 2083–2091

```
2085 Объявляет — string result = GetStringResult(Command_Query, Filepath);
2086 Если result != null && bStripEndingSlash && result.EndsWith("/")
2088   Возвращает result.Substring(0, result.Length - 1)
2090 Возвращает result
```

<a id="sym-3259"></a>

## GetProp

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2093 · method

```
GetProp(string Filepath)
```

AST · строки 2093–2096

```
2095 Возвращает GetStringResult(Command_GetProp, Filepath)
```

<a id="sym-3260"></a>

## SetBaseDir

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2098 · method

```
SetBaseDir(string Filepath)
```

AST · строки 2098–2106

```
2100 Если Filepath.EndsWith("/")
2102   Записывает в Filepath значение Filepath.Substring(0, Filepath.Length - 1)
2104 Записывает в LastBaseDir значение Filepath
2105 Возвращает GetBoolResult(Command_SetBaseDir, Filepath)
```

<a id="sym-3261"></a>

## DirExists

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2108 · method

```
DirExists(string Filepath)
```

AST · строки 2108–2111

```
2110 Возвращает GetBoolResult(Command_DirExists, Filepath)
```

<a id="sym-3262"></a>

## DirList

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2113 · method

```
DirList(string Filepath)
```

AST · строки 2113–2116

```
2115 Возвращает GetStringResult(Command_DirList, Filepath)
```

<a id="sym-3263"></a>

## DirListFlat

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2118 · method

```
DirListFlat(string Filepath)
```

AST · строки 2118–2121

```
2120 Возвращает GetStringResult(Command_DirListFlat, Filepath)
```

<a id="sym-3264"></a>

## DirCreate

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2123 · method

```
DirCreate(string Filepath)
```

AST · строки 2123–2126

```
2125 Возвращает GetBoolResult(Command_DirCreate, Filepath)
```

<a id="sym-3265"></a>

## DirDelete

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2128 · method

```
DirDelete(string Filepath)
```

AST · строки 2128–2131

```
2130 Возвращает GetBoolResult(Command_DirDelete, Filepath)
```

<a id="sym-3266"></a>

## DirDeleteRecurse

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2133 · method

```
DirDeleteRecurse(string Filepath)
```

AST · строки 2133–2136

```
2135 Возвращает GetBoolResult(Command_DirDeleteRecurse, Filepath)
```

<a id="sym-3267"></a>

## FileExists

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2138 · method

```
FileExists(string Filepath)
```

AST · строки 2138–2141

```
2140 Возвращает GetBoolResult(Command_FileExists, Filepath)
```

<a id="sym-3268"></a>

## FileDelete

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2143 · method

```
FileDelete(string Filepath)
```

AST · строки 2143–2146

```
2145 Возвращает GetBoolResult(Command_FileDelete, Filepath)
```

<a id="sym-3269"></a>

## FileCopy

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2148 · method

```
FileCopy(string SourcePath, string DestPath)
```

AST · строки 2148–2151

```
2150 Возвращает GetBoolResult(Command_FileCopy, SourcePath + "\0" + DestPath)
```

<a id="sym-3270"></a>

## FileMove

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2153 · method

```
FileMove(string SourcePath, string DestPath)
```

AST · строки 2153–2156

```
2155 Возвращает GetBoolResult(Command_FileMove, SourcePath + "\0" + DestPath)
```

<a id="sym-3271"></a>

## FileRead

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2158 · method

```
FileRead(string SourcePath, string DestPath)
```

AST · строки 2158–2236

```
2160 Объявляет — Boolean Result = false;
2162 Вызывает Logger.LogInformation("FileRead {SourcePath}", SourcePath)
2164 Если ClientSocket == null
2166   Возвращает Result
2169 Если File.Exists(DestPath)
2171   Вызывает File.Delete(DestPath)
2174 Защищённый блок — try
2177   Записывает в SourcePath значение OptimizePath(SourcePath)
2179   Объявляет — byte[] paramMessage = Encoding.UTF8.GetBytes(SourcePath + "\0");
2180   Объявляет — long paramSize = paramMessage.Length;
2181   Объявляет — byte[] commandMessage = CommandPacket(Command_FileRead, paramSize);
2183   Объявляет — int bytesSent = SocketSend(false, commandMessage);
2184   Записывает в bytesSent значение SocketSend(false, paramMessage)
2186   Объявляет — long resultSize = ResultSize();
2187   Объявляет — long startSize = resultSize;
2188   Если resultSize >= 0
2190     Объявляет — int bytesRead;
2191     Объявляет — byte[] buffer = new byte[FILE_BUFFERSIZE];
2193     Операция — Stats_FilesRead++
2195     Защищённый блок — try
2197       Область использования — using (FileStream fileStream = File.Open(DestPath, FileMode.Create, FileAccess.Write))
2198         Область использования — using (BufferedStream bufferedStream = new BufferedStream(fileStream))
2200           Объявляет — long remaining = resultSize;
2201           Цикл с условием — while (remaining > 0)
2203             Объявляет — int readSize = remaining > FILE_BUFFERSIZE ? FILE_BUFFERSIZE : (int)remaining;
2204             Записывает в bytesRead значение SocketReceive(true, buffer, readSize)
2205             Обновляет remaining операцией -= с bytesRead
2206             Вызывает bufferedStream.Write(buffer, 0, bytesRead)
2207             Обновляет Stats_CompressedBytesReceived операцией += с bytesRead
2209           Вызывает bufferedStream.Close()
2210           Вызывает fileStream.Close()
2213       Обработчик исключения — catch (Exception e)
2215         Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
2217         Объявляет — long remainingSkip = resultSize;
2218         Цикл с условием — while (remainingSkip > 0)
2220           Объявляет — int readSize = remainingSkip > FILE_BUFFERSIZE ? FILE_BUFFERSIZE : (int)remainingSkip;
2221           Записывает в bytesRead значение SocketReceive(true, buffer, readSize)
2222           Обновляет remainingSkip операцией -= с bytesRead
2224         Возвращает Result
2227     Записывает в Result значение true
2230   Обработчик исключения — catch (Exception e)
2232     Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
2233     Вызывает CloseConnection()
2235 Возвращает Result
```

<a id="sym-3272"></a>

## FileReadString

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2238 · method

```
FileReadString(string SourcePath)
```

AST · строки 2238–2304

```
2240 Если ClientSocket == null
2242   Возвращает null
2245 Защищённый блок — try
2248   Записывает в SourcePath значение OptimizePath(SourcePath)
2251   Объявляет — byte[] paramMessage = Encoding.UTF8.GetBytes(SourcePath + "\0");
2252   Объявляет — long paramSize = paramMessage.Length;
2253   Объявляет — byte[] commandMessage = CommandPacket(Command_FileRead, paramSize);
2255   Вызывает SocketSend(false, commandMessage)
2256   Вызывает SocketSend(false, paramMessage)
2259   Объявляет — long resultSize = ResultSize();
2260   Если resultSize >= 0
2262     Объявляет — byte[] buffer = new byte[FILE_BUFFERSIZE];
2264     Операция — Stats_FilesRead++
2266     Защищённый блок — try
2268       Объявляет — MemoryStream stringStream = new MemoryStream();
2270       Цикл — for (long remaining = resultSize; remaining > 0;)
2272         Объявляет — int readSize = remaining > FILE_BUFFERSIZE ? FILE_BUFFERSIZE : (int)remaining;
2273         Объявляет — int bytesRead = SocketReceive(true, buffer, readSize);
2274         Обновляет remaining операцией -= с bytesRead
2275         Вызывает stringStream.Write(buffer, 0, bytesRead)
2276         Обновляет Stats_CompressedBytesReceived операцией += с bytesRead
2279       Записывает в stringStream.Position значение 0
2280       Возвращает new StreamReader(stringStream).ReadToEnd()
2282       Обработчик исключения — catch (Exception e)
2284         Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
2287         Цикл — for (long remainingSkip = resultSize; remainingSkip > 0;)
2289           Объявляет — int readSize = remainingSkip > FILE_BUFFERSIZE ? FILE_BUFFERSIZE : (int)remainingSkip;
2290           Объявляет — int bytesRead = SocketReceive(true, buffer, readSize);
2291           Обновляет remainingSkip операцией -= с bytesRead
2296   Обработчик исключения — catch (Exception e)
2298     Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
2300     Вызывает CloseConnection()
2303 Возвращает null
```

<a id="sym-3273"></a>

## FileWrite

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2309 · method

```
FileWrite(string SourcePath, string DestPath, int bLog = 0)
```

AST · строки 2309–2372

```
2311 Если ClientSocket == null
2313   Возвращает false
2320 Объявляет — int TryNum = 0;
2321 Объявляет — bool HasNetError = false;
2322 Цикл с условием — while (true)
2324   Если !HasNetError
2326     Записывает в (bool Result, HasNetError) значение FileWriteInternal(SourcePath, DestPath, bLog)
2327     Если !HasNetError
2329       Возвращает Result
2333   Если TryNum++ == RetriesMax
2335     Вызывает Logger.LogInformation($"Too many retries writing {DestPath}; giving up")
2336     Выходит из ближайшего цикла или switch — break;
2339   Вызывает Logger.LogInformation($"Retry {TryNum}/{RetriesMax} writing file {DestPath} because of network error")
2340   Если !ClientSocket.Connected
2342     Защищённый блок — try
2344       Вызывает ClientSocket.Close()
2345       Вызывает ClientSocket.Dispose()
2347       Обработчик исключения — catch (Exception)
2350     Записывает в ClientSocket значение null
2352   Вызывает Thread.Sleep(RetryMillisecondsDelay)
2354   Объявляет — bool bUSB;
2355   Объявляет — bool bWifi;
2356   Объявляет — string WifiAddress;
2357   Если GetListenStatus(Device, ServerPort, out bUSB, out bWifi, out WifiAddress)
2359     Объявляет — bool bIsUSB = (ActiveIPAddress == null || ActiveIPAddress == "" || ActiveIPAddress == "127.0.0.1");
2360     Если (bUSB && bIsUSB) || (bWifi && !bIsUSB)
2362       Записывает в HasNetError значение !OpenConnection()
2363       Переходит к следующей итерации — continue;
2365     Записывает в HasNetError значение !StartServer(ActivePackageName, ActiveToken, ActiveIPAddress)
2366     Переходит к следующей итерации — continue;
2368   Записывает в HasNetError значение !OpenConnection()
2371 Возвращает false
```

<a id="sym-3274"></a>

## FileWriteInternal_Normal

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2374 · method

```
FileWriteInternal_Normal(string SourcePath, string DestPath, int bLog = 0)
```

AST · строки 2374–2476

```
2376 Объявляет — bool Result = false;
2377 Объявляет — bool HasNetError = false;
2378 Защищённый блок — try
2380   Область использования — using (FileStream fileStream = new FileStream(SourcePath, FileMode.Open, FileAccess.Read, FileShare.None, 4096, FileOptions.SequentialScan))
2383     Записывает в DestPath значение OptimizePath(DestPath)
2384     Если bLog > 0
2386       Вызывает Logger.LogInformation("{bLog}> Writing {DestPath}", bLog, DestPath)
2389     Объявляет — long fileSize = fileStream.Length;
2390     Операция — Stats_FilesWrite++
2392     Объявляет — int bytesSent;
2393     Объявляет — int bytesRead;
2394     Объявляет — long remaining = fileSize;
2396     Объявляет — byte[] paramMessage = Encoding.UTF8.GetBytes(DestPath + "\0");
2397     Объявляет — int headerSize = paramMessage.Length;
2398     Объявляет — long paramSize = headerSize + fileSize;
2400     Если BatchBuffer != null
2402       Объявляет — byte[] commandMessage = CommandPacket(Command_FileWrite, paramSize);
2403       Записывает в bytesSent значение SocketSend(false, commandMessage)
2404       Записывает в bytesSent значение SocketSend(false, paramMessage)
2407       Цикл с условием — while (remaining > 0)
2409         Объявляет — int batchRemaining = BATCH_BUFFERSIZE - BatchBufferIndex;
2410         Объявляет — int chunkSize = (int)(BatchBufferIndex + remaining > BATCH_BUFFERSIZE ? BATCH_BUFFERSIZE - BatchBufferIndex : remaining);
2411         Записывает в bytesRead значение fileStream.Read(BatchBuffer, BatchBufferIndex, chunkSize)
2414         Если RecordStream != null
2416           Вызывает RecordStream.Write(BatchBuffer, BatchBufferIndex, bytesRead)
2419         Обновляет Stats_CompressedBytesSent операцией += с bytesRead
2420         Обновляет Stats_TotalBytesSent операцией += с bytesRead
2421         Обновляет Stats_PayloadBytesSent операцией += с bytesRead
2423         Обновляет BatchBufferIndex операцией += с bytesRead
2424         Обновляет remaining операцией -= с bytesRead
2426         Если BatchBufferIndex == BATCH_BUFFERSIZE
2428           Вызывает Batch_Flush()
2433     Иначе
2436       Объявляет — byte[] commandMessage = new byte[8 + headerSize];
2437       Записывает в commandMessage[0] значение (byte)(Command_FileWrite & 255)
2438       Записывает в commandMessage[1] значение (byte)((Command_FileWrite >> 8) & 255)
2439       Записывает в commandMessage[2] значение (byte)(paramSize & 255)
2440       Записывает в commandMessage[3] значение (byte)((paramSize >> 8) & 255)
2441       Записывает в commandMessage[4] значение (byte)((paramSize >> 16) & 255)
2442       Записывает в commandMessage[5] значение (byte)((paramSize >> 24) & 255)
2443       Записывает в commandMessage[6] значение (byte)((paramSize >> 32) & 255)
2444       Записывает в commandMessage[7] значение (byte)((paramSize >> 40) & 255)
2445       Вызывает Buffer.BlockCopy(paramMessage, 0, commandMessage, 8, headerSize)
2446       Записывает в bytesSent значение SocketSend(false, commandMessage)
2448       Объявляет — byte[] buffer = new byte[FILE_BUFFERSIZE];
2450       Цикл с условием — while ((bytesRead = fileStream.Read(buffer, 0, FILE_BUFFERSIZE)) != 0)
2452         Записывает в bytesSent значение SocketSend(true, buffer, bytesRead)
2453         Обновляет Stats_CompressedBytesSent операцией += с bytesSent
2456     Вызывает fileStream.Close()
2458   Записывает в Result значение true
2460   Обработчик исключения — catch (IOException)
2464   Обработчик исключения — catch (SocketException e)
2466     Записывает в HasNetError значение true
2467     Вызывает Logger.LogWarning("{bLog}> Network Exception: {Arg1}", bLog, e.ToString())
2468     Вызывает CloseConnection()
2470   Обработчик исключения — catch (Exception e)
2472     Вызывает Logger.LogError("{bLog}> Unexpected Exception: {Arg1}", bLog, e.ToString())
2473     Вызывает CloseConnection()
2475 Возвращает (Result, HasNetError)
```

<a id="sym-3275"></a>

## FileWriteInternal

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2478 · method

```
FileWriteInternal(string SourcePath, string DestPath, int bLog = 0)
```

AST · строки 2478–2594

```
2480 Если BatchBuffer != null || ActiveVersion < ServerVersion_Handshake
2482   Возвращает FileWriteInternal_Normal(SourcePath, DestPath, bLog)
2485 Объявляет — bool Result = false;
2486 Объявляет — bool HasNetError = false;
2487 Защищённый блок — try
2489   Область использования — using (FileStream fileStream = new FileStream(SourcePath, FileMode.Open, FileAccess.Read, FileShare.None, 4096, FileOptions.SequentialScan))
2492     Записывает в DestPath значение OptimizePath(DestPath)
2494     Объявляет — long fileSize = fileStream.Length;
2495     Если fileSize <= FILE_BUFFERSIZE
2498       Вызывает fileStream.Close()
2499       Возвращает FileWriteInternal_Normal(SourcePath, DestPath, bLog)
2502     Если bLog > 0
2504       Вызывает Logger.LogInformation("{bLog}> Writing {DestPath}", bLog, DestPath)
2508     Объявляет — long Timestamp = File.GetLastWriteTimeUtc(SourcePath).ToBinary();
2510     Объявляет — int BytesRead;
2511     Объявляет — int BytesSent = 0;
2512     Объявляет — byte[] buffer = new byte[FILE_BUFFERSIZE];
2515     Объявляет — byte[] paramMessage = Encoding.UTF8.GetBytes(DestPath + "\0");
2516     Объявляет — int headerSize = paramMessage.Length;
2517     Объявляет — long paramSize = headerSize + 8 + fileSize;
2520     Объявляет — byte[] commandMessage = new byte[8 + 8 + headerSize];
2521     Записывает в commandMessage[0] значение (byte)(Command_FileWriteHandshake & 255)
2522     Записывает в commandMessage[1] значение (byte)((Command_FileWriteHandshake >> 8) & 255)
2523     Записывает в commandMessage[2] значение (byte)(paramSize & 255)
2524     Записывает в commandMessage[3] значение (byte)((paramSize >> 8) & 255)
2525     Записывает в commandMessage[4] значение (byte)((paramSize >> 16) & 255)
2526     Записывает в commandMessage[5] значение (byte)((paramSize >> 24) & 255)
2527     Записывает в commandMessage[6] значение (byte)((paramSize >> 32) & 255)
2528     Записывает в commandMessage[7] значение (byte)((paramSize >> 40) & 255)
2529     Записывает в commandMessage[8] значение (byte)(Timestamp & 255)
2530     Записывает в commandMessage[9] значение (byte)((Timestamp >> 8) & 255)
2531     Записывает в commandMessage[10] значение (byte)((Timestamp >> 16) & 255)
2532     Записывает в commandMessage[11] значение (byte)((Timestamp >> 24) & 255)
2533     Записывает в commandMessage[12] значение (byte)((Timestamp >> 32) & 255)
2534     Записывает в commandMessage[13] значение (byte)((Timestamp >> 40) & 255)
2535     Записывает в commandMessage[14] значение (byte)((Timestamp >> 48) & 255)
2536     Записывает в commandMessage[15] значение (byte)((Timestamp >> 56) & 255)
2537     Вызывает Buffer.BlockCopy(paramMessage, 0, commandMessage, 16, headerSize)
2538     Объявляет — int bytesSent = SocketSend(false, commandMessage);
2541     Объявляет — long resultSize = ResultSize();
2542     Если resultSize == -1
2545       Записывает в Result значение false
2547     Иначе
2547       Если resultSize == 0
2550         Операция — Stats_FilesWrite++
2551         Цикл с условием — while ((BytesRead = fileStream.Read(buffer, 0, FILE_BUFFERSIZE)) != 0)
2553           Записывает в BytesSent значение SocketSend(true, buffer, BytesRead)
2554           Обновляет Stats_CompressedBytesSent операцией += с BytesSent
2556         Вызывает fileStream.Close()
2557         Записывает в Result значение GetStringResult() == "true"
2560       Иначе
2562         Если resultSize < fileSize
2565           Операция — Stats_FilesWrite++
2566           Вызывает fileStream.Seek(resultSize, SeekOrigin.Begin)
2567           Цикл с условием — while ((BytesRead = fileStream.Read(buffer, 0, FILE_BUFFERSIZE)) != 0)
2569             Записывает в BytesSent значение SocketSend(true, buffer, BytesRead)
2570             Обновляет Stats_CompressedBytesSent операцией += с BytesSent
2573         Вызывает fileStream.Close()
2574         Записывает в Result значение GetStringResult() == "true"
2578   Обработчик исключения — catch (IOException)
2582   Обработчик исключения — catch (SocketException e)
2584     Записывает в HasNetError значение true
2585     Вызывает Logger.LogWarning("{bLog}> Network Exception: {Arg1}", bLog, e.ToString())
2586     Вызывает CloseConnection()
2588   Обработчик исключения — catch (Exception e)
2590     Вызывает Logger.LogError("{bLog}> Unexpected Exception: {Arg1}", bLog, e.ToString())
2591     Вызывает CloseConnection()
2593 Возвращает (Result, HasNetError)
```

<a id="sym-3276"></a>

## FileWriteCompressed

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2596 · method

```
FileWriteCompressed(string SourcePath, string DestPath, int bLog = 0)
```

AST · строки 2596–2728

```
2598 Объявляет — Boolean Result = false;
2600 Если ClientSocket == null
2602   Возвращает Result
2605 Защищённый блок — try
2607   Область использования — using (FileStream fileStream = File.Open(SourcePath, FileMode.Open, FileAccess.Read))
2609     Объявляет — long fileSize = fileStream.Length;
2610     Если fileSize < 1024
2612       Вызывает fileStream.Close()
2613       Возвращает FileWrite(SourcePath, DestPath, bLog)
2617     Записывает в DestPath значение OptimizePath(DestPath)
2618     Если bLog > 0
2620       Вызывает Logger.LogInformation("{bLog}> Writing Compressed {DestPath}", bLog, DestPath)
2623     Операция — Stats_FilesWrite++
2624     Объявляет — int COMPRESS_BUFFERSIZE = 1024 * 1024;
2626     Объявляет — int bytesSent;
2627     Объявляет — int bytesRead;
2628     Объявляет — long remaining = fileSize;
2630     Объявляет — byte[] paramMessage = Encoding.UTF8.GetBytes("Z" + DestPath + "\0");
2631     Объявляет — int headerSize = paramMessage.Length;
2632     Объявляет — long paramSize = headerSize + fileSize;
2633     Если BatchBuffer != null
2635       Объявляет — byte[] commandMessage = CommandPacket(Command_FileWriteCompressed, paramSize);
2636       Записывает в bytesSent значение SocketSend(false, commandMessage)
2637       Записывает в bytesSent значение SocketSend(false, paramMessage)
2640     Иначе
2642       Объявляет — byte[] commandMessage = new byte[8 + headerSize];
2643       Записывает в commandMessage[0] значение (byte)(Command_FileWriteCompressed & 255)
2644       Записывает в commandMessage[1] значение (byte)((Command_FileWriteCompressed >> 8) & 255)
2645       Записывает в commandMessage[2] значение (byte)(paramSize & 255)
2646       Записывает в commandMessage[3] значение (byte)((paramSize >> 8) & 255)
2647       Записывает в commandMessage[4] значение (byte)((paramSize >> 16) & 255)
2648       Записывает в commandMessage[5] значение (byte)((paramSize >> 24) & 255)
2649       Записывает в commandMessage[6] значение (byte)((paramSize >> 32) & 255)
2650       Записывает в commandMessage[7] значение (byte)((paramSize >> 40) & 255)
2651       Вызывает Buffer.BlockCopy(paramMessage, 0, commandMessage, 8, headerSize)
2652       Записывает в bytesSent значение SocketSend(false, commandMessage)
2655     Объявляет — byte[] buffer = new byte[COMPRESS_BUFFERSIZE + 3];
2656     Объявляет — byte[] header = new byte[3];
2659     Записывает в buffer[0] значение 0
2660     Записывает в buffer[1] значение 0
2661     Записывает в buffer[2] значение 0
2663     Цикл с условием — while ((bytesRead = fileStream.Read(buffer, 3, COMPRESS_BUFFERSIZE)) != 0)
2665       Обновляет Stats_CompressedBytesSent операцией += с bytesRead
2667       Объявляет — var compressedStream = new MemoryStream();
2668       Объявляет — var zipStream = new GZipStream(compressedStream, CompressionLevel.Fastest);
2669       Вызывает zipStream.Write(buffer, 3, bytesRead)
2670       Вызывает zipStream.Close()
2671       Объявляет — byte[] compressedArray = compressedStream.ToArray();
2672       Объявляет — int compsize = compressedArray.Length;
2674       Если compsize < COMPRESS_BUFFERSIZE
2676         Если BatchBuffer != null
2679           Записывает в header[0] значение (byte)(compsize & 255)
2680           Записывает в header[1] значение (byte)((compsize >> 8) & 255)
2681           Записывает в header[2] значение (byte)((compsize >> 16) & 255)
2682           Записывает в bytesSent значение SocketSend(true, header)
2683           Записывает в bytesSent значение SocketSend(true, compressedArray)
2686         Иначе
2688           Объявляет — byte[] compPacket = new byte[compsize + 3];
2689           Записывает в compPacket[0] значение (byte)(compsize & 255)
2690           Записывает в compPacket[1] значение (byte)((compsize >> 8) & 255)
2691           Записывает в compPacket[2] значение (byte)((compsize >> 16) & 255)
2692           Вызывает Buffer.BlockCopy(compressedArray, 0, compPacket, 3, compsize)
2693           Записывает в bytesSent значение SocketSend(true, compPacket)
2697       Иначе
2698         Записывает в bytesSent значение SocketSend(true, buffer)
2701     Вызывает fileStream.Close()
2714     Записывает в Result значение true
2717   Обработчик исключения — catch (IOException)
2720     Записывает в Result значение false
2722   Обработчик исключения — catch (Exception e)
2724     Вызывает Logger.LogError("{bLog}> Unexpected Exception: {Arg1}", bLog, e.ToString())
2725     Вызывает CloseConnection()
2727 Возвращает Result
```

<a id="sym-3277"></a>

## FileWriteString

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2730 · method

```
FileWriteString(string Contents, string DestPath)
```

AST · строки 2730–2775

```
2732 Объявляет — Boolean Result = false;
2734 Если ClientSocket == null
2736   Возвращает Result
2739 Защищённый блок — try
2742   Записывает в DestPath значение OptimizePath(DestPath)
2744   Объявляет — byte[] paramMessage = Encoding.UTF8.GetBytes(DestPath + "\0");
2745   Объявляет — byte[] contentsMessage = Encoding.UTF8.GetBytes(Contents);
2746   Объявляет — long paramSize = paramMessage.Length + contentsMessage.Length;
2747   Объявляет — byte[] commandMessage = CommandPacket(Command_FileWrite, paramSize);
2749   Операция — Stats_FilesWrite++
2751   Объявляет — int bytesSent = SocketSend(false, commandMessage);
2752   Записывает в bytesSent значение SocketSend(false, paramMessage)
2754   Обновляет Stats_CompressedBytesSent операцией += с bytesSent
2756   Записывает в bytesSent значение SocketSend(true, contentsMessage)
2767   Записывает в Result значение true
2769   Обработчик исключения — catch (Exception e)
2771     Вызывает Logger.LogError("Unexpected Exception: {Arg0}", e.ToString())
2772     Вызывает CloseConnection()
2774 Возвращает Result
```

<a id="sym-3278"></a>

## PushFile

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2777 · method

```
PushFile(string InSource, string InDest, bool bCompress = false, int bLog = 0)
```

AST · строки 2777–2804

```
2779 Записывает в InSource значение InSource.Replace("\\", "/")
2780 Записывает в InDest значение InDest.Replace("\\", "/")
2782 Объявляет — bool Result = false;
2783 Если bCompress
2785   Записывает в Result значение FileWriteCompressed(InSource, InDest, bLog)
2788 Иначе
2789   Записывает в Result значение FileWrite(InSource, InDest, bLog)
2791 Если !Result && bLog > 0
2793   Вызывает Logger.LogInformation("{bLog}> Failed to copy {InSource} to {InDest}", bLog, InSource, InDest)
2794   Возвращает false
2803 Возвращает true
```

<a id="sym-3279"></a>

## PushDirectory

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2806 · method

```
PushDirectory(string InSource, string InDest, bool bCompress = false, int bLog = 0)
```

AST · строки 2806–2819

```
2808 Если Directory.Exists(InSource)
2810   Перебор — foreach (string File in Directory.EnumerateFiles(InSource))
2812     Если !PushFile(File, File.Replace(InSource, InDest), bCompress, bLog)
2814       Возвращает false
2818 Возвращает true
```

<a id="sym-3280"></a>

## PushDirectories

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2821 · method

```
PushDirectories(string InSource, string InDest, bool bCompress = false, int bLog = 0)
```

AST · строки 2821–2842

```
2823 Если Directory.Exists(InSource)
2825   Перебор — foreach (string File in Directory.EnumerateFiles(InSource))
2827     Если !PushFile(File, File.Replace(InSource, InDest), bCompress, bLog)
2829       Возвращает false
2833   Перебор — foreach (string Directory in Directory.EnumerateDirectories(InSource))
2835     Если !PushDirectories(Directory, Directory.Replace(InSource, InDest), bCompress, bLog)
2837       Возвращает false
2841 Возвращает true
```

<a id="sym-3281"></a>

## AddDeployDirectories

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2844 · method

```
AddDeployDirectories(ref List<KeyValuePair<string, string>> USBClientFiles, ref List<KeyValuePair<string, string>> WiFiClientFiles, ref bool bAlternate, string InSource, string InDest)
```

AST · строки 2844–2867

```
2846 Если Directory.Exists(InSource)
2848   Перебор — foreach (string File in Directory.EnumerateFiles(InSource))
2850     Если bAlternate
2852       Вызывает WiFiClientFiles.Add(new KeyValuePair<string, string>(File, File.Replace(InSource, InDest)))
2855     Иначе
2856       Вызывает USBClientFiles.Add(new KeyValuePair<string, string>(File, File.Replace(InSource, InDest)))
2859     Записывает в bAlternate значение !bAlternate
2862   Перебор — foreach (string Directory in Directory.EnumerateDirectories(InSource))
2864     Вызывает AddDeployDirectories(ref USBClientFiles, ref WiFiClientFiles, ref bAlternate, Directory, Directory.Replace(InSource, InDest))
```

<a id="sym-3282"></a>

## DeployThread

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2872 · method

```
DeployThread(AndroidFileClient Client, ref List<KeyValuePair<string, string>> Files, bool bCompress, int bLog)
```

AST · строки 2872–2887

```
2875 Перебор — foreach (KeyValuePair<string, string> Entry in Files)
2877   Если !Client.PushFile(Entry.Key, Entry.Value, bCompress, bLog)
2879     Вызывает Volatile.Write(ref bDeployThreadError, true)
2880     Выходит из ближайшего цикла или switch — break;
2882   Если Volatile.Read(ref bDeployThreadInterruptRequested)
2884     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-3283"></a>

## AddSourceDirectories

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2889 · method

```
AddSourceDirectories(ref List<string> Directories, string InSource, string InDest)
```

AST · строки 2889–2904

```
2891 Если Directory.Exists(InSource)
2893   Перебор — foreach (string Directory in Directory.EnumerateDirectories(InSource))
2895     Вызывает AddSourceDirectories(ref Directories, Directory, Directory.Replace(InSource, InDest))
2897   Объявляет — string Entry = InDest.Replace("\\", "/");
2898   Объявляет — int LastIndex = Directories.Count - 1;
2899   Если LastIndex < 0 || !Directories[LastIndex].StartsWith(Entry)
2901     Вызывает Directories.Add(Entry)
```

<a id="sym-3284"></a>

## Deploy

Source/Programs/AutomationTool/Android/AndroidFileClient.cs, строка 2906 · method

```
Deploy(HashSet<string> EntriesToDeploy, string SourceDir, string DestDir, bool bCompress = false, bool bLog = false, bool bReportStats = true, AndroidFileClient WiFiClient = null)
```

AST · строки 2906–3074

```
2908 Объявляет — bool Result = true;
2909 Объявляет — int logId = bLog ? 1 : 0;
2911 Объявляет — Stopwatch totalwatch = System.Diagnostics.Stopwatch.StartNew();
2912 Объявляет — Stopwatch stopwatch = System.Diagnostics.Stopwatch.StartNew();
2915 Объявляет — List<string> Directories = new List<string>();
2916 Перебор — foreach (string Entry in EntriesToDeploy)
2918   Объявляет — string RemotePath = Entry.Replace(SourceDir, DestDir).Replace("\\", "/");
2920   Объявляет — FileAttributes attributes = File.GetAttributes(Entry);
2921   Если (attributes & FileAttributes.Directory) == FileAttributes.Directory
2923     Вызывает AddSourceDirectories(ref Directories, Entry, RemotePath)
2926   Иначе
2927     Вызывает Directories.Add(Path.GetDirectoryName(RemotePath).Replace("\\", "/"))
2930 Перебор — foreach (string Entry in Directories)
2932   Вызывает DirCreate(Entry)
2935 Вызывает stopwatch.Stop()
2936 Объявляет — var ElapsedMs = stopwatch.ElapsedMilliseconds;
2937 Если bReportStats
2939   Вызывает Logger.LogInformation("Time to create directories:  {0:N3}s", (float)(ElapsedMs / 1000.0))
2942 Вызывает Stats_Clear()
2943 Вызывает Batch_Start()
2945 Вызывает stopwatch.Restart()
2947 Если WiFiClient != null
2949   Вызывает WiFiClient.Stats_Clear(false)
2950   Вызывает WiFiClient.Batch_Start()
2953   Объявляет — List<KeyValuePair<string, string>> USBClientFiles = new List<KeyValuePair<string, string>>();
2954   Объявляет — List<KeyValuePair<string, string>> WiFiClientFiles = new List<KeyValuePair<string, string>>();
2955   Объявляет — bool bAlternate = false;
2957   Перебор — foreach (string Entry in EntriesToDeploy)
2959     Объявляет — string RemotePath = Entry.Replace(SourceDir, DestDir).Replace("\\", "/");
2961     Объявляет — FileAttributes attributes = File.GetAttributes(Entry);
2962     Если (attributes & FileAttributes.Directory) == FileAttributes.Directory
2964       Вызывает AddDeployDirectories(ref USBClientFiles, ref WiFiClientFiles, ref bAlternate, Entry, RemotePath)
2967     Иначе
2968       Если bAlternate
2970         Вызывает WiFiClientFiles.Add(new KeyValuePair<string, string>(Entry, RemotePath))
2973       Иначе
2974         Вызывает USBClientFiles.Add(new KeyValuePair<string, string>(Entry, RemotePath))
2977       Записывает в bAlternate значение !bAlternate
2981   Объявляет — Thread WiFiDeployThread = new Thread(() => DeployThread(WiFiClient, ref WiFiClientFiles, bCompress, bLog ? 2 : 0)) { Name = "WiFiDeployThread" };
2986   Записывает в bDeployThreadInterruptRequested значение false
2987   Записывает в bDeployThreadError значение false
2989   Вызывает WiFiDeployThread.Start()
2992   Перебор — foreach (KeyValuePair<string, string> Entry in USBClientFiles)
2994     Если !PushFile(Entry.Key, Entry.Value, bCompress, logId)
2996       Вызывает Volatile.Write(ref bDeployThreadInterruptRequested, true)
2997       Записывает в Result значение false
2998       Выходит из ближайшего цикла или switch — break;
3000     Если Volatile.Read(ref bDeployThreadError)
3001       Если bDeployThreadError
3003         Записывает в Result значение false
3004         Выходит из ближайшего цикла или switch — break;
3009   Вызывает WiFiDeployThread.Join()
3011   Вызывает WiFiClient.Batch_Stop()
3012   Вызывает Stats_Combine(WiFiClient)
3015 Иначе
3017   Перебор — foreach (string Entry in EntriesToDeploy)
3019     Объявляет — string RemotePath = Entry.Replace(SourceDir, DestDir).Replace("\\", "/");
3021     Объявляет — FileAttributes attributes = File.GetAttributes(Entry);
3022     Если (attributes & FileAttributes.Directory) == FileAttributes.Directory
3024       Если !PushDirectories(Entry, RemotePath, bCompress, logId)
3026         Записывает в Result значение false
3027         Выходит из ближайшего цикла или switch — break;
3031     Иначе
3032       Если !PushFile(Entry, RemotePath, bCompress, logId)
3034         Записывает в Result значение false
3035         Выходит из ближайшего цикла или switch — break;
3042 Вызывает stopwatch.Stop()
3045 Операция — #pragma warning disable
3046 Если TimeBatching
3048   Если bReportStats
3050     Записывает в ElapsedMs значение stopwatch.ElapsedMilliseconds
3051     Вызывает Logger.LogInformation("Time to build batch:  {0:N3}s", (float)(ElapsedMs / 1000.0))
3053   Вызывает Stats_Stopwatch.Stop()
3054   Вызывает Stats_StartStopwatch()
3056 Операция — #pragma warning restore
3059 Вызывает Batch_Stop()
3062 Вызывает Query("^^")
3063 Вызывает totalwatch.Stop()
3065 Если bReportStats
3067   Вызывает Stats_Report()
3069   Записывает в ElapsedMs значение totalwatch.ElapsedMilliseconds
3070   Вызывает Logger.LogInformation("Total time to Deploy AFS:  {0:N3}s", (float)(ElapsedMs / 1000.0))
3073 Возвращает Result
```

<a id="sym-3285"></a>

## AdbCreatedProcess

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 42 · method

```
AdbCreatedProcess( IProcessResult InAdbLogProcess, string InLogPath, string InPackageName, string InDeviceName)
```

Границы Ctags · строки 42–53

```
48 Записывает в AdbLogProcess значение InAdbLogProcess
49 Записывает в LogPath значение InLogPath
50 Записывает в PackageName значение InPackageName
51 Записывает в DeviceName значение InDeviceName
52 Вызывает ProcessManager.AddProcess(this)
```

<a id="sym-3286"></a>

## ~AdbCreatedProcess

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 55 · method

```
~AdbCreatedProcess()
```

Границы Ctags · строки 55–58

```
57 Вызывает ProcessManager.RemoveProcess(this)
```

<a id="sym-3287"></a>

## StopProcess

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 60 · method

```
StopProcess(bool KillDescendants = true)
```

AST · строки 60–75

```
62 Под блокировкой — lock (StopSyncObject)
64   Если !bStopped
66     Вызывает AndroidPlatform.RunAdbCommand(DeviceName, "shell am force-stop " + PackageName)
67     Если !AdbLogProcess.HasExited
69       Вызывает AdbLogProcess.StopProcess(KillDescendants)
71     Вызывает DumpDeviceOutputToLogFiles()
72     Записывает в bStopped значение true
```

<a id="sym-3288"></a>

## GetProcessName

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 89 · method

```
GetProcessName()
```

AST · строки 89–92

```
91 Возвращает String.Format("{0}@{1}", PackageName, DeviceName)
```

<a id="sym-3289"></a>

## OnProcessExited

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 94 · method

```
OnProcessExited()
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-3290"></a>

## DisposeProcess

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 98 · method

```
DisposeProcess()
```

AST · строки 98–101

```
100 Вызывает AdbLogProcess.DisposeProcess()
```

<a id="sym-3291"></a>

## StdOut

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 103 · method

```
StdOut(object sender, DataReceivedEventArgs e)
```

AST · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-3292"></a>

## StdErr

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 107 · method

```
StdErr(object sender, DataReceivedEventArgs e)
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-3293"></a>

## WaitForExit

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 129 · method

```
WaitForExit()
```

AST · строки 129–136

```
131 Цикл с условием — while (!AdbLogProcess.HasExited && IsPackageRunningOnDevice())
133   Вызывает Thread.Sleep(100)
135 Вызывает StopProcess()
```

<a id="sym-3294"></a>

## WriteOutputToFile

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 138 · method

```
WriteOutputToFile(string FileName)
```

AST · строки 138–141

```
140 Возвращает AdbLogProcess.WriteOutputToFile(FileName)
```

<a id="sym-3295"></a>

## IsPackageRunningOnDevice

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 143 · method

```
IsPackageRunningOnDevice()
```

AST · строки 143–150

```
145 Объявляет — ERunOptions Options = ERunOptions.Default | ERunOptions.SpewIsVerbose | ERunOptions.NoLoggingOfRunCommand;
146 Объявляет — IProcessResult Result = AndroidPlatform.RunAdbCommand(DeviceName, "shell ps", null, Options);
147 Объявляет — string ProcessList = Result.Output;
148 Объявляет — bool bIsProcessRunning = ProcessList.Contains(PackageName);
149 Возвращает bIsProcessRunning
```

<a id="sym-3296"></a>

## DumpDeviceOutputToLogFiles

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 152 · method

```
DumpDeviceOutputToLogFiles()
```

AST · строки 152–164

```
154 Объявляет — string SanitizedDeviceName = DeviceName.Replace(":", "_");
155 Объявляет — string LogFilename = Path.Combine(LogPath, "devicelog" + SanitizedDeviceName + ".log");
156 Объявляет — string ServerLogFilename = Path.Combine(CmdEnv.LogFolder, "devicelog" + SanitizedDeviceName + ".log");
157 Объявляет — ERunOptions Options = ERunOptions.Default & ~ERunOptions.AllowSpew;
158 Объявляет — IProcessResult LogFileProcess = RunAdbCommand(DeviceName, "logcat -d", null, Options);
159 Объявляет — string AllOutput = LogFileProcess.Output;
160 Вызывает File.WriteAllText(LogFilename, AllOutput)
161 Вызывает File.WriteAllText(ServerLogFilename, AllOutput)
163 Записывает в ExitCode значение LogFileProcess.ExitCode
```

<a id="sym-3297"></a>

## AndroidPlatform

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 167 · method

```
AndroidPlatform()
```

Границы Ctags · строки 167–171

```
169 Пустое тело функции.
```

<a id="sym-3298"></a>

## GetCodeSpecifiedSdkVersions

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 174 · method

```
GetCodeSpecifiedSdkVersions()
```

AST · строки 174–179

```
176 Объявляет — UEBuildPlatformSDK AndroidSDK = UEBuildPlatformSDK.GetSDKForPlatform("Android");
178 Возвращает AndroidSDK != null ? new string[] { AndroidSDK.GetMainVersion() } : Array.Empty<string>()
```

<a id="sym-3299"></a>

## InstallSDK

Source/Programs/AutomationTool/Android/AndroidPlatform.Automation.cs, строка 182 · method

```
InstallSDK(BuildCommand BuildCommand, ITurnkeyContext TurnkeyContext, DeviceInfo Device, bool bUnattended, bool bSdkAlreadyInstalled)
```

AST файла · строки 182–357

```
184 Если Device != null
186   Возвращает base.InstallSDK(BuildCommand, TurnkeyContext, Device, bUnattended, bSdkAlreadyInstalled)
189 Вложенное определение — bool InstallCommandlineTools()
324 Если !InstallCommandlineTools()
326   Возвращает false
331 Объявляет — string Command;
332 Если HostPlatform.Platform == UnrealTargetPlatform.Win64
334   Записывает в Command значение "$(EngineDir)/Extras/Android/SetupAndroid.bat"
336 Иначе
336   Если HostPlatform.Platform == UnrealTargetPlatform.Mac
338     Записывает в Command значение "$(EngineDir)/Extras/Android/SetupAndroid.command"
341   Иначе
342     Записывает в Command значение "$(EngineDir)/Extras/Android/SetupAndroid.sh"
346 Объявляет — UEBuildPlatformSDK AndroidSDK = UEBuildPlatformSDK.GetSDKForPlatform("Android");
347 Объявляет — string PlatformsVersion = AndroidSDK.GetPlatformSpecificVersion("platforms");
348 Объявляет — string BuildToolsVersion = AndroidSDK.GetPlatformSpecificVersion("build-tools");
349 Объявляет — string CMakeVersion = AndroidSDK.GetPlatformSpecificVersion("cmake");
350 Объявляет — string NDKVersion = AndroidSDK.GetPlatformSpecificVersion("ndk");
352 Объявляет — string Params = $"{PlatformsVersion} {BuildToolsVersion} {CMakeVersion} {NDKVersion} -noninteractive";
355 Объявляет — int ExitCode = TurnkeyContext.RunExternalCommand(Command, Params, bRequiresPrivilegeElevation: false, bUnattended, bCreateWindow: true);
356 Возвращает ExitCode == 0
```

<a id="sym-3300"></a>

## Execute

Source/Programs/AutomationTool/Android/Scripts/AndroidAutomationUtils.cs, строка 14 · method

```
Execute()
```

AST · строки 14–48

```
16 Объявляет — FileReference ProjectFile = new (ParseParamValue("ProjectFile", null));
17 Объявляет — FileReference Executable = new (ParseParamValue("Executable", null));
18 Объявляет — FileReference SourceApk = new (ParseParamValue("SourceApk", null));
19 Объявляет — FileReference TargetApk = new (ParseParamValue("TargetApk", null));
20 Объявляет — string Architecture = ParseParamValue("Architecture", null);
22 Если !FileReference.Exists(ProjectFile)
24   Выбрасывает исключение — throw new AutomationException("The Project file '{0}' does not exist", ProjectFile);
26 Если !FileReference.Exists(Executable)
28   Выбрасывает исключение — throw new AutomationException("The executable '{0}' to use as a replacement does not exist", Executable);
30 Если !FileReference.Exists(SourceApk)
32   Выбрасывает исключение — throw new AutomationException("The source apk '{0}' does not exist", SourceApk);
34 Если string.IsNullOrEmpty(Architecture)
36   Выбрасывает исключение — throw new AutomationException("The architecture was null or empty");
39 Объявляет — string RelativeSO = $"lib/{Architecture}/libUnreal.so";
41 Вызывает Logger.LogInformation("Replacing shared object file...")
42 Вызывает AndroidExports.ReplaceSO(SourceApk, TargetApk, Executable, RelativeSO, Logger)
44 Вызывает Logger.LogInformation("Signing apk...")
45 Вызывает AndroidExports.SignDebugApk(ProjectFile, TargetApk, TargetApk, Logger)
47 Возвращает ExitCode.Success
```

<a id="sym-3301"></a>

## ApplePlatform

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 17 · method

```
ApplePlatform(UnrealTargetPlatform TargetPlatform)
```

Границы Ctags · строки 17–20

```
19 Пустое тело функции.
```

<a id="sym-3302"></a>

## GetSDKInstallCommand

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 24 · method

```
GetSDKInstallCommand(out string Command, out string Params, ref bool bRequiresPrivilegeElevation, ref bool bCreateWindow, ITurnkeyContext TurnkeyContext)
```

AST · строки 24–53

```
26 Записывает в Command значение ""
27 Записывает в Params значение ""
29 Если UnrealBuildTool.BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Mac
31   Вызывает TurnkeyContext.Log("Moving your original Xcode application from /Applications to the Trash, and unzipping the new version into /Applications")
34   Записывает в Command значение "osascript"
35   Записывает в Params значение " -e \"try\"" + " -e   \"tell application \\\"Finder\\\" to delete POSIX file \\\"/Applications/Xcode.app\\\"\"" + " -e \"end try\"" + " -e \"do shell script \\\"cd /Applications; xip --expand $(CopyOutputPath);\\\"\"" + " -e \"try\"" + " -e   \"do shell script \\\"xcode-select -s /Applications/Xcode.app; xcode-select --install; xcodebuild -license accept; xcodebuild -runFirstLaunch\\\" with administrator privileges\"" + " -e \"end try\""
44 Иначе
44   Если UnrealBuildTool.BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Win64
47     Вызывает TurnkeyContext.Log("Uninstalling old iTunes and preparing the new one to be installed.")
49     Записывает в Command значение "$(EngineDir)/Extras/iTunes/Install_iTunes.bat"
50     Записывает в Params значение "$(CopyOutputPath)"
52 Возвращает true
```

<a id="sym-3303"></a>

## OnSDKInstallComplete

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 55 · method

```
OnSDKInstallComplete(int ExitCode, ITurnkeyContext TurnkeyContext, DeviceInfo Device)
```

AST · строки 55–69

```
57 Если Device == null
59   Если ExitCode == 0
61     Если UnrealBuildTool.BuildHostPlatform.Current.Platform == UnrealTargetPlatform.Mac
63       Вызывает TurnkeyContext.PauseForUser("If you had Xcode in your Dock, you will need to remove it and add the new one (even though it was in the same location). macOS follows the move to the Trash for the Dock icon")
68 Возвращает ExitCode == 0
```

<a id="sym-3304"></a>

## PreBuildAgenda

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 73 · method

```
PreBuildAgenda(UnrealBuild Build, UnrealBuild.BuildAgenda Agenda, ProjectParams Params)
```

AST · строки 73–82

```
75 Если !AppleExports.CreatingAppOnWindows(Params.RawProjectPath)
78   Вызывает Environment.SetEnvironmentVariable("UE_SKIP_STAGEDDATA_SYNC", "1", EnvironmentVariableTarget.Process)
81 Вызывает base.PreBuildAgenda(Build, Agenda, Params)
```

<a id="sym-3305"></a>

## MakeContentOnlyTargetName

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 84 · method

```
MakeContentOnlyTargetName(TargetReceipt Target, string GameName)
```

AST · строки 84–92

```
91 Возвращает $"{GameName}{Target.TargetType}"
```

<a id="sym-3306"></a>

## PostStagingFileCopy

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 94 · method

```
PostStagingFileCopy(ProjectParams Params, DeploymentContext SC)
```

AST · строки 94–160

```
97 Если Params.HasDLCName
99   Вызывает Logger.LogInformation("Skipping PostStagingFileCopy because we are cooking a DLC plugin")
100   Завершает вызов без значения
108 Объявляет — string RootDirName = "Engine";
109 Если Params.IsCodeBasedProject && SC.StageTargets[0].Receipt.TargetType != TargetType.Program
111   Записывает в RootDirName значение SC.ShortProjectName
113 Если SC.StageExecutables.Any()
115   Объявляет — FileReference BinaryPath = FileReference.Combine(SC.StageDirectory, RootDirName, "Binaries", SC.PlatformDir, SC.StageExecutables[0]);
116   Вызывает InternalUtils.SafeDeleteFile(BinaryPath.FullName, true)
119   Если SC.StageTargetPlatform.PlatformType == UnrealTargetPlatform.Mac
121     Вызывает Directory.CreateDirectory(BinaryPath.Directory.FullName)
122     Вызывает File.WriteAllText(Path.Combine(BinaryPath.Directory.FullName, ".binariesdir"), "")
125   Объявляет — DirectoryReference AppPath = new DirectoryReference(BinaryPath.FullName + ".app");
126   Вызывает InternalUtils.SafeDeleteDirectory(AppPath.FullName, true)
129 Если !AppleExports.CreatingAppOnWindows(Params.RawProjectPath)
132   Вызывает Environment.SetEnvironmentVariable("UE_SKIP_STAGEDDATA_SYNC", "0", EnvironmentVariableTarget.Process)
134   Перебор — foreach (TargetReceipt Target in SC.StageTargets.Select(x => x.Receipt))
136     Объявляет — string ExtraOptions = // fiddle with some envvars to redirect the .app into root of Staging directory, without going under any build subdirectories $"SYMROOT=\"{SC.StageDirectory.ParentDirectory}\" " + $"EFFECTIVE_PLATFORM_NAME={SC.StageDirectory.GetDirectoryName()} " + // set where the stage directory is $"UE_OVERRIDE_STAGE_DIR=\"{SC.StageDirectory}\"";
143     Если Params.XcodeBuildOptions != null
145       Обновляет ExtraOptions операцией += с $" {Params.XcodeBuildOptions}"
148     Объявляет — string TargetName = Target.TargetName;
149     Если !Params.IsCodeBasedProject
151       Если Params.RawProjectPath != null
153         Записывает в TargetName значение MakeContentOnlyTargetName(Target, Params.ShortProjectName)
157     Вызывает AppleExports.BuildWithStubXcodeProject(SC.RawProjectPath, Target.Platform, Target.Architectures, Target.Configuration, TargetName, AppleExports.XcodeBuildMode.Stage, Logger, ExtraOptions, DestinationIds:Params.DeviceNames)
```

<a id="sym-3307"></a>

## GetArchivePath

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 162 · method

```
GetArchivePath(StageTarget Target, DeploymentContext SC)
```

AST · строки 162–185

```
164 Объявляет — string TargetName = Target.Receipt.TargetName;
165 Если !SC.IsCodeBasedProject
167   Если SC.RawProjectPath != null
169     Записывает в TargetName значение MakeContentOnlyTargetName(Target.Receipt, SC.ShortProjectName)
175 Объявляет — string ArchiveName = AppleExports.MakeBinaryFileName(TargetName, "-", Target.Receipt.Platform, UnrealTargetConfiguration.Development, Target.Receipt.Architectures, UnrealTargetConfiguration.Development, null);
178 Если ArchiveName != TargetName
181   Выбрасывает исключение — throw new AutomationException($"GetArchivePath changed name of Target from {TargetName} to {ArchiveName} - tell Josh Adams");
184 Возвращает AppleExports.FindLatestXcArchive(TargetName)
```

<a id="sym-3308"></a>

## GetFinalAppPath

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 187 · method

```
GetFinalAppPath(StageTarget Target, DeploymentContext SC)
```

AST · строки 187–219

```
190 Если !SC.IsCodeBasedProject
192   Объявляет — string AppBundleName = AppleExports.MakeBinaryFileName(SC.ShortProjectName, "-", Target.Receipt.Platform, Target.Receipt.Configuration, Target.Receipt.Architectures, UnrealTargetConfiguration.Development, ".app");
195   Возвращает DirectoryReference.Combine(SC.ProjectRoot, "Binaries", Target.Receipt.Platform.ToString(), AppBundleName)
198 Объявляет — DirectoryReference AppDir;
200 Объявляет — FileReference Executable = Target.Receipt.BuildProducts.First(x => x.Type == BuildProductType.Executable).Path;
203 Если Executable.FullName.Contains(".app/")
205   Записывает в AppDir значение Executable.Directory
207   Цикл с условием — while (AppDir.HasExtension(".app") == false)
209     Записывает в AppDir значение AppDir.ParentDirectory
214 Иначе
215   Записывает в AppDir значение new DirectoryReference(Executable.FullName + ".app")
218 Возвращает AppDir
```

<a id="sym-3309"></a>

## Package

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 221 · method

```
Package(ProjectParams Params, DeploymentContext SC, int WorkingCL)
```

AST · строки 221–317

```
223 Если AppleExports.CreatingAppOnWindows(Params.RawProjectPath)
225   Вызывает PrintRunTime()
226   Завершает вызов без значения
230 Если DirectoryReference.Exists(SC.StageDirectory)
232   Перебор — foreach (string DSStorePath in Directory.EnumerateFiles(SC.StageDirectory.FullName, ".DS_Store", SearchOption.AllDirectories))
234     Вызывает Logger.LogInformation("Removing .DS_Store file from stage: {File}", DSStorePath)
235     Вызывает File.Delete(DSStorePath)
239 Перебор — foreach (StageTarget Target in SC.StageTargets)
241   Объявляет — TargetReceipt Receipt = Target.Receipt;
242   Объявляет — string TargetName = Receipt.TargetName;
244   Объявляет — string ExtraOptions = // set where the stage directory is $"UE_OVERRIDE_STAGE_DIR=\"{SC.StageDirectory}\"";
247   Если !Params.IsCodeBasedProject
249     Если !Params.Distribution
252       Обновляет ExtraOptions операцией += с $" SYMROOT=\"{SC.ProjectRoot}/Binaries\""
255     Если Params.RawProjectPath != null
257       Записывает в TargetName значение MakeContentOnlyTargetName(Receipt, Params.ShortProjectName)
264   Объявляет — string XcArchivePath = "";
265   Если Params.Distribution && Params.Archive == false && Params.ArchiveDirectoryParam.EndsWith(".xcarchive")
267     Записывает в XcArchivePath значение Params.ArchiveDirectoryParam
268     Обновляет ExtraOptions операцией += с $" -archivePath \"{XcArchivePath}\""
271   Если Params.XcodeBuildOptions != null
273     Обновляет ExtraOptions операцией += с $" {Params.XcodeBuildOptions}"
279   Объявляет — AppleExports.XcodeBuildMode BuildMode = Params.Distribution ? AppleExports.XcodeBuildMode.Distribute : AppleExports.XcodeBuildMode.Package;
280   Если AppleExports.BuildWithStubXcodeProject(Params.RawProjectPath, Receipt.Platform, Receipt.Architectures, Receipt.Configuration, TargetName, BuildMode, Logger, ExtraOptions, DestinationIds:Params.DeviceNames) == 0
282     Вызывает Logger.LogInformation("==================================================================================================================================================")
283     Если Params.Distribution
285       Если XcArchivePath == ""
287         Записывает в XcArchivePath значение AppleExports.FindLatestXcArchive(TargetName)?.FullName
288         Если XcArchivePath == null
290           Вызывает Logger.LogError("Unable to discover a xcarchive for {TargetName} in ~/Library/Developer/Xcode/Archives.", TargetName)
291           Вызывает Logger.LogError("This is unexpected since the command succeeded")
294         Иначе
295           Вызывает Logger.LogInformation("Created '{XcArchivePath}', which can be seen in Xcode's Organizer window.", XcArchivePath)
296           Вызывает Logger.LogInformation("You may use this to validate and prepare for various distribution methods")
300       Иначе
301         Вызывает Logger.LogInformation("Created '{XcArchivePath}' using an overriden location - this will _not_ appear in Xcode's Organizer window.", XcArchivePath)
302         Вызывает Logger.LogInformation("You may use this to validate and prepare for various distribution methods")
306     Иначе
307       Вызывает Logger.LogInformation("Finalized {App} for running fully self-contained", GetFinalAppPath(Target, SC))
310     Вызывает Logger.LogInformation("==================================================================================================================================================")
316 Вызывает PrintRunTime()
```

<a id="sym-3310"></a>

## GetFilesToArchive

Source/Programs/AutomationTool/Apple/ApplePlatform.Automation.cs, строка 319 · method

```
GetFilesToArchive(ProjectParams Params, DeploymentContext SC)
```

AST · строки 319–379

```
321 Если AppleExports.CreatingAppOnWindows(Params.RawProjectPath)
323   Вызывает base.GetFilesToArchive(Params, SC)
324   Завершает вызов без значения
327 Вызывает Logger.LogInformation("staging targets: '{tagets}', '{configs}'", string.Join(", ", Params.ClientCookedTargets), string.Join(", ", SC.StageTargetConfigurations))
329 Перебор — foreach (StageTarget Target in SC.StageTargets)
336   Объявляет — DirectoryReference ArchiveSource;
337   Объявляет — DirectoryReference ArchiveDestination = null;
338   Если Params.Distribution
341     Записывает в ArchiveSource значение GetArchivePath(Target, SC)
343     Если ArchiveSource == null
345       Вызывает Logger.LogError("Unable to find a .xcarchive in Xcode's Library to archive to {ArchiveDir}", SC.ArchiveDirectory)
346       Завершает вызов без значения
349     Если SC.ArchiveDirectory.HasExtension(".xcarchive")
351       Записывает в ArchiveDestination значение SC.ArchiveDirectory
352       Если DirectoryReference.Exists(ArchiveDestination)
354         Вызывает DirectoryReference.Delete(ArchiveDestination)
359   Иначе
360     Записывает в ArchiveSource значение GetFinalAppPath(Target, SC)
361     Если !DirectoryReference.Exists(ArchiveSource)
363       Вызывает Logger.LogError("Unable to find the expected application ({App}) for achiving", ArchiveSource)
364       Завершает вызов без значения
368   Если ArchiveDestination == null
370     Записывает в ArchiveDestination значение DirectoryReference.Combine(SC.ArchiveDirectory, ArchiveSource.GetDirectoryName())
373   Вызывает Logger.LogInformation("==================================================================================================================================================")
374   Вызывает Logger.LogInformation("Copying {Type} package {ArchiveSource} to archive directory {ArchiveDir}", Params.Distribution ? "Distribution" : "Development", ArchiveSource, ArchiveDestination)
375   Вызывает Logger.LogInformation("==================================================================================================================================================")
377   Вызывает Utils.RunLocalProcessAndReturnStdOut("/usr/bin/env", $"ditto \"{ArchiveSource}\" \"{ArchiveDestination}\"", null)
```

<a id="sym-3311"></a>

## Execute

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 31 · method

```
Execute()
```

AST · строки 31–181

```
33 Объявляет — FileReference ProjectFile = ParseProjectParam();
34 Если ProjectFile == null
36   Вызывает Logger.LogError("Project not specified, of found, with -project param")
37   Возвращает ExitCode.Error_Arguments
40 Объявляет — string PlistParam = ParseParamValue("Plist");
41 Объявляет — string XcArchivePathParam = ParseParamValue("XcArchive");
42 Объявляет — string LatestXcArchiveParam = ParseParamValue("LatestXcArchiveForTarget");
43 Объявляет — string LatestXcArchiveSearch = ParseParamValue("LatestXcArchiveSearchPath");
44 Объявляет — string ExportPath = ParseParamValue("ExportPath");
45 Объявляет — string WhatsNew = ParseParamValue("WhatsNew");
46 Объявляет — bool bUpload = !ParseParam("SkipUpload");
47 Объявляет — bool bCheckVersion = ParseParam("CheckVersion");
48 Объявляет — string VersionConflictSigningIdentity = ParseParamValue("VersionConflictSigningIdentity");
49 Объявляет — string VersionConflictIncrement = ParseParamValue("VersionConflictIncrement");
50 Объявляет — string ExportAuthOverride = ParseParamValue("ExportAuthOverride");
51 Объявляет — string CheckDelay = ParseParamValue("CheckDelay");
52 Объявляет — string CheckCount = ParseParamValue("CheckCount");
54 Объявляет — DirectoryReference XcArchive;
55 Если !string.IsNullOrEmpty(LatestXcArchiveParam)
58   Объявляет — DirectoryReference SearchPath = null;
59   Если !string.IsNullOrEmpty(LatestXcArchiveSearch)
61     Записывает в SearchPath значение new DirectoryReference(LatestXcArchiveSearch)
63   Записывает в XcArchive значение AppleExports.FindLatestXcArchive(LatestXcArchiveParam, SearchPath)
66 Иначе
67   Записывает в XcArchive значение new DirectoryReference(XcArchivePathParam)
70 Если XcArchive == null || !DirectoryReference.Exists(XcArchive)
72   Вызывает Logger.LogError("No XCArchive found, with -XCArchive or -LatestXCArchiveForTarget params")
73   Возвращает ExitCode.Error_Arguments
76 Записывает в TokenClient значение new JwtTokenClient(ProjectFile)
78 Если bCheckVersion
80   Если CheckVersion(TokenClient, ref XcArchive, VersionConflictSigningIdentity, VersionConflictIncrement) == false
82     Возвращает ExitCode.Error_Arguments
86 Если bUpload
88   Объявляет — string PlistPath;
89   Если !string.IsNullOrEmpty(PlistParam) && PlistParam[0] == '/'
91     Записывает в PlistPath значение PlistParam
94   Иначе
96     Записывает в PlistPath значение Path.Combine(ProjectFile.Directory.FullName, "Build", "Xcode", PlistParam + ".plist")
97     Если !File.Exists(PlistPath)
99       Записывает в PlistPath значение Path.Combine(Unreal.EngineDirectory.FullName, "Build", "Xcode", PlistParam + ".plist")
103   Если !File.Exists(PlistPath)
105     Вызывает Logger.LogError("No plist options file found, with -plist param")
106     Возвращает ExitCode.Error_Arguments
109   Вызывает Logger.LogInformation("Project: {Project}, XCArchive: {XC}, Plist {Plist}", ProjectFile, XcArchive, PlistPath)
112   Объявляет — string CommandLine = $"-exportArchive";
113   Обновляет CommandLine операцией += с $" -archivePath \"{XcArchive}\""
114   Обновляет CommandLine операцией += с $" -exportOptionsPlist \"{PlistPath}\""
115   Обновляет CommandLine операцией += с $" -allowProvisioningUpdates"
116   Если !string.IsNullOrEmpty(ExportAuthOverride)
118     Вызывает Logger.LogInformation("Auth Overrides: {Overrides}", ExportAuthOverride)
119     Обновляет CommandLine операцией += с " " + ExportAuthOverride
122   Иначе
123     Обновляет CommandLine операцией += с AppleExports.GetXcodeBuildAuthOptions(ProjectFile)
126   Если !string.IsNullOrEmpty(ExportPath)
128     Обновляет CommandLine операцией += с $" -exportPath {ExportPath}"
131   Вызывает Logger.LogInformation($"Running 'xcodebuild {CommandLine}'...")
133   Объявляет — int Return;
134   Объявляет — string Output = Utils.RunLocalProcessAndReturnStdOut("/usr/bin/xcodebuild", CommandLine, null, out Return);
135   Вызывает Logger.LogInformation(Output)
137   Если Return != 0
139     Возвращает (ExitCode)Return
143 Если !string.IsNullOrEmpty(WhatsNew)
145   Объявляет — int Delay = 30;
146   Если !string.IsNullOrEmpty(CheckDelay)
148     Объявляет — int Result = 0;
149     Если Int32.TryParse(CheckDelay, out Result)
151       Записывает в Delay значение Int32.Max(Int32.Min(Result, 300), 15)
154   Объявляет — int Tries = 30;
155   Если !string.IsNullOrEmpty(CheckCount)
157     Объявляет — int Result = 0;
158     Если Int32.TryParse(CheckCount, out Result)
160       Записывает в Tries значение Int32.Max(Int32.Min(Result, 100), 5)
165   Объявляет — string BundleId, AppVersion, BundleVersion, CommandLine;
166   Вызывает GetInfoFromXcArchive(XcArchive, out BundleId, out AppVersion, out BundleVersion, out CommandLine)
168   Вызывает Logger.LogInformation("Setting What's New for {BundleId}, app version {Version}, build version {BundleVersion}, commandline {CommandLine}, final whatsnew = {WhatsNew}", BundleId, AppVersion, BundleVersion, CommandLine, WhatsNew)
171   Записывает в WhatsNew значение WhatsNew.Replace("@appversion", AppVersion)
172   Записывает в WhatsNew значение WhatsNew.Replace("@buildversion", BundleVersion)
173   Записывает в WhatsNew значение WhatsNew.Replace("@bundleid", BundleId)
174   Записывает в WhatsNew значение WhatsNew.Replace("@uecommandline", CommandLine)
175   Записывает в WhatsNew значение WhatsNew.Replace("@commandline", CommandLine)
177   Вызывает UpdateWhatsNew(TokenClient, BundleId, AppVersion, BundleVersion, WhatsNew, Delay, Tries)
180 Возвращает (ExitCode)0
```

<a id="sym-3312"></a>

## Links

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 184 · method

```
Links(string self, string related)
```

Явное объявление · строки 184–184

```
184 Первичный конструктор типа Links. При создании экземпляра передаются параметры (string self, string related). Вид объявления — record_declaration.
```

<a id="sym-3313"></a>

## Relationship

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 185 · method

```
Relationship(Links links)
```

Явное объявление · строки 185–185

```
185 Первичный конструктор типа Relationship. При создании экземпляра передаются параметры (Links links). Вид объявления — record_declaration.
```

<a id="sym-3314"></a>

## AppInfo

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 187 · method

```
AppInfo(string type, string id)
```

Явное объявление · строки 187–187

```
187 Первичный конструктор типа AppInfo. При создании экземпляра передаются параметры (string type, string id). Вид объявления — record_declaration.
```

<a id="sym-3315"></a>

## AppResponse

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 188 · method

```
AppResponse(List<AppInfo> data)
```

Явное объявление · строки 188–188

```
188 Первичный конструктор типа AppResponse. При создании экземпляра передаются параметры (List<AppInfo> data). Вид объявления — record_declaration.
```

<a id="sym-3316"></a>

## BuildRelationships

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 191 · method

```
BuildRelationships(Relationship preReleaseVersion)
```

Явное объявление · строки 191–191

```
191 Первичный конструктор типа BuildRelationships. При создании экземпляра передаются параметры (Relationship preReleaseVersion). Вид объявления — record_declaration.
```

<a id="sym-3317"></a>

## BuildAttributes

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 192 · method

```
BuildAttributes(string version, string processingState, string uploadedDate)
```

Явное объявление · строки 192–192

```
192 Первичный конструктор типа BuildAttributes. При создании экземпляра передаются параметры (string version, string processingState, string uploadedDate). Вид объявления — record_declaration.
```

<a id="sym-3318"></a>

## BuildInfo

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 193 · method

```
BuildInfo(string type, string id, BuildAttributes attributes, BuildRelationships relationships)
```

Явное объявление · строки 193–193

```
193 Первичный конструктор типа BuildInfo. При создании экземпляра передаются параметры (string type, string id, BuildAttributes attributes, BuildRelationships relationships). Вид объявления — record_declaration.
```

<a id="sym-3319"></a>

## BuildsResponse

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 194 · method

```
BuildsResponse(List<BuildInfo> data)
```

Явное объявление · строки 194–194

```
194 Первичный конструктор типа BuildsResponse. При создании экземпляра передаются параметры (List<BuildInfo> data). Вид объявления — record_declaration.
```

<a id="sym-3320"></a>

## VersionAttributes

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 196 · method

```
VersionAttributes(string version, string platform)
```

Явное объявление · строки 196–196

```
196 Первичный конструктор типа VersionAttributes. При создании экземпляра передаются параметры (string version, string platform). Вид объявления — record_declaration.
```

<a id="sym-3321"></a>

## VersionInfo

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 197 · method

```
VersionInfo(string id, VersionAttributes attributes)
```

Явное объявление · строки 197–197

```
197 Первичный конструктор типа VersionInfo. При создании экземпляра передаются параметры (string id, VersionAttributes attributes). Вид объявления — record_declaration.
```

<a id="sym-3322"></a>

## VersionResponse

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 198 · method

```
VersionResponse(VersionInfo data)
```

Явное объявление · строки 198–198

```
198 Первичный конструктор типа VersionResponse. При создании экземпляра передаются параметры (VersionInfo data). Вид объявления — record_declaration.
```

<a id="sym-3323"></a>

## VersionsResponse

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 199 · method

```
VersionsResponse(List<VersionInfo> data)
```

Явное объявление · строки 199–199

```
199 Первичный конструктор типа VersionsResponse. При создании экземпляра передаются параметры (List<VersionInfo> data). Вид объявления — record_declaration.
```

<a id="sym-3324"></a>

## BuildsWithVersionsResponse

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 201 · method

```
BuildsWithVersionsResponse(List<BuildInfo> data, List<VersionInfo> included)
```

Явное объявление · строки 201–201

```
201 Первичный конструктор типа BuildsWithVersionsResponse. При создании экземпляра передаются параметры (List<BuildInfo> data, List<VersionInfo> included). Вид объявления — record_declaration.
```

<a id="sym-3325"></a>

## PagedLinks

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 203 · method

```
PagedLinks(string next)
```

Явное объявление · строки 203–203

```
203 Первичный конструктор типа PagedLinks. При создании экземпляра передаются параметры (string next). Вид объявления — record_declaration.
```

<a id="sym-3326"></a>

## PagedBuildsResponse

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 204 · method

```
PagedBuildsResponse(List<BuildInfo> data, PagedLinks links)
```

Явное объявление · строки 204–204

```
204 Первичный конструктор типа PagedBuildsResponse. При создании экземпляра передаются параметры (List<BuildInfo> data, PagedLinks links). Вид объявления — record_declaration.
```

<a id="sym-3327"></a>

## LocalizationAttributes

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 206 · method

```
LocalizationAttributes(string whatsNew)
```

Явное объявление · строки 206–206

```
206 Первичный конструктор типа LocalizationAttributes. При создании экземпляра передаются параметры (string whatsNew). Вид объявления — record_declaration.
```

<a id="sym-3328"></a>

## LocalizationInfo

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 207 · method

```
LocalizationInfo(string type, string id, LocalizationAttributes attributes)
```

Явное объявление · строки 207–207

```
207 Первичный конструктор типа LocalizationInfo. При создании экземпляра передаются параметры (string type, string id, LocalizationAttributes attributes). Вид объявления — record_declaration.
```

<a id="sym-3329"></a>

## LocalizationResponse

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 208 · method

```
LocalizationResponse(List<LocalizationInfo> data)
```

Явное объявление · строки 208–208

```
208 Первичный конструктор типа LocalizationResponse. При создании экземпляра передаются параметры (List<LocalizationInfo> data). Вид объявления — record_declaration.
```

<a id="sym-3330"></a>

## LocalizationUpdate

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 209 · method

```
LocalizationUpdate(LocalizationInfo data)
```

Явное объявление · строки 209–209

```
209 Первичный конструктор типа LocalizationUpdate. При создании экземпляра передаются параметры (LocalizationInfo data). Вид объявления — record_declaration.
```

<a id="sym-3331"></a>

## LocalizationRelationship

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 211 · method

```
LocalizationRelationship(string id, string type)
```

Явное объявление · строки 211–211

```
211 Первичный конструктор типа LocalizationRelationship. При создании экземпляра передаются параметры (string id, string type). Вид объявления — record_declaration.
```

<a id="sym-3332"></a>

## LocalizationRelationshipsData

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 212 · method

```
LocalizationRelationshipsData(LocalizationRelationship data)
```

Явное объявление · строки 212–212

```
212 Первичный конструктор типа LocalizationRelationshipsData. При создании экземпляра передаются параметры (LocalizationRelationship data). Вид объявления — record_declaration.
```

<a id="sym-3333"></a>

## LocalizationRelationships

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 213 · method

```
LocalizationRelationships(LocalizationRelationshipsData build)
```

Явное объявление · строки 213–213

```
213 Первичный конструктор типа LocalizationRelationships. При создании экземпляра передаются параметры (LocalizationRelationshipsData build). Вид объявления — record_declaration.
```

<a id="sym-3334"></a>

## LocalizationCreateAttributes

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 214 · method

```
LocalizationCreateAttributes(string locale, string whatsNew)
```

Явное объявление · строки 214–214

```
214 Первичный конструктор типа LocalizationCreateAttributes. При создании экземпляра передаются параметры (string locale, string whatsNew). Вид объявления — record_declaration.
```

<a id="sym-3335"></a>

## LocalizationCreateInfo

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 215 · method

```
LocalizationCreateInfo(LocalizationCreateAttributes attributes, LocalizationRelationships relationships, string type)
```

Явное объявление · строки 215–215

```
215 Первичный конструктор типа LocalizationCreateInfo. При создании экземпляра передаются параметры (LocalizationCreateAttributes attributes, LocalizationRelationships relationships, string type). Вид объявления — record_declaration.
```

<a id="sym-3336"></a>

## LocalizationCreateRequest

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 216 · method

```
LocalizationCreateRequest(LocalizationCreateInfo data)
```

Явное объявление · строки 216–216

```
216 Первичный конструктор типа LocalizationCreateRequest. При создании экземпляра передаются параметры (LocalizationCreateInfo data). Вид объявления — record_declaration.
```

<a id="sym-3337"></a>

## GetAsync

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 224 · method

```
GetAsync(string RelativePath, CancellationToken CancellationToken = default)
```

AST · строки 224–228

```
226 Объявляет — TResponse Response = await TokenClient.Client.GetFromJsonAsync<TResponse>(RelativePath, CancellationToken);
227 Возвращает Response ?? throw new InvalidCastException($"Expected non-null response from GET to {RelativePath}")
```

<a id="sym-3338"></a>

## GetAppId

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 230 · method

```
GetAppId(string BundleId)
```

AST · строки 230–234

```
232 Объявляет — AppResponse Response = GetAsync<AppResponse>($"apps?filter[bundleId]={BundleId}&fields[apps]=name", CancellationToken).Result;
233 Возвращает Response.data[0].id
```

<a id="sym-3339"></a>

## GetBuildId

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 236 · method

```
GetBuildId(string AppId, string PreReleaseVersion, string BuildVersion)
```

AST · строки 236–271

```
238 Объявляет — int Limit = 1;
239 Объявляет — string SubURL = $"builds?filter[app]={AppId}&filter[version]={BuildVersion}&sort=-uploadedDate&limit={Limit}";
241 Объявляет — bool bHasProcessedAll = false;
242 Цикл с условием — while (!bHasProcessedAll)
244   Объявляет — PagedBuildsResponse Response = GetAsync<PagedBuildsResponse>(SubURL, CancellationToken).Result;
245   Перебор — foreach (BuildInfo Build in Response.data)
248     Записывает в SubURL значение Build.relationships.preReleaseVersion.links.related.Replace(TokenClient.Client.BaseAddress.ToString(), "")
249     Объявляет — VersionResponse VersionResponse = GetAsync<VersionResponse>(SubURL, CancellationToken).Result;
252     Если VersionResponse.data.attributes.version == PreReleaseVersion
254       Возвращает Build.id
258   Если Response.links.next == null
260     Записывает в bHasProcessedAll значение true
263   Иначе
265     Записывает в SubURL значение Response.links.next.Replace(TokenClient.Client.BaseAddress.ToString(), "")
270 Возвращает null
```

<a id="sym-3340"></a>

## GetLocalizationId

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 274 · method

```
GetLocalizationId(string BuildId)
```

AST · строки 274–287

```
276 Объявляет — string SubURL = $"builds/{BuildId}/betaBuildLocalizations";
277 Объявляет — LocalizationResponse Response = GetAsync<LocalizationResponse>(SubURL, CancellationToken).Result;
279 Если Response.data.Count == 0
281   Вызывает Console.WriteLine("no current beta build localized data, will create new english data")
282   Возвращает null
284 Вызывает Console.WriteLine("current whats new is: {0}", Response.data[0].attributes.whatsNew)
286 Возвращает Response.data[0].id
```

<a id="sym-3341"></a>

## CheckVersion

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 290 · method

```
CheckVersion(JwtTokenClient TokenClient, ref DirectoryReference XcArchive, string SigningIdentity, string Increment)
```

AST · строки 290–443

```
293 Объявляет — string BundleId, AppVersion, BundleVersion;
294 Вызывает GetInfoFromXcArchive(XcArchive, out BundleId, out AppVersion, out BundleVersion, out _)
296 Вызывает Logger.LogInformation("Checking for version >= {Version}", BundleVersion)
297 Объявляет — Version BundleVersionNumber = new Version(BundleVersion);
299 Объявляет — int Attempts = 0;
300 Цикл с условием — while (Attempts < 5)
302   Если Attempts > 0
304     Вызывает Thread.Sleep(30 * 1000)
306   Операция — Attempts++
308   Защищённый блок — try
310     Объявляет — string AppId = GetAppId(BundleId);
313     Объявляет — string SubURL = $"preReleaseVersions?filter[app]={AppId}&filter[version]={AppVersion}&fields[preReleaseVersions]=version";
314     Объявляет — VersionsResponse VersionResponse = GetAsync<VersionsResponse>(SubURL, CancellationToken).Result;
316     Если VersionResponse.data.Count == 0
318       Возвращает true
321     Объявляет — Version MaxVersion = new Version(0, 0);
324     Объявляет — string VersionId = VersionResponse.data[0].id;
325     Записывает в SubURL значение $"preReleaseVersions/{VersionId}/builds?limit=5&fields[builds]=version"
326     Объявляет — bool bHasProcessedAll = false;
327     Цикл с условием — while (!bHasProcessedAll)
329       Объявляет — PagedBuildsResponse Response = GetAsync<PagedBuildsResponse>(SubURL, CancellationToken).Result;
331       Перебор — foreach (BuildInfo Build in Response.data)
333         Объявляет — string VersionString = Build.attributes.version;
335         Если !VersionString.Contains(".")
337           Обновляет VersionString операцией += с ".0.0"
340         Объявляет — Version Version = new Version(VersionString);
341         Если Version > MaxVersion
343           Записывает в MaxVersion значение Version
347       Если Response.links.next == null
349         Записывает в bHasProcessedAll значение true
352       Иначе
354         Записывает в SubURL значение Response.links.next.Replace(TokenClient.Client.BaseAddress.ToString(), "")
358     Если MaxVersion >= BundleVersionNumber
360       Если SigningIdentity != null && Increment != null
362         Объявляет — Version IncrementVersion = new Version(Increment);
363         Если IncrementVersion == new Version(0, 0, 0)
365           Выбрасывает исключение — throw new Exception($"Invalid version increment {Increment}");
368         Объявляет — string TempDir = Path.GetTempFileName();
369         Вызывает File.Delete(TempDir)
370         Вызывает Directory.CreateDirectory(TempDir)
372         Объявляет — FileReference Script = FileReference.Combine(Unreal.EngineDirectory, "Build/BatchFiles/Mac/ResignApp.sh");
373         Объявляет — string FixedXcArchive = TempDir + "/FixedVersion.xcarchive";
374         Объявляет — Version FixedVersion = new Version(MaxVersion.Major + IncrementVersion.Major, MaxVersion.Minor + IncrementVersion.Minor, MaxVersion.Build + IncrementVersion.Build);
375         Объявляет — string Options = $"{Script} -s \"{XcArchive}\" -d \"{FixedXcArchive}\" -i \"{SigningIdentity}\" -bv {FixedVersion}";
377         Если MaxVersion == BundleVersionNumber
379           Вызывает Logger.LogInformation("A build exists with same version that is in the .xcarchive ({BundleVersion}). Making a new\n" + ".xcarchive ({FixedXcArchive}) with a version using the supplied increment. The new version is {FixedVersion}.", BundleVersion, FixedXcArchive, FixedVersion)
384         Иначе
385           Вызывает Logger.LogInformation("A build exists with LARGER version ({MaxVersion}) that is in the .xcarchive ({BundleVersion})\n" + "which would cause the uploaded build to be auto-incremented. Making a new .xcarchive ({FixedXcArchive})\n" + "with a incremented FROM THE LARGER VERSION (not the version in your .xcarchive!). The new version is {FixedVersion}.", MaxVersion, BundleVersion, FixedXcArchive, FixedVersion)
391         Вызывает Logger.LogInformation("Running: {Script} {Options}...", "/usr/bin/env", Options)
392         Объявляет — int ExitCode;
393         Объявляет — string Output = Utils.RunLocalProcessAndReturnStdOut("/usr/bin/env", Options, out ExitCode);
394         Если ExitCode != 0
396           Вызывает Logger.LogError("{Output}", Output)
397           Возвращает false
400         Вызывает Logger.LogInformation("{Output}", Output)
403         Вызывает Logger.LogInformation("Overwriting xcarchive: {XcArchive} with updated version", XcArchive.FullName)
404         Вызывает Directory.Delete(XcArchive.FullName, true)
405         Вызывает Directory.Move(FixedXcArchive, XcArchive.FullName)
410       Иначе
411         Объявляет — Version PossibleVersion = new Version(MaxVersion.Major, MaxVersion.Minor + 1, MaxVersion.Build);
413         Вызывает Logger.LogError("A build exists with same or larger version ({MaxVersion}) than is in the .xcarchive ({BundleVersion}). Either make a new build,\n" + "or modify the build version in the .xcarchive with a command like:\n" + "   Engine/Build/BatchFiles/Mac/ResignApp.sh -s {XcArchive} -d UpdatedVersion.xcarchive -i <signing identity> -bv {NewVersion}\n" + "and then upload that .xcarchive", MaxVersion, BundleVersion, XcArchive, PossibleVersion)
419         Возвращает false
424     Возвращает true
426     Обработчик исключения — catch (AggregateException Ex)
428       Вызывает Ex.Handle(x => { if (x is HttpRequestException) { Logger.LogWarning("Got an exception while checking for existing version numbers: '{Msg}'. Will try again...", x.Message); return true; } return false; } )
442 Возвращает false
```

<a id="sym-3342"></a>

## CreateWhatsNew

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 446 · method

```
CreateWhatsNew(string BuildId, string Text)
```

AST · строки 446–467

```
448 Объявляет — LocalizationRelationship Relationship = new(id: BuildId, type:"builds");
449 Объявляет — LocalizationRelationshipsData RelationshipData = new(data: Relationship);
450 Объявляет — LocalizationRelationships Relationships = new(build: RelationshipData);
451 Объявляет — LocalizationCreateAttributes Attributes = new(locale:"en-US", whatsNew:Text);
452 Объявляет — LocalizationCreateInfo Info = new(type:"betaBuildLocalizations", attributes:Attributes, relationships:Relationships);
453 Объявляет — LocalizationCreateRequest LocUpdate = new(data: Info);
455 Объявляет — StringContent JsonContent = new StringContent(JsonSerializer.Serialize<LocalizationCreateRequest>(LocUpdate), System.Text.Encoding.UTF8, "application/json");
457 Объявляет — string SubURL = $"betaBuildLocalizations";
458 Объявляет — HttpResponseMessage Response = TokenClient.Client.PostAsync(SubURL, JsonContent).Result;
460 Если !Response.IsSuccessStatusCode
462   Вызывает Logger.LogError("Create Localization Data failed!: StatusCode {Code}\n{Response}", Response.StatusCode, Response.Content.ReadAsStringAsync().Result)
463   Возвращает false
466 Возвращает true
```

<a id="sym-3343"></a>

## SetWhatsNew

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 469 · method

```
SetWhatsNew(string LocId, string Text)
```

AST · строки 469–487

```
471 Объявляет — LocalizationAttributes Attributes = new(whatsNew: Text);
472 Объявляет — LocalizationInfo Info = new(type: "betaBuildLocalizations", id: LocId, attributes: Attributes);
473 Объявляет — LocalizationUpdate LocUpdate = new(data: Info);
475 Объявляет — StringContent JsonContent = new StringContent(JsonSerializer.Serialize<LocalizationUpdate>(LocUpdate), System.Text.Encoding.UTF8, "application/json");
477 Объявляет — string SubURL = $"betaBuildLocalizations/{LocId}";
478 Объявляет — HttpResponseMessage Response = TokenClient.Client.PatchAsync(SubURL, JsonContent).Result;
480 Если !Response.IsSuccessStatusCode
482   Вызывает Logger.LogError("Patch Localization Data failed!: StatusCode {Code}\n{Response}", Response.StatusCode, Response.Content.ReadAsStringAsync().Result)
483   Возвращает false
486 Возвращает true
```

<a id="sym-3344"></a>

## UpdateWhatsNew

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 489 · method

```
UpdateWhatsNew(JwtTokenClient TokenClient, string BundleId, string PreReleaseVersion, string BundleVersion, string Text, int Delay = 30, int Tries = 30)
```

AST · строки 489–585

```
491 Объявляет — string BuildId = null;
492 Цикл с условием — while (BuildId == null && Tries-- > 0)
494   Защищённый блок — try
496     Объявляет — string AppId = GetAppId(BundleId);
498     Записывает в BuildId значение GetBuildId(AppId, PreReleaseVersion, BundleVersion)
500     Обработчик исключения — catch (AggregateException Ex)
502       Вызывает Ex.Handle(x => { if (x is HttpRequestException) { Logger.LogWarning("Got an exception while checking for looking for uploaded version: '{Msg}'. Will try again...", Ex.Message); return true; } return false; } )
514   Если BuildId == null
516     Вызывает Logger.LogInformation("Build not found yet, waiting and will try again...")
517     Вызывает Thread.Sleep(Delay * 1000)
521 Если BuildId == null
523   Вызывает Logger.LogWarning("Unable to find build for BundleId: {BundleId}, App Version {PreReleaseVersion}, Build Version {BundleVersion}. It could be due to:\n" + "  * The build was never actually uploaded to AppStoreConnect to TestFlight\n" + "  * A later version was already there, and Apple changed the version number automatically. Run again with -CheckVersion -SkipUpload to check\n" + "  * There was a problem with the app. Check your email (or others on your team) to see if Apple rejected the app after uploading", BundleId, PreReleaseVersion, BundleVersion)
528   Возвращает false
531 Объявляет — string BuildVersion = BundleVersion;
541 Вызывает Logger.LogInformation("Found a build with version: {BuildVersion} [id is {Id}]", BuildVersion, BuildId)
543 Объявляет — int Attempts = 0;
544 Цикл с условием — while (Attempts < 5)
546   Если Attempts > 0
548     Вызывает Thread.Sleep(30 * 1000)
550   Операция — Attempts++
552   Защищённый блок — try
554     Объявляет — string LocId = GetLocalizationId(BuildId);
556     Объявляет — bool bUpdateSucceeded;
557     Если LocId == null
559       Записывает в bUpdateSucceeded значение CreateWhatsNew(BuildId, Text)
562     Иначе
563       Записывает в bUpdateSucceeded значение SetWhatsNew(LocId, Text)
565     Если bUpdateSucceeded
567       Вызывает GetLocalizationId(BuildId)
568       Возвращает true
570     Возвращает false
572     Обработчик исключения — catch (AggregateException Ex)
574       Вызывает Ex.Handle(x => { Logger.LogWarning("Got an unknown exception ('{Exception}') while updating the WhatsNew of the build. Will try again...", Ex.Message); return true; } )
580       Возвращает false
584 Возвращает false
```

<a id="sym-3345"></a>

## GetInfoFromXcArchive

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 587 · method

```
GetInfoFromXcArchive(DirectoryReference XcArchive, out string BundleId, out string AppVersion, out string BundleVersion, out string CommandLine)
```

AST · строки 587–654

```
589 Записывает в BundleId значение null
590 Записывает в AppVersion значение null
591 Записывает в BundleVersion значение null
592 Объявляет — FileReference Plist = FileReference.Combine(XcArchive, "Info.plist");
594 Объявляет — string[] Lines = FileReference.ReadAllLines(Plist);
595 Объявляет — bool bMatchBundleId = false;
596 Объявляет — bool bMatchAppVersion = false;
597 Объявляет — bool bMatchBundleVersion = false;
598 Перебор — foreach (string Line in Lines)
600   Если bMatchBundleId || bMatchAppVersion || bMatchBundleVersion
602     Объявляет — Match Match = Regex.Match(Line, @"\<string\>(.*)\<\/string\>");
603     Если Match.Success
605       Если bMatchBundleId
607         Записывает в BundleId значение Match.Groups[1].Value
609       Иначе
609         Если bMatchAppVersion
611           Записывает в AppVersion значение Match.Groups[1].Value
613         Иначе
613           Если bMatchBundleVersion
615             Записывает в BundleVersion значение Match.Groups[1].Value
618     Записывает в bMatchBundleId значение bMatchAppVersion = bMatchBundleVersion = false
620   Иначе
620     Если Line.Contains("CFBundleIdentifier")
622       Записывает в bMatchBundleId значение true
624     Иначе
624       Если Line.Contains("CFBundleShortVersionString")
626         Записывает в bMatchAppVersion значение true
628       Иначе
628         Если Line.Contains("CFBundleVersion")
630           Записывает в bMatchBundleVersion значение true
634 Если BundleId == null || AppVersion == null || BundleVersion == null
636   Выбрасывает исключение — throw new Exception($"Failed to get bundle ID and versions from {Plist}");
639 Записывает в CommandLine значение ""
641 Объявляет — DirectoryReference ProductsDir = DirectoryReference.Combine(XcArchive, "Products", "Applications");
642 Перебор — foreach (DirectoryReference AppDir in DirectoryReference.EnumerateDirectories(ProductsDir, "*.app"))
644   Объявляет — FileReference CmdLineFile = FileReference.Combine(AppDir, "uecommandline.txt");
645   Если FileReference.Exists(CmdLineFile)
647     Если CommandLine != ""
649       Выбрасывает исключение — throw new Exception("Multiple .app's in the .xcarchive. This is unexpected");
651     Записывает в CommandLine значение File.ReadAllText(CmdLineFile.FullName).Trim()
```

<a id="sym-3346"></a>

## JwtTokenClient

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 659 · method

```
JwtTokenClient(FileReference ProjectFile)
```

Границы Ctags · строки 659–665

```
661 Записывает в projectFile значение ProjectFile
663 Записывает в client значение new HttpClient()
664 Записывает в client.BaseAddress значение new Uri("https://api.appstoreconnect.apple.com/v1/")
```

<a id="sym-3347"></a>

## CheckExpiration

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 681 · method

```
CheckExpiration()
```

AST · строки 681–690

```
683 Если token == "" || DateTime.UtcNow.AddSeconds(30) > expirationDate
685   Вызывает CreateJWTToken()
688   Записывает в client.DefaultRequestHeaders.Authorization значение new AuthenticationHeaderValue("Bearer", token)
```

<a id="sym-3348"></a>

## CreateJWTToken

Source/Programs/AutomationTool/Apple/ExportAppleBuild.Automation.cs, строка 692 · method

```
CreateJWTToken()
```

AST · строки 692–758

```
695 Объявляет — ConfigHierarchy SharedPlatformIni = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, projectFile?.Directory, UnrealTargetPlatform.Mac);
696 Объявляет — string IssuerID, KeyID, KeyPath;
697 Объявляет — string P8Path;
698 Если SharedPlatformIni.TryGetValue("/Script/MacTargetPlatform.XcodeProjectSettings", "AppStoreConnectIssuerID", out IssuerID) && SharedPlatformIni.TryGetValue("/Script/MacTargetPlatform.XcodeProjectSettings", "AppStoreConnectKeyID", out KeyID) && SharedPlatformIni.TryGetValue("/Script/MacTargetPlatform.XcodeProjectSettings", "AppStoreConnectKeyPath", out KeyPath)
702   Записывает в P8Path значение AppleExports.ConvertFilePath(projectFile?.Directory, KeyPath).FullName
705 Иначе
706   Выбрасывает исключение — throw new Exception("Checking the version, or setting WhatsNew requires the AppStoreConnect API, which needs these config properties:\n" + "  [/Script/MacTargetPlatform.XcodeProjectSettings]\n" + "  AppStoreConnectIssuerID\n" + "  AppStoreConnectKeyID\n" + "  AppStoreConnectKeyPath\n" + "to be set correctly in your Engine config files. Note that you don't need to set bUseAppStoreConnect to true for this to work");
717 Объявляет — ECDsa Key;
718 Область использования — using (TextReader P8Reader = File.OpenText(P8Path))
720   Объявляет — ECPrivateKeyParameters ECPrivateKeyParameters = (ECPrivateKeyParameters)new Org.BouncyCastle.OpenSsl.PemReader(P8Reader).ReadObject();
722   Объявляет — Org.BouncyCastle.Math.EC.ECPoint Q = ECPrivateKeyParameters.Parameters.G.Multiply(ECPrivateKeyParameters.D).Normalize();
723   Объявляет — ECParameters MsEcp = new ECParameters { Curve = ECCurve.NamedCurves.nistP256, Q = { X = Q.AffineXCoord.GetEncoded(), Y = Q.AffineYCoord.GetEncoded() }, D = ECPrivateKeyParameters.D.ToByteArrayUnsigned() };
731   Записывает в Key значение ECDsa.Create(MsEcp)
735 Объявляет — ECDsaSecurityKey SecurityKey = new ECDsaSecurityKey(Key) { KeyId = KeyID };
736 Объявляет — SigningCredentials Credentials = new SigningCredentials(SecurityKey, SecurityAlgorithms.EcdsaSha256);
737 Объявляет — JwtHeader Header = new JwtHeader(Credentials);
740 Записывает в expirationDate значение DateTime.UtcNow.AddMinutes(19)
744 Объявляет — JwtPayload Payload = new JwtPayload { { "aud", "appstoreconnect-v1" }, { "exp", (long)(expirationDate - DateTime.UnixEpoch).TotalSeconds }, { "iss", IssuerID } };
752 Объявляет — JwtSecurityToken JwtToken = new JwtSecurityToken(Header, Payload);
753 Записывает в token значение new JwtSecurityTokenHandler().WriteToken(JwtToken)
```

<a id="sym-3349"></a>

## CtrlHandler

Source/Programs/AutomationTool/AutomationUtils/Automation.cs, строка 35 · method

```
CtrlHandler(CtrlTypes EventType)
```

AST · строки 35–44

```
37 Вызывает Domain_ProcessExit(null, null)
38 Если EventType == CtrlTypes.CTRL_C_EVENT
41   Вызывает Environment.Exit(3)
43 Возвращает true
```

<a id="sym-3350"></a>

## Domain_ProcessExit

Source/Programs/AutomationTool/AutomationUtils/Automation.cs, строка 46 · method

```
Domain_ProcessExit(object sender, EventArgs e)
```

AST · строки 46–54

```
49 Если ShouldKillProcesses && OperatingSystem.IsWindows()
51   Вызывает ProcessManager.KillAll()
53 Вызывает Trace.Close()
```

<a id="sym-3351"></a>

## ProcessAsync

Source/Programs/AutomationTool/AutomationUtils/Automation.cs, строка 61 · method

```
ProcessAsync(ParsedCommandLine AutomationToolCommandLine, HashSet<FileReference> ScriptModuleAssemblies)
```

AST · строки 61–238

```
63 Вызывает GlobalCommandLine.Initialize(AutomationToolCommandLine)
66 Объявляет — AppDomain Domain = AppDomain.CurrentDomain;
67 Обновляет Domain.ProcessExit операцией += с Domain_ProcessExit
68 Обновляет Domain.DomainUnload операцией += с Domain_ProcessExit
69 Вызывает HostPlatform.Current.SetConsoleCtrlHandler(CtrlHandlerDelegateInstance)
71 Защищённый блок — try
73   Записывает в IsBuildMachine значение GlobalCommandLine.BuildMachine
74   Если !IsBuildMachine
76     Объявляет — int Value;
77     Если int.TryParse(Environment.GetEnvironmentVariable("IsBuildMachine"), out Value) && Value != 0
79       Записывает в IsBuildMachine значение true
83   Вызывает Logger.LogDebug("IsBuildMachine={IsBuildMachine}", IsBuildMachine)
84   Вызывает Environment.SetEnvironmentVariable("IsBuildMachine", IsBuildMachine ? "1" : "0")
87   Вызывает Log.EventParser.AddMatchers(LogMatcherCollections.AutomationUtilsMatchers)
88   Вызывает Log.EventParser.AddMatchers(LogMatcherCollections.UBTMatchers)
91   Объявляет — string TelemetryFile = GlobalCommandLine.TelemetryPath;
92   Объявляет — JsonTracer Tracer = JsonTracer.TryRegisterAsGlobalTracer();
95   Записывает в ShouldKillProcesses значение !GlobalCommandLine.NoKill
96   Вызывает Logger.LogDebug("ShouldKillProcesses={ShouldKillProcesses}", ShouldKillProcesses)
98   Если AutomationToolCommandLine.CommandsToExecute.Count == 0
100     Если GlobalCommandLine.Help
102       Вызывает DisplayHelp(AutomationToolCommandLine.GlobalParameters)
103       Возвращает ExitCode.Success
105     Если GlobalCommandLine.CompileOnly
107       Возвращает ExitCode.Success
112   Если GlobalCommandLine.NoAutoSDK
114     Вызывает PlatformExports.PreventAutoSDKSwitching()
118   Вызывает Logger.LogDebug("Setting up command environment.")
119   Вызывает CommandUtils.InitCommandEnvironment()
122   Вызывает LogUtils.AddLogFileListener(new DirectoryReference(CommandUtils.CmdEnv.LogFolder), new DirectoryReference(CommandUtils.CmdEnv.FinalLogFolder))
123   Если LogUtils.FinalLogFileName != LogUtils.LogFileName
125     Вызывает Logger.LogInformation("Final log location: {Location}", LogUtils.FinalLogFileName)
129   Если !UnrealBuildTool.PlatformExports.Initialize(Environment.GetCommandLineArgs(), Log.Logger)
131     Вызывает Logger.LogInformation("Failed to initialize UBT")
132     Возвращает ExitCode.Error_Unknown
136   Если !CommandUtils.CmdEnv.IsChildInstance
138     Вызывает ProjectUtils.CleanupFolders()
142   Область использования — using (GlobalTracer.Instance.BuildSpan("ScriptLoad").StartActive())
144     Вызывает ScriptManager.LoadScriptAssemblies(ScriptModuleAssemblies, Logger)
147   Если GlobalCommandLine.List
149     Вызывает ListAvailableCommands(ScriptManager.Commands)
150     Возвращает ExitCode.Success
153   Если GlobalCommandLine.Help
155     Вызывает DisplayHelp(AutomationToolCommandLine.CommandsToExecute, ScriptManager.Commands)
156     Возвращает ExitCode.Success
160   Вызывает CommandUtils.InitP4Support(AutomationToolCommandLine.CommandsToExecute, ScriptManager.Commands)
161   Если CommandUtils.P4Enabled
163     Вызывает Logger.LogDebug("Setting up Perforce environment.")
164     Область использования — using (GlobalTracer.Instance.BuildSpan("InitP4").StartActive())
166       Вызывает CommandUtils.InitP4Environment()
167       Вызывает CommandUtils.InitDefaultP4Connection()
171   Защищённый блок — try
174     Объявляет — ExitCode Result = await ExecuteAsync(AutomationToolCommandLine.CommandsToExecute, ScriptManager.Commands);
175     Если TelemetryFile != null
177       Вызывает Directory.CreateDirectory(Path.GetDirectoryName(TelemetryFile))
178       Вызывает CommandUtils.Telemetry.Write(TelemetryFile)
181     Возвращает Result
183   finally
186     Вызывает TraceSpan.Flush()
188     Если Tracer != null
190       Вызывает Tracer.Flush()
194   Обработчик исключения — catch (AutomationException Ex)
197     Если Ex.OutputFormat == AutomationExceptionOutputFormat.Silent
199       Вызывает Logger.LogDebug("{Arg0}", ExceptionUtils.FormatExceptionDetails(Ex))
201     Иначе
201       Если Ex.OutputFormat == AutomationExceptionOutputFormat.Minimal
203         Вызывает Logger.LogInformation(Ex, "{Message}", Ex.ToString().Replace("\n", "\n  "))
204         Вызывает Logger.LogDebug(Ex, "{Details}", ExceptionUtils.FormatExceptionDetails(Ex))
206       Иначе
206         Если Ex.OutputFormat == AutomationExceptionOutputFormat.MinimalError
208           Вызывает Logger.LogError(Ex, "{Message}", Ex.ToString().Replace("\n", "\n  "))
209           Вызывает Logger.LogDebug(Ex, "{Details}", ExceptionUtils.FormatExceptionDetails(Ex))
212         Иначе
213           Вызывает Log.WriteException(Ex, LogUtils.FinalLogFileName)
217     Возвращает Ex.ErrorCode
219   Обработчик исключения — catch (Exception Ex)
222     Вызывает Log.WriteException(Ex, LogUtils.FinalLogFileName)
223     Возвращает ExitCode.Error_Unknown
225 finally
230   Вызывает NoThrow(() => CommandUtils.ClearDirStack(), "Clear Dir Stack")
233   Вызывает NoThrow(() => { if (ShouldKillProcesses && OperatingSystem.IsWindows()) ProcessManager.KillAll(); }, "Kill All Processes")
```

<a id="sym-3352"></a>

## NoThrow

Source/Programs/AutomationTool/AutomationUtils/Automation.cs, строка 247 · method

```
NoThrow(System.Action Action, string ActionDesc)
```

AST · строки 247–257

```
249 Защищённый блок — try
251   Вызывает Action()
253   Обработчик исключения — catch (Exception Ex)
255     Вызывает Logger.LogError(Ex, "Exception performing nothrow action \"{ActionDesc}\": {Exception}", ActionDesc, ExceptionUtils.FormatException(Ex))
```

<a id="sym-3353"></a>

## ExecuteAsync

Source/Programs/AutomationTool/AutomationUtils/Automation.cs, строка 264 · method

```
ExecuteAsync(List<CommandInfo> CommandsToExecute, Dictionary<string, Type> Commands)
```

AST · строки 264–344

```
266 Объявляет — ServiceCollection serviceCollection = new ServiceCollection();
267 Вызывает serviceCollection.AddLogging(builder => builder.AddEpicDefault())
268 Вызывает serviceCollection.AddHorde(options => options.AllowAuthPrompt = !CommandUtils.IsBuildMachine)
270 Вызывает serviceCollection.AddScoped<BuildCommandContainer>()
271 Вызывает serviceCollection.AddCloudStorage((CloudStorageOptions options) => { BuildCommandContainer currentBuildCommand = CommandUtils.ServiceScope.ServiceProvider.GetService<BuildCommandContainer>(); string projectFile = currentBuildCommand.CurrentCommand.ParseParamValue("Project"); options.ReadFromIni(projectFile != null ? new FileReference(projectFile) : null /* no project file specified, only engine inis will be applied */); options.AllowAuthPrompt = !CommandUtils.IsBuildMachine; options.FindExecutablesFromUnrealRoot(); options.EchoZenCliToStdout = true; options.ReadFromEnv(); options.OnProcessCreated += process => ProcessManager.AddProcess(ZenUATProcessUtil.GetUATProcessStub(process)); options.OnProcessExited += process => ProcessManager.RemoveProcess(ZenUATProcessUtil.GetUATProcessStub(process)); })
287 Объявляет — await using ServiceProvider serviceProvider = serviceCollection.BuildServiceProvider();
288 Защищённый блок — try
290   Записывает в CommandUtils.ServiceProvider значение serviceProvider
292   Вызывает Logger.LogInformation("Executing commands...")
293   Цикл — for (int CommandIndex = 0; CommandIndex < CommandsToExecute.Count; ++CommandIndex)
295     Объявляет — CommandInfo CommandInfo = CommandsToExecute[CommandIndex];
296     Вызывает Logger.LogDebug("Attempting to execute {CommandInfo}", CommandInfo.ToString())
297     Объявляет — Type CommandType;
298     Если !Commands.TryGetValue(CommandInfo.CommandName, out CommandType)
300       Выбрасывает исключение — throw new AutomationException("Failed to find command {0}", CommandInfo.CommandName);
305     Объявляет — using IServiceScope serviceScope = serviceProvider.CreateScope();
306     Записывает в CommandUtils.ServiceScope значение serviceScope
308     Объявляет — BuildCommand Command = (BuildCommand)Activator.CreateInstance(CommandType);
311     Объявляет — BuildCommandContainer buildCommandContainer = serviceScope.ServiceProvider.GetService<BuildCommandContainer>();
312     Записывает в buildCommandContainer.CurrentCommand значение Command
314     Записывает в Command.Params значение CommandInfo.Arguments.ToArray()
315     Защищённый блок — try
317       Объявляет — ExitCode Result = await Command.ExecuteAsync();
318       Если Result != ExitCode.Success
320         Возвращает Result
322       Вызывает Logger.LogInformation("BUILD SUCCESSFUL")
324     finally
327       Объявляет — IDisposable CommandDisposable = Command as IDisposable;
328       Если CommandDisposable != null
330         Вызывает CommandDisposable.Dispose()
335     Вызывает CommandUtils.ClearDirStack()
337   Возвращает ExitCode.Success
339 finally
341   Записывает в CommandUtils.ServiceProvider значение null!
342   Записывает в CommandUtils.ServiceScope значение null!
```

<a id="sym-3354"></a>

## DisplayHelp

Source/Programs/AutomationTool/AutomationUtils/Automation.cs, строка 351 · method

```
DisplayHelp(List<CommandInfo> CommandsToExecute, Dictionary<string, Type> Commands)
```

AST · строки 351–366

```
353 Цикл — for (int CommandIndex = 0; CommandIndex < CommandsToExecute.Count; ++CommandIndex)
355   Объявляет — CommandInfo CommandInfo = CommandsToExecute[CommandIndex];
356   Объявляет — Type CommandType;
357   Если Commands.TryGetValue(CommandInfo.CommandName, out CommandType) == false
359     Вызывает Logger.LogError("Help: Failed to find command {CommandName}", CommandInfo.CommandName)
362   Иначе
363     Вызывает CommandUtils.Help(CommandType)
```

<a id="sym-3355"></a>

## DisplayHelp

Source/Programs/AutomationTool/AutomationUtils/Automation.cs, строка 371 · method

```
DisplayHelp(Dictionary<string, string> ParamDict)
```

AST · строки 371–379

```
373 Вызывает HelpUtils.PrintHelp("Automation Help:", @"Executes scripted commands

AutomationTool [-verbose] [-Help|-List|-CompileOnly] [-p4] Command0 [-Arg0 -Arg1 -Arg2 ...] Command1 [-Arg0 -Arg1 ...] Command2 [-Arg0 ...] CommandN ... [EnvVar0=MyValue0 ... EnvVarN=MyValueN]", ParamDict.ToList())
378 Вызывает CommandUtils.LogHelp(typeof(Automation))
```

<a id="sym-3356"></a>

## ListAvailableCommands

Source/Programs/AutomationTool/AutomationUtils/Automation.cs, строка 385 · method

```
ListAvailableCommands(Dictionary<string, Type> Commands)
```

AST · строки 385–403

```
387 Объявляет — string Message = Environment.NewLine;
388 Обновляет Message операцией += с "Available commands:" + Environment.NewLine
389 Объявляет — string AssemblyName = "";
390 Перебор — foreach (KeyValuePair<string, Type> AvailableCommand in Commands.OrderBy(Command => Command.Value.Assembly.GetName().Name).ThenBy(Command => Command.Key))
393   Объявляет — string NewAssemblyName = AvailableCommand.Value.Assembly.GetName().Name;
394   Если !String.Equals(AssemblyName, NewAssemblyName)
396     Записывает в AssemblyName значение NewAssemblyName
397     Обновляет Message операцией += с $"  {AssemblyName}:\n"
399   Обновляет Message операцией += с String.Format($"    {AvailableCommand.Key}\n")
402 Вызывает Logger.LogInformation("{Text}", Message)
```

<a id="sym-3357"></a>

## Initialize

Source/Programs/AutomationTool/AutomationUtils/Automation.cs, строка 454 · method

```
Initialize(ParsedCommandLine AutomationToolCommandLine)
```

AST · строки 454–477

```
456 Записывает в BuildMachine значение AutomationToolCommandLine.IsSetGlobal("-BuildMachine")
457 Записывает в NoKill значение AutomationToolCommandLine.IsSetGlobal("-NoKill")
458 Записывает в Help значение AutomationToolCommandLine.IsSetGlobal("-Help")
459 Записывает в NoAutoSDK значение AutomationToolCommandLine.IsSetGlobal("-NoAutoSDK")
460 Записывает в List значение AutomationToolCommandLine.IsSetGlobal("-List")
461 Записывает в CompileOnly значение AutomationToolCommandLine.IsSetGlobal("-CompileOnly")
462 Записывает в TelemetryPath значение (string)AutomationToolCommandLine.GetValueUnchecked("-Telemetry")
463 Записывает в Verbose значение AutomationToolCommandLine.IsSetGlobal("-Verbose")
464 Записывает в AllowStdOutLogVerbosity значение AutomationToolCommandLine.IsSetGlobal("-AllowStdOutLogVerbosity")
465 Записывает в UTF8Output значение AutomationToolCommandLine.IsSetGlobal("-UTF8Output")
466 Записывает в UseLocalBuildStorage значение AutomationToolCommandLine.IsSetGlobal("-UseLocalBuildStorage")
467 Записывает в Submit значение AutomationToolCommandLine.IsSetGlobal("-Submit")
468 Записывает в NoSubmit значение AutomationToolCommandLine.IsSetGlobal("-NoSubmit")
469 Записывает в P4 значение AutomationToolCommandLine.IsSetGlobal("-P4")
470 Записывает в NoP4 значение AutomationToolCommandLine.IsSetGlobal("-NoP4")
472 Объявляет — int WaitTimeMs;
473 Если int.TryParse((string)AutomationToolCommandLine.GetValueUnchecked("-WaitForStdStreams"), out WaitTimeMs)
475   Записывает в WaitForStdStreams значение WaitTimeMs
```

<a id="sym-3358"></a>

## AutomationException

Source/Programs/AutomationTool/AutomationUtils/AutomationException.cs, строка 45 · method

```
AutomationException(string Msg)
```

Границы Ctags · строки 45–48

```
47 Пустое тело функции.
```

<a id="sym-3359"></a>

## AutomationException

Source/Programs/AutomationTool/AutomationUtils/AutomationException.cs, строка 50 · method

```
AutomationException(ExitCode ErrorCode, string Msg)
```

Границы Ctags · строки 50–54

```
53 Записывает в this.ErrorCode значение ErrorCode
```

<a id="sym-3360"></a>

## AutomationException

Source/Programs/AutomationTool/AutomationUtils/AutomationException.cs, строка 56 · method

```
AutomationException(Exception InnerException, string Format, params object[] Args)
```

Границы Ctags · строки 56–59

```
58 Пустое тело функции.
```

<a id="sym-3361"></a>

## AutomationException

Source/Programs/AutomationTool/AutomationUtils/AutomationException.cs, строка 61 · method

```
AutomationException(ExitCode ErrorCode, Exception InnerException, string Format, params object[] Args)
```

Границы Ctags · строки 61–65

```
64 Записывает в this.ErrorCode значение ErrorCode
```

<a id="sym-3362"></a>

## AutomationException

Source/Programs/AutomationTool/AutomationUtils/AutomationException.cs, строка 67 · method

```
AutomationException(string Format, params object[] Args)
```

Границы Ctags · строки 67–70

```
69 Пустое тело функции.
```

<a id="sym-3363"></a>

## AutomationException

Source/Programs/AutomationTool/AutomationUtils/AutomationException.cs, строка 72 · method

```
AutomationException(ExitCode ErrorCode, string Format, params object[] Args)
```

Границы Ctags · строки 72–76

```
75 Записывает в this.ErrorCode значение ErrorCode
```

<a id="sym-3364"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/AutomationException.cs, строка 78 · method

```
ToString()
```

AST · строки 78–81

```
80 Возвращает Message
```

<a id="sym-3365"></a>

## ParseParam

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 37 · method

```
ParseParam(string Param)
```

AST · строки 37–40

```
39 Возвращает ParseParam(Params, Param)
```

<a id="sym-3366"></a>

## ParseParamValue

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 51 · method

```
ParseParamValue(string Param, string? Default = null, string? ObsoleteParam = null)
```

AST · строки 51–74

```
53 Объявляет — string ParamValue = ParseParamValue(Params, Param, null);
55 Если ObsoleteParam != null
57   Объявляет — string ObsoleteParamValue = ParseParamValue(Params, ObsoleteParam, null);
59   Если ObsoleteParamValue != null
61     Если ParamValue == null
63       Вызывает Logger.LogWarning("Param name \"{ObsoleteParam}\" is deprecated, use \"{Param}\" instead.", ObsoleteParam, Param)
66     Иначе
67       Вызывает Logger.LogWarning("Deprecated param name \"{ObsoleteParam}\" was ignored because \"{Param}\" was set.", ObsoleteParam, Param)
73 Возвращает ParamValue ?? Default
```

<a id="sym-3367"></a>

## ParseSetPropertyValue

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 84 · method

```
ParseSetPropertyValue(string propertyName, string? Default = null)
```

AST · строки 84–87

```
86 Возвращает ParseParamValue(Params, $"set:{propertyName}", Default)
```

<a id="sym-3368"></a>

## ParseOptionalStringParam

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 94 · method

```
ParseOptionalStringParam(string Param)
```

AST · строки 94–97

```
96 Возвращает ParseParamValue(Param, null)
```

<a id="sym-3369"></a>

## ParseRequiredStringParam

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 104 · method

```
ParseRequiredStringParam(string Param)
```

AST · строки 104–112

```
106 Объявляет — string? value = ParseOptionalStringParam(Param);
107 Если value == null
109   Выбрасывает исключение — throw new AutomationException("Missing -{0}=... parameter", Param);
111 Возвращает value
```

<a id="sym-3370"></a>

## ParseOptionalFileReferenceParam

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 119 · method

```
ParseOptionalFileReferenceParam(string Param)
```

AST · строки 119–130

```
121 Объявляет — string? stringValue = ParseParamValue(Param);
122 Если stringValue == null
124   Возвращает null
127 Иначе
128   Возвращает new FileReference(stringValue)
```

<a id="sym-3371"></a>

## ParseRequiredFileReferenceParam

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 137 · method

```
ParseRequiredFileReferenceParam(string Param)
```

AST · строки 137–145

```
139 Объявляет — FileReference? value = ParseOptionalFileReferenceParam(Param);
140 Если value == null
142   Выбрасывает исключение — throw new AutomationException("Missing -{0}=... parameter", Param);
144 Возвращает value
```

<a id="sym-3372"></a>

## ParseOptionalDirectoryReferenceParam

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 152 · method

```
ParseOptionalDirectoryReferenceParam(string Param)
```

AST · строки 152–163

```
154 Объявляет — string? stringValue = ParseOptionalStringParam(Param);
155 Если stringValue == null
157   Возвращает null
160 Иначе
161   Возвращает new DirectoryReference(stringValue)
```

<a id="sym-3373"></a>

## ParseRequiredDirectoryReferenceParam

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 170 · method

```
ParseRequiredDirectoryReferenceParam(string Param)
```

AST · строки 170–178

```
172 Объявляет — DirectoryReference? value = ParseOptionalDirectoryReferenceParam(Param);
173 Если value == null
175   Выбрасывает исключение — throw new AutomationException("Missing -{0}=... parameter", Param);
177 Возвращает value
```

<a id="sym-3374"></a>

## ParseParamValues

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 223 · method

```
ParseParamValues(string Param)
```

AST · строки 223–226

```
225 Возвращает ParseParamValues(Params, Param)
```

<a id="sym-3375"></a>

## ParseParamBool

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 235 · method

```
ParseParamBool(string Param, bool Default = false)
```

AST · строки 235–239

```
237 Объявляет — string boolValue = ParseParamValue(Params, Param, Default.ToString());
238 Возвращает bool.Parse(boolValue)
```

<a id="sym-3376"></a>

## ParseParamInt

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 248 · method

```
ParseParamInt(string Param, int Default = 0)
```

AST · строки 248–252

```
250 Объявляет — string num = ParseParamValue(Params, Param, Default.ToString());
251 Возвращает int.Parse(num)
```

<a id="sym-3377"></a>

## ParseParamNullableInt

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 260 · method

```
ParseParamNullableInt(string Param)
```

AST · строки 260–271

```
262 Объявляет — string value = ParseParamValue(Params, Param, null);
263 Если value == null
265   Возвращает null
268 Иначе
269   Возвращает int.Parse(value)
```

<a id="sym-3378"></a>

## ParseProjectString

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 277 · method

```
ParseProjectString(string originalProjectName)
```

AST · строки 277–311

```
279 Объявляет — FileReference? projectFullPath = null;
281 Если string.IsNullOrEmpty(originalProjectName)
283   Возвращает null
286 Объявляет — string projectName = originalProjectName;
287 Записывает в projectName значение projectName.Trim(new char[] { '\"' })
288 Если projectName.IndexOfAny(new char[] { '\\', '/' }) < 0
290   Записывает в projectName значение CombinePaths(CmdEnv.LocalRoot, projectName, projectName + ".uproject")
292 Иначе
292   Если !FileExists_NoExceptions(projectName)
294     Записывает в projectName значение CombinePaths(CmdEnv.LocalRoot, projectName)
296 Если FileExists_NoExceptions(projectName)
298   Записывает в projectFullPath значение new FileReference(projectName)
301 Иначе
302   Объявляет — BranchInfo Branch = new BranchInfo();
303   Объявляет — BranchInfo.BranchUProject GameProj = Branch.FindGame(originalProjectName);
304   Если GameProj != null
306     Записывает в projectFullPath значение GameProj.FilePath
310 Возвращает projectFullPath
```

<a id="sym-3379"></a>

## ParseProjectParam

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 317 · method

```
ParseProjectParam()
```

AST · строки 317–353

```
319 Объявляет — FileReference? projectFullPath = null;
321 Объявляет — bool bForeign = ParseParam("foreign");
322 Объявляет — bool bForeignCode = ParseParam("foreigncode");
323 Если bForeign
325   Объявляет — string destSample = ParseParamValue("DestSample", "CopiedHoverShip");
326   Объявляет — string dest = ParseParamValue("ForeignDest", CombinePaths(@"C:\testue\foreign\", destSample + "_ _Dir"));
327   Записывает в projectFullPath значение new FileReference(CombinePaths(dest, destSample + ".uproject"))
329 Иначе
329   Если bForeignCode
331     Объявляет — string destSample = ParseParamValue("DestSample", "PlatformerGame");
332     Объявляет — string dest = ParseParamValue("ForeignDest", CombinePaths(@"C:\testue\foreign\", destSample + "_ _Dir"));
333     Записывает в projectFullPath значение new FileReference(CombinePaths(dest, destSample + ".uproject"))
336   Иначе
337     Объявляет — string originalProjectName = ParseParamValue("project", "");
339     Если string.IsNullOrEmpty(originalProjectName)
341       Возвращает null
344     Записывает в projectFullPath значение ParseProjectString(originalProjectName)
346     Если projectFullPath == null || !FileExists_NoExceptions(projectFullPath.FullName)
348       Выбрасывает исключение — throw new AutomationException("Could not find a project file {0}.", originalProjectName);
352 Возвращает projectFullPath
```

<a id="sym-3380"></a>

## CheckParamsArePresent

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 392 · method

```
CheckParamsArePresent(params string[] args)
```

AST · строки 392–407

```
394 Объявляет — List<string> missingParams = new List<string>();
395 Перебор — foreach (string arg in args)
397   Если ParseParamValue(arg, null) == null
399     Вызывает missingParams.Add(arg)
403 Если missingParams.Count > 0
405   Выбрасывает исключение — throw new AutomationException("Params {0} are missing but required. Required params are {1}", string.Join(",", missingParams), string.Join(",", args));
```

<a id="sym-3381"></a>

## ExecuteBuild

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 412 · method

```
ExecuteBuild()
```

AST · строки 412–415

```
414 Выбрасывает исключение — throw new AutomationException("Either Execute() or ExecuteBuild() should be implemented for {0}", GetType().Name);
```

<a id="sym-3382"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 420 · method

```
Execute()
```

AST · строки 420–424

```
422 Вызывает ExecuteBuild()
423 Возвращает ExitCode.Success
```

<a id="sym-3383"></a>

## ExecuteAsync

Source/Programs/AutomationTool/AutomationUtils/BuildCommand.cs, строка 429 · method

```
ExecuteAsync()
```

AST · строки 429–432

```
431 Возвращает Task.FromResult(Execute())
```

<a id="sym-3384"></a>

## MsBuild

Source/Programs/AutomationTool/AutomationUtils/BuildUtils.cs, строка 22 · method

```
MsBuild(CommandEnvironment Env, string Project, string Arguments, string LogName)
```

AST · строки 22–39

```
24 Если String.IsNullOrEmpty(Env.FrameworkMsbuildPath)
26   Выбрасывает исключение — throw new AutomationException("Unable to find msbuild.exe at: \"{0}\"", Env.FrameworkMsbuildPath);
28 Если !FileExists(Project)
30   Выбрасывает исключение — throw new AutomationException("Project {0} does not exist!", Project);
32 Объявляет — string RunArguments = MakePathSafeToUseWithCommandLine(Project);
33 Если !String.IsNullOrEmpty(Arguments)
35   Обновляет RunArguments операцией += с " " + Arguments
38 Вызывает RunAndLog(Env, Env.FrameworkMsbuildPath, RunArguments, LogName)
```

<a id="sym-3385"></a>

## BuildSolution

Source/Programs/AutomationTool/AutomationUtils/BuildUtils.cs, строка 50 · method

```
BuildSolution(CommandEnvironment Env, string SolutionFile, string BuildConfig, string BuildPlatform, string LogName = null)
```

AST · строки 50–68

```
52 Если !FileExists(SolutionFile)
54   Выбрасывает исключение — throw new AutomationException(String.Format("Unabled to build Solution {0}. Solution file not found.", SolutionFile));
56 Если String.IsNullOrEmpty(Env.FrameworkMsbuildPath)
58   Выбрасывает исключение — throw new AutomationException("Unable to find msbuild.exe at: \"{0}\"", Env.FrameworkMsbuildPath);
60 Объявляет — string CmdLine = String.Format("\"{0}\" /m /t:Build /p:Configuration=\"{1}\" /p:Platform=\"{2}\" /verbosity:minimal /nologo", SolutionFile, BuildConfig, BuildPlatform);
61 Область использования — using (IScope Scope = GlobalTracer.Instance.BuildSpan("Compile").StartActive())
63   Вызывает Scope.Span.SetTag("solution", Path.GetFileName(SolutionFile))
64   Вызывает Scope.Span.SetTag("platform", "WinC#")
65   Вызывает Scope.Span.SetTag("config", BuildConfig)
66   Вызывает RunAndLog(Env, Env.FrameworkMsbuildPath, CmdLine, LogName)
```

<a id="sym-3386"></a>

## BuildCSharpProject

Source/Programs/AutomationTool/AutomationUtils/BuildUtils.cs, строка 78 · method

```
BuildCSharpProject(CommandEnvironment Env, string ProjectFile, string BuildConfig = "Development", string LogName = null)
```

AST · строки 78–91

```
80 Если !ProjectFile.EndsWith(".csproj")
82   Выбрасывает исключение — throw new AutomationException(String.Format("Unabled to build Project {0}. Not a valid .csproj file.", ProjectFile));
84 Если !FileExists(ProjectFile)
86   Выбрасывает исключение — throw new AutomationException(String.Format("Unabled to build Project {0}. Project file not found.", ProjectFile));
89 Объявляет — string CmdLine = String.Format(@"/verbosity:minimal /nologo /target:Build /property:Configuration={0} /property:Platform=AnyCPU", BuildConfig);
90 Вызывает MsBuild(Env, ProjectFile, CmdLine, LogName)
```

<a id="sym-3387"></a>

## IsProbablyALinuxExe

Source/Programs/AutomationTool/AutomationUtils/BuildUtils.cs, строка 98 · method

```
IsProbablyALinuxExe(string Filename)
```

AST · строки 98–107

```
100 Возвращает Path.GetExtension(Filename) == ".sh" || (( CommandUtils.CombinePaths(Filename).ToLower().Contains(CommandUtils.CombinePaths("Binaries", "Linux").ToLower()) || CommandUtils.CombinePaths(Filename).ToLower().Contains(CommandUtils.CombinePaths("Binaries", "LinuxArm64").ToLower()) || CommandUtils.CombinePaths(Filename).ToLower().Contains(CommandUtils.CombinePaths("Binaries", "ThirdParty").ToLower()) ) && (Path.GetExtension(Filename) == "" || Path.GetExtension(Filename) == "."))
```

<a id="sym-3388"></a>

## IsProbablyAMacOrIOSExe

Source/Programs/AutomationTool/AutomationUtils/BuildUtils.cs, строка 113 · method

```
IsProbablyAMacOrIOSExe(string Filename)
```

AST · строки 113–124

```
115 Возвращает Path.GetExtension(Filename) == ".sh" || Path.GetExtension(Filename) == ".command" || (( CommandUtils.CombinePaths(Filename).ToLower().Contains(CommandUtils.CombinePaths("Binaries", "Mac").ToLower()) || CommandUtils.CombinePaths(Filename).ToLower().Contains(CommandUtils.CombinePaths("Binaries", "IOS").ToLower()) || CommandUtils.CombinePaths(Filename).ToLower().Contains(CommandUtils.CombinePaths("Binaries", "ThirdParty").ToLower()) || CommandUtils.CombinePaths(PathSeparator.Slash, Filename).ToLower().Contains(".app/Contents/MacOS".ToLower()) ) && (Path.GetExtension(Filename) == "" || Path.GetExtension(Filename) == "."))
```

<a id="sym-3389"></a>

## FixUnixFilePermissions

Source/Programs/AutomationTool/AutomationUtils/BuildUtils.cs, строка 130 · method

```
FixUnixFilePermissions(string Filename)
```

AST · строки 130–144

```
132 Объявляет — string Permissions = IsProbablyAMacOrIOSExe(Filename) || IsProbablyALinuxExe(Filename) ? "0755" : "0644";
133 Объявляет — string CommandString = string.Format("-c 'chmod {0} \"{1}\"'", Permissions, Filename.Replace("'", "'\"'\"'"));
134 Объявляет — IProcessResult Result = CommandUtils.Run("sh", CommandString, Options:ERunOptions.SpewIsVerbose);
135 Если Result.ExitCode != 0
138   Объявляет — IProcessResult DirectResult = CommandUtils.Run("chmod", string.Format("{0} \"{1}\"", Permissions, Filename.Replace("'", "'\"'\"'")));
139   Если DirectResult.ExitCode != 0
141     Выбрасывает исключение — throw new AutomationException(String.Format("Command 'sh {0}' failed to chmod \"{1}\" (Exit Code {2}): {3}", CommandString, Filename, Result.ExitCode, Result.Output));
```

<a id="sym-3390"></a>

## LoadConfigHierarchy

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 46 · method

```
LoadConfigHierarchy(DirectoryReference ProjectDir, UnrealTargetPlatform Platform, string CustomConfig)
```

AST · строки 46–50

```
48 Объявляет — ConfigHierarchy BundleConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.InstallBundle, ProjectDir, Platform, CustomConfig);
49 Возвращает BundleConfig
```

<a id="sym-3391"></a>

## LoadBundleConfig

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 52 · method

```
LoadBundleConfig(ConfigHierarchy BundleConfig, out IReadOnlyDictionary<string, BundleSettings> Bundles)
```

AST · строки 52–55

```
54 Вызывает LoadBundleConfig<BundleSettings>(BundleConfig, out Bundles, delegate (BundleSettings Settings, ConfigHierarchy BundleConfig, string Section) { })
```

<a id="sym-3392"></a>

## LoadBundleConfig

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 57 · method

```
LoadBundleConfig(DirectoryReference ProjectDir, UnrealTargetPlatform Platform, string CustomConfig, out IReadOnlyDictionary<string, BundleSettings> Bundles)
```

AST · строки 57–60

```
59 Вызывает LoadBundleConfig<BundleSettings>(ProjectDir, Platform, CustomConfig, out Bundles, delegate (BundleSettings Settings, ConfigHierarchy BundleConfig, string Section) { })
```

<a id="sym-3393"></a>

## LoadBundleSubsetConfig

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 273 · method

```
LoadBundleSubsetConfig(ConfigHierarchy BundleConfig, out IReadOnlyDictionary<string, BundleSubsetSettings> BundlesSubsets)
```

AST · строки 273–316

```
275 Объявляет — Dictionary<string, BundleSubsetSettings> Results = new Dictionary<string, BundleSubsetSettings>();
277 Объявляет — const string BundleDefinitionSubsetPrefix = "InstallBundleSubsetDefinition ";
279 Перебор — foreach (string SectionName in BundleConfig.SectionNames)
281   Если !SectionName.StartsWith(BundleDefinitionSubsetPrefix)
283     Переходит к следующей итерации — continue;
286   Объявляет — BundleSubsetSettings Settings = new BundleSubsetSettings();
287   Записывает в Settings.Name значение SectionName.Substring(BundleDefinitionSubsetPrefix.Length)
290   Объявляет — List<string> Tags;
291   Если BundleConfig.GetArray(SectionName, "Tags", out Tags)
293     Записывает в Settings.Tags значение Tags
296   Иначе
297     Записывает в Settings.Tags значение new List<string>()
301   Объявляет — List<string> FileRegex;
302   Если BundleConfig.GetArray(SectionName, "FileRegex", out FileRegex)
304     Записывает в Settings.FileRegex значение FileRegex
307   Иначе
308     Записывает в Settings.FileRegex значение new List<string>()
312   Вызывает Results.Add(Settings.Name, Settings)
315 Записывает в BundlesSubsets значение Results
```

<a id="sym-3394"></a>

## LoadBundleSubsetConfig

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 318 · method

```
LoadBundleSubsetConfig(DirectoryReference ProjectDir, UnrealTargetPlatform Platform, string CustomConfig, out IReadOnlyDictionary<string, BundleSubsetSettings> BundlesSubsets)
```

AST · строки 318–323

```
321 Объявляет — ConfigHierarchy BundleConfig = LoadConfigHierarchy(ProjectDir, Platform, CustomConfig);
322 Вызывает LoadBundleSubsetConfig(BundleConfig, out BundlesSubsets)
```

<a id="sym-3395"></a>

## MatchBundleSubsetSettings

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 350 · method

```
MatchBundleSubsetSettings(BundleSettings Bundle, string FileName, IReadOnlyDictionary<string, BundleSubsetSettings> InstallBundleSubsets)
```

AST · строки 350–372

```
353 Объявляет — List<BundleSubsetSettings> Results = new List<BundleSubsetSettings>();
356 Перебор — foreach (string Subset in Bundle.Subsets)
358   Если InstallBundleSubsets.TryGetValue(Subset, out BundleSubsetSettings SubsetSettings)
360     Перебор — foreach (string RegexString in SubsetSettings.FileRegex)
362       Если Regex.Match(FileName, RegexString, RegexOptions.IgnoreCase).Success
364         Вызывает Results.Add(SubsetSettings)
365         Выходит из ближайшего цикла или switch — break;
371 Возвращает Results
```

<a id="sym-3396"></a>

## HasPlatformBundleSource

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 417 · method

```
HasPlatformBundleSource(DirectoryReference ProjectDir, UnrealTargetPlatform Platform, string CustomConfig)
```

AST · строки 417–423

```
419 Объявляет — ConfigHierarchy BundleConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.InstallBundle, ProjectDir, Platform, CustomConfig);
420 Возвращает BundleConfig.GetArray("InstallBundleManager.BundleSources", "DefaultBundleSources", out List<string> InstallBundleSources) && InstallBundleSources.Contains("Platform")
```

<a id="sym-3397"></a>

## HasPlatformDLCBundleSource

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 425 · method

```
HasPlatformDLCBundleSource(DirectoryReference ProjectDir, UnrealTargetPlatform Platform, string CustomConfig)
```

AST · строки 425–442

```
427 Объявляет — ConfigHierarchy BundleConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.InstallBundle, ProjectDir, Platform, CustomConfig);
428 Если BundleConfig.GetArray("InstallBundleManager.BundleSources", "DefaultBundleSources", out List<string> InstallBundleSources)
430   Перебор — foreach (string Source in InstallBundleSources)
434     Если Source.EndsWith("PlatformDLC")
436       Возвращает true
441 Возвращает false
```

<a id="sym-3398"></a>

## InferVirtualBundleTagsFromManifest

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 446 · method

```
InferVirtualBundleTagsFromManifest(BuildPatchToolBase.ManifestMetadataOutput ManifestContents)
```

AST · строки 446–466

```
448 Объявляет — List<string> VirtualBundleTags = new List<string>();
449 Если ManifestContents != null
451   Перебор — foreach (BuildPatchToolBase.ManifestMetadataOutput.ManifestMetadataOutputFile TaggedFile in ManifestContents.Files)
453     Если TaggedFile.Tags.Count > 1
455       Перебор — foreach (string TagName in TaggedFile.Tags)
457         Если TagName.Contains("virtual", StringComparison.OrdinalIgnoreCase)
459           Вызывает VirtualBundleTags.AddUnique(TagName)
465 Возвращает VirtualBundleTags
```

<a id="sym-3399"></a>

## InferVirtualBundleTagsFromManifest

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 469 · method

```
InferVirtualBundleTagsFromManifest(string ManifestPath, BuildPatchToolBase.ToolVersion BPTVersion = BuildPatchToolBase.ToolVersion.Live)
```

AST · строки 469–486

```
471 Объявляет — List<string> VirtualBundleTags = new List<string>();
472 Если !string.IsNullOrEmpty(ManifestPath)
474   Объявляет — BuildPatchToolBase.ManifestMetadataOptions MetadataOptions = new BuildPatchToolBase.ManifestMetadataOptions { SourceManifestFilename = ManifestPath };
478   Объявляет — BuildPatchToolBase.ManifestMetadataOutput ManifestMetadataOutput = null;
479   Вызывает BuildPatchToolBase.Get().Execute(MetadataOptions, out ManifestMetadataOutput, BPTVersion)
480   Если ManifestMetadataOutput != null
482     Записывает в VirtualBundleTags значение InferVirtualBundleTagsFromManifest(ManifestMetadataOutput)
485 Возвращает VirtualBundleTags
```

<a id="sym-3400"></a>

## InferNonVirtualBundleTagsFromManifest

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 488 · method

```
InferNonVirtualBundleTagsFromManifest(BuildPatchToolBase.ManifestMetadataOutput ManifestContents)
```

AST · строки 488–505

```
490 Объявляет — List<string> NonVirtualTags = new List<string>();
491 Если ManifestContents != null
493   Объявляет — List<string> VirtualBundleTags = InferVirtualBundleTagsFromManifest(ManifestContents);
496   Перебор — foreach (string Tag in ManifestContents.FileTagList)
498     Если !VirtualBundleTags.Contains(Tag)
500       Вызывает NonVirtualTags.Add(Tag)
504 Возвращает NonVirtualTags
```

<a id="sym-3401"></a>

## InferNonVirtualBundleTagsFromManifest

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 508 · method

```
InferNonVirtualBundleTagsFromManifest(string ManifestPath, BuildPatchToolBase.ToolVersion BPTVersion = BuildPatchToolBase.ToolVersion.Live)
```

AST · строки 508–522

```
510 Объявляет — List<string> NonVirtualTags = new List<string>();
511 Если !string.IsNullOrEmpty(ManifestPath)
513   Объявляет — BuildPatchToolBase.ManifestMetadataOptions MetadataOptions = new BuildPatchToolBase.ManifestMetadataOptions { SourceManifestFilename = ManifestPath };
517   Объявляет — BuildPatchToolBase.ManifestMetadataOutput ManifestMetadataOutput = null;
518   Вызывает BuildPatchToolBase.Get().Execute(MetadataOptions, out ManifestMetadataOutput, BPTVersion)
519   Записывает в NonVirtualTags значение InferNonVirtualBundleTagsFromManifest(ManifestMetadataOutput)
521 Возвращает NonVirtualTags
```

<a id="sym-3402"></a>

## InferVirtualBundleChildTagsFromManifest

Source/Programs/AutomationTool/AutomationUtils/BundleUtils.cs, строка 524 · method

```
InferVirtualBundleChildTagsFromManifest(string VirtualBundleTag, BuildPatchToolBase.ManifestMetadataOutput ManifestContents)
```

AST · строки 524–552

```
526 Объявляет — HashSet<string> ChildTags = [];
527 Если ManifestContents != null
529   Перебор — foreach (BuildPatchToolBase.ManifestMetadataOutput.ManifestMetadataOutputFile TaggedFile in ManifestContents.Files)
531     Если TaggedFile.Tags.Exists(Tag => Tag.Equals(VirtualBundleTag, StringComparison.OrdinalIgnoreCase))
534       Объявляет — List<string> NonVirtualBundleTags = TaggedFile.Tags.FindAll(Tag => !Tag.Contains("virtual", StringComparison.OrdinalIgnoreCase));
535       Перебор — foreach (string ChildTag in NonVirtualBundleTags)
537         Вызывает ChildTags.Add(ChildTag)
540       Если NonVirtualBundleTags.Count == 0
542         Вызывает Console.WriteLine($"Couldn't find the base tag when inferring virtual bundle children for file {TaggedFile.Filename}")
544       Иначе
544         Если NonVirtualBundleTags.Count > 1
546           Вызывает Console.WriteLine($"Found multiple base tags when inferring virtual bundle children for file {TaggedFile.Filename}: Base: {NonVirtualBundleTags[0]}, Found {NonVirtualBundleTags.Count}")
551 Возвращает ChildTags
```

<a id="sym-3403"></a>

## ToJson

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 24 · method

```
ToJson()
```

AST · строки 24–31

```
26 Объявляет — JsonObject Json = new JsonObject();
27 Вызывает Json.AddOrSetFieldValue("namespace", Namespace)
28 Вызывает Json.AddOrSetFieldValue("catalogItemId", CatalogItemId)
29 Вызывает Json.AddOrSetFieldValue("dependencies", Dependencies.ToArray())
30 Возвращает Json
```

<a id="sym-3404"></a>

## FromJson

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 33 · method

```
FromJson(JsonObject Json)
```

AST · строки 33–38

```
35 Записывает в Namespace значение Json.GetStringField("namespace")
36 Записывает в CatalogItemId значение Json.GetStringField("catalogItemId")
37 Записывает в Dependencies значение Json.GetStringArrayField("dependencies").ToHashSet()
```

<a id="sym-3405"></a>

## CloudAppDependencyTree

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 46 · method

```
CloudAppDependencyTree()
```

Границы Ctags · строки 46–50

```
48 Записывает в Aliases значение new Dictionary<string, string>()
49 Записывает в Entries значение new Dictionary<string, Entry>()
```

<a id="sym-3406"></a>

## GetAliases

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 52 · method

```
GetAliases()
```

AST · строки 52–55

```
54 Возвращает Aliases.Keys
```

<a id="sym-3407"></a>

## AddEntry

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 57 · method

```
AddEntry(string CloudAppName, string ArtifactId, string Namespace, string CatalogItemId, List<string> Dependencies)
```

AST · строки 57–83

```
59 Если string.IsNullOrEmpty(CloudAppName)
61   Выбрасывает исключение — throw new ArgumentException("Cannot add an entry with an empty or null cloud app name to a dependency tree.");
63 Если string.IsNullOrEmpty(ArtifactId)
65   Выбрасывает исключение — throw new ArgumentException("Cannot add an entry with an empty or null artifact ID to a dependency tree.");
67 Если string.IsNullOrEmpty(Namespace)
69   Выбрасывает исключение — throw new ArgumentException("Cannot add an entry with an empty or null namespace to a dependency tree.");
71 Если string.IsNullOrEmpty(CatalogItemId)
73   Выбрасывает исключение — throw new ArgumentException("Cannot add an entry with an empty or null catalog ID to a dependency tree.");
75 Объявляет — Entry NewEntry = new Entry { Namespace = Namespace, CatalogItemId = CatalogItemId, Dependencies = Dependencies?.ToHashSet() ?? new HashSet<string>() };
81 Вызывает Entries.Add(ArtifactId, NewEntry)
82 Вызывает Aliases.Add(CloudAppName, ArtifactId)
```

<a id="sym-3408"></a>

## UpdateCloudAppIdValues

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 93 · method

```
UpdateCloudAppIdValues(string CloudAppName, string NewArtifactId, string NewNamespace, string NewCatalogId)
```

AST · строки 93–135

```
95 Если !Aliases.TryGetValue(CloudAppName, out string OldArtifactId)
97   Выбрасывает исключение — throw new ArgumentException($"Cannot update cloud app '{CloudAppName}' because it does not exist in this tree.");
99 Если Entries.ContainsKey(NewArtifactId)
101   Выбрасывает исключение — throw new ArgumentException($"Cannot update cloud app '{CloudAppName}' with the new artifact ID '{NewArtifactId}' because the new value is already present in the tree.");
103 Если NewCatalogId == null
105   Выбрасывает исключение — throw new ArgumentException("Null catalog item ID values are not valid for use in cloud app dependency trees.");
107 Если string.IsNullOrEmpty(NewNamespace)
109   Выбрасывает исключение — throw new ArgumentException("Empty or null namespace values are not valid for use in cloud app dependency trees.");
112 Если Entries.Remove(OldArtifactId, out Entry OldEntry)
114   Записывает в OldEntry.CatalogItemId значение NewCatalogId
115   Записывает в OldEntry.Namespace значение NewNamespace
116   Вызывает Entries.Add(NewArtifactId, OldEntry)
119 Объявляет — List<string> AliasKeys = Aliases.Keys.ToList();
120 Перебор — foreach (var Alias in AliasKeys)
122   Если Aliases.TryGetValue(Alias, out string Id) && Id == OldArtifactId
124     Записывает в Aliases[Alias] значение NewArtifactId
128 Перебор — foreach (KeyValuePair<string, Entry> Node in Entries)
130   Если Node.Value.Dependencies.Remove(OldArtifactId)
132     Вызывает Node.Value.Dependencies.Add(NewArtifactId)
```

<a id="sym-3409"></a>

## SanitizeCloudAppName

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 137 · method

```
SanitizeCloudAppName(string CloudAppName, string BaseAppName)
```

AST · строки 137–140

```
139 Возвращает string.IsNullOrWhiteSpace(CloudAppName) ? BaseAppName : CloudAppName
```

<a id="sym-3410"></a>

## CreateTemplateFromBundleConfig

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 149 · method

```
CreateTemplateFromBundleConfig(string BaseAppName, IReadOnlyDictionary<string, BundleUtils.BundleSettings> Bundles)
```

AST · строки 149–200

```
151 Объявляет — CloudAppDependencyTree TemplateTree = new CloudAppDependencyTree();
152 Объявляет — Dictionary<string, HashSet<string>> CloudAppsToDependencies = new Dictionary<string, HashSet<string>>();
153 Вызывает CloudAppsToDependencies.Add(BaseAppName, new HashSet<string>())
154 Перебор — foreach (BundleUtils.BundleSettings Bundle in Bundles.Values)
156   Если string.IsNullOrWhiteSpace(Bundle.CloudAppNameOverride)
159     Переходит к следующей итерации — continue;
161   Объявляет — string BundleCloudAppName = SanitizeCloudAppName(Bundle.CloudAppNameOverride, BaseAppName);
162   Если !CloudAppsToDependencies.TryGetValue(BundleCloudAppName, out HashSet<string> CloudAppDependencies)
164     Записывает в CloudAppDependencies значение new HashSet<string>()
165     Вызывает CloudAppsToDependencies.Add(BundleCloudAppName, CloudAppDependencies)
168   Объявляет — IEnumerable<BundleUtils.BundleSettings> BundleDependencies = BundleUtils.GetBundleDependencies(Bundle, Bundles);
169   Перебор — foreach (BundleUtils.BundleSettings BundleDependency in BundleDependencies)
171     Если BundleDependency.Name == Bundle.Name
174       Переходит к следующей итерации — continue;
176     Вызывает CloudAppDependencies.Add(SanitizeCloudAppName(BundleDependency.CloudAppNameOverride, BaseAppName))
180 Перебор — foreach (KeyValuePair<string, HashSet<string>> DependencySet in CloudAppsToDependencies)
182   Объявляет — string CloudAppName = DependencySet.Key;
183   Если !TemplateTree.Aliases.ContainsKey(CloudAppName)
185     Вызывает TemplateTree.Aliases.Add(CloudAppName, DependencySet.Key)
187   Если !TemplateTree.Entries.TryGetValue(CloudAppName, out Entry CloudAppEntry)
189     Записывает в CloudAppEntry значение new Entry() { Namespace = "", CatalogItemId = "", Dependencies = DependencySet.Value }
195     Вызывает TemplateTree.Entries.Add(CloudAppName, CloudAppEntry)
199 Возвращает TemplateTree
```

<a id="sym-3411"></a>

## ToJson

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 202 · method

```
ToJson()
```

AST · строки 202–218

```
204 Объявляет — JsonObject Json = new JsonObject();
205 Объявляет — JsonObject AliasesObject = new JsonObject();
206 Объявляет — JsonObject EntriesObject = new JsonObject();
207 Перебор — foreach (KeyValuePair<string, string> Alias in Aliases)
209   Вызывает AliasesObject.AddOrSetFieldValue(Alias.Key, Alias.Value)
211 Перебор — foreach (KeyValuePair<string, Entry> Node in Entries)
213   Вызывает EntriesObject.AddOrSetFieldValue(Node.Key, Node.Value.ToJson())
215 Вызывает Json.AddOrSetFieldValue("aliases", AliasesObject)
216 Вызывает Json.AddOrSetFieldValue("entries", EntriesObject)
217 Возвращает Json
```

<a id="sym-3412"></a>

## FromJson

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 220 · method

```
FromJson(JsonObject Json)
```

AST · строки 220–270

```
222 Если Json.TryGetObjectArrayField("elements", out JsonObject[] Elements)
225   Объявляет — int LatestRevision = 0;
226   Объявляет — JsonObject LatestTree = null;
227   Перебор — foreach (JsonObject Element in Elements)
229     Если !Element.TryGetIntegerField("rvn", out int Revision)
231       Переходит к следующей итерации — continue;
233     Если Revision > LatestRevision
235       Записывает в LatestRevision значение Revision
236       Записывает в LatestTree значение Element
240   Если LatestTree != null
243     Записывает в Json значение LatestTree
246   Иначе
248     Возвращает false
251 Если !Json.TryGetObjectField("aliases", out JsonObject AliasesObject)
253   Возвращает false
255 Если !Json.TryGetObjectField("entries", out JsonObject EntriesObject)
257   Возвращает false
259 Перебор — foreach (string AliasKey in AliasesObject.KeyNames)
261   Вызывает Aliases.Add(AliasKey, AliasesObject.GetStringField(AliasKey))
263 Перебор — foreach (string Artifact in EntriesObject.KeyNames)
265   Объявляет — Entry NewEntry = new Entry();
266   Вызывает NewEntry.FromJson(EntriesObject.GetObjectField(Artifact))
267   Вызывает Entries.Add(Artifact, NewEntry)
269 Возвращает true
```

<a id="sym-3413"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 272 · method

```
ToString()
```

AST · строки 272–275

```
274 Возвращает ToJson().ToJsonString()
```

<a id="sym-3414"></a>

## TryParse

Source/Programs/AutomationTool/AutomationUtils/CloudAppDependencyTree.cs, строка 277 · method

```
TryParse(string JsonText, out CloudAppDependencyTree Tree)
```

AST · строки 277–291

```
279 Записывает в Tree значение null
280 Если !JsonObject.TryParse(JsonText, out JsonObject Json)
282   Возвращает false
284 Объявляет — CloudAppDependencyTree Result = new CloudAppDependencyTree();
285 Если !Result.FromJson(Json)
287   Возвращает false
289 Записывает в Tree значение Result
290 Возвращает true
```

<a id="sym-3415"></a>

## ReadFromIni

Source/Programs/AutomationTool/AutomationUtils/CloudStorageUtils.cs, строка 20 · method

```
ReadFromIni(this CloudStorageOptions options, [CanBeNull] FileReference projectPath)
```

AST · строки 20–52

```
22 Объявляет — Dictionary<UnrealTargetPlatform, ConfigHierarchy> engineConfigs = new Dictionary<UnrealTargetPlatform, ConfigHierarchy>();
23 Объявляет — Dictionary<UnrealTargetPlatform, ConfigHierarchy> gameConfigs = new Dictionary<UnrealTargetPlatform, ConfigHierarchy>();
24 Перебор — foreach (UnrealTargetPlatform targetPlatformType in UnrealTargetPlatform.GetValidPlatforms())
26   Объявляет — DirectoryReference projectDir = projectPath?.Directory;
28   Объявляет — ConfigHierarchy engineConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Engine, projectDir, targetPlatformType);
29   Вызывает engineConfigs.Add(targetPlatformType, engineConfig)
31   Объявляет — ConfigHierarchy gameConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Game, projectDir, targetPlatformType);
32   Вызывает gameConfigs.Add(targetPlatformType, gameConfig)
35 Объявляет — ConfigHierarchy config = engineConfigs[HostPlatform.Current.HostEditorPlatform];
36 Объявляет — bool foundConfig = config.TryGetValueGeneric("StorageServers", "Cloud", out IniCloudConfiguration foundCloudConfig);
38 Если !foundConfig
40   Завершает вызов без значения
43 Объявляет — string host = foundCloudConfig.Host;
44 Если host.Contains(';', StringComparison.OrdinalIgnoreCase)
47   Записывает в host значение host.Split(";").First()
49 Записывает в options.Host значение host
50 Записывает в options.NamespaceId значение foundCloudConfig.BuildsNamespace
51 Записывает в options.BaselineBranch значение foundCloudConfig.BuildsBaselineBranch
```

<a id="sym-3416"></a>

## ReadFromEnv

Source/Programs/AutomationTool/AutomationUtils/CloudStorageUtils.cs, строка 57 · method

```
ReadFromEnv(this CloudStorageOptions options)
```

AST · строки 57–85

```
59 Вложенное определение — string ToEnvKey(string env)
71 Вложенное определение — string SetFromEnv(string envVar, string defaultValue)
82 Записывает в options.Host значение SetFromEnv("UE-CloudPublishHost", options.Host)
83 Записывает в options.NamespaceId значение SetFromEnv("UE-CloudPublishNamespace", options.NamespaceId)
84 Записывает в options.BaselineBranch значение SetFromEnv("UE-CloudPublishBaselineBranch", options.BaselineBranch)
```

<a id="sym-3417"></a>

## IniCloudConfiguration

Source/Programs/AutomationTool/AutomationUtils/CloudStorageUtils.cs, строка 95 · method

```
IniCloudConfiguration()
```

Границы Ctags · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-3418"></a>

## CommandEnvironment

Source/Programs/AutomationTool/AutomationUtils/CommandEnvironment.cs, строка 76 · method

```
CommandEnvironment()
```

Границы Ctags · строки 76–161

```
79 Записывает в AutomationToolDll значение Assembly.GetEntryAssembly().GetOriginalLocation()
81 Если !CommandUtils.FileExists(AutomationToolDll)
83   Выбрасывает исключение — throw new AutomationException("Could not find AutomationTool.dll. Reflection indicated it was here: {0}", AutomationToolDll);
87 Записывает в LocalRoot значение CommandUtils.GetEnvVar(EnvVarNames.LocalRoot)
88 Если String.IsNullOrEmpty(LocalRoot)
90   Записывает в LocalRoot значение CommandUtils.ConvertSeparators(PathSeparator.Slash, Unreal.RootDirectory.FullName)
91   Вызывает CommandUtils.ConditionallySetEnvVar(EnvVarNames.LocalRoot, LocalRoot)
94 Объявляет — string SavedPath = CommandUtils.GetEnvVar(EnvVarNames.EngineSavedFolder);
95 Если String.IsNullOrEmpty(SavedPath)
97   Записывает в SavedPath значение CommandUtils.CombinePaths(PathSeparator.Slash, LocalRoot, "Engine", "Programs", "AutomationTool", "Saved")
98   Вызывает CommandUtils.SetEnvVar(EnvVarNames.EngineSavedFolder, SavedPath)
101 Записывает в EngineSavedFolder значение CommandUtils.GetEnvVar(EnvVarNames.EngineSavedFolder)
102 Записывает в CSVFile значение CommandUtils.GetEnvVar(EnvVarNames.CSVFile)
104 Записывает в LogFolder значение CommandUtils.GetEnvVar(EnvVarNames.LogFolder)
105 Если String.IsNullOrEmpty(LogFolder)
107   Если Unreal.IsEngineInstalled()
109     Записывает в LogFolder значение GetInstalledLogFolder()
112   Иначе
113     Записывает в LogFolder значение CommandUtils.CombinePaths(PathSeparator.Slash, EngineSavedFolder, "Logs")
115   Вызывает CommandUtils.SetEnvVar(EnvVarNames.LogFolder, LogFolder)
119 Если ProcessSingleton.IsSoleInstance
121   Вызывает ClearLogFolder(LogFolder)
124 Записывает в FinalLogFolder значение CommandUtils.GetEnvVar(EnvVarNames.FinalLogFolder)
125 Если String.IsNullOrEmpty(FinalLogFolder)
127   Записывает в FinalLogFolder значение LogFolder
128   Вызывает CommandUtils.SetEnvVar(EnvVarNames.FinalLogFolder, FinalLogFolder)
131 Записывает в RobocopyExe значение GetSystemExePath("robocopy.exe")
132 Записывает в MountExe значение GetSystemExePath("mount.exe")
133 Записывает в CmdExe значение OperatingSystem.IsWindows() ? GetSystemExePath("cmd.exe") : "/bin/sh"
134 Записывает в MallocNanoZone значение "0"
135 Вызывает CommandUtils.SetEnvVar(EnvVarNames.MacMallocNanoZone, MallocNanoZone)
137 Объявляет — int IsChildInstanceInt;
138 Вызывает int.TryParse(CommandUtils.GetEnvVar(EnvVarNames.IsChildInstance, "0"), out IsChildInstanceInt)
139 Записывает в IsChildInstance значение (IsChildInstanceInt != 0)
141 Если IsChildInstance
143   Вызывает Logger.LogInformation("AutomationTool is running as a child instance ({Name}={Value})", EnvVarNames.IsChildInstance, IsChildInstanceInt.ToString())
147 Объявляет — DateTime LocalTime = DateTime.Now;
149 Объявляет — string TimeStamp = LocalTime.Year + "-" + LocalTime.Month.ToString("00") + "-" + LocalTime.Day.ToString("00") + "_" + LocalTime.Hour.ToString("00") + "." + LocalTime.Minute.ToString("00") + "." + LocalTime.Second.ToString("00");
156 Записывает в TimestampAsString значение TimeStamp
158 Вызывает SetupBuildEnvironment()
160 Вызывает LogSettings()
```

<a id="sym-3419"></a>

## GetSystemExePath

Source/Programs/AutomationTool/AutomationUtils/CommandEnvironment.cs, строка 170 · method

```
GetSystemExePath(string ExeName)
```

AST · строки 170–184

```
172 Объявляет — var Result = CommandUtils.CombinePaths(Environment.SystemDirectory, ExeName);
173 Если !CommandUtils.FileExists(Result)
176   Объявляет — var SysNativeDirectory = Regex.Replace(Environment.SystemDirectory, "System32", "Sysnative", RegexOptions.IgnoreCase);
177   Объявляет — var SysNativeExe = CommandUtils.CombinePaths(SysNativeDirectory, ExeName);
178   Если CommandUtils.FileExists(SysNativeExe)
180     Записывает в Result значение SysNativeExe
183 Возвращает Result
```

<a id="sym-3420"></a>

## LogSettings

Source/Programs/AutomationTool/AutomationUtils/CommandEnvironment.cs, строка 186 · method

```
LogSettings()
```

AST · строки 186–200

```
188 Вызывает Logger.LogDebug("Command Environment settings:")
189 Вызывает Logger.LogDebug("CmdExe={CmdExe}", CmdExe)
190 Вызывает Logger.LogDebug("EngineSavedFolder={EngineSavedFolder}", EngineSavedFolder)
191 Вызывает Logger.LogDebug("HasCapabilityToCompile={HasCapabilityToCompile}", HasCapabilityToCompile)
192 Вызывает Logger.LogDebug("LocalRoot={LocalRoot}", LocalRoot)
193 Вызывает Logger.LogDebug("LogFolder={LogFolder}", LogFolder)
194 Вызывает Logger.LogDebug("MountExe={MountExe}", MountExe)
195 Вызывает Logger.LogDebug("FrameworkMsbuildExe={FrameworkMsbuildPath}", FrameworkMsbuildPath)
196 Вызывает Logger.LogDebug("DotnetMsbuildExe={DotnetMsbuildPath}", DotnetMsbuildPath)
197 Вызывает Logger.LogDebug("RobocopyExe={RobocopyExe}", RobocopyExe)
198 Вызывает Logger.LogDebug("TimestampAsString={TimestampAsString}", TimestampAsString)
199 Вызывает Logger.LogDebug("AutomationToolDll={AutomationToolDll}", AutomationToolDll)
```

<a id="sym-3421"></a>

## SetupBuildEnvironment

Source/Programs/AutomationTool/AutomationUtils/CommandEnvironment.cs, строка 205 · method

```
SetupBuildEnvironment()
```

AST · строки 205–226

```
208 Записывает в HasCapabilityToCompile значение true
210 Защищённый блок — try
212   Записывает в FrameworkMsbuildPath значение HostPlatform.Current.GetFrameworkMsbuildExe()
214   Обработчик исключения — catch (Exception Ex)
216     Вызывает Log.WriteLine(LogEventType.Log, Ex.Message)
217     Вызывает Log.WriteLine(LogEventType.Log, "Assuming no compilation capability for NET Framework projects.")
218     Записывает в HasCapabilityToCompile значение false
219     Записывает в FrameworkMsbuildPath значение ""
221 Вызывает Logger.LogDebug("CompilationEvironment.HasCapabilityToCompile={HasCapabilityToCompile}", HasCapabilityToCompile)
222 Вызывает Logger.LogDebug("CompilationEvironment.FrameworkMsbuildExe={FrameworkMsbuildPath}", FrameworkMsbuildPath)
224 Записывает в DotnetMsbuildPath значение Unreal.DotnetPath.FullName
225 Вызывает Logger.LogDebug("CompilationEvironment.DotnetMsbuildExe={DotnetMsbuildPath}", DotnetMsbuildPath)
```

<a id="sym-3422"></a>

## RootFromUATLocation

Source/Programs/AutomationTool/AutomationUtils/CommandEnvironment.cs, строка 233 · method

```
RootFromUATLocation(string UATLocation)
```

AST · строки 233–261

```
236 Объявляет — var KnownFilePathFromRoot = CommandEnvironment.KnownFileRelativeToRoot;
237 Объявляет — var CurrentPath = CommandUtils.ConvertSeparators(PathSeparator.Slash, Path.GetDirectoryName(UATLocation));
238 Объявляет — var UATPathRoot = CommandUtils.CombinePaths(Path.GetPathRoot(CurrentPath), KnownFilePathFromRoot);
241 Цикл с условием — while (true)
243   Объявляет — var PathToCheck = Path.GetFullPath(CommandUtils.CombinePaths(CurrentPath, KnownFilePathFromRoot));
244   Вызывает Logger.LogDebug("Checking for {PathToCheck}", PathToCheck)
245   Если !File.Exists(PathToCheck)
247     Объявляет — var LastSeparatorIndex = CurrentPath.LastIndexOf('/');
248     Если String.Compare(PathToCheck, UATPathRoot, true) == 0 || LastSeparatorIndex < 0
250       Выбрасывает исключение — throw new AutomationException("{0} does not appear to exist at a valid location with the branch, so the local root cannot be determined.", UATLocation);
254     Записывает в CurrentPath значение CurrentPath.Substring(0, LastSeparatorIndex)
257   Иначе
258     Возвращает CurrentPath
```

<a id="sym-3423"></a>

## GetInstalledLogFolder

Source/Programs/AutomationTool/AutomationUtils/CommandEnvironment.cs, строка 267 · method

```
GetInstalledLogFolder()
```

AST · строки 267–277

```
269 Объявляет — var LocalRootPath = CommandUtils.GetEnvVar(EnvVarNames.LocalRoot);
270 Объявляет — var LocalRootEscaped = CommandUtils.ConvertSeparators(PathSeparator.Slash, LocalRootPath.Replace(":", ""));
271 Если LocalRootEscaped[LocalRootEscaped.Length - 1] == '/'
273   Записывает в LocalRootEscaped значение LocalRootEscaped.Substring(0, LocalRootEscaped.Length - 1)
275 Записывает в LocalRootEscaped значение CommandUtils.EscapePath(LocalRootEscaped)
276 Возвращает CommandUtils.CombinePaths(PathSeparator.Slash, HostPlatform.Current.LocalBuildsLogFolder, LocalRootEscaped)
```

<a id="sym-3424"></a>

## ClearLogFolder

Source/Programs/AutomationTool/AutomationUtils/CommandEnvironment.cs, строка 283 · method

```
ClearLogFolder(string LogFolder)
```

AST · строки 283–307

```
285 Защищённый блок — try
287   Если Directory.Exists(LogFolder)
289     Вызывает CommandUtils.DeleteDirectoryContents(LogFolder)
293     Объявляет — var RandomFilename = Path.GetRandomFileName();
294     Объявляет — var RandomFilePath = CommandUtils.CombinePaths(LogFolder, RandomFilename);
295     Вызывает File.WriteAllText(RandomFilePath, RandomFilename)
296     Вызывает File.Delete(RandomFilePath)
299   Иначе
300     Вызывает Directory.CreateDirectory(LogFolder)
303   Обработчик исключения — catch(Exception Ex)
305     Выбрасывает исключение — throw new AutomationException(Ex, "Unable to clear log folder ({0})", LogFolder);
```

<a id="sym-3425"></a>

## ParamList

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 36 · method

```
ParamList(params T[] Args)
```

Границы Ctags · строки 36–39

```
38 Вызывает AddRange(Args)
```

<a id="sym-3426"></a>

## ParamList

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 41 · method

```
ParamList(ICollection<T> Collection)
```

Границы Ctags · строки 41–44

```
43 Пустое тело функции.
```

<a id="sym-3427"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 46 · method

```
ToString()
```

AST · строки 46–58

```
48 Объявляет — var Text = "";
49 Цикл — for (int Index = 0; Index < Count; ++Index)
51   Если Index > 0
53     Обновляет Text операцией += с ", "
55   Обновляет Text операцией += с this[Index].ToString()
57 Возвращает Text
```

<a id="sym-3428"></a>

## OverrideCopyDelegate

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 74 · method

```
OverrideCopyDelegate(ILogger Logger, string SourceName, string TargetName)
```

Явное объявление · строки 74–74

```
Объявление типа делегата C#. При вызове делегата исполняется привязанный обработчик.
```

<a id="sym-3429"></a>

## InitCommandEnvironment

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 104 · method

```
InitCommandEnvironment()
```

AST · строки 104–107

```
106 Записывает в CmdEnvironment значение new CommandEnvironment()
```

<a id="sym-3430"></a>

## CreateActivitySource

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 132 · method

```
CreateActivitySource()
```

AST · строки 132–142

```
134 Объявляет — ActivitySource activitySource = new ActivitySource("AutomationTool");
136 Записывает в _activityListener значение new ActivityListener()
137 Записывает в _activityListener.ShouldListenTo значение x => x == activitySource
138 Записывает в _activityListener.Sample значение (ref ActivityCreationOptions<ActivityContext> x) => ActivitySamplingResult.AllData
139 Вызывает ActivitySource.AddActivityListener(_activityListener)
141 Возвращает activitySource
```

<a id="sym-3431"></a>

## LogInformation

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 151 · method

```
LogInformation(string Format, params object[] Args)
```

AST · строки 151–154

```
153 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.Console, Format, Args)
```

<a id="sym-3432"></a>

## LogInformation

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 161 · method

```
LogInformation(string Message)
```

AST · строки 161–164

```
163 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.Console, Message)
```

<a id="sym-3433"></a>

## LogError

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 173 · method

```
LogError(string Format, params object[] Args)
```

AST · строки 173–176

```
175 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.Error, Format, Args)
```

<a id="sym-3434"></a>

## LogError

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 183 · method

```
LogError(string Message)
```

AST · строки 183–186

```
185 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.Error, Message)
```

<a id="sym-3435"></a>

## LogWarning

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 195 · method

```
LogWarning(string Format, params object[] Args)
```

AST · строки 195–198

```
197 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.Warning, Format, Args)
```

<a id="sym-3436"></a>

## LogWarning

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 205 · method

```
LogWarning(string Message)
```

AST · строки 205–208

```
207 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.Warning, Message)
```

<a id="sym-3437"></a>

## LogVerbose

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 217 · method

```
LogVerbose(string Format, params object[] Args)
```

AST · строки 217–220

```
219 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.Verbose, Format, Args)
```

<a id="sym-3438"></a>

## LogVerbose

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 227 · method

```
LogVerbose(string Message)
```

AST · строки 227–230

```
229 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.Verbose, Message)
```

<a id="sym-3439"></a>

## LogVeryVerbose

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 239 · method

```
LogVeryVerbose(string Format, params object[] Args)
```

AST · строки 239–242

```
241 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.VeryVerbose, Format, Args)
```

<a id="sym-3440"></a>

## LogVeryVerbose

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 249 · method

```
LogVeryVerbose(string Message)
```

AST · строки 249–252

```
251 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.VeryVerbose, Message)
```

<a id="sym-3441"></a>

## LogLog

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 261 · method

```
LogLog(string Format, params object[] Args)
```

AST · строки 261–264

```
263 Вызывает EpicGames.Core.Log.WriteLine(EpicGames.Core.LogEventType.Log, Format, Args)
```

<a id="sym-3442"></a>

## LogLog

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 271 · method

```
LogLog(string Message)
```

AST · строки 271–274

```
273 Вызывает EpicGames.Core.Log.WriteLine(LogEventType.Log, Message)
```

<a id="sym-3443"></a>

## LogWithVerbosity

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 283 · method

```
LogWithVerbosity(EpicGames.Core.LogEventType Verbosity, string Format, params object[] Args)
```

AST · строки 283–286

```
285 Вызывает EpicGames.Core.Log.WriteLine(Verbosity, Format, Args)
```

<a id="sym-3444"></a>

## LogWithVerbosity

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 293 · method

```
LogWithVerbosity(EpicGames.Core.LogEventType Verbosity, string Message)
```

AST · строки 293–296

```
295 Вызывает EpicGames.Core.Log.WriteLine(Verbosity, Message)
```

<a id="sym-3445"></a>

## LogWithVerbosity

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 303 · method

```
LogWithVerbosity(EpicGames.Core.LogEventType Verbosity, Exception Ex)
```

AST · строки 303–306

```
305 Вызывает EpicGames.Core.Log.WriteLine(Verbosity, LogUtils.FormatException(Ex))
```

<a id="sym-3446"></a>

## LogPushProgress

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 308 · method

```
LogPushProgress(bool bShowProgress, int Numerator, int Denominator)
```

AST · строки 308–314

```
310 Если bShowProgress
312   Вызывает Logger.LogInformation("[@progress push {Numerator}/{Denominator} skipline]", Numerator, Denominator)
```

<a id="sym-3447"></a>

## LogPopProgress

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 316 · method

```
LogPopProgress(bool bShowProgress)
```

AST · строки 316–322

```
318 Если bShowProgress
320   Вызывает Logger.LogInformation("[@progress pop skipline]")
```

<a id="sym-3448"></a>

## LogIncrementProgress

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 324 · method

```
LogIncrementProgress(bool bShowProgress, int Numerator, int Denominator)
```

AST · строки 324–330

```
326 Если bShowProgress
328   Вызывает Logger.LogInformation("[@progress increment {Numerator}/{Denominator} skipline]", Numerator, Denominator)
```

<a id="sym-3449"></a>

## LogSetProgress

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 333 · method

```
LogSetProgress(bool bShowProgress, string Format, params string[] Args)
```

AST · строки 333–339

```
335 Если bShowProgress
337   Вызывает Logger.LogInformation("[@progress '{Message}' skipline]", String.Format(Format, Args))
```

<a id="sym-3450"></a>

## LogSetProgress

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 342 · method

```
LogSetProgress(bool bShowProgress, int Numerator, int Denominator, string Format, params string[] Args)
```

AST · строки 342–348

```
344 Если bShowProgress
346   Вызывает Logger.LogInformation("[@progress {Numerator}/{Denominator} '{Arg2}' skipline]", Numerator, Denominator, String.Format(Format, Args))
```

<a id="sym-3451"></a>

## FindFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 357 · method

```
FindFiles(string SearchPattern, bool Recursive, string PathToSearch)
```

AST · строки 357–373

```
359 Объявляет — List<string> FoundFiles = new List<string>();
361 Объявляет — var NormalizedPath = ConvertSeparators(PathSeparator.Default, PathToSearch);
362 Если DirectoryExists(NormalizedPath)
364   Объявляет — var FoundInPath = InternalUtils.SafeFindFiles(NormalizedPath, SearchPattern, Recursive);
365   Если FoundInPath == null
367     Выбрасывает исключение — throw new AutomationException(String.Format("Failed to find files in '{0}'", NormalizedPath));
369   Вызывает FoundFiles.AddRange(FoundInPath)
372 Возвращает FoundFiles.ToArray()
```

<a id="sym-3452"></a>

## FindFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 382 · method

```
FindFiles(string SearchPattern, bool Recursive, DirectoryReference PathToSearch)
```

AST · строки 382–385

```
384 Возвращает FindFiles(SearchPattern, Recursive, PathToSearch.FullName).Select(x => new FileReference(x)).ToArray()
```

<a id="sym-3453"></a>

## FindFiles_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 394 · method

```
FindFiles_NoExceptions(string SearchPattern, bool Recursive, string PathToSearch)
```

AST · строки 394–409

```
396 Объявляет — List<string> FoundFiles = new List<string>();
398 Объявляет — var NormalizedPath = ConvertSeparators(PathSeparator.Default, PathToSearch);
399 Если DirectoryExists(NormalizedPath)
401   Объявляет — var FoundInPath = InternalUtils.SafeFindFiles(NormalizedPath, SearchPattern, Recursive);
402   Если FoundInPath != null
404     Вызывает FoundFiles.AddRange(FoundInPath)
408 Возвращает FoundFiles.ToArray()
```

<a id="sym-3454"></a>

## FindFiles_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 418 · method

```
FindFiles_NoExceptions(bool bQuiet, string SearchPattern, bool Recursive, string PathToSearch)
```

AST · строки 418–433

```
420 Объявляет — List<string> FoundFiles = new List<string>();
422 Объявляет — var NormalizedPath = ConvertSeparators(PathSeparator.Default, PathToSearch);
423 Если DirectoryExists(NormalizedPath)
425   Объявляет — var FoundInPath = InternalUtils.SafeFindFiles(NormalizedPath, SearchPattern, Recursive, bQuiet);
426   Если FoundInPath != null
428     Вызывает FoundFiles.AddRange(FoundInPath)
432 Возвращает FoundFiles.ToArray()
```

<a id="sym-3455"></a>

## FindDirectories

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 442 · method

```
FindDirectories(bool bQuiet, string SearchPattern, bool Recursive, string PathToSearch)
```

AST · строки 442–458

```
444 Объявляет — List<string> FoundDirs = new List<string>();
446 Объявляет — var NormalizedPath = ConvertSeparators(PathSeparator.Default, PathToSearch);
447 Если DirectoryExists(NormalizedPath)
449   Объявляет — var FoundInPath = InternalUtils.SafeFindDirectories(NormalizedPath, SearchPattern, Recursive, bQuiet);
450   Если FoundInPath == null
452     Выбрасывает исключение — throw new AutomationException(String.Format("Failed to find directories in '{0}'", NormalizedPath));
454   Вызывает FoundDirs.AddRange(FoundInPath)
457 Возвращает FoundDirs.ToArray()
```

<a id="sym-3456"></a>

## FindDirectories_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 467 · method

```
FindDirectories_NoExceptions(bool bQuiet, string SearchPattern, bool Recursive, string PathToSearch)
```

AST · строки 467–482

```
469 Объявляет — List<string> FoundDirs = new List<string>();
471 Объявляет — var NormalizedPath = ConvertSeparators(PathSeparator.Default, PathToSearch);
472 Если DirectoryExists(NormalizedPath)
474   Объявляет — var FoundInPath = InternalUtils.SafeFindDirectories(NormalizedPath, SearchPattern, Recursive, bQuiet);
475   Если FoundInPath != null
477     Вызывает FoundDirs.AddRange(FoundInPath)
481 Возвращает FoundDirs.ToArray()
```

<a id="sym-3457"></a>

## DeleteFile

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 489 · method

```
DeleteFile(string FileName)
```

AST · строки 489–496

```
491 Объявляет — var NormalizedFilename = ConvertSeparators(PathSeparator.Default, FileName);
492 Если !InternalUtils.SafeDeleteFile(NormalizedFilename)
494   Выбрасывает исключение — throw new AutomationException(String.Format("Failed to delete file '{0}'", NormalizedFilename));
```

<a id="sym-3458"></a>

## DeleteFile

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 504 · method

```
DeleteFile(FileReference FileName)
```

AST · строки 504–507

```
506 Вызывает DeleteFile(FileName.FullName)
```

<a id="sym-3459"></a>

## DeleteFile

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 516 · method

```
DeleteFile(bool bQuiet, string FileName)
```

AST · строки 516–523

```
518 Объявляет — var NormalizedFilename = ConvertSeparators(PathSeparator.Default, FileName);
519 Если !InternalUtils.SafeDeleteFile(NormalizedFilename, bQuiet)
521   Выбрасывает исключение — throw new AutomationException(String.Format("Failed to delete file '{0}'", NormalizedFilename));
```

<a id="sym-3460"></a>

## DeleteFile_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 530 · method

```
DeleteFile_NoExceptions(string FileName)
```

AST · строки 530–541

```
532 Объявляет — bool Result = true;
534 Объявляет — var NormalizedFilename = ConvertSeparators(PathSeparator.Default, FileName);
535 Если !InternalUtils.SafeDeleteFile(NormalizedFilename)
537   Вызывает Logger.LogWarning("Failed to delete file '{NormalizedFilename}'", NormalizedFilename)
538   Записывает в Result значение false
540 Возвращает Result
```

<a id="sym-3461"></a>

## DeleteFile_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 548 · method

```
DeleteFile_NoExceptions(string Filename, bool bQuiet = false)
```

AST · строки 548–558

```
550 Объявляет — bool Result = true;
551 Объявляет — var NormalizedFilename = ConvertSeparators(PathSeparator.Default, Filename);
552 Если !InternalUtils.SafeDeleteFile(NormalizedFilename, bQuiet)
554   Вызывает LogWithVerbosity(bQuiet ? LogEventType.Log : LogEventType.Warning, "Failed to delete file '{0}'", NormalizedFilename)
555   Записывает в Result значение false
557 Возвращает Result
```

<a id="sym-3462"></a>

## DeleteDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 566 · method

```
DeleteDirectory(bool bQuiet, string Directory)
```

AST · строки 566–573

```
568 Объявляет — var NormalizedDirectory = ConvertSeparators(PathSeparator.Default, Directory);
569 Если !InternalUtils.SafeDeleteDirectory(NormalizedDirectory, bQuiet)
571   Выбрасывает исключение — throw new AutomationException(String.Format("Failed to delete directory '{0}'", NormalizedDirectory));
```

<a id="sym-3463"></a>

## DeleteDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 580 · method

```
DeleteDirectory(string Directory)
```

AST · строки 580–583

```
582 Вызывает DeleteDirectory(false, Directory)
```

<a id="sym-3464"></a>

## DeleteDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 590 · method

```
DeleteDirectory(DirectoryReference Directory)
```

AST · строки 590–593

```
592 Вызывает DeleteDirectory(Directory.FullName)
```

<a id="sym-3465"></a>

## DeleteDirectory_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 601 · method

```
DeleteDirectory_NoExceptions(bool bQuiet, string Directory)
```

AST · строки 601–625

```
603 Объявляет — bool Result = true;
605 Объявляет — var NormalizedDirectory = ConvertSeparators(PathSeparator.Default, Directory);
606 Защищённый блок — try
608   Если !InternalUtils.SafeDeleteDirectory(NormalizedDirectory, bQuiet)
610     Вызывает Logger.LogWarning("Failed to delete directory '{NormalizedDirectory}'", NormalizedDirectory)
611     Записывает в Result значение false
614   Обработчик исключения — catch (Exception Ex)
616     Если !bQuiet
618       Вызывает Logger.LogWarning("Failed to delete directory, exception '{NormalizedDirectory}'", NormalizedDirectory)
619       Вызывает Logger.LogWarning(Ex, "{Text}", Ex.Message)
621     Записывает в Result значение false
624 Возвращает Result
```

<a id="sym-3466"></a>

## DeleteDirectory_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 632 · method

```
DeleteDirectory_NoExceptions(string DirectoryName)
```

AST · строки 632–635

```
634 Возвращает DeleteDirectory_NoExceptions(false, DirectoryName)
```

<a id="sym-3467"></a>

## DeleteDirectoryContents

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 644 · method

```
DeleteDirectoryContents(string DirectoryName)
```

AST · строки 644–658

```
646 Вызывает Logger.LogDebug("DeleteDirectoryContents({DirectoryName})", DirectoryName)
647 Объявляет — const bool bQuiet = true;
648 Объявляет — var Files = CommandUtils.FindFiles_NoExceptions(bQuiet, "*", false, DirectoryName);
649 Перебор — foreach (var Filename in Files)
651   Вызывает CommandUtils.DeleteFile_NoExceptions(Filename)
653 Объявляет — var Directories = CommandUtils.FindDirectories_NoExceptions(bQuiet, "*", false, DirectoryName);
654 Перебор — foreach (var SubDirectoryName in Directories)
656   Вызывает CommandUtils.DeleteDirectory_NoExceptions(bQuiet, SubDirectoryName)
```

<a id="sym-3468"></a>

## DeleteDirectoryContents

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 666 · method

```
DeleteDirectoryContents(DirectoryReference DirectoryName)
```

AST · строки 666–669

```
668 Вызывает DeleteDirectoryContents(DirectoryName.FullName)
```

<a id="sym-3469"></a>

## DirectoryExists

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 676 · method

```
DirectoryExists(string DirectoryName)
```

AST · строки 676–680

```
678 Объявляет — var NormalizedDirectory = ConvertSeparators(PathSeparator.Default, DirectoryName);
679 Возвращает System.IO.Directory.Exists(NormalizedDirectory)
```

<a id="sym-3470"></a>

## DirectoryExists_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 687 · method

```
DirectoryExists_NoExceptions(string DirectoryName)
```

AST · строки 687–700

```
689 Объявляет — var NormalizedDirectory = ConvertSeparators(PathSeparator.Default, DirectoryName);
690 Защищённый блок — try
692   Возвращает System.IO.Directory.Exists(NormalizedDirectory)
694   Обработчик исключения — catch (Exception Ex)
696     Вызывает Logger.LogWarning("Unable to check if directory exists: {NormalizedDirectory}", NormalizedDirectory)
697     Вызывает Logger.LogWarning(Ex, "{Text}", Ex.Message)
698     Возвращает false
```

<a id="sym-3471"></a>

## RenameDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 710 · method

```
RenameDirectory(string OldName, string NewName, bool bQuiet = false, bool bRetry = true)
```

AST · строки 710–715

```
712 Объявляет — var OldNormalized = ConvertSeparators(PathSeparator.Default, OldName);
713 Объявляет — var NewNormalized = ConvertSeparators(PathSeparator.Default, NewName);
714 Вызывает InternalUtils.SafeRenameDirectory(OldNormalized, NewNormalized, bQuiet, bRetry, /*bThrow*/true)
```

<a id="sym-3472"></a>

## RenameDirectory_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 725 · method

```
RenameDirectory_NoExceptions(string OldName, string NewName, bool bQuiet = false, bool bRetry = true)
```

AST · строки 725–730

```
727 Объявляет — var OldNormalized = ConvertSeparators(PathSeparator.Default, OldName);
728 Объявляет — var NewNormalized = ConvertSeparators(PathSeparator.Default, NewName);
729 Возвращает InternalUtils.SafeRenameDirectory(OldNormalized, NewNormalized, bQuiet, bRetry, /*bThrow*/false)
```

<a id="sym-3473"></a>

## CreateDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 736 · method

```
CreateDirectory(string DirectoryName)
```

AST · строки 736–747

```
738 Объявляет — string NormalizedDirectory = ConvertSeparators(PathSeparator.Default, DirectoryName);
739 Защищённый блок — try
741   Вызывает Directory.CreateDirectory(DirectoryName)
743   Обработчик исключения — catch (Exception Ex)
745     Выбрасывает исключение — throw new AutomationException(Ex, "Failed to create directory '{0}'", NormalizedDirectory);
```

<a id="sym-3474"></a>

## CreateDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 753 · method

```
CreateDirectory(DirectoryReference Location)
```

AST · строки 753–756

```
755 Вызывает CreateDirectory(Location.FullName)
```

<a id="sym-3475"></a>

## RenameFile

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 765 · method

```
RenameFile(string OldName, string NewName, bool bQuiet = false)
```

AST · строки 765–773

```
767 Объявляет — var OldNormalized = ConvertSeparators(PathSeparator.Default, OldName);
768 Объявляет — var NewNormalized = ConvertSeparators(PathSeparator.Default, NewName);
769 Если !InternalUtils.SafeRenameFile(OldNormalized, NewNormalized, bQuiet)
771   Выбрасывает исключение — throw new AutomationException(String.Format("Failed to rename/move file '{0}' to '{1}'", OldNormalized, NewNormalized));
```

<a id="sym-3476"></a>

## RenameFile_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 781 · method

```
RenameFile_NoExceptions(string OldName, string NewName)
```

AST · строки 781–791

```
783 Объявляет — var OldNormalized = ConvertSeparators(PathSeparator.Default, OldName);
784 Объявляет — var NewNormalized = ConvertSeparators(PathSeparator.Default, NewName);
785 Объявляет — var Result = InternalUtils.SafeRenameFile(OldNormalized, NewNormalized);
786 Если !Result
788   Вызывает Logger.LogWarning("Failed to rename/move file '{OldName}' to '{NewName}'", OldName, NewName)
790 Возвращает Result
```

<a id="sym-3477"></a>

## FileExists

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 798 · method

```
FileExists(string FileName)
```

AST · строки 798–803

```
801 Объявляет — var NormalizedFilename = ConvertSeparators(PathSeparator.Default, FileName).Replace("\"", "");
802 Возвращает InternalUtils.SafeFileExists(NormalizedFilename, true)
```

<a id="sym-3478"></a>

## FileExists_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 810 · method

```
FileExists_NoExceptions(string FileName)
```

AST · строки 810–814

```
813 Возвращает FileExists(FileName)
```

<a id="sym-3479"></a>

## FileExists

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 822 · method

```
FileExists(bool bQuiet, string FileName)
```

AST · строки 822–827

```
825 Объявляет — var NormalizedFilename = ConvertSeparators(PathSeparator.Default, FileName).Replace("\"", "");
826 Возвращает InternalUtils.SafeFileExists(NormalizedFilename, bQuiet)
```

<a id="sym-3480"></a>

## FileExists_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 835 · method

```
FileExists_NoExceptions(bool bQuiet, string FileName)
```

AST · строки 835–839

```
838 Возвращает FileExists(bQuiet, FileName)
```

<a id="sym-3481"></a>

## PushDir

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 847 · method

```
PushDir(string WorkingDirectory)
```

AST · строки 847–861

```
849 Объявляет — string OrigCurrentDirectory = Environment.CurrentDirectory;
850 Записывает в WorkingDirectory значение ConvertSeparators(PathSeparator.Default, WorkingDirectory)
851 Защищённый блок — try
853   Записывает в Environment.CurrentDirectory значение WorkingDirectory
855   Обработчик исключения — catch (Exception Ex)
857     Выбрасывает исключение — throw new AutomationException(Ex, "Unable to change current directory to {0}", WorkingDirectory);
860 Вызывает WorkingDirectoryStack.Push(OrigCurrentDirectory)
```

<a id="sym-3482"></a>

## PushDir_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 867 · method

```
PushDir_NoExceptions(string WorkingDirectory)
```

AST · строки 867–883

```
869 Объявляет — bool Result = true;
870 Объявляет — string OrigCurrentDirectory = Environment.CurrentDirectory;
871 Записывает в WorkingDirectory значение ConvertSeparators(PathSeparator.Default, WorkingDirectory)
872 Защищённый блок — try
874   Записывает в Environment.CurrentDirectory значение WorkingDirectory
875   Вызывает WorkingDirectoryStack.Push(OrigCurrentDirectory)
877   Обработчик исключения — catch
879     Вызывает Logger.LogWarning("Unable to change current directory to {WorkingDirectory}", WorkingDirectory)
880     Записывает в Result значение false
882 Возвращает Result
```

<a id="sym-3483"></a>

## PopDir

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 888 · method

```
PopDir()
```

AST · строки 888–898

```
890 Если WorkingDirectoryStack.Count > 0
892   Записывает в Environment.CurrentDirectory значение WorkingDirectoryStack.Pop()
895 Иначе
896   Выбрасывает исключение — throw new AutomationException("Unable to PopDir. WorkingDirectoryStack is empty.");
```

<a id="sym-3484"></a>

## PopDir_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 903 · method

```
PopDir_NoExceptions()
```

AST · строки 903–916

```
905 Объявляет — bool Result = true;
906 Если WorkingDirectoryStack.Count > 0
908   Записывает в Environment.CurrentDirectory значение WorkingDirectoryStack.Pop()
911 Иначе
912   Вызывает Logger.LogWarning("Unable to PopDir. WorkingDirectoryStack is empty.")
913   Записывает в Result значение false
915 Возвращает Result
```

<a id="sym-3485"></a>

## ClearDirStack

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 921 · method

```
ClearDirStack()
```

AST · строки 921–927

```
923 Цикл с условием — while (WorkingDirectoryStack.Count > 0)
925   Вызывает PopDir()
```

<a id="sym-3486"></a>

## ChDir

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 933 · method

```
ChDir(string WorkingDirectory)
```

AST · строки 933–944

```
935 Записывает в WorkingDirectory значение ConvertSeparators(PathSeparator.Default, WorkingDirectory)
936 Защищённый блок — try
938   Записывает в Environment.CurrentDirectory значение WorkingDirectory
940   Обработчик исключения — catch (Exception Ex)
942     Выбрасывает исключение — throw new ArgumentException(String.Format("Unable to change current directory to {0}", WorkingDirectory), Ex);
```

<a id="sym-3487"></a>

## ChDir_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 950 · method

```
ChDir_NoExceptions(string WorkingDirectory)
```

AST · строки 950–964

```
952 Объявляет — bool Result = true;
953 Записывает в WorkingDirectory значение ConvertSeparators(PathSeparator.Default, WorkingDirectory)
954 Защищённый блок — try
956   Записывает в Environment.CurrentDirectory значение WorkingDirectory
958   Обработчик исключения — catch
960     Вызывает Logger.LogWarning("Unable to change current directory to {WorkingDirectory}", WorkingDirectory)
961     Записывает в Result значение false
963 Возвращает Result
```

<a id="sym-3488"></a>

## TouchFile

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 972 · method

```
TouchFile(string Filename, DateTime? UtcDate = null)
```

AST · строки 972–987

```
974 Объявляет — DateTime Date = UtcDate ?? DateTime.UtcNow;
975 Записывает в Filename значение ConvertSeparators(PathSeparator.Slash, Filename)
976 Если !File.Exists(Filename)
978   Объявляет — var Dir = GetDirectoryName(Filename);
979   Если !DirectoryExists_NoExceptions(Dir)
981     Выбрасывает исключение — throw new AutomationException(new DirectoryNotFoundException("Directory not found: " + Dir), "Unable to create file {0} as directory does not exist.", Filename);
983   Вызывает File.Create(Filename).Dispose()
985 Вызывает File.SetLastAccessTimeUtc(Filename, Date)
986 Вызывает File.SetLastWriteTimeUtc(Filename, Date)
```

<a id="sym-3489"></a>

## IsReadOnly

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 994 · method

```
IsReadOnly(string Filename)
```

AST · строки 994–1004

```
996 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
997 Если !File.Exists(Filename)
999   Выбрасывает исключение — throw new AutomationException(new FileNotFoundException("File not found.", Filename), "Unable to set attributes for a non-existing file.");
1002 Объявляет — FileAttributes Attributes = File.GetAttributes(Filename);
1003 Возвращает (Attributes & FileAttributes.ReadOnly) != 0
```

<a id="sym-3490"></a>

## SetFileAttributes

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1013 · method

```
SetFileAttributes(string Filename, bool? ReadOnly = null, bool? Hidden = null, bool? Archive = null)
```

AST · строки 1013–1024

```
1015 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1016 Если !File.Exists(Filename)
1018   Выбрасывает исключение — throw new AutomationException(new FileNotFoundException("File not found.", Filename), "Unable to set attributes for a non-existing file.");
1021 Объявляет — FileAttributes Attributes = File.GetAttributes(Filename);
1022 Записывает в Attributes значение InternalSetAttributes(ReadOnly, Hidden, Archive, Attributes)
1023 Вызывает File.SetAttributes(Filename, Attributes)
```

<a id="sym-3491"></a>

## SetFileAttributes_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1033 · method

```
SetFileAttributes_NoExceptions(string Filename, bool? ReadOnly = null, bool? Hidden = null, bool? Archive = null)
```

AST · строки 1033–1056

```
1035 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1036 Если !File.Exists(Filename)
1038   Вызывает Logger.LogWarning("Unable to set attributes for a non-exisiting file ({Filename})", Filename)
1039   Возвращает false
1042 Объявляет — bool Result = true;
1043 Защищённый блок — try
1045   Объявляет — FileAttributes Attributes = File.GetAttributes(Filename);
1046   Записывает в Attributes значение InternalSetAttributes(ReadOnly, Hidden, Archive, Attributes)
1047   Вызывает File.SetAttributes(Filename, Attributes)
1049   Обработчик исключения — catch (Exception Ex)
1051     Вызывает Logger.LogWarning("Error trying to set file attributes for: {Filename}", Filename)
1052     Вызывает Logger.LogWarning(Ex, "{Text}", Ex.Message)
1053     Записывает в Result значение false
1055 Возвращает Result
```

<a id="sym-3492"></a>

## WriteToFile

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1102 · method

```
WriteToFile(string Filename, string Text)
```

AST · строки 1102–1113

```
1104 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1105 Защищённый блок — try
1107   Вызывает File.AppendAllText(Filename, Text + Environment.NewLine)
1109   Обработчик исключения — catch (Exception Ex)
1111     Выбрасывает исключение — throw new AutomationException(Ex, "Failed to Write to file {0}", Filename);
```

<a id="sym-3493"></a>

## ReadAllLines

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1120 · method

```
ReadAllLines(string Filename)
```

AST · строки 1120–1124

```
1122 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1123 Возвращает InternalUtils.SafeReadAllLines(Filename)
```

<a id="sym-3494"></a>

## ReadAllText

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1131 · method

```
ReadAllText(string Filename)
```

AST · строки 1131–1135

```
1133 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1134 Возвращает InternalUtils.SafeReadAllText(Filename)
```

<a id="sym-3495"></a>

## WriteAllLines

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1142 · method

```
WriteAllLines(string Filename, string[] Lines)
```

AST · строки 1142–1149

```
1144 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1145 Если !InternalUtils.SafeWriteAllLines(Filename, Lines)
1147   Выбрасывает исключение — throw new AutomationException("Unable to write to file: {0}", Filename);
```

<a id="sym-3496"></a>

## WriteAllLines_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1156 · method

```
WriteAllLines_NoExceptions(string Filename, string[] Lines)
```

AST · строки 1156–1160

```
1158 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1159 Возвращает InternalUtils.SafeWriteAllLines(Filename, Lines)
```

<a id="sym-3497"></a>

## WriteAllText

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1167 · method

```
WriteAllText(string Filename, string Text)
```

AST · строки 1167–1174

```
1169 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1170 Если !InternalUtils.SafeWriteAllText(Filename, Text)
1172   Выбрасывает исключение — throw new AutomationException("Unable to write to file: {0}", Filename);
```

<a id="sym-3498"></a>

## WriteAllText_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1181 · method

```
WriteAllText_NoExceptions(string Filename, string Text)
```

AST · строки 1181–1185

```
1183 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1184 Возвращает InternalUtils.SafeWriteAllText(Filename, Text)
```

<a id="sym-3499"></a>

## WriteAllBytes

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1193 · method

```
WriteAllBytes(string Filename, byte[] Bytes)
```

AST · строки 1193–1200

```
1195 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1196 Если !InternalUtils.SafeWriteAllBytes(Filename, Bytes)
1198   Выбрасывает исключение — throw new AutomationException("Unable to write to file: {0}", Filename);
```

<a id="sym-3500"></a>

## WriteAllBytes_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1207 · method

```
WriteAllBytes_NoExceptions(string Filename, byte[] Bytes)
```

AST · строки 1207–1211

```
1209 Записывает в Filename значение ConvertSeparators(PathSeparator.Default, Filename)
1210 Возвращает InternalUtils.SafeWriteAllBytes(Filename, Bytes)
```

<a id="sym-3501"></a>

## GetPathSeparatorChar

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1218 · method

```
GetPathSeparatorChar(PathSeparator SeparatorType)
```

AST · строки 1218–1235

```
1220 Объявляет — char Separator;
1221 Выбор ветви — switch (SeparatorType)
1222   Операция — { case PathSeparator.Slash: case PathSeparator.Depot: Separator = '/'; break; case PathSeparator.Backslash: Separator = '\\'; break; default: Separator = Path.DirectorySeparatorChar; break; }
1234 Возвращает Separator
```

<a id="sym-3502"></a>

## IsPathSeparator

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1242 · method

```
IsPathSeparator(char Character)
```

AST · строки 1242–1245

```
1244 Возвращает (Character == '/' || Character == '\\')
```

<a id="sym-3503"></a>

## CombinePaths

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1252 · method

```
CombinePaths(params string[] Paths)
```

AST · строки 1252–1255

```
1254 Возвращает CombinePaths(PathSeparator.Default, Paths)
```

<a id="sym-3504"></a>

## CombinePaths

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1263 · method

```
CombinePaths(PathSeparator SeparatorType, params string[] Paths)
```

AST · строки 1263–1309

```
1266 Объявляет — var SeparatorToUse = GetPathSeparatorChar(SeparatorType);
1267 Объявляет — var SeparatorToReplace = SeparatorToUse == '/' ? '\\' : '/';
1270 Объявляет — int CombinePathMaxLength = 0;
1271 Перебор — foreach (var PathPart in Paths)
1273   Обновляет CombinePathMaxLength операцией += с (PathPart != null) ? PathPart.Length : 0
1275 Обновляет CombinePathMaxLength операцией += с Paths.Length
1276 Объявляет — StringBuilder CombinedPath = new StringBuilder(CombinePathMaxLength);
1279 Вызывает CombinedPath.Append(Paths[0].Replace("\"", ""))
1280 Цикл — for (int PathIndex = 1; PathIndex < Paths.Length; ++PathIndex)
1282   Если String.IsNullOrEmpty(Paths[PathIndex]) == false
1284     Объявляет — var NextPath = Paths[PathIndex].Replace("\"", "");
1285     Объявляет — int NextPathStartIndex = 0;
1286     Если CombinedPath.Length != 0
1288       Объявляет — var LastChar = CombinedPath[CombinedPath.Length - 1];
1289       Объявляет — var NextChar = NextPath[0];
1290       Объявляет — var IsLastCharPathSeparator = IsPathSeparator(LastChar);
1291       Объявляет — var IsNextCharPathSeparator = IsPathSeparator(NextChar);
1293       Если !IsLastCharPathSeparator && !IsNextCharPathSeparator
1295         Вызывает CombinedPath.Append(SeparatorToUse)
1298       Иначе
1298         Если IsLastCharPathSeparator && IsNextCharPathSeparator
1300           Записывает в NextPathStartIndex значение 1
1303     Вызывает CombinedPath.Append(NextPath, NextPathStartIndex, NextPath.Length - NextPathStartIndex)
1307 Вызывает CombinedPath.Replace(SeparatorToReplace, SeparatorToUse)
1308 Возвращает CombinedPath.ToString()
```

<a id="sym-3505"></a>

## ConvertSeparators

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1317 · method

```
ConvertSeparators(PathSeparator ToSperatorType, string PathToConvert)
```

AST · строки 1317–1320

```
1319 Возвращает CombinePaths(ToSperatorType, PathToConvert)
```

<a id="sym-3506"></a>

## CopyFile

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1329 · method

```
CopyFile(string Source, string Dest, bool bQuiet = false, bool bRetry = false)
```

AST · строки 1329–1380

```
1331 Записывает в Source значение ConvertSeparators(PathSeparator.Default, Source)
1332 Записывает в Dest значение ConvertSeparators(PathSeparator.Default, Dest)
1334 Объявляет — String DestDirName = "";
1335 Защищённый блок — try
1337   Записывает в DestDirName значение Path.GetDirectoryName(Dest)
1339   Обработчик исключения — catch (Exception Ex)
1341     Выбрасывает исключение — throw new AutomationException(String.Format("Failed to get directory name for dest: {0}, {1}", Dest, Ex.Message));
1344 Если !InternalUtils.SafeDirectoryExists(DestDirName, true)
1346   Если !InternalUtils.SafeCreateDirectory(DestDirName, bQuiet)
1348     Выбрасывает исключение — throw new AutomationException("Failed to create directory {0} for copy", DestDirName);
1352 Цикл — for (int AttemptsRemaining = 5; AttemptsRemaining >= 0; --AttemptsRemaining)
1354   Если InternalUtils.SafeFileExists(Dest, true)
1356     Вызывает InternalUtils.SafeDeleteFile(Dest, bQuiet)
1358   Если InternalUtils.SafeFileExists(Dest, true)
1360     Если bRetry && AttemptsRemaining > 0
1362       Вызывает Logger.LogDebug("Failed to delete {Dest} for copy, retrying..", Dest)
1363       Вызывает Thread.Sleep(1000)
1364       Переходит к следующей итерации — continue;
1366     Выбрасывает исключение — throw new AutomationException("Failed to delete {0} for copy", Dest);
1368   Если !InternalUtils.SafeCopyFile(Source, Dest, bQuiet)
1370     Если bRetry && AttemptsRemaining > 0
1372       Вызывает Logger.LogDebug("Failed to copy {Source} to {Dest}, retrying..", Source, Dest)
1373       Вызывает Thread.Sleep(1000)
1374       Переходит к следующей итерации — continue;
1376     Выбрасывает исключение — throw new AutomationException("Failed to copy {0} to {1}", Source, Dest);
1378   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-3507"></a>

## CopyFile_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1389 · method

```
CopyFile_NoExceptions(string Source, string Dest, bool bQuiet = false)
```

AST · строки 1389–1409

```
1391 Записывает в Source значение ConvertSeparators(PathSeparator.Default, Source)
1392 Записывает в Dest значение ConvertSeparators(PathSeparator.Default, Dest)
1393 Если InternalUtils.SafeFileExists(Dest, true)
1395   Вызывает InternalUtils.SafeDeleteFile(Dest, bQuiet)
1397 Иначе
1397   Если !InternalUtils.SafeDirectoryExists(Path.GetDirectoryName(Dest), true)
1399     Если !InternalUtils.SafeCreateDirectory(Path.GetDirectoryName(Dest))
1401       Возвращает false
1404 Если InternalUtils.SafeFileExists(Dest, true)
1406   Возвращает false
1408 Возвращает InternalUtils.SafeCopyFile(Source, Dest, bQuiet)
```

<a id="sym-3508"></a>

## IsTargetFileUpToDate

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1417 · method

```
IsTargetFileUpToDate(FileReference Target, FileReference Source)
```

AST · строки 1417–1428

```
1419 Если FileReference.Exists(Target)
1421   Объявляет — TimeSpan Diff = FileReference.GetLastWriteTimeUtc(Target) - FileReference.GetLastWriteTimeUtc(Source);
1422   Если Math.Abs(Diff.TotalSeconds) < 1
1424     Возвращает true
1427 Возвращает false
```

<a id="sym-3509"></a>

## CopyFileIncremental

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1440 · method

```
CopyFileIncremental(FileReference Source, FileReference Dest, OverrideCopyDelegate OverrideCopyHandler = null, bool bAllowDifferingTimestamps = false, List<string> IniKeyDenyList = null, List<string> IniSectionDenyList = null)
```

AST · строки 1440–1478

```
1442 Если InternalUtils.SafeFileExists(Dest.FullName, true)
1444   Если bAllowDifferingTimestamps == true
1446     Вызывает Logger.LogDebug("CopyFileIncremental Skipping {Dest}, already exists", Dest)
1447     Завершает вызов без значения
1449   Объявляет — TimeSpan Diff = File.GetLastWriteTimeUtc(Dest.FullName) - File.GetLastWriteTimeUtc(Source.FullName);
1450   Если Diff.TotalSeconds > -1 && Diff.TotalSeconds < 1
1452     Вызывает Logger.LogDebug("CopyFileIncremental Skipping {Dest}, up to date.", Dest)
1453     Завершает вызов без значения
1455   Вызывает InternalUtils.SafeDeleteFile(Dest.FullName)
1457 Иначе
1457   Если !InternalUtils.SafeDirectoryExists(Path.GetDirectoryName(Dest.FullName), true)
1459     Если !InternalUtils.SafeCreateDirectory(Path.GetDirectoryName(Dest.FullName))
1461       Выбрасывает исключение — throw new AutomationException("Failed to create directory {0} for copy", Path.GetDirectoryName(Dest.FullName));
1464 Если InternalUtils.SafeFileExists(Dest.FullName, true)
1466   Выбрасывает исключение — throw new AutomationException("Failed to delete {0} for copy", Dest);
1468 Если !InternalUtils.SafeCopyFile(Source.FullName, Dest.FullName, OverrideCopyHandler: OverrideCopyHandler, IniKeyDenyList: IniKeyDenyList, IniSectionDenyList: IniSectionDenyList)
1470   Выбрасывает исключение — throw new AutomationException("Failed to copy {0} to {1}", Source, Dest);
1472 Объявляет — FileAttributes Attributes = File.GetAttributes(Dest.FullName);
1473 Если (Attributes & FileAttributes.ReadOnly) != 0
1475   Вызывает File.SetAttributes(Dest.FullName, Attributes & ~FileAttributes.ReadOnly)
1477 Вызывает File.SetLastWriteTimeUtc(Dest.FullName, File.GetLastWriteTimeUtc(Source.FullName))
```

<a id="sym-3510"></a>

## CopyDirectory_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1499 · method

```
CopyDirectory_NoExceptions(DirectoryReference Source, DirectoryReference Dest, bool bQuiet = false)
```

AST · строки 1499–1502

```
1501 Возвращает CopyDirectory_NoExceptions(Source.FullName, Dest.FullName, bQuiet)
```

<a id="sym-3511"></a>

## CopyDirectory_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1511 · method

```
CopyDirectory_NoExceptions(string Source, string Dest, bool bQuiet = false)
```

AST · строки 1511–1514

```
1513 Возвращает CopyDirectory_NoExceptions(Source, Dest, CopyDirectoryOptions.Default | (bQuiet ? CopyDirectoryOptions.SuppressLogging : CopyDirectoryOptions.None))
```

<a id="sym-3512"></a>

## MergeDirectory_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1523 · method

```
MergeDirectory_NoExceptions(DirectoryReference Source, DirectoryReference Dest, bool bQuiet = false)
```

AST · строки 1523–1526

```
1525 Возвращает CopyDirectory_NoExceptions(Source.FullName, Dest.FullName, CopyDirectoryOptions.KeepExistingDirectories | (bQuiet ? CopyDirectoryOptions.SuppressLogging : CopyDirectoryOptions.None))
```

<a id="sym-3513"></a>

## MergeDirectory_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1535 · method

```
MergeDirectory_NoExceptions(string Source, string Dest, bool bQuiet = false)
```

AST · строки 1535–1538

```
1537 Возвращает CopyDirectory_NoExceptions(Source, Dest, CopyDirectoryOptions.KeepExistingDirectories | (bQuiet ? CopyDirectoryOptions.SuppressLogging : CopyDirectoryOptions.None))
```

<a id="sym-3514"></a>

## CopyDirectory_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1547 · method

```
CopyDirectory_NoExceptions(string Source, string Dest, CopyDirectoryOptions Options)
```

AST · строки 1547–1597

```
1549 Объявляет — bool bQuiet = !Options.HasFlag(CopyDirectoryOptions.SuppressLogging);
1551 Записывает в Source значение ConvertSeparators(PathSeparator.Default, Source)
1552 Записывает в Dest значение ConvertSeparators(PathSeparator.Default, Dest)
1553 Записывает в Dest значение Dest.TrimEnd(new char[] { Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar })
1556 Если !Options.HasFlag(CopyDirectoryOptions.KeepExistingDirectories) && InternalUtils.SafeDirectoryExists(Dest)
1558   Вызывает InternalUtils.SafeDeleteDirectory(Dest, bQuiet)
1559   Если InternalUtils.SafeDirectoryExists(Dest, true)
1561     Возвращает false
1565 Если !InternalUtils.SafeCreateDirectory(Dest, bQuiet)
1567   Возвращает false
1570 Если InternalUtils.SafeDirectoryExists(Source)
1572   Перебор — foreach (var SourceSubDirectory in Directory.GetDirectories(Source))
1574     Объявляет — string DestPath = Dest + GetPathSeparatorChar(PathSeparator.Default) + GetLastDirectoryName(SourceSubDirectory + GetPathSeparatorChar(PathSeparator.Default));
1575     Если !CopyDirectory_NoExceptions(SourceSubDirectory, DestPath, Options)
1577       Возвращает false
1580   Перебор — foreach (var SourceFile in Directory.GetFiles(Source))
1582     Объявляет — int FilenameStart = SourceFile.LastIndexOf(GetPathSeparatorChar(PathSeparator.Default));
1583     Объявляет — string DestPath = Dest + SourceFile.Substring(FilenameStart);
1585     Если Options.HasFlag(CopyDirectoryOptions.KeepExistingFiles) && InternalUtils.SafeFileExists(DestPath, true)
1587       Переходит к следующей итерации — continue;
1589     Если !CopyFile_NoExceptions(SourceFile, DestPath, bQuiet)
1591       Возвращает false
1596 Возвращает true
```

<a id="sym-3515"></a>

## GetDirectoryName

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1608 · method

```
GetDirectoryName(string FilePath)
```

AST · строки 1608–1620

```
1610 Объявляет — var LastSeparatorIndex = Math.Max(FilePath.LastIndexOf('/'), FilePath.LastIndexOf('\\'));
1611 Объявляет — var ExtensionIndex = FilePath.LastIndexOf('.');
1612 Если ExtensionIndex > LastSeparatorIndex || LastSeparatorIndex == (FilePath.Length - 1)
1614   Возвращает FilePath.Substring(0, LastSeparatorIndex)
1617 Иначе
1618   Возвращает FilePath
```

<a id="sym-3516"></a>

## GetLastDirectoryName

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1628 · method

```
GetLastDirectoryName(string FilePath)
```

AST · строки 1628–1637

```
1630 Объявляет — var LastDir = GetDirectoryName(FilePath);
1631 Объявляет — var LastSeparatorIndex = Math.Max(LastDir.LastIndexOf('/'), LastDir.LastIndexOf('\\'));
1632 Если LastSeparatorIndex >= 0
1634   Записывает в LastDir значение LastDir.Substring(LastSeparatorIndex + 1)
1636 Возвращает LastDir
```

<a id="sym-3517"></a>

## GetFilenameWithoutAnyExtensions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1644 · method

```
GetFilenameWithoutAnyExtensions(string Filename)
```

AST · строки 1644–1652

```
1646 Тело цикла — do
1648   Записывает в Filename значение Path.GetFileNameWithoutExtension(Filename)
1646 Условие продолжения — Filename.IndexOf('.') >= 0
1651 Возвращает Filename
```

<a id="sym-3518"></a>

## ReadManifest

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1659 · method

```
ReadManifest(FileReference ManifestFile)
```

AST · строки 1659–1691

```
1662 Объявляет — BuildManifest Instance = new UnrealBuildTool.BuildManifest();
1663 Объявляет — XmlReader XmlStream = null;
1664 Защищённый блок — try
1667   Объявляет — XmlReaderSettings ReaderSettings = new XmlReaderSettings();
1668   Записывает в ReaderSettings.CloseInput значение true
1669   Записывает в ReaderSettings.IgnoreComments значение true
1672   Записывает в XmlStream значение XmlReader.Create(ManifestFile.FullName, ReaderSettings)
1675   Записывает в Instance значение (BuildManifest)BuildManifestSerializer.Deserialize(XmlStream)
1677   Обработчик исключения — catch (Exception Ex)
1679     Вызывает Debug.WriteLine(Ex.Message)
1681 finally
1683   Если XmlStream != null
1686     Вызывает XmlStream.Close()
1690 Возвращает Instance
```

<a id="sym-3519"></a>

## CloneDirectoryRecursiveWorker

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1696 · method

```
CloneDirectoryRecursiveWorker(string SourcePathBase, string TargetPathBase, List<string> ClonedFiles, bool bIncremental = false)
```

AST · строки 1696–1735

```
1698 Объявляет — bool bDirectoryCreated = InternalUtils.SafeCreateDirectory(TargetPathBase);
1699 Если !bIncremental && !bDirectoryCreated
1701   Выбрасывает исключение — throw new AutomationException("Failed to create directory {0} for copy", TargetPathBase);
1703 Иначе
1703   Если bIncremental && !CommandUtils.DirectoryExists_NoExceptions(TargetPathBase)
1705     Выбрасывает исключение — throw new AutomationException("Target directory {0} does not exist", TargetPathBase);
1708 Объявляет — DirectoryInfo SourceDirectory = new DirectoryInfo(SourcePathBase);
1709 Объявляет — DirectoryInfo[] SourceSubdirectories = SourceDirectory.GetDirectories();
1712 Объявляет — FileInfo[] SourceFiles = SourceDirectory.GetFiles();
1713 Перебор — foreach (FileInfo SourceFI in SourceFiles)
1715   Объявляет — string TargetFilename = CommandUtils.CombinePaths(TargetPathBase, SourceFI.Name);
1717   Если !bIncremental || !CommandUtils.FileExists(TargetFilename)
1719     Вызывает SourceFI.CopyTo(TargetFilename)
1721     Если ClonedFiles != null
1723       Вызывает ClonedFiles.Add(TargetFilename)
1729 Перебор — foreach (DirectoryInfo SourceSubdir in SourceSubdirectories)
1731   Объявляет — string NewSourcePath = CommandUtils.CombinePaths(SourcePathBase, SourceSubdir.Name);
1732   Объявляет — string NewTargetPath = CommandUtils.CombinePaths(TargetPathBase, SourceSubdir.Name);
1733   Вызывает CloneDirectoryRecursiveWorker(NewSourcePath, NewTargetPath, ClonedFiles, bIncremental)
```

<a id="sym-3520"></a>

## CloneDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1745 · method

```
CloneDirectory(string SourcePath, string TargetPath, List<string> ClonedFiles = null)
```

AST · строки 1745–1749

```
1747 Вызывает DeleteDirectory_NoExceptions(TargetPath)
1748 Вызывает CloneDirectoryRecursiveWorker(SourcePath, TargetPath, ClonedFiles)
```

<a id="sym-3521"></a>

## CloneDirectoryIncremental

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1758 · method

```
CloneDirectoryIncremental(string SourcePath, string TargetPath, List<string> ClonedFiles = null)
```

AST · строки 1758–1761

```
1760 Вызывает CloneDirectoryRecursiveWorker(SourcePath, TargetPath, ClonedFiles, bIncremental: true)
```

<a id="sym-3522"></a>

## ThreadedCopyFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1769 · method

```
ThreadedCopyFiles(string SourceDirectory, string DestDirectory, int MaxThreads = 64)
```

AST · строки 1769–1775

```
1771 Вызывает CreateDirectory(DestDirectory)
1772 Объявляет — List<string> SourceFiles = Directory.EnumerateFiles(SourceDirectory, "*", SearchOption.AllDirectories).ToList();
1773 Объявляет — List<string> DestFiles = SourceFiles.Select(SourceFile => CommandUtils.MakeRerootedFilePath(SourceFile, SourceDirectory, DestDirectory)).ToList();
1774 Вызывает ThreadedCopyFiles(SourceFiles, DestFiles, MaxThreads)
```

<a id="sym-3523"></a>

## ThreadedCopyFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1777 · method

```
ThreadedCopyFiles(DirectoryReference SourceDirectory, DirectoryReference DestDirectory, int MaxThreads = 64)
```

AST · строки 1777–1780

```
1779 Вызывает ThreadedCopyFiles(SourceDirectory.FullName, DestDirectory.FullName, MaxThreads)
```

<a id="sym-3524"></a>

## ThreadedCopyFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1787 · method

```
ThreadedCopyFiles(List<FileReference> SourceFiles, List<FileReference> TargetFiles)
```

AST · строки 1787–1790

```
1789 Вызывает ThreadedCopyFiles(SourceFiles.ConvertAll(x => x.FullName), TargetFiles.ConvertAll(x => x.FullName))
```

<a id="sym-3525"></a>

## ThreadedCopyFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1798 · method

```
ThreadedCopyFiles(List<FileReference> SourceFiles, DirectoryReference SourceDir, DirectoryReference TargetDir)
```

AST · строки 1798–1813

```
1800 Объявляет — List<FileReference> TargetFiles = new List<FileReference>();
1801 Перебор — foreach (FileReference SourceFile in SourceFiles)
1803   Если !SourceFile.IsUnderDirectory(SourceDir)
1805     Выбрасывает исключение — throw new AutomationException($"Source file '{SourceFile}' is not under source directory '{SourceDir}'");
1808   Иначе
1809     Вызывает TargetFiles.Add(FileReference.Combine(TargetDir, SourceFile.MakeRelativeTo(SourceDir)))
1812 Вызывает ThreadedCopyFiles(SourceFiles, TargetFiles)
```

<a id="sym-3526"></a>

## ThreadedCopyFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1823 · method

```
ThreadedCopyFiles(List<string> Source, List<string> Dest, int MaxThreads = 64, bool bQuiet = false, bool bRetry = false)
```

AST · строки 1823–1838

```
1825 Если !bQuiet
1827   Вызывает Logger.LogInformation("Copying {NumFiles} file(s) using max {MaxThreads} thread(s)", Source.Count, MaxThreads)
1830 Если Source.Count != Dest.Count
1832   Выбрасывает исключение — throw new AutomationException("Source count ({0}) does not match Dest count ({1})", Source.Count, Dest.Count);
1834 Вызывает Parallel.ForEach(Source.Zip(Dest, (Src, Dst) => new { SourceFile = Src, DestFile = Dst }), new ParallelOptions { MaxDegreeOfParallelism = MaxThreads }, (Pair) => { CommandUtils.CopyFile(Pair.SourceFile, Pair.DestFile, true, bRetry); })
```

<a id="sym-3527"></a>

## ThreadedCopyFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1849 · method

```
ThreadedCopyFiles(string SourceDir, string TargetDir, List<string> RelativePaths, int MaxThreads = 64, bool bRetry = false)
```

AST · строки 1849–1855

```
1851 Объявляет — List<string> SourceFileNames = RelativePaths.Select(RelativePath => CommandUtils.CombinePaths(SourceDir, RelativePath)).ToList();
1852 Объявляет — List<string> TargetFileNames = RelativePaths.Select(RelativePath => CommandUtils.CombinePaths(TargetDir, RelativePath)).ToList();
1853 Вызывает CommandUtils.ThreadedCopyFiles(SourceFileNames, TargetFileNames, MaxThreads, bRetry: bRetry)
1854 Возвращает TargetFileNames
```

<a id="sym-3528"></a>

## ThreadedCopyFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1867 · method

```
ThreadedCopyFiles(string SourceDir, string TargetDir, FileFilter Filter, bool bIgnoreSymlinks, int MaxThreads = 64, bool bRetry = false)
```

AST · строки 1867–1874

```
1870 Вызывает Logger.LogInformation("Applying filter to {SourceDir}...", SourceDir)
1871 Объявляет — DirectoryReference SourceDirRef = new DirectoryReference(SourceDir);
1872 Объявляет — List<string> RelativePaths = Filter.ApplyToDirectory(SourceDirRef, bIgnoreSymlinks).Select(x => x.MakeRelativeTo(SourceDirRef)).ToList();
1873 Возвращает ThreadedCopyFiles(SourceDir, TargetDir, RelativePaths, MaxThreads, bRetry: bRetry)
```

<a id="sym-3529"></a>

## ParallelMoveFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1880 · method

```
ParallelMoveFiles(IEnumerable<KeyValuePair<FileReference, FileReference>> SourceAndTargetPairs)
```

AST · строки 1880–1883

```
1882 Вызывает ParallelMoveFiles(SourceAndTargetPairs, false)
```

<a id="sym-3530"></a>

## ParallelMoveFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1890 · method

```
ParallelMoveFiles(IEnumerable<KeyValuePair<FileReference, FileReference>> SourceAndTargetPairs, bool Overwrite)
```

AST · строки 1890–1900

```
1892 Защищённый блок — try
1894   Вызывает Parallel.ForEach(SourceAndTargetPairs, x => MoveFile(x.Key, x.Value, Overwrite))
1896   Обработчик исключения — catch (AggregateException Ex)
1898     Выбрасывает исключение — throw new AutomationException(Ex, "Failed to thread-copy files.");
```

<a id="sym-3531"></a>

## MoveFile

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1907 · method

```
MoveFile(FileReference SourceFile, FileReference TargetFile)
```

AST · строки 1907–1910

```
1909 Вызывает MoveFile(SourceFile, TargetFile, false)
```

<a id="sym-3532"></a>

## MoveFile

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1918 · method

```
MoveFile(FileReference SourceFile, FileReference TargetFile, bool Overwrite)
```

AST · строки 1918–1943

```
1921 Защищённый блок — try
1923   Вызывает Directory.CreateDirectory(TargetFile.Directory.FullName)
1925   Обработчик исключения — catch (Exception Ex)
1927     Выбрасывает исключение — throw new AutomationException(Ex, "Unable to create directory {0} while moving {1} to {2}", TargetFile.Directory, SourceFile, TargetFile);
1931 Защищённый блок — try
1933   Если Overwrite && FileReference.Exists(TargetFile)
1935     Вызывает FileReference.Delete(TargetFile)
1937   Вызывает File.Move(SourceFile.FullName, TargetFile.FullName)
1939   Обработчик исключения — catch (Exception Ex)
1941     Выбрасывает исключение — throw new AutomationException(Ex, "Unable to move {0} to {1}", SourceFile, TargetFile);
```

<a id="sym-3533"></a>

## FindFilesAndSymlinks

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 1967 · method

```
FindFilesAndSymlinks(string RootPath, string Wildcard, bool bRecursive, SymlinkMode DirSymlinkMode, List<string> FoundFiles)
```

AST · строки 1967–1999

```
1970 Если DirSymlinkMode == SymlinkMode.Follow
1972   Вызывает FoundFiles.AddRange(Directory.GetFiles(RootPath, Wildcard, bRecursive ? SearchOption.AllDirectories : SearchOption.TopDirectoryOnly))
1974 Иначе
1974   Если DirSymlinkMode == SymlinkMode.Retain || DirSymlinkMode == SymlinkMode.Ignore
1976     Объявляет — DirectoryInfo DirInfo = new DirectoryInfo(RootPath);
1979     Вызывает FoundFiles.AddRange(Directory.GetFiles(RootPath, Wildcard, SearchOption.TopDirectoryOnly))
1982     Перебор — foreach (DirectoryInfo Dir in DirInfo.EnumerateDirectories(Wildcard, SearchOption.TopDirectoryOnly))
1984       Если Dir.Attributes.HasFlag(FileAttributes.ReparsePoint)
1987         Если DirSymlinkMode == SymlinkMode.Retain
1990           Вызывает FoundFiles.Add(Dir.FullName)
1994       Иначе
1995         Вызывает FindFilesAndSymlinks(Dir.FullName, Wildcard, bRecursive, DirSymlinkMode, FoundFiles)
```

<a id="sym-3534"></a>

## FindFilesAndSymlinks

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2001 · method

```
FindFilesAndSymlinks(string RootPath, string Wildcard, bool bRecursive, List<string> FoundFiles)
```

AST · строки 2001–2004

```
2003 Вызывает FindFilesAndSymlinks(RootPath, Wildcard, bRecursive, DefaultSymlinkMode, FoundFiles)
```

<a id="sym-3535"></a>

## CopyFileOrSymlink

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2006 · method

```
CopyFileOrSymlink(FileReference Source, FileReference Dest, SymlinkMode SymlinkMode)
```

AST · строки 2006–2035

```
2008 Если SymlinkMode == SymlinkMode.Retain || SymlinkMode == SymlinkMode.Ignore
2010   Если File.GetAttributes(Source.FullName).HasFlag(FileAttributes.ReparsePoint)
2012     Если SymlinkMode == SymlinkMode.Retain
2014       Если OperatingSystem.IsWindows()
2016         Выбрасывает исключение — throw new AutomationException("Windows ReparsePoint copying is not supported at this time");
2019       Иначе
2020         Вызывает Logger.LogInformation("Retaining symlink {0} as {1}", Source, Dest)
2021         Вызывает DirectoryReference.CreateDirectory(Dest.Directory)
2022         Вызывает Utils.RunLocalProcessAndReturnStdOut("/usr/bin/env", $"cp -a \"{Source}\" \"{Dest}\"", null)
2026     Иначе
2027       Вызывает Logger.LogInformation("Ignoring symlink {0}", Source)
2029     Завершает вызов без значения
2034 Вызывает InternalUtils.SafeCopyFile(Source.FullName, Dest.FullName, bSafeCreateDirectory: true)
```

<a id="sym-3536"></a>

## CopyFileOrSymlink

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2037 · method

```
CopyFileOrSymlink(FileReference Source, FileReference Dest)
```

AST · строки 2037–2040

```
2039 Вызывает CopyFileOrSymlink(Source, Dest, DefaultSymlinkMode)
```

<a id="sym-3537"></a>

## GetEnvVar

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2048 · method

```
GetEnvVar(string Name)
```

AST · строки 2048–2051

```
2050 Возвращает InternalUtils.GetEnvironmentVariable(Name, "")
```

<a id="sym-3538"></a>

## GetEnvVar

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2059 · method

```
GetEnvVar(string Name, string DefaultValue)
```

AST · строки 2059–2062

```
2061 Возвращает InternalUtils.GetEnvironmentVariable(Name, DefaultValue)
```

<a id="sym-3539"></a>

## SetEnvVar

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2070 · method

```
SetEnvVar(string Name, object Value)
```

AST · строки 2070–2081

```
2072 Защищённый блок — try
2074   Вызывает Logger.LogDebug("SetEnvVar {Name}={Value}", Name, Value)
2075   Вызывает Environment.SetEnvironmentVariable(Name, Value.ToString())
2077   Обработчик исключения — catch (Exception Ex)
2079     Выбрасывает исключение — throw new AutomationException(Ex, "Failed to set environment variable {0} to {1}", Name, Value);
```

<a id="sym-3540"></a>

## ConditionallySetEnvVar

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2088 · method

```
ConditionallySetEnvVar(string VarName, string Value)
```

AST · строки 2088–2094

```
2090 Если String.IsNullOrEmpty(CommandUtils.GetEnvVar(VarName))
2092   Вызывает Environment.SetEnvironmentVariable(VarName, Value)
```

<a id="sym-3541"></a>

## ParseParam

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2102 · method

```
ParseParam(string[] ArgList, string Param)
```

AST · строки 2102–2118

```
2104 Объявляет — string ValueParam = Param;
2105 Если !ValueParam.EndsWith("=")
2107   Обновляет ValueParam операцией += с "="
2110 Перебор — foreach (string ArgStr in ArgList)
2112   Если ArgStr.Equals(Param, StringComparison.InvariantCultureIgnoreCase) || ArgStr.StartsWith(ValueParam, StringComparison.InvariantCultureIgnoreCase)
2114     Возвращает true
2117 Возвращает false
```

<a id="sym-3542"></a>

## ParseParamValue

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2128 · method

```
ParseParamValue(object[] ArgList, string Param, string Default = null)
```

AST · строки 2128–2144

```
2130 Если !Param.EndsWith("=")
2132   Обновляет Param операцией += с "="
2135 Перебор — foreach (object Arg in ArgList)
2137   Объявляет — string ArgStr = Arg.ToString();
2138   Если ArgStr.StartsWith(Param, StringComparison.InvariantCultureIgnoreCase)
2140     Возвращает ArgStr.Substring(Param.Length)
2143 Возвращает Default
```

<a id="sym-3543"></a>

## ParseParamValues

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2152 · method

```
ParseParamValues(object[] ArgList, string Param)
```

AST · строки 2152–2170

```
2154 Объявляет — string ParamEquals = Param;
2155 Если !ParamEquals.EndsWith("=")
2157   Обновляет ParamEquals операцией += с "="
2160 Объявляет — List<string> Values = new List<string>();
2161 Перебор — foreach (object Arg in ArgList)
2163   Объявляет — string ArgStr = Arg.ToString();
2164   Если ArgStr.StartsWith(ParamEquals, StringComparison.InvariantCultureIgnoreCase)
2166     Вызывает Values.Add(ArgStr.Substring(ParamEquals.Length))
2169 Возвращает Values.ToArray()
```

<a id="sym-3544"></a>

## MakePathSafeToUseWithCommandLine

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2177 · method

```
MakePathSafeToUseWithCommandLine(string InPath)
```

AST · строки 2177–2180

```
2179 Возвращает UnrealBuildTool.Utils.MakePathSafeToUseWithCommandLine(InPath)
```

<a id="sym-3545"></a>

## EscapePath

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2182 · method

```
EscapePath(string InPath)
```

AST · строки 2182–2185

```
2184 Возвращает InPath.Replace(":", "").Replace("/", "+").Replace("\\", "+").Replace(" ", "+")
```

<a id="sym-3546"></a>

## IsNullOrEmpty

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2192 · method

```
IsNullOrEmpty(ICollection Collection)
```

AST · строки 2192–2195

```
2194 Возвращает Collection == null || Collection.Count == 0
```

<a id="sym-3547"></a>

## GetAllEngineDirectories

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2208 · method

```
GetAllEngineDirectories()
```

AST · строки 2208–2218

```
2210 Объявляет — List<DirectoryReference> EngineDirectories = new List<DirectoryReference>() { Unreal.EngineDirectory };
2211 Объявляет — DirectoryReference EnginePlatformsDirectory = DirectoryReference.Combine(Unreal.EngineDirectory, "Platforms");
2212 Если DirectoryReference.Exists(EnginePlatformsDirectory)
2214   Вызывает EngineDirectories.AddRange(DirectoryReference.EnumerateDirectories(EnginePlatformsDirectory).ToList())
2217 Возвращает EngineDirectories.ToArray()
```

<a id="sym-3548"></a>

## GetAllProjectDirectories

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2223 · method

```
GetAllProjectDirectories(FileReference ProjectFile)
```

AST · строки 2223–2233

```
2225 Объявляет — List<DirectoryReference> ProjectDirectories = new List<DirectoryReference>() { ProjectFile.Directory };
2226 Объявляет — DirectoryReference ProjectPlatformsDirectory = DirectoryReference.Combine(ProjectFile.Directory, "Platforms");
2227 Если DirectoryReference.Exists(ProjectPlatformsDirectory)
2229   Вызывает ProjectDirectories.AddRange(DirectoryReference.EnumerateDirectories(ProjectPlatformsDirectory).ToList())
2232 Возвращает ProjectDirectories.ToArray()
```

<a id="sym-3549"></a>

## RootBuildStorageDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2249 · method

```
RootBuildStorageDirectory()
```

AST · строки 2249–2276

```
2251 Если string.IsNullOrEmpty(CachedRootBuildStorageDirectory)
2253   Если GlobalCommandLine.UseLocalBuildStorage
2255     Записывает в CachedRootBuildStorageDirectory значение CombinePaths(CmdEnv.LocalRoot, "Engine", "Saved", "LocalBuilds")
2257     Вызывает CreateDirectory(CombinePaths(CachedRootBuildStorageDirectory, "UE4"))
2260   Иначе
2261     Если OperatingSystem.IsMacOS()
2263       Записывает в CachedRootBuildStorageDirectory значение CombinePaths("/Volumes", "Builds")
2265     Иначе
2265       Если OperatingSystem.IsLinux()
2267         Записывает в CachedRootBuildStorageDirectory значение CombinePaths("/mnt", "Builds")
2270       Иначе
2271         Записывает в CachedRootBuildStorageDirectory значение CombinePaths("P:", "Builds")
2275 Возвращает CachedRootBuildStorageDirectory
```

<a id="sym-3550"></a>

## DirectoryExistsAndIsWritable_NoExceptions

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2278 · method

```
DirectoryExistsAndIsWritable_NoExceptions(string Dir)
```

AST · строки 2278–2307

```
2280 Если !DirectoryExists_NoExceptions(Dir)
2282   Вызывает Logger.LogDebug("Directory {Dir} does not exist", Dir)
2283   Возвращает false
2286 Защищённый блок — try
2288   Объявляет — string Filename = CombinePaths(Dir, Guid.NewGuid().ToString() + ".Temp.txt");
2289   Объявляет — string NativeFilename = ConvertSeparators(PathSeparator.Default, Filename);
2290   Область использования — using (StreamWriter Writer = new StreamWriter(NativeFilename))
2292     Вызывает Writer.Write("Test")
2294   Если File.Exists(NativeFilename)
2296     Вызывает DeleteFile_NoExceptions(Filename, true)
2297     Вызывает Logger.LogDebug("Directory {Dir} is writable", Dir)
2298     Возвращает true
2301   Обработчик исключения — catch (Exception)
2305 Вызывает Logger.LogDebug("Directory {Dir} is not writable", Dir)
2306 Возвращает false
```

<a id="sym-3551"></a>

## CleanFormalBuilds

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2309 · method

```
CleanFormalBuilds(string ParentDir, string SearchPattern, double MaximumDaysToKeepTempStorage = 4, int maxParallelDeletes = 4)
```

AST · строки 2309–2350

```
2311 Если !IsBuildMachine || !ParentDir.StartsWith(RootBuildStorageDirectory())
2313   Завершает вызов без значения
2315 Объявляет — DirectoryInfo DirInfo = new DirectoryInfo(ParentDir);
2316 Вызывает Logger.LogInformation("Looking for directories to delete in {ParentDir}", ParentDir)
2317 Объявляет — List<DirectoryInfo> BuildsToClean = new List<DirectoryInfo>();
2318 Перебор — foreach (DirectoryInfo ThisDirInfo in DirInfo.EnumerateDirectories(SearchPattern))
2320   Объявляет — double AgeDays = (DateTime.UtcNow - ThisDirInfo.CreationTimeUtc).TotalDays;
2321   Если AgeDays > MaximumDaysToKeepTempStorage
2323     Вызывает Logger.LogInformation("Marking formal build for delete directory {Directory}, because it is {Age} days old (maximum {MaximumDaysToKeepTempStorage}).", ThisDirInfo.FullName, AgeDays, MaximumDaysToKeepTempStorage)
2324     Вызывает BuildsToClean.Add(new DirectoryInfo(ThisDirInfo.FullName))
2327   Иначе
2328     Вызывает Logger.LogDebug("Not deleting formal build directory {Directory}, because it is {Age} days old (maximum {MaximumDaysToKeepTempStorage}).", ThisDirInfo.FullName, AgeDays, MaximumDaysToKeepTempStorage)
2332 Вызывает Parallel.ForEach(BuildsToClean, new ParallelOptions() { MaxDegreeOfParallelism = maxParallelDeletes }, (buildName, CancelToken) => { try { Logger.LogInformation("Deleting {Path}", buildName.FullName); Stopwatch Timer = Stopwatch.StartNew(); DeleteDirectory_NoExceptions(false, buildName.FullName); Timer.Stop(); Logger.LogInformation("{Time} time spent deleting {Path}", Timer.Elapsed, buildName.FullName); } catch (System.Exception Ex) { Logger.LogWarning("Failed to delete {Path} due to error: {Exception}", buildName.FullName, LogUtils.FormatException(Ex)); Logger.LogWarning(Ex, " Exception was {Exception}", LogUtils.FormatException(Ex)); } })
```

<a id="sym-3552"></a>

## GetGenericPlatformName

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2357 · method

```
GetGenericPlatformName(UnrealBuildTool.UnrealTargetPlatform Platform)
```

AST · строки 2357–2371

```
2359 Если Platform == UnrealTargetPlatform.Win64
2361   Возвращает "Windows"
2363 Иначе
2363   Если Platform == UnrealTargetPlatform.Linux || Platform == UnrealTargetPlatform.LinuxArm64
2365     Возвращает "Linux"
2368   Иначе
2369     Возвращает Platform.ToString()
```

<a id="sym-3553"></a>

## ZipFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2379 · method

```
ZipFiles(FileReference ZipFileName, DirectoryReference BaseDirectory, FileFilter Filter)
```

AST · строки 2379–2383

```
2381 Объявляет — List<FileReference> Files = Filter.ApplyToDirectory(BaseDirectory, true);
2382 Вызывает ZipFiles(ZipFileName, BaseDirectory, Files)
```

<a id="sym-3554"></a>

## ZipFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2392 · method

```
ZipFiles(FileReference OutputFile, DirectoryReference BaseDirectory, IEnumerable<FileReference> Files, HashSet<FileReference> ExecutableFiles = null)
```

AST · строки 2392–2428

```
2394 Если !DirectoryReference.Exists(OutputFile.Directory)
2396   Вызывает DirectoryReference.CreateDirectory(OutputFile.Directory)
2399 Если FileReference.Exists(OutputFile)
2401   Вызывает FileUtils.ForceDeleteFile(OutputFile)
2404 Область использования — using (ZipArchive ZipArchive = ZipFile.Open(OutputFile.FullName, ZipArchiveMode.Create))
2406   Перебор — foreach (FileReference File in Files)
2408     Объявляет — string Name = File.MakeRelativeTo(BaseDirectory);
2409     Если Path.DirectorySeparatorChar != '/'
2411       Записывает в Name значение Name.Replace(Path.DirectorySeparatorChar, '/')
2414     Объявляет — ZipArchiveEntry entry = ZipArchive.CreateEntryFromFile_CrossPlatform(File.FullName, Name, CompressionLevel.Fastest);
2415     Если ExecutableFiles != null
2417       Если ExecutableFiles.Contains(File)
2419         Обновляет entry.ExternalAttributes операцией |= с 0b_111_111_101 << 16
2422       Иначе
2423         Обновляет entry.ExternalAttributes операцией |= с 0b_110_110_100 << 16
```

<a id="sym-3555"></a>

## UnzipFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2436 · method

```
UnzipFiles(string ZipFileName, string BaseDirectory)
```

AST · строки 2436–2439

```
2438 Возвращает UnzipFiles(new FileReference(ZipFileName), new DirectoryReference(BaseDirectory)).Select(x => x.FullName)
```

<a id="sym-3556"></a>

## UnzipFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2448 · method

```
UnzipFiles(FileReference ZipFileName, DirectoryReference BaseDirectory, bool OverwriteFiles = true)
```

AST · строки 2448–2476

```
2450 Объявляет — List<FileReference> OutputFiles = new List<FileReference>();
2452 Если !FileReference.Exists(ZipFileName)
2454   Выбрасывает исключение — throw new AutomationException("Cannot unzip {0}. File not found", ZipFileName);
2457 Область использования — using (ZipArchive ZipArchive = ZipFile.Open(ZipFileName.FullName, ZipArchiveMode.Read))
2459   Перебор — foreach (ZipArchiveEntry Entry in ZipArchive.Entries)
2461     Если Entry.FullName.EndsWith("/")
2464       Переходит к следующей итерации — continue;
2466     Объявляет — FileReference OutputFile = FileReference.Combine(BaseDirectory, Entry.FullName);
2467     Если OverwriteFiles || File.Exists(OutputFile.FullName) == false
2469       Вызывает DirectoryReference.CreateDirectory(OutputFile.Directory)
2470       Вызывает Entry.ExtractToFile_CrossPlatform(OutputFile.FullName, OverwriteFiles)
2472     Вызывает OutputFiles.Add(OutputFile)
2475 Возвращает OutputFiles
```

<a id="sym-3557"></a>

## LegacyUnzipFiles

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2485 · method

```
LegacyUnzipFiles(string ZipFileName, string BaseDirectory, bool OverwriteFiles = true)
```

AST · строки 2485–2547

```
2487 Объявляет — List<string> OutputFileNames = new List<string>();
2488 Если !OperatingSystem.IsWindows()
2490   Вызывает CommandUtils.CreateDirectory(BaseDirectory)
2495   Объявляет — string OverwriteFileUnzipArg = (OverwriteFiles) ? "-u -o" : "-n";
2497   Объявляет — string Output = CommandUtils.RunAndLog("unzip", OverwriteFileUnzipArg + " \"" + ZipFileName + "\" -d \"" + BaseDirectory + "\"", Options: ERunOptions.Default | ERunOptions.SpewIsVerbose);
2500   Объявляет — string[] Lines = Output.Split(new char[] { '\n', '\r' });
2502   Перебор — foreach (string LogLine in Lines)
2504     Вызывает Logger.LogInformation("{Text}", LogLine)
2507     Объявляет — string[] SplitLine = LogLine.Split(new char[] { ' ', '\t' }, 2, StringSplitOptions.RemoveEmptyEntries);
2508     Если SplitLine.Length == 2
2511       Объявляет — string FilePath = SplitLine[1].Trim();
2512       Вызывает Logger.LogInformation("{Text}", FilePath)
2513       Если File.Exists(FilePath) && !OutputFileNames.Contains(FilePath) && FilePath != ZipFileName
2515         Если CommandUtils.IsProbablyAMacOrIOSExe(FilePath) || CommandUtils.IsProbablyALinuxExe(FilePath)
2517           Вызывает FixUnixFilePermissions(FilePath)
2519         Вызывает OutputFileNames.Add(FilePath)
2523   Если OutputFileNames.Count == 0
2525     Вызывает Logger.LogWarning("Unable to parse unzipped files from {ZipFileName}", ZipFileName)
2529 Иначе
2531   Объявляет — using ZipArchive Zip = ZipFile.OpenRead(ZipFileName);
2532   Объявляет — FileMode OutputFileMode = (OverwriteFiles) ? FileMode.Create : FileMode.CreateNew;
2533   Перебор — foreach (ZipArchiveEntry Entry in Zip.Entries.Where(e => !string.IsNullOrEmpty(e.Name)))
2535     Объявляет — string OutputFileName = Path.Combine(BaseDirectory, Entry.FullName);
2536     Если OverwriteFiles || File.Exists(OutputFileName) == false
2538       Вызывает Directory.CreateDirectory(Path.GetDirectoryName(OutputFileName))
2539       Объявляет — using FileStream OutputStream = new(OutputFileName, OutputFileMode, FileAccess.Write);
2540       Объявляет — using Stream EntryStream = Entry.Open();
2541       Вызывает EntryStream.CopyTo(OutputStream)
2543     Вызывает OutputFileNames.Add(OutputFileName)
2546 Возвращает OutputFileNames
```

<a id="sym-3558"></a>

## ResolveFilespec

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2556 · method

```
ResolveFilespec(DirectoryReference DefaultDir, string Pattern, IEnumerable<string> ExcludePatterns)
```

AST · строки 2556–2601

```
2558 Объявляет — List<FileReference> Files = new List<FileReference>();
2561 Объявляет — int WildcardIdx = FileFilter.FindWildcardIndex(Pattern);
2562 Если WildcardIdx == -1
2565   Объявляет — FileFilter Filter = new FileFilter(FileFilterType.Include);
2566   Если ExcludePatterns != null
2568     Вызывает Filter.AddRules(ExcludePatterns, FileFilterType.Exclude)
2572   Объявляет — FileReference File = FileReference.Combine(DefaultDir, Pattern);
2573   Если Filter.Matches(File.FullName)
2575     Вызывает Files.Add(File)
2579 Иначе
2582   Объявляет — int LastDirectoryIdx = Pattern.LastIndexOfAny(new char[] { Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar }, WildcardIdx);
2583   Объявляет — DirectoryReference BaseDir = DirectoryReference.Combine(DefaultDir, Pattern.Substring(0, LastDirectoryIdx + 1));
2586   Объявляет — string IncludePattern = BaseDir.FullName.TrimEnd(new char[] { Path.DirectorySeparatorChar, Path.AltDirectorySeparatorChar }) + "/" + Pattern.Substring(LastDirectoryIdx + 1);
2589   Если DirectoryReference.Exists(BaseDir)
2591     Объявляет — FileFilter Filter = new FileFilter();
2592     Вызывает Filter.AddRule(IncludePattern, FileFilterType.Include)
2593     Если ExcludePatterns != null
2595       Вызывает Filter.AddRules(ExcludePatterns, FileFilterType.Exclude)
2597     Вызывает Files.AddRange(Filter.ApplyToDirectory(BaseDir, BaseDir.FullName, true))
2600 Возвращает Files
```

<a id="sym-3559"></a>

## FormatSizeString

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2603 · method

```
FormatSizeString(long Size)
```

AST · строки 2603–2616

```
2605 Объявляет — string[] Units = { "bytes", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB" };
2607 Объявляет — int UnitIndex = 0;
2608 Объявляет — double AbsSize = Math.Abs(Size);
2609 Цикл с условием — while (AbsSize >= 1024)
2611   Обновляет AbsSize операцией /= с 1024
2612   Операция — ++UnitIndex
2615 Возвращает String.Format("{0} {1}", AbsSize.ToString("N2"), Units[UnitIndex])
```

<a id="sym-3560"></a>

## TakeLock

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2618 · method

```
TakeLock(DirectoryReference LockDirectory, TimeSpan Timeout, System.Action Callback)
```

AST · строки 2618–2686

```
2620 Объявляет — string LockFilePath = Path.Combine(LockDirectory.FullName, ".lock");
2622 Объявляет — FileStream Stream = null;
2623 Объявляет — DateTime StartTime = DateTime.Now;
2624 Объявляет — DateTime Deadline = StartTime.Add(Timeout);
2626 Защищённый блок — try
2628   Вызывает DirectoryReference.CreateDirectory(LockDirectory)
2630   Цикл — for (int Iterations = 0; ; ++Iterations)
2633     Защищённый блок — try
2633       Записывает в Stream значение new FileStream(LockFilePath, FileMode.Create, FileAccess.Write, FileShare.Read, 4096, FileOptions.DeleteOnClose)
2634       Обработчик исключения — catch (IOException)
2636     Если Stream != null
2639       Защищённый блок — try
2642         Вызывает Stream.Write(Encoding.UTF8.GetBytes(Unreal.MachineName))
2643         Вызывает Stream.Flush()
2644         Выходит из ближайшего цикла или switch — break;
2646         Обработчик исключения — catch
2648           Выбрасывает исключение — throw new AutomationException("Failed to write to the lock file '{0}'.", LockFilePath);
2654     Объявляет — DateTime CurrentTime = DateTime.Now;
2655     Если CurrentTime >= Deadline
2657       Выбрасывает исключение — throw new AutomationException("Couldn't create lock file '{0}' after {1} seconds.", LockFilePath, CurrentTime.Subtract(StartTime).TotalSeconds);
2660     Если Iterations == 0
2662       Вызывает Logger.LogInformation("Waiting for lock file '{LockFilePath}' to be removed...", LockFilePath)
2664     Иначе
2664       Если (Iterations % 30) == 0
2666         Вызывает Logger.LogInformation("Still waiting for lock file '{LockFilePath}' after {Seconds} seconds.", LockFilePath, CurrentTime.Subtract(StartTime).TotalSeconds)
2670     Вызывает Thread.Sleep(1000)
2674   Вызывает Callback()
2676 finally
2680   Если Stream != null
2682     Вызывает Stream.Dispose()
2683     Записывает в Stream значение null
```

<a id="sym-3561"></a>

## OptionallyTakeLock

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2687 · method

```
OptionallyTakeLock(bool Condition, DirectoryReference LockDirectory, TimeSpan Timeout, System.Action Callback)
```

AST · строки 2687–2698

```
2689 Если Condition
2691   Вызывает TakeLock(LockDirectory, Timeout, Callback)
2694 Иначе
2696   Вызывает Callback()
```

<a id="sym-3562"></a>

## FindToolInPath

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2700 · method

```
FindToolInPath(string ToolName)
```

AST · строки 2700–2730

```
2702 Объявляет — string PathVariable = Environment.GetEnvironmentVariable("PATH");
2703 Перебор — foreach (string PathEntry in PathVariable.Split(Path.PathSeparator))
2705   Защищённый блок — try
2707     Объявляет — DirectoryReference PathDir = new DirectoryReference(PathEntry);
2708     Если HostPlatform.Current.HostEditorPlatform == UnrealTargetPlatform.Win64
2710       Объявляет — FileReference ToolFile = FileReference.Combine(PathDir, $"{ToolName}.exe");
2711       Если FileReference.Exists(ToolFile)
2713         Возвращает ToolFile
2717     Иначе
2718       Объявляет — FileReference ToolFile = FileReference.Combine(PathDir, ToolName);
2719       Если FileReference.Exists(ToolFile)
2721         Возвращает ToolFile
2725     Обработчик исключения — catch
2729 Возвращает null
```

<a id="sym-3563"></a>

## Add

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2789 · method

```
Add(string Name, double Value, TelemetryUnits Units)
```

AST · строки 2789–2794

```
2791 Вызывает Samples.RemoveAll(x => x.Name == Name)
2792 Вызывает Samples.Add(new TelemetrySample() { Name = Name, Value = Value, Units = Units })
2793 Вызывает Logger.LogDebug("Added telemetry value: {Name} = {Value} ({Units})", Name, Value, Units)
```

<a id="sym-3564"></a>

## Merge

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2801 · method

```
Merge(string Prefix, TelemetryData Other)
```

AST · строки 2801–2807

```
2803 Перебор — foreach (TelemetrySample Sample in Other.Samples)
2805   Вызывает Add(Sample.Name, Sample.Value, Sample.Units)
```

<a id="sym-3565"></a>

## TryRead

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2815 · method

```
TryRead(FileReference FileName, out TelemetryData Telemetry)
```

AST · строки 2815–2848

```
2818 Объявляет — JsonObject RawObject;
2819 Если !JsonObject.TryRead(FileName, out RawObject)
2821   Записывает в Telemetry значение null
2822   Возвращает false
2826 Объявляет — int Version;
2827 Если !RawObject.TryGetIntegerField("Version", out Version) || Version != CurrentVersion
2829   Записывает в Telemetry значение null
2830   Возвращает false
2834 Объявляет — JsonObject[] RawSamples;
2835 Если !RawObject.TryGetObjectArrayField("Samples", out RawSamples)
2837   Записывает в Telemetry значение null
2838   Возвращает false
2842 Записывает в Telemetry значение new TelemetryData()
2843 Перебор — foreach (JsonObject RawSample in RawSamples)
2845   Вызывает Telemetry.Add(RawSample.GetStringField("Name"), RawSample.GetDoubleField("Value"), RawSample.GetEnumField<TelemetryUnits>("Units"))
2847 Возвращает true
```

<a id="sym-3566"></a>

## Write

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2854 · method

```
Write(string FileName)
```

AST · строки 2854–2873

```
2856 Вызывает Logger.LogDebug("Writing telemetry to {FileName}...", FileName)
2857 Область использования — using (JsonWriter Writer = new JsonWriter(FileName))
2859   Вызывает Writer.WriteObjectStart()
2860   Вызывает Writer.WriteValue("Version", CurrentVersion)
2861   Вызывает Writer.WriteArrayStart("Samples")
2862   Перебор — foreach (TelemetrySample Sample in Samples)
2864     Вызывает Writer.WriteObjectStart()
2865     Вызывает Writer.WriteValue("Name", Sample.Name)
2866     Вызывает Writer.WriteValue("Value", Sample.Value)
2867     Вызывает Writer.WriteValue("Units", Sample.Units.ToString())
2868     Вызывает Writer.WriteObjectEnd()
2870   Вызывает Writer.WriteArrayEnd()
2871   Вызывает Writer.WriteObjectEnd()
```

<a id="sym-3567"></a>

## TelemetryStopwatch

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2886 · method

```
TelemetryStopwatch(string Format, params object[] Args)
```

Границы Ctags · строки 2886–2890

```
2888 Записывает в Name значение String.Format(Format, Args)
2889 Записывает в StartTime значение DateTime.Now
```

<a id="sym-3568"></a>

## Cancel

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2892 · method

```
Cancel()
```

AST · строки 2892–2895

```
2894 Записывает в bFinished значение true
```

<a id="sym-3569"></a>

## Finish

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2902 · method

```
Finish(string AlternateName = null)
```

AST · строки 2902–2926

```
2904 Если !bFinished
2906   Если !String.IsNullOrEmpty(AlternateName)
2908     Записывает в Name значение AlternateName
2911   Объявляет — var OutputStr = $"UAT,{Name},{StartTime},{DateTime.Now}" + Environment.NewLine;
2912   Вызывает Logger.LogDebug("{CSVHeader}", OutputStr)
2913   Если CommandUtils.IsBuildMachine && !String.IsNullOrEmpty(CommandUtils.CmdEnv.CSVFile) && CommandUtils.CmdEnv.CSVFile != "nul"
2915     Защищённый блок — try
2917       Вызывает File.AppendAllText(CommandUtils.CmdEnv.CSVFile, OutputStr)
2919       Обработчик исключения — catch (Exception Ex)
2921         Вызывает Logger.LogWarning("Could not append to csv file ({File}) : {Exception}", CommandUtils.CmdEnv.CSVFile, Ex.ToString())
2925 Записывает в bFinished значение true
```

<a id="sym-3570"></a>

## Dispose

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2928 · method

```
Dispose()
```

AST · строки 2928–2931

```
2930 Вызывает Finish()
```

<a id="sym-3571"></a>

## Start

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2939 · method

```
Start()
```

AST · строки 2939–2942

```
2941 Возвращает new DateTimeStopwatch()
```

<a id="sym-3572"></a>

## DateTimeStopwatch

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2947 · method

```
DateTimeStopwatch()
```

Границы Ctags · строки 2947–2947

```
2947 Пустое тело функции.
```

<a id="sym-3573"></a>

## PushedDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2959 · method

```
PushedDirectory(string DirectoryName)
```

Границы Ctags · строки 2959–2962

```
2961 Вызывает CommandUtils.PushDir(DirectoryName)
```

<a id="sym-3574"></a>

## Dispose

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2964 · method

```
Dispose()
```

AST · строки 2964–2968

```
2966 Вызывает CommandUtils.PopDir()
2967 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-3575"></a>

## ScopedEnvVar

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2978 · method

```
ScopedEnvVar(string EnvVar, string Value)
```

Границы Ctags · строки 2978–2982

```
2980 Записывает в StoredEnvVar значение EnvVar
2981 Вызывает CommandUtils.SetEnvVar(StoredEnvVar, Value)
```

<a id="sym-3576"></a>

## Dispose

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 2984 · method

```
Dispose()
```

AST · строки 2984–2988

```
2986 Вызывает CommandUtils.SetEnvVar(StoredEnvVar, "")
2987 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-3577"></a>

## Sign

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3062 · method

```
Sign(FileReference File, SignatureType SignatureType, bool AllowMultipleSignatures = true, string Description = null, bool RunInParallel = false)
```

AST · строки 3062–3066

```
3064 Объявляет — List<FileReference> Files = new List<FileReference> { File };
3065 Вызывает Sign(Files, SignatureType, AllowMultipleSignatures, Description, RunInParallel)
```

<a id="sym-3578"></a>

## Sign

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3069 · method

```
Sign(List<FileReference> Files, SignatureType SignatureType, bool AllowMultipleSignatures = true, string Description = null, bool RunInParallel = false)
```

AST · строки 3069–3177

```
3071 Объявляет — const int MaxAttempts = 10;
3072 Объявляет — string SignToolPath = GetSignToolPath();
3073 Объявляет — string DescriptionArg = String.IsNullOrEmpty(Description) ? "" : $"/d \"{Description}\"";
3074 Объявляет — string SpecificStoreArg = bUseMachineStoreForCertificates ? " /sm" : "";
3075 Объявляет — string MultipleSignatureArg = AllowMultipleSignatures ? " /as" : "";
3076 Объявляет — string SHA1TimestampArg = " /tr";
3077 Объявляет — string SHA256TimestampArg = " /tr";
3079 Объявляет — ICodeSignHelper SigningHelper = CodeSignHelper.FindHelper(SignToolPath);
3081 Вызывает SigningHelper?.Validate(Logger)
3083 Объявляет — List<Task> SignTaskList = new List<Task>();
3085 Цикл — for (int FileIdx = 0; FileIdx < Files.Count;)
3090   Объявляет — StringBuilder CommandLine = new StringBuilder();
3091   Объявляет — StringBuilder FileList = new StringBuilder();
3092   Если SignatureType == SignatureType.SHA1
3094     Вызывает CommandLine.Append($"sign{SpecificStoreArg} /a /fd sha1 /td sha256 /n \"{SigningIdentity}\" /v {MultipleSignatureArg} {DescriptionArg}")
3096   Иначе
3096     Если SignatureType == SignatureType.SHA256
3098       Вызывает CommandLine.Append($"sign{SpecificStoreArg} /a /fd sha256 /td sha256 /as /n \"{SigningIdentity}\" {DescriptionArg}")
3101     Иначе
3102       Выбрасывает исключение — throw new ArgumentException($"Invalid signature type type ({SignatureType})");
3108   Объявляет — int NextFileIdx = FileIdx;
3109   Объявляет — int FileCount = 0;
3110   Объявляет — int TimeStampLength = SignatureType == SignatureType.SHA1 ? SHA1TimestampArg.Length + LongestSHA1 : SHA256TimestampArg.Length + LongestSHA256;
3111   Цикл с условием — while (NextFileIdx < Files.Count && (SignToolPath.Length + TimeStampLength + CommandLine.Length + FileList.Length + Files[NextFileIdx].FullName.Length < 2080))
3113     Вызывает FileList.Append($" \"{Files[NextFileIdx]}\"")
3114     Операция — NextFileIdx++
3115     Операция — FileCount++
3118   Объявляет — Action SignToolAction = new Action(() => { double TaskTimerLimit = 180.0; Stopwatch TaskTimer = Stopwatch.StartNew(); for (int Attempts = 0; ; ++Attempts) { StringBuilder FinalCommandline = new StringBuilder(); FinalCommandline.Append(CommandLine); if (SignatureType == SignatureType.SHA1) { FinalCommandline.Append($"{SHA1TimestampArg} {TimestampServersSHA1[Attempts % TimestampServersSHA1.Length]} "); } else { FinalCommandline.Append($"{SHA256TimestampArg} {TimestampServersSHA256[Attempts % TimestampServersSHA256.Length]} "); } FinalCommandline.Append(FileList); IProcessResult Result = CommandUtils.Run(SignToolPath, FinalCommandline.ToString(), null, CommandUtils.ERunOptions.AllowSpew); if (Result.ExitCode != 1) { if (Result.ExitCode == 2) { Logger.LogWarning(KnownLogEvents.AutomationTool_CodeSign, "Signtool returned a warning."); } // Success! break; } if (SigningHelper != null && !SigningHelper.IsHealthy(Result, Logger)) { Stopwatch FixTimer = Stopwatch.StartNew(); SigningHelper.Fix(Attempts, Logger); // Push out the max time. TaskTimerLimit += FixTimer.Elapsed.TotalSeconds; } if (TaskTimer.Elapsed.TotalSeconds > TaskTimerLimit && Attempts > MaxAttempts) { throw new AutomationException($"Failed to sign files {Attempts} times over a period of {TaskTimer.Elapsed}"); } } });
3168   Записывает в FileIdx значение NextFileIdx
3170   Вызывает SignTaskList.Add(new Task(SignToolAction))
3174 Объявляет — int MaxParallelism = RunInParallel ? Math.Max(16, Math.Min(Environment.ProcessorCount, 4)) : 1;
3175 Вызывает Logger.LogInformation(KnownLogEvents.AutomationTool_CodeSign, "Running {Count}, {Concurrent} max concurrent, signtool instances", SignTaskList.Count, MaxParallelism)
3176 Вызывает Parallel.ForEach(SignTaskList, new ParallelOptions() { MaxDegreeOfParallelism = MaxParallelism }, x => { x.Start(); x.Wait(); })
```

<a id="sym-3579"></a>

## GetSignToolPath

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3184 · method

```
GetSignToolPath()
```

AST · строки 3184–3211

```
3186 Объявляет — List<KeyValuePair<string, DirectoryReference>> WindowsSdkDirs = WindowsExports.GetWindowsSdkDirs();
3187 Перебор — foreach (KeyValuePair<string, DirectoryReference> Pair in WindowsSdkDirs)
3189   Объявляет — FileReference SignToolFile = FileReference.Combine(Pair.Value, "bin", Pair.Key, "x64", "SignTool.exe");
3190   Если FileReference.Exists(SignToolFile)
3192     Возвращает SignToolFile.FullName
3196 Объявляет — string[] PossibleSignToolNames = { "C:/Program Files (x86)/Windows Kits/8.1/bin/x86/SignTool.exe", "C:/Program Files (x86)/Windows Kits/10/bin/x86/SignTool.exe" };
3202 Перебор — foreach (string PossibleSignToolName in PossibleSignToolNames)
3204   Если File.Exists(PossibleSignToolName)
3206     Возвращает PossibleSignToolName
3210 Выбрасывает исключение — throw new AutomationException("SignTool not found at '{0}' (are you missing the Windows SDK?)", String.Join("' or '", PossibleSignToolNames));
```

<a id="sym-3580"></a>

## FindHelper

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3218 · method

```
FindHelper(string SignToolPath)
```

AST · строки 3218–3259

```
3220 Если HelperClass == null
3223   Объявляет — Assembly[] LoadedAssemblies = AppDomain.CurrentDomain.GetAssemblies();
3224   Перебор — foreach (Assembly Dll in LoadedAssemblies)
3226     Объявляет — Type[] AllTypes = Dll.SafeGetLoadedTypes();
3227     Перебор — foreach (Type PotentialConfigType in AllTypes.Where(x => !x.IsAbstract && x != typeof(ICodeSignHelper) && typeof(ICodeSignHelper).IsAssignableFrom(x)))
3229       Защищённый блок — try
3231         Объявляет — ICodeSignHelper NewHelper = Activator.CreateInstance(PotentialConfigType) as ICodeSignHelper;
3232         Если NewHelper != null
3234           Вызывает NewHelper.Initialize(SignToolPath)
3235           Записывает в HelperClass значение NewHelper
3236           Выходит из ближайшего цикла или switch — break;
3239         Обработчик исключения — catch (Exception Ex)
3241           Объявляет — Exception Inner = Ex.InnerException;
3242           Цикл с условием — while (null != Inner)
3244             Вызывает Logger.LogWarning("Exception encountered creating HelperClass [{Name}] with error: {Message}", PotentialConfigType.Name, Inner.Message)
3245             Записывает в Inner значение Inner.InnerException
3247           Вызывает Logger.LogWarning("Unable to create HelperClass [{Name}] with error: {Message} \n {Trace}", PotentialConfigType.Name, Ex.Message, Ex.StackTrace)
3250       Если HelperClass != null
3252         Выходит из ближайшего цикла или switch — break;
3258 Возвращает HelperClass
```

<a id="sym-3581"></a>

## Initialize

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3269 · method

```
Initialize(string SignToolPath)
```

Явное объявление · строки 3269–3269

```
3269 Объявляет член интерфейса ICodeSignHelper. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-3582"></a>

## Validate

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3270 · method

```
Validate(ILogger Logger)
```

Явное объявление · строки 3270–3270

```
3270 Объявляет член интерфейса ICodeSignHelper. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-3583"></a>

## IsHealthy

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3271 · method

```
IsHealthy(IProcessResult Result, ILogger Logger)
```

Явное объявление · строки 3271–3271

```
3271 Объявляет член интерфейса ICodeSignHelper. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-3584"></a>

## IsFixing

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3272 · method

```
IsFixing()
```

Явное объявление · строки 3272–3272

```
3272 Объявляет член интерфейса ICodeSignHelper. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-3585"></a>

## Fix

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3273 · method

```
Fix(int SignAttempt, ILogger Logger)
```

Явное объявление · строки 3273–3273

```
3273 Объявляет член интерфейса ICodeSignHelper. Метод завершается точкой с запятой. Для вызова используется реализация соответствующего типа.
```

<a id="sym-3586"></a>

## SignSingleExecutableIfEXEOrDLL

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3285 · method

```
SignSingleExecutableIfEXEOrDLL(string Filename, bool bIgnoreExtension = false, string Description = null)
```

AST · строки 3285–3333

```
3287 Если !OperatingSystem.IsWindows()
3289   Вызывает Logger.LogDebug(KnownLogEvents.AutomationTool_CodeSign, "Can't sign '{File}' on non-Windows platform.", Filename)
3290   Завершает вызов без значения
3292 Если !CommandUtils.FileExists(Filename)
3294   Выбрасывает исключение — throw new AutomationException("Can't sign '{0}', file does not exist.", Filename);
3297 Объявляет — FileInfo TargetFileInfo = new FileInfo(Filename);
3300 Объявляет — List<string> Extensions = new List<string> { ".dll", ".exe" };
3306 Объявляет — bool IsExecutable = bIgnoreExtension;
3308 Перебор — foreach (var Ext in Extensions)
3310   Если TargetFileInfo.FullName.EndsWith(Ext, StringComparison.InvariantCultureIgnoreCase)
3312     Записывает в IsExecutable значение true
3313     Выходит из ближайшего цикла или switch — break;
3316 Если !IsExecutable
3318   Вызывает Logger.LogDebug(KnownLogEvents.AutomationTool_CodeSign, "Won't sign '{File}', not an executable.", TargetFileInfo.FullName)
3319   Завершает вызов без значения
3322 Записывает в TargetFileInfo.IsReadOnly значение false
3325 Если !TargetFileInfo.FullName.EndsWith(".msi", StringComparison.InvariantCultureIgnoreCase)
3327   Вызывает CodeSignWindows.Sign(new FileReference(TargetFileInfo), CodeSignWindows.SignatureType.SHA256, Description: Description)
3330 Иначе
3331   Вызывает CodeSignWindows.Sign(new FileReference(TargetFileInfo), CodeSignWindows.SignatureType.SHA1, AllowMultipleSignatures: false, Description: Description)
```

<a id="sym-3587"></a>

## SignMacFileOrFolder

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3338 · method

```
SignMacFileOrFolder(string InPath, bool bIgnoreExtension = false, string NotarizationEntitlements = null)
```

AST · строки 3338–3447

```
3340 Объявляет — TimeSpan CodeSignTimeOut = new TimeSpan(0, 3, 0);
3341 Объявляет — bool bIsDirectory = CommandUtils.DirectoryExists(InPath);
3342 Объявляет — bool bExists = CommandUtils.FileExists(InPath) || bIsDirectory;
3343 Если !bExists
3345   Выбрасывает исключение — throw new AutomationException("Can't sign '{0}', file or folder does not exist.", InPath);
3348 Если string.IsNullOrEmpty(NotarizationEntitlements)
3350   Объявляет — string EntitlementsPath = Path.Combine(Path.GetDirectoryName(InPath), "Notarization.entitlements");
3351   Если File.Exists(EntitlementsPath)
3353     Записывает в NotarizationEntitlements значение EntitlementsPath
3357 Если bIsDirectory && !InPath.EndsWith(".app/Contents/_CodeSignature")
3359   Объявляет — DirectoryReference PathRef = new DirectoryReference(InPath);
3360   Перебор — foreach (DirectoryReference DirRef in DirectoryReference.EnumerateDirectories(PathRef, "*", SearchOption.TopDirectoryOnly))
3362     Вызывает SignMacFileOrFolder(DirRef.FullName, bIgnoreExtension, NotarizationEntitlements)
3365   Перебор — foreach (FileReference FileRef in DirectoryReference.EnumerateFiles(PathRef, "*", SearchOption.TopDirectoryOnly))
3367     Если FileRef.GetExtension() == ".dylib" || FileRef.GetExtension() == ".so" || FileRef.GetExtension() == ".bundle"
3369       Вызывает SignMacFileOrFolder(FileRef.FullName, bIgnoreExtension, NotarizationEntitlements)
3375 Объявляет — List<string> Extensions = new List<string> { ".dylib", ".so", ".app", ".framework", ".bundle" };
3384 Объявляет — bool bIsExecutable = bIgnoreExtension || (!bIsDirectory && Path.GetExtension(InPath) == "" && !InPath.EndsWith("PkgInfo"));
3386 Перебор — foreach (var Ext in Extensions)
3388   Если InPath.EndsWith(Ext, StringComparison.InvariantCultureIgnoreCase)
3390     Записывает в bIsExecutable значение true
3391     Выходит из ближайшего цикла или switch — break;
3394 Если !bIsExecutable
3396   Если !bIsDirectory
3398     Вызывает Logger.LogDebug(KnownLogEvents.AutomationTool_CodeSign, "Won't sign '{File}', not an executable.", InPath)
3400   Завершает вызов без значения
3404 Объявляет — string SignToolName = "/usr/local/bin/codesign_old";
3407 Если !File.Exists(SignToolName) || !string.IsNullOrEmpty(NotarizationEntitlements)
3409   Записывает в SignToolName значение "/usr/bin/codesign"
3413 Объявляет — string CodeSignArgs;
3414 Если string.IsNullOrEmpty(NotarizationEntitlements)
3416   Записывает в CodeSignArgs значение String.Format("-f --deep -s \"{0}\" -v \"{1}\" --no-strict", "Developer ID Application", InPath)
3419 Иначе
3420   Записывает в CodeSignArgs значение String.Format("-f --deep -s \"{0}\" -o runtime --entitlements \"{1}\" -v \"{2}\" --timestamp --no-strict", "Developer ID Application", NotarizationEntitlements, InPath)
3423 Объявляет — DateTime StartTime = DateTime.Now;
3425 Объявляет — int NumTrials = 0;
3426 Цикл — for (; ; )
3428   Объявляет — IProcessResult Result = CommandUtils.Run(SignToolName, CodeSignArgs, null, CommandUtils.ERunOptions.AllowSpew);
3429   Объявляет — int ExitCode = Result.ExitCode;
3430   Операция — ++NumTrials
3432   Если ExitCode == 0
3435     Выходит из ближайшего цикла или switch — break;
3438   Иначе
3440     Объявляет — TimeSpan RunTime = DateTime.Now - StartTime;
3441     Если RunTime > CodeSignTimeOut
3443       Выбрасывает исключение — throw new AutomationException("Failed to sign '{0}' {1} times over a period of {2}", InPath, NumTrials, RunTime);
```

<a id="sym-3588"></a>

## SignMultipleIfEXEOrDLL

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3457 · method

```
SignMultipleIfEXEOrDLL(BuildCommand Command, IEnumerable<string> Files, string Description = null, bool bRunInParallel = false)
```

AST · строки 3457–3484

```
3459 Если !Command.ParseParam("NoSign")
3461   Вызывает Logger.LogInformation(KnownLogEvents.AutomationTool_CodeSign, "Signing up to {FileCount} files...", Files.Count())
3462   Объявляет — UnrealBuildTool.UnrealTargetPlatform TargetPlatform = UnrealBuildTool.BuildHostPlatform.Current.Platform;
3463   Если TargetPlatform == UnrealBuildTool.UnrealTargetPlatform.Mac
3465     Перебор — foreach (var File in Files)
3467       Вызывает SignMacFileOrFolder(File)
3471   Иначе
3472     Объявляет — List<FileReference> FilesToSign = new List<FileReference>();
3473     Перебор — foreach (string File in Files)
3475       Вызывает FilesToSign.Add(new FileReference(File))
3477     Вызывает SignMultipleFilesIfEXEOrDLL(FilesToSign, Description: Description, bRunInParallel: bRunInParallel)
3481 Иначе
3482   Вызывает Logger.LogDebug(KnownLogEvents.AutomationTool_CodeSign, "Skipping signing {FileCount} files due to -nosign.", Files.Count())
```

<a id="sym-3589"></a>

## SignMultipleFilesIfEXEOrDLL

Source/Programs/AutomationTool/AutomationUtils/CommandUtils.cs, строка 3486 · method

```
SignMultipleFilesIfEXEOrDLL(List<FileReference> Files, bool bIgnoreExtension = false, string Description = null, bool bRunInParallel = false)
```

AST · строки 3486–3535

```
3488 Если !OperatingSystem.IsWindows()
3490   Вызывает Logger.LogDebug(KnownLogEvents.AutomationTool_CodeSign, "Can't sign on non-Windows platform.")
3491   Завершает вызов без значения
3493 Объявляет — List<FileReference> FinalFiles = new List<FileReference>();
3494 Перебор — foreach (string Filename in Files.Select(x => x.FullName))
3496   Объявляет — FileInfo TargetFileInfo = new FileInfo(Filename);
3499   Объявляет — List<string> Extensions = new List<string> { ".dll", ".exe", ".msi", ".dle" };
3507   Объявляет — bool IsExecutable = bIgnoreExtension;
3509   Перебор — foreach (var Ext in Extensions)
3511     Если TargetFileInfo.FullName.EndsWith(Ext, StringComparison.InvariantCultureIgnoreCase)
3514       Записывает в TargetFileInfo.IsReadOnly значение false
3515       Записывает в IsExecutable значение true
3516       Выходит из ближайшего цикла или switch — break;
3519   Если IsExecutable && CommandUtils.FileExists(Filename)
3521     Вызывает FinalFiles.Add(new FileReference(TargetFileInfo))
3525 Если FinalFiles.Any(x => x.HasExtension(".msi"))
3528   Вызывает CodeSignWindows.Sign(FinalFiles, CodeSignWindows.SignatureType.SHA1, AllowMultipleSignatures: false, Description: Description, RunInParallel: bRunInParallel)
3531 Иначе
3532   Вызывает CodeSignWindows.Sign(FinalFiles, CodeSignWindows.SignatureType.SHA256, Description: Description, RunInParallel: bRunInParallel)
```

<a id="sym-3590"></a>

## CommandletException

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 39 · method

```
CommandletException(string LogFilename, int ErrorNumber, string Format, params object[] Args)
```

Границы Ctags · строки 39–44

```
42 Записывает в this.LogFileName значение LogFilename
43 Записывает в this.ErrorNumber значение ErrorNumber
```

<a id="sym-3591"></a>

## CookCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 60 · method

```
CookCommandlet(FileReference ProjectFile, string UnrealExe = null, string[] Maps = null, string[] Dirs = null, string InternationalizationPreset = "", string[] CulturesToCook = null, string TargetPlatform = "Windows", string Parameters = "-Unversioned")
```

AST · строки 60–94

```
62 Объявляет — string CommandletArguments = "";
64 Если IsNullOrEmpty(Maps)
69 Иначе
70   Объявляет — string MapsToCookArg = "-Map=" + CombineCommandletParams(Maps).Trim();
71   Обновляет CommandletArguments операцией += с (CommandletArguments.Length > 0 ? " " : "") + MapsToCookArg
74 Если !IsNullOrEmpty(Dirs)
76   Перебор — foreach(string Dir in Dirs)
78     Обновляет CommandletArguments операцией += с (CommandletArguments.Length > 0 ? " " : "") + String.Format("-CookDir={0}", CommandUtils.MakePathSafeToUseWithCommandLine(Dir))
82 Если !String.IsNullOrEmpty(InternationalizationPreset)
84   Обновляет CommandletArguments операцией += с (CommandletArguments.Length > 0 ? " " : "") + InternationalizationPreset
87 Если !IsNullOrEmpty(CulturesToCook)
89   Объявляет — string CulturesToCookArg = "-CookCultures=" + CombineCommandletParams(CulturesToCook).Trim();
90   Обновляет CommandletArguments операцией += с (CommandletArguments.Length > 0 ? " " : "") + CulturesToCookArg
93 Вызывает RunCommandlet(ProjectFile, UnrealExe, "Cook", String.Format("{0} -TargetPlatform={1} {2}", CommandletArguments, TargetPlatform, Parameters))
```

<a id="sym-3592"></a>

## DDCCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 104 · method

```
DDCCommandlet(FileReference ProjectFile, string UnrealExe = null, string[] Maps = null, string TargetPlatform = "Windows", string Parameters = "")
```

AST · строки 104–113

```
106 Объявляет — string MapsToCook = "";
107 Если !IsNullOrEmpty(Maps)
109   Записывает в MapsToCook значение "-Map=" + CombineCommandletParams(Maps).Trim()
112 Вызывает RunCommandlet(ProjectFile, UnrealExe, "DerivedDataCache", String.Format("{0} -TargetPlatform={1} {2}", MapsToCook, TargetPlatform, Parameters))
```

<a id="sym-3593"></a>

## RebuildLightMapsCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 122 · method

```
RebuildLightMapsCommandlet(FileReference ProjectFile, string UnrealExe = null, string[] Maps = null, string Parameters = "")
```

AST · строки 122–131

```
124 Объявляет — string MapsToRebuildLighting = "";
125 Если !IsNullOrEmpty(Maps)
127   Записывает в MapsToRebuildLighting значение "-Map=" + CombineCommandletParams(Maps).Trim()
130 Вызывает RunCommandlet(ProjectFile, UnrealExe, "ResavePackages", String.Format("-buildtexturestreaming -buildlighting -MapsOnly -ProjectOnly -AllowCommandletRendering -SkipSkinVerify {0} {1}", MapsToRebuildLighting, Parameters))
```

<a id="sym-3594"></a>

## RebuildHLODCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 133 · method

```
RebuildHLODCommandlet(FileReference ProjectName, string UnrealExe = null, string[] Maps = null, string Parameters = "")
```

AST · строки 133–136

```
135 Вызывает RebuildHLODCommandlet(ProjectName, out string LogFile, UnrealExe, Maps, Parameters)
```

<a id="sym-3595"></a>

## RebuildHLODCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 138 · method

```
RebuildHLODCommandlet(FileReference ProjectFile, out string DestLogFile, string UnrealExe = null, string[] Maps = null, string Parameters = "")
```

AST · строки 138–147

```
140 Объявляет — string MapsToRebuildHLODs = "";
141 Если !IsNullOrEmpty(Maps)
143   Записывает в MapsToRebuildHLODs значение "-Map=" + CombineCommandletParams(Maps).Trim()
146 Вызывает RunCommandlet(ProjectFile, UnrealExe, "ResavePackages", String.Format("-BuildHLOD -ProjectOnly -AllowCommandletRendering -SkipSkinVerify {0} {1}", MapsToRebuildHLODs, Parameters), out DestLogFile)
```

<a id="sym-3596"></a>

## ResavePackagesCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 156 · method

```
ResavePackagesCommandlet(FileReference ProjectFile, string UnrealExe = null, string[] Maps = null, string Parameters = "")
```

AST · строки 156–165

```
158 Объявляет — string MapsToRebuildLighting = "";
159 Если !IsNullOrEmpty(Maps)
161   Записывает в MapsToRebuildLighting значение "-Map=" + CombineCommandletParams(Maps).Trim()
164 Вызывает RunCommandlet(ProjectFile, UnrealExe, "ResavePackages", String.Format((!String.IsNullOrEmpty(MapsToRebuildLighting) ? "-MapsOnly" : "") + "-ProjectOnly {0} {1}", MapsToRebuildLighting, Parameters))
```

<a id="sym-3597"></a>

## GenerateDistillFileSetsCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 175 · method

```
GenerateDistillFileSetsCommandlet(FileReference ProjectFile, string ManifestFile, string UnrealExe = null, string[] Maps = null, string Parameters = "")
```

AST · строки 175–223

```
177 Объявляет — string MapsToCook = "";
178 Если !IsNullOrEmpty(Maps)
180   Записывает в MapsToCook значение CombineCommandletParams(Maps, " ").Trim()
182 Объявляет — var Dir = Path.GetDirectoryName(ManifestFile);
183 Объявляет — var Filename = Path.GetFileName(ManifestFile);
184 Если String.IsNullOrEmpty(Dir) || String.IsNullOrEmpty(Filename)
186   Выбрасывает исключение — throw new AutomationException("GenerateDistillFileSets should have a full path and file for {0}.", ManifestFile);
188 Вызывает CreateDirectory(Dir)
189 Если FileExists_NoExceptions(ManifestFile)
191   Вызывает DeleteFile(ManifestFile)
194 Вызывает RunCommandlet(ProjectFile, UnrealExe, "GenerateDistillFileSets", String.Format("{0} -OutputFolder={1} -Output={2} {3}", MapsToCook, CommandUtils.MakePathSafeToUseWithCommandLine(Dir), Filename, Parameters))
196 Если !FileExists_NoExceptions(ManifestFile)
198   Выбрасывает исключение — throw new AutomationException("GenerateDistillFileSets did not produce a manifest for {0}.", ProjectFile);
200 Объявляет — List<string> Lines = new List<string>(ReadAllLines(ManifestFile));
201 Если Lines.Count < 1
203   Выбрасывает исключение — throw new AutomationException("GenerateDistillFileSets for {0} did not produce any files.", ProjectFile);
205 Объявляет — List<FileReference> Result = new List<FileReference>();
206 Перебор — foreach (var ThisFile in Lines)
208   Объявляет — var TestFile = CombinePaths(ThisFile);
209   Если !FileExists_NoExceptions(TestFile)
211     Выбрасывает исключение — throw new AutomationException("GenerateDistillFileSets produced {0}, but {1} doesn't exist.", ThisFile, TestFile);
214   Объявляет — FileInfo TestFileInfo = new FileInfo(TestFile);
215   Объявляет — FileReference FinalFile = new FileReference(TestFileInfo);
216   Если !FileReference.Exists(FinalFile)
218     Выбрасывает исключение — throw new AutomationException("GenerateDistillFileSets produced {0}, but {1} doesn't exist.", ThisFile, FinalFile);
220   Вызывает Result.Add(FinalFile)
222 Возвращает Result
```

<a id="sym-3598"></a>

## UpdateGameProjectCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 231 · method

```
UpdateGameProjectCommandlet(FileReference ProjectFile, string UnrealExe = null, string Parameters = "")
```

AST · строки 231–234

```
233 Вызывает RunCommandlet(ProjectFile, UnrealExe, "UpdateGameProject", Parameters)
```

<a id="sym-3599"></a>

## RunCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 244 · method

```
RunCommandlet(FileReference ProjectFile, string UnrealExe, string Commandlet, string Parameters = null, uint ErrorLevel = 1)
```

AST · строки 244–248

```
246 Объявляет — string LogFile;
247 Вызывает RunCommandlet(ProjectFile, UnrealExe, Commandlet, Parameters, out LogFile, ErrorLevel)
```

<a id="sym-3600"></a>

## RunCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 258 · method

```
RunCommandlet(FileReference ProjectFile, string UnrealExe, string Commandlet, string Parameters, int ErrorLevel)
```

AST · строки 258–262

```
260 Объявляет — string LogFile;
261 Вызывает RunCommandlet(ProjectFile, UnrealExe, Commandlet, Parameters, out LogFile, (uint)ErrorLevel)
```

<a id="sym-3601"></a>

## RunCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 273 · method

```
RunCommandlet(FileReference ProjectFile, string UnrealExe, string Commandlet, string Parameters, out string DestLogFile, uint ErrorLevel = 1)
```

AST · строки 273–282

```
275 Объявляет — string LocalLogFile;
276 Объявляет — IProcessResult RunResult;
278 Объявляет — DateTime StartTime = DateTime.UtcNow;
280 Вызывает StartRunCommandlet(ProjectFile, UnrealExe, Commandlet, Parameters, ERunOptions.Default, out LocalLogFile, out RunResult)
281 Вызывает FinishRunCommandlet(ProjectFile, Commandlet, StartTime, RunResult, LocalLogFile, out DestLogFile, ErrorLevel)
```

<a id="sym-3602"></a>

## RunCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 293 · method

```
RunCommandlet(FileReference ProjectFile, string UnrealExe, string Commandlet, string Parameters, out string DestLogFile, int ErrorLevel)
```

AST · строки 293–296

```
295 Вызывает RunCommandlet(ProjectFile, UnrealExe, Commandlet, Parameters, out DestLogFile, (uint)ErrorLevel)
```

<a id="sym-3603"></a>

## StartRunCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 298 · method

```
StartRunCommandlet(FileReference ProjectFile, string UnrealExe, string Commandlet, string Parameters, ERunOptions RunOptions, out string LocalLogFile, out IProcessResult RunResult, ProcessResult.SpewFilterCallbackType SpewFilterCallback=null)
```

AST · строки 298–336

```
300 Вызывает Logger.LogInformation("Running UnrealEditor {Commandlet} for project {ProjectName}", Commandlet, ProjectFile)
302 Объявляет — var CWD = Path.GetDirectoryName(UnrealExe);
304 Объявляет — string EditorExe = UnrealExe;
306 Если EditorExe == null
308   Записывает в EditorExe значение ProjectUtils.GetEditorForProject(ProjectFile).FullName
311 Если String.IsNullOrEmpty(CWD)
313   Записывает в EditorExe значение HostPlatform.Current.GetUnrealExePath(EditorExe)
314   Записывает в CWD значение CombinePaths(CmdEnv.LocalRoot, HostPlatform.Current.RelativeBinariesFolder)
317 Вызывает PushDir(CWD)
319 Записывает в LocalLogFile значение LogUtils.GetUniqueLogName(CombinePaths(CmdEnv.EngineSavedFolder, Commandlet))
320 Вызывает Logger.LogInformation("Commandlet log file is {LocalLogFile}", LocalLogFile)
321 Объявляет — string Args = String.Format( "{0} -run={1} {2} -abslog={3} -stdout -CrashForUAT -unattended -NoLogTimes {5}{4}", (ProjectFile == null) ? "" : CommandUtils.MakePathSafeToUseWithCommandLine(ProjectFile.FullName), Commandlet, String.IsNullOrEmpty(Parameters) ? "" : Parameters, CommandUtils.MakePathSafeToUseWithCommandLine(LocalLogFile), IsBuildMachine ? "-buildmachine" : "", (GlobalCommandLine.Verbose || GlobalCommandLine.AllowStdOutLogVerbosity) ? "-AllowStdOutLogVerbosity " : "" );
332 Обновляет RunOptions операцией |= с ERunOptions.UTF8Output
334 Записывает в RunResult значение Run(EditorExe, Args, Options: RunOptions, Identifier: Commandlet, SpewFilterCallback: SpewFilterCallback)
335 Вызывает PopDir()
```

<a id="sym-3604"></a>

## FinishRunCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 338 · method

```
FinishRunCommandlet(FileReference ProjectFile, string Commandlet, DateTime StartTime, IProcessResult RunResult, string LocalLogFile, out string DestLogFile, uint ErrorLevel = 1)
```

AST · строки 338–478

```
341 Если HostPlatform.Current.HostEditorPlatform == UnrealTargetPlatform.Win64 && IsBuildMachine
343   Объявляет — DirectoryInfo CrashesDir = new DirectoryInfo(GetCrashesDirectory(ProjectFile).FullName);
344   Если CrashesDir.Exists
346     Перебор — foreach(DirectoryInfo CrashDir in CrashesDir.EnumerateDirectories())
348       Если CrashDir.LastWriteTimeUtc > StartTime
350         Объявляет — DirectoryInfo OutputCrashesDir = new DirectoryInfo(Path.Combine(CmdEnv.LogFolder, "Crashes", CrashDir.Name));
351         Защищённый блок — try
353           Вызывает Logger.LogInformation("Copying crash data to {Arg0}...", OutputCrashesDir.FullName)
354           Вызывает OutputCrashesDir.Create()
356           Перебор — foreach(FileInfo CrashFile in CrashDir.EnumerateFiles())
358             Вызывает CrashFile.CopyTo(Path.Combine(OutputCrashesDir.FullName, CrashFile.Name))
361           Обработчик исключения — catch(Exception Ex)
363             Вызывает Logger.LogWarning("Unable to copy crash data; skipping. See log for exception details.")
364             Вызывает Logger.LogDebug("{Text}", EpicGames.Core.ExceptionUtils.FormatExceptionDetails(Ex))
372 Если HostPlatform.Current.HostEditorPlatform == UnrealTargetPlatform.Mac
376   Если RunResult.ExitCode > 128
378     Вызывает Logger.LogInformation("Pausing before checking for crash logs...")
379     Вызывает Thread.Sleep(10 * 1000)
383   Объявляет — List<string> CrashDirs = new List<string>();
384   Вызывает CrashDirs.Add("/Library/Logs/DiagnosticReports")
387   Объявляет — string HomeDir = Environment.GetEnvironmentVariable("HOME");
388   Если !String.IsNullOrEmpty(HomeDir)
390     Вызывает CrashDirs.Add(Path.Combine(HomeDir, "Library/Logs/DiagnosticReports"))
394   Объявляет — List<FileInfo> CrashFileInfos = new List<FileInfo>();
395   Перебор — foreach(string CrashDir in CrashDirs)
397     Защищённый блок — try
399       Объявляет — DirectoryInfo CrashDirInfo = new DirectoryInfo(CrashDir);
400       Если CrashDirInfo.Exists
402         Вызывает CrashFileInfos.AddRange(CrashDirInfo.EnumerateFiles("*.crash", SearchOption.TopDirectoryOnly).Where(x => x.LastWriteTimeUtc >= StartTime))
405       Обработчик исключения — catch (UnauthorizedAccessException)
412   Перебор — foreach(FileInfo CrashFileInfo in CrashFileInfos)
416     Если !CrashFileInfo.Name.StartsWith("snmpd_") && !CrashFileInfo.Name.StartsWith("mdworker32_") && !CrashFileInfo.Name.StartsWith("Dock_")
418       Вызывает Logger.LogInformation("Found crash log - {Arg0}", CrashFileInfo.FullName)
419       Защищённый блок — try
421         Объявляет — string[] Lines = File.ReadAllLines(CrashFileInfo.FullName);
422         Перебор — foreach(string Line in Lines)
424           Вызывает Logger.LogInformation("Crash: {Line}", Line)
427         Обработчик исключения — catch(Exception Ex)
429           Вызывает Logger.LogWarning("Failed to read file ({Arg0})", Ex.Message)
436 Записывает в DestLogFile значение LogUtils.GetUniqueLogName(CombinePaths(CmdEnv.LogFolder, Commandlet))
437 Если !CommandUtils.CopyFile_NoExceptions(LocalLogFile, DestLogFile)
439   Вызывает Logger.LogWarning("Commandlet {Commandlet} failed to copy the local log file from {LocalLogFile} to {DestLogFile}. The log file will be lost.", Commandlet, LocalLogFile, DestLogFile)
441 Объявляет — string ProjectStatsDirectory = CombinePaths((ProjectFile == null)? CombinePaths(CmdEnv.LocalRoot, "Engine") : Path.GetDirectoryName(ProjectFile.FullName), "Saved", "Stats");
442 Если Directory.Exists(ProjectStatsDirectory)
444   Объявляет — string DestCookerStats = CmdEnv.LogFolder;
445   Перебор — foreach (var StatsFile in Directory.EnumerateFiles(ProjectStatsDirectory, "*.csv"))
447     Если !CommandUtils.CopyFile_NoExceptions(StatsFile, CombinePaths(DestCookerStats, Path.GetFileName(StatsFile)))
449       Вызывает Logger.LogWarning("Commandlet {Commandlet} failed to copy the local log file from {StatsFile} to {Arg2}. The log file will be lost.", Commandlet, StatsFile, CombinePaths(DestCookerStats, Path.GetFileName(StatsFile)))
459 Вызывает CommandUtils.DeleteFile_NoExceptions(LocalLogFile)
462 Если RunResult.ExitCode != 0 && (uint)RunResult.ExitCode >= ErrorLevel
464   Объявляет — string ExitCodeDesc = "";
465   Если RunResult.ExitCode > 128 && RunResult.ExitCode < 128 + 32
467     Если RunResult.ExitCode == 139
469       Записывает в ExitCodeDesc значение " (segmentation fault)"
472     Иначе
473       Записывает в ExitCodeDesc значение String.Format(" (signal {0})", RunResult.ExitCode - 128)
476   Выбрасывает исключение — throw new CommandletException(DestLogFile, RunResult.ExitCode, "Editor terminated with exit code {0}{1} while running {2}{3}; see log {4}", RunResult.ExitCode, ExitCodeDesc, Commandlet, (ProjectFile == null)? "" : String.Format(" for {0}", ProjectFile), DestLogFile) { OutputFormat = AutomationExceptionOutputFormat.Minimal };
```

<a id="sym-3605"></a>

## FinishRunCommandlet

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 480 · method

```
FinishRunCommandlet(FileReference ProjectFile, string Commandlet, DateTime StartTime, IProcessResult RunResult, string LocalLogFile, out string DestLogFile, int ErrorLevel)
```

AST · строки 480–483

```
482 Вызывает FinishRunCommandlet(ProjectFile, Commandlet, StartTime, RunResult, LocalLogFile, out DestLogFile, (uint)ErrorLevel)
```

<a id="sym-3606"></a>

## GetEditorCommandletExe

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 491 · method

```
GetEditorCommandletExe(string BuildRoot, UnrealBuildTool.UnrealTargetPlatform HostPlatform)
```

AST · строки 491–506

```
493 Если HostPlatform == UnrealBuildTool.UnrealTargetPlatform.Mac
495   Возвращает CommandUtils.CombinePaths(BuildRoot, "Engine/Binaries/Mac/UnrealEditor.app/Contents/MacOS/UnrealEditor")
497 Если HostPlatform == UnrealBuildTool.UnrealTargetPlatform.Win64
499   Возвращает CommandUtils.CombinePaths(BuildRoot, "Engine/Binaries/Win64/UnrealEditor-Cmd.exe")
501 Если HostPlatform == UnrealBuildTool.UnrealTargetPlatform.Linux
503   Возвращает CommandUtils.CombinePaths(BuildRoot, "Engine/Binaries/Linux/UnrealEditor")
505 Выбрасывает исключение — throw new AutomationException("EditorCommandlet is not supported for platform {0}", HostPlatform);
```

<a id="sym-3607"></a>

## CombineCommandletParams

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 515 · method

```
CombineCommandletParams(IEnumerable<string> ParamValues, string Separator = "+")
```

AST · строки 515–540

```
517 Объявляет — string CombinedParams = String.Empty;
518 Если ParamValues != null
520   Объявляет — IEnumerator<string> Iter = ParamValues.GetEnumerator();
521   Цикл с условием — while (Iter.MoveNext())
523     Если !String.IsNullOrEmpty(Iter.Current)
525       Обновляет CombinedParams операцией += с Iter.Current
526       Выходит из ближайшего цикла или switch — break;
530   Цикл с условием — while (Iter.MoveNext())
532     Если !String.IsNullOrEmpty(Iter.Current)
534       Обновляет CombinedParams операцией += с Separator + Iter.Current
539 Возвращает CombinedParams
```

<a id="sym-3608"></a>

## GetCommandletProjectFile

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 547 · method

```
GetCommandletProjectFile(string ProjectName)
```

AST · строки 547–578

```
549 Объявляет — FileReference ProjectFullPath = null;
550 Объявляет — var OriginalProjectName = ProjectName;
551 Записывает в ProjectName значение ProjectName.Trim(new char[] { '\"' })
552 Если ProjectName.IndexOfAny(new char[] { '\\', '/' }) < 0
554   Записывает в ProjectName значение CombinePaths(CmdEnv.LocalRoot, ProjectName, ProjectName + ".uproject")
556 Иначе
556   Если !FileExists_NoExceptions(ProjectName)
558     Записывает в ProjectName значение CombinePaths(CmdEnv.LocalRoot, ProjectName)
560 Если FileExists_NoExceptions(ProjectName)
562   Записывает в ProjectFullPath значение new FileReference(ProjectName)
565 Иначе
566   Объявляет — BranchInfo Branch = new BranchInfo();
567   Объявляет — BranchInfo.BranchUProject GameProj = Branch.FindGame(OriginalProjectName);
568   Если GameProj != null
570     Записывает в ProjectFullPath значение GameProj.FilePath
572   Если !FileExists_NoExceptions(ProjectFullPath.FullName)
574     Выбрасывает исключение — throw new AutomationException("Could not find a project file {0}.", ProjectName);
577 Возвращает ProjectFullPath
```

<a id="sym-3609"></a>

## GetCrashesDirectory

Source/Programs/AutomationTool/AutomationUtils/CommandletUtils.cs, строка 585 · method

```
GetCrashesDirectory(FileReference ProjectFullPath)
```

AST · строки 585–589

```
587 Объявляет — DirectoryReference CrashesDir = DirectoryReference.Combine(DirectoryReference.FromFile(ProjectFullPath) ?? Unreal.EngineDirectory, "Saved", "Crashes");
588 Возвращает CrashesDir
```

<a id="sym-3610"></a>

## IsNullOrEmpty

Source/Programs/AutomationTool/AutomationUtils/CompatibilityShims.cs, строка 21 · method

```
IsNullOrEmpty(this string? value)
```

AST · строки 21–24

```
23 Возвращает String.IsNullOrEmpty(value)
```

<a id="sym-3611"></a>

## IsNullOrEmpty

Source/Programs/AutomationTool/AutomationUtils/CompatibilityShims.cs, строка 31 · method

```
IsNullOrEmpty(this IEnumerable<T>? enumerable)
```

AST · строки 31–34

```
33 Возвращает enumerable == null || !enumerable.Any()
```

<a id="sym-3612"></a>

## ExecuteBuild

Source/Programs/AutomationTool/AutomationUtils/CopyUAT.cs, строка 19 · method

```
ExecuteBuild()
```

AST · строки 19–60

```
22 Объявляет — string TargetDirParam = ParseParamValue("TargetDir");
23 Если TargetDirParam == null
25   Выбрасывает исключение — throw new AutomationException("Missing -TargetDir=... argument to CopyUAT");
29 Объявляет — UnrealBuild Build = new UnrealBuild(this);
30 Вызывает Build.AddUATFilesToBuildProducts()
31 Вызывает Build.AddUBTFilesToBuildProducts()
34 Объявляет — HashSet<FileReference> SourceFilesSet = new HashSet<FileReference>();
35 Перебор — foreach(string BuildProductFile in Build.BuildProductFiles)
37   Объявляет — FileReference SourceFile = new FileReference(BuildProductFile);
38   Вызывает SourceFilesSet.Add(SourceFile)
40   Объявляет — FileReference SourceSymbolFile = SourceFile.ChangeExtension(".pdb");
41   Если FileReference.Exists(SourceSymbolFile)
43     Вызывает SourceFilesSet.Add(SourceSymbolFile)
46   Объявляет — FileReference DocumentationFile = SourceFile.ChangeExtension(".xml");
47   Если FileReference.Exists(DocumentationFile)
49     Вызывает SourceFilesSet.Add(DocumentationFile)
54 Объявляет — DirectoryReference TargetDir = new DirectoryReference(TargetDirParam);
55 Объявляет — List<FileReference> SourceFiles = SourceFilesSet.OrderBy(x => x.FullName).ToList();
56 Вызывает CommandUtils.ThreadedCopyFiles(SourceFiles, Unreal.RootDirectory, TargetDir)
58 Вызывает Logger.LogInformation("Copied {NumFiles} files to {TargetDir}", SourceFiles.Count, TargetDir)
59 Вызывает File.WriteAllLines(Path.Combine(TargetDirParam, "CopiedFiles.txt"), SourceFiles.Select(F => F.FullName))
```

<a id="sym-3613"></a>

## CustomDeploymentHandler

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 15 · method

```
CustomDeploymentHandler( Platform AutomationPlatform, ProjectParams Params, DeploymentContext SC )
```

Границы Ctags · строки 15–18

```
17 Пустое тело функции.
```

<a id="sym-3614"></a>

## CustomDeploymentHandler

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 19 · method

```
CustomDeploymentHandler( Platform AutomationPlatform )
```

Границы Ctags · строки 19–22

```
21 Записывает в this.Platform значение AutomationPlatform
```

<a id="sym-3615"></a>

## SupportsPlatform

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 23 · method

```
SupportsPlatform( UnrealTargetPlatform Platform )
```

Явное объявление · строки 23–23

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3616"></a>

## GetPlatformPakCommandLine

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 26 · method

```
GetPlatformPakCommandLine(ProjectParams Params, DeploymentContext SC, ref string CmdLine)
```

AST · строки 26–26

```
26 Результат выражения — false
```

<a id="sym-3617"></a>

## GetPlatformIoStoreCommandLine

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 27 · method

```
GetPlatformIoStoreCommandLine(ProjectParams Params, DeploymentContext SC, ref string CmdLine)
```

AST · строки 27–27

```
27 Результат выражения — false
```

<a id="sym-3618"></a>

## PrePackage

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 28 · method

```
PrePackage(ProjectParams Params, DeploymentContext SC, int WorkingCL)
```

AST · строки 28–28

```
28 Результат выражения — false
```

<a id="sym-3619"></a>

## Deploy

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 29 · method

```
Deploy(ProjectParams Params, DeploymentContext SC)
```

AST · строки 29–29

```
29 Результат выражения — false
```

<a id="sym-3620"></a>

## PreGetFilesToDeployOrStage

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 30 · method

```
PreGetFilesToDeployOrStage(ProjectParams Params, DeploymentContext SC)
```

AST · строки 30–30

```
30 Результат выражения — false
```

<a id="sym-3621"></a>

## GetFilesToStageForDLC

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 31 · method

```
GetFilesToStageForDLC(ProjectParams Params, DeploymentContext SC)
```

AST · строки 31–31

```
31 Результат выражения — false
```

<a id="sym-3622"></a>

## GetFilesToArchive

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 32 · method

```
GetFilesToArchive(ProjectParams Params, DeploymentContext SC)
```

AST · строки 32–32

```
32 Результат выражения — false
```

<a id="sym-3623"></a>

## PostStagingFileCopy

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 33 · method

```
PostStagingFileCopy(ProjectParams Params, DeploymentContext SC)
```

AST · строки 33–33

```
33 Результат выражения — false
```

<a id="sym-3624"></a>

## PostPackage

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 36 · method

```
PostPackage(ProjectParams Params, DeploymentContext SC, int WorkingCL)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-3625"></a>

## PostGetFilesToDeployOrStage

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 37 · method

```
PostGetFilesToDeployOrStage(ProjectParams Params, DeploymentContext SC)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-3626"></a>

## GetPlatformPatchesWithDiffPak

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 40 · method

```
GetPlatformPatchesWithDiffPak(ProjectParams Params, DeploymentContext SC)
```

AST · строки 40–40

```
40 Результат выражения — null
```

<a id="sym-3627"></a>

## RunClient

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 41 · method

```
RunClient(CommandUtils.ERunOptions ClientRunFlags, string ClientApp, string ClientCmdLine, ProjectParams Params, DeploymentContext SC)
```

AST · строки 41–41

```
41 Результат выражения — null
```

<a id="sym-3628"></a>

## Create

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 49 · method

```
Create(string Name, Platform AutomationPlatform, ProjectParams Params, DeploymentContext SC)
```

AST · строки 49–86

```
52 Если HandlerRegistry == null
54   Записывает в HandlerRegistry значение new()
56   Перебор — foreach (Assembly LoadedAssembly in ScriptManager.AllScriptAssemblies)
58     Объявляет — IEnumerable<Type> HandlerTypes = LoadedAssembly.GetTypes().Where(X => !X.IsAbstract && X.IsSubclassOf(typeof(CustomDeploymentHandler)) && X.GetCustomAttribute(typeof(CustomDeploymentHandlerAttribute)) != null);
59     Перебор — foreach (Type HandlerType in HandlerTypes)
61       Объявляет — string HandlerName = HandlerType.GetCustomAttribute<CustomDeploymentHandlerAttribute>().Name;
62       Вызывает HandlerRegistry.Add(HandlerName, HandlerType)
67 Объявляет — Type SelectedType;
68 Если !HandlerRegistry.TryGetValue(Name, out SelectedType) || SelectedType == null
70   Выбрасывает исключение — throw new BuildException($"Unknown custom deployment handler {Name}");
73 Объявляет — CustomDeploymentHandler Handler = (CustomDeploymentHandler)Activator.CreateInstance(SelectedType, AutomationPlatform, Params, SC);
74 Если Handler == null
76   Выбрасывает исключение — throw new BuildException($"Could not instantiate the custom deployment handler {Name}");
79 Если !Handler.SupportsPlatform(AutomationPlatform.PlatformType)
81   Выбрасывает исключение — throw new BuildException($"Custom deployment handler {Name} does not support platform {AutomationPlatform.PlatformType}");
84 Возвращает Handler
```

<a id="sym-3629"></a>

## CustomDeploymentHandlerAttribute

Source/Programs/AutomationTool/AutomationUtils/CustomDeploymentHandler.cs, строка 101 · method

```
CustomDeploymentHandlerAttribute( string Name)
```

Границы Ctags · строки 101–104

```
103 Записывает в this.Name значение Name
```

<a id="sym-3630"></a>

## CanCopyFile

Source/Programs/AutomationTool/AutomationUtils/CustomStageCopyHandler.cs, строка 18 · method

```
CanCopyFile(string SourceName)
```

AST · строки 18–21

```
20 Возвращает false
```

<a id="sym-3631"></a>

## StageFile

Source/Programs/AutomationTool/AutomationUtils/CustomStageCopyHandler.cs, строка 27 · method

```
StageFile(ILogger Logger, string SourceName, string TargetName)
```

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-3632"></a>

## CreateDescriptorForPluginManifest

Source/Programs/AutomationTool/AutomationUtils/CustomStageCopyHandler.cs, строка 36 · method

```
CreateDescriptorForPluginManifest(ILogger Logger, FileReference PluginFile)
```

AST · строки 36–39

```
38 Возвращает PluginDescriptor.FromFile(PluginFile)
```

<a id="sym-3633"></a>

## Create

Source/Programs/AutomationTool/AutomationUtils/CustomStageCopyHandler.cs, строка 41 · method

```
Create(string Name)
```

AST · строки 41–72

```
44 Если HandlerRegistry == null
46   Записывает в HandlerRegistry значение new()
48   Перебор — foreach (Assembly LoadedAssembly in ScriptManager.AllScriptAssemblies)
50     Объявляет — IEnumerable<Type> HandlerTypes = LoadedAssembly.GetTypes().Where(X => !X.IsAbstract && X.IsSubclassOf(typeof(CustomStageCopyHandler)) && X.GetCustomAttribute(typeof(CustomStageCopyHandlerAttribute)) != null);
51     Перебор — foreach (Type HandlerType in HandlerTypes)
53       Объявляет — string HandlerName = HandlerType.GetCustomAttribute<CustomStageCopyHandlerAttribute>().Name;
54       Вызывает HandlerRegistry.Add(HandlerName, HandlerType)
59 Объявляет — Type SelectedType;
60 Если !HandlerRegistry.TryGetValue(Name, out SelectedType) || SelectedType == null
62   Выбрасывает исключение — throw new BuildException($"Unknown custom stage copy handler {Name}");
65 Объявляет — CustomStageCopyHandler Handler = (CustomStageCopyHandler)Activator.CreateInstance(SelectedType);
66 Если Handler == null
68   Выбрасывает исключение — throw new BuildException($"Could not instantiate the custom stage copy handler {Name}");
71 Возвращает Handler
```

<a id="sym-3634"></a>

## Init

Source/Programs/AutomationTool/AutomationUtils/CustomStageCopyHandler.cs, строка 74 · method

```
Init(ConfigHierarchy InPlatformEngineConfig)
```

AST · строки 74–77

```
76 Записывает в PlatformEngineConfig значение InPlatformEngineConfig
```

<a id="sym-3635"></a>

## CustomStageCopyHandlerAttribute

Source/Programs/AutomationTool/AutomationUtils/CustomStageCopyHandler.cs, строка 94 · method

```
CustomStageCopyHandlerAttribute(string Name)
```

Границы Ctags · строки 94–97

```
96 Записывает в this.Name значение Name
```

<a id="sym-3636"></a>

## TryInitialize

Source/Programs/AutomationTool/AutomationUtils/CustomStagingHandler.cs, строка 17 · method

```
TryInitialize(ProjectParams Params, DeploymentContext SC)
```

Явное объявление · строки 17–17

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3637"></a>

## GetFilesToStage

Source/Programs/AutomationTool/AutomationUtils/CustomStagingHandler.cs, строка 22 · method

```
GetFilesToStage(ProjectParams Params, DeploymentContext SC)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-3638"></a>

## GetFilesToStageForDLC

Source/Programs/AutomationTool/AutomationUtils/CustomStagingHandler.cs, строка 27 · method

```
GetFilesToStageForDLC(ProjectParams Params, DeploymentContext SC)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-3639"></a>

## PostStagingFileCopy

Source/Programs/AutomationTool/AutomationUtils/CustomStagingHandler.cs, строка 32 · method

```
PostStagingFileCopy(ProjectParams Params, DeploymentContext SC)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-3640"></a>

## Package

Source/Programs/AutomationTool/AutomationUtils/CustomStagingHandler.cs, строка 37 · method

```
Package(ProjectParams Params, DeploymentContext SC, int WorkingCL)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-3641"></a>

## GetFilesToArchive

Source/Programs/AutomationTool/AutomationUtils/CustomStagingHandler.cs, строка 42 · method

```
GetFilesToArchive(ProjectParams Params, DeploymentContext SC )
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-3642"></a>

## TryDeploy

Source/Programs/AutomationTool/AutomationUtils/CustomStagingHandler.cs, строка 48 · method

```
TryDeploy(ProjectParams Params, DeploymentContext SC)
```

AST · строки 48–48

```
48 Результат выражения — false
```

<a id="sym-3643"></a>

## TryRunClient

Source/Programs/AutomationTool/AutomationUtils/CustomStagingHandler.cs, строка 53 · method

```
TryRunClient(ERunOptions ClientRunFlags, string ClientApp, string ClientCmdLine, ProjectParams Params, DeploymentContext SC)
```

AST · строки 53–53

```
53 Результат выражения — null
```

<a id="sym-3644"></a>

## GetCustomStagingHandlers

Source/Programs/AutomationTool/AutomationUtils/CustomStagingHandler.cs, строка 62 · method

```
GetCustomStagingHandlers( ProjectParams Params, DeploymentContext SC)
```

AST · строки 62–106

```
65 Если HandlerRegistry == null
67   Записывает в HandlerRegistry значение new()
69   Перебор — foreach (Assembly LoadedAssembly in ScriptManager.AllScriptAssemblies)
71     Защищённый блок — try
73       Объявляет — IEnumerable<Type> HandlerTypes = LoadedAssembly.GetTypes().Where(X => !X.IsAbstract && X.IsSubclassOf(typeof(CustomStagingHandler)));
74       Перебор — foreach (Type HandlerType in HandlerTypes)
76         Вызывает HandlerRegistry.Add(HandlerType)
79       Обработчик исключения — catch(ReflectionTypeLoadException)
86 Объявляет — List<CustomStagingHandler> AvailableHandlers = [];
87 Перебор — foreach (Type HandlerType in HandlerRegistry)
89   Объявляет — CustomStagingHandler Handler;
90   Защищённый блок — try
92     Записывает в Handler значение (CustomStagingHandler)Activator.CreateInstance(HandlerType)
94     Обработчик исключения — catch (Exception)
96       Переходит к следующей итерации — continue;
99   Если Handler != null && Handler.TryInitialize(Params, SC)
101     Вызывает AvailableHandlers.Add(Handler)
105 Возвращает AvailableHandlers
```

<a id="sym-3645"></a>

## Add

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 66 · method

```
Add(StagedFileType FileType, StagedFileReference StagedFile, FileReference InputFile)
```

AST · строки 66–84

```
68 Если FileType == StagedFileType.UFS
70   Вызывает AddToDictionary(UFSFiles, StagedFile, InputFile)
72 Иначе
72   Если FileType == StagedFileType.NonUFS
74     Вызывает AddToDictionary(NonUFSFiles, StagedFile, InputFile)
76   Иначе
76     Если FileType == StagedFileType.DebugNonUFS
78       Вызывает AddToDictionary(NonUFSDebugFiles, StagedFile, InputFile)
80     Иначе
80       Если FileType == StagedFileType.SystemNonUFS
82         Вызывает AddToDictionary(NonUFSSystemFiles, StagedFile, InputFile)
```

<a id="sym-3646"></a>

## AddToDictionary

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 92 · method

```
AddToDictionary(Dictionary<StagedFileReference, FileReference> FilesToStage, StagedFileReference StagedFile, FileReference InputFile)
```

AST · строки 92–95

```
94 Записывает в FilesToStage[StagedFile] значение InputFile
```

<a id="sym-3647"></a>

## DeploymentContext

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 427 · method

```
DeploymentContext( FileReference RawProjectPathOrName, DirectoryReference InLocalRoot, DirectoryReference BaseStageDirectory, DirectoryReference OptionalFileStageDirectory, DirectoryReference OptionalFileInputDirectory, DirectoryReference BaseArchiveDirectory, string CookerSupportFilesSubdirectory, Platform InSourcePlatform, Platform InTargetPlatform, List<UnrealTargetConfiguration> InTargetConfigurations, IEnumerable<StageTarget> InStageTargets, List<String> InStageExecutables, bool InServer, bool InCooked, bool InStageCrashReporter, bool InStage, bool InCookOnTheFly, bool InArchive, bool InProgram, bool IsClientInsteadOfNoEditor, bool InForceChunkManifests, bool InSeparateDebugStageDirectory, DirectoryReference InDLCRoot, List<DirectoryReference> InAdditionalPluginDirectories )
```

Границы Ctags · строки 427–717

```
454 Записывает в bStageCrashReporter значение InStageCrashReporter
455 Записывает в RawProjectPath значение RawProjectPathOrName
456 Записывает в DedicatedServer значение InServer
457 Записывает в LocalRoot значение InLocalRoot
458 Записывает в CookSourcePlatform значение InSourcePlatform
459 Записывает в StageTargetPlatform значение InTargetPlatform
460 Записывает в StageTargetConfigurations значение new List<UnrealTargetConfiguration>(InTargetConfigurations)
461 Записывает в StageTargets значение new List<StageTarget>(InStageTargets)
462 Записывает в StageExecutables значение InStageExecutables
463 Записывает в IsCodeBasedProject значение ProjectUtils.IsCodeBasedUProjectFile(RawProjectPath, StageTargetPlatform.PlatformType, StageTargetConfigurations)
464 Записывает в ShortProjectName значение ProjectUtils.GetShortProjectName(RawProjectPath)
465 Записывает в Stage значение InStage
466 Записывает в Archive значение InArchive
467 Записывает в DLCRoot значение InDLCRoot
468 Записывает в AdditionalPluginDirectories значение InAdditionalPluginDirectories
470 Если CookSourcePlatform != null && InCooked
472   Записывает в CookPlatform значение CookSourcePlatform.GetCookPlatform(DedicatedServer, IsClientInsteadOfNoEditor)
474 Иначе
474   Если CookSourcePlatform != null && InProgram
476     Записывает в CookPlatform значение CookSourcePlatform.GetCookPlatform(false, false)
479   Иначе
480     Записывает в CookPlatform значение ""
483 Если StageTargetPlatform != null && InCooked
485   Записывает в FinalCookPlatform значение StageTargetPlatform.GetCookPlatform(DedicatedServer, IsClientInsteadOfNoEditor)
487 Иначе
487   Если StageTargetPlatform != null && InProgram
489     Записывает в FinalCookPlatform значение StageTargetPlatform.GetCookPlatform(false, false)
492   Иначе
493     Записывает в FinalCookPlatform значение ""
496 Записывает в PlatformDir значение StageTargetPlatform.PlatformType.ToString()
498 Если BaseStageDirectory != null
500   Записывает в StageDirectory значение DirectoryReference.Combine(BaseStageDirectory, FinalCookPlatform)
501   Записывает в DebugStageDirectory значение InSeparateDebugStageDirectory ? DirectoryReference.Combine(BaseStageDirectory, FinalCookPlatform + "Debug") : StageDirectory
503 Записывает в this.OptionalFileStageDirectory значение OptionalFileStageDirectory
504 Записывает в this.OptionalFileInputDirectory значение OptionalFileInputDirectory
505 Записывает в this.CookerSupportFilesSubdirectory значение CookerSupportFilesSubdirectory
507 Если BaseArchiveDirectory != null
510   Объявляет — string PlatformName = StageTargetPlatform.GetStagePlatforms().FirstOrDefault().ToString();
511   Объявляет — IEnumerable<string> PathComponents = new DirectoryInfo(BaseArchiveDirectory.FullName).FullName.Split(Path.DirectorySeparatorChar, StringSplitOptions.RemoveEmptyEntries);
513   Если !PathComponents.Any(C => C.StartsWith(FinalCookPlatform, StringComparison.OrdinalIgnoreCase) || C.StartsWith(PlatformName, StringComparison.OrdinalIgnoreCase))
515     Записывает в ArchiveDirectory значение DirectoryReference.Combine(BaseArchiveDirectory, FinalCookPlatform)
518   Иначе
519     Записывает в ArchiveDirectory значение BaseArchiveDirectory
523 Если !FileReference.Exists(RawProjectPath)
525   Выбрасывает исключение — throw new AutomationException("Can't find uproject file {0}.", RawProjectPathOrName);
528 Записывает в EngineRoot значение DirectoryReference.Combine(LocalRoot, "Engine")
529 Записывает в ProjectRoot значение RawProjectPath.Directory
531 Записывает в RelativeProjectRootForStage значение new StagedDirectoryReference(ShortProjectName)
533 Записывает в ProjectArgForCommandLines значение string.Format("-project={0}", CommandUtils.MakePathSafeToUseWithCommandLine(RawProjectPath.FullName))
534 Записывает в CookSourceRuntimeRootDir значение RuntimeRootDir = LocalRoot
535 Записывает в RuntimeProjectRootDir значение ProjectRoot
538 Перебор — foreach (StageTarget Target in StageTargets)
540   Объявляет — IEnumerable<ReceiptProperty> Results = Target.Receipt.AdditionalProperties.Where(x => x.Name == "CustomConfig");
541   Перебор — foreach (ReceiptProperty Property in Results)
543     Объявляет — string FoundCustomConfig = Property.Value;
544     Если String.IsNullOrEmpty(FoundCustomConfig)
546       Переходит к следующей итерации — continue;
548     Иначе
548       Если String.IsNullOrEmpty(CustomConfig)
550         Записывает в CustomConfig значение FoundCustomConfig
552       Иначе
552         Если CustomConfig != FoundCustomConfig
554           Выбрасывает исключение — throw new AutomationException("Cannot deploy targts with conflicting CustomConfig values! {0} does not match {1}", FoundCustomConfig, CustomConfig);
559 Если Stage
561   Вызывает CommandUtils.CreateDirectory(StageDirectory.FullName)
563   Записывает в RuntimeRootDir значение StageDirectory
564   Записывает в CookSourceRuntimeRootDir значение DirectoryReference.Combine(BaseStageDirectory, CookPlatform)
565   Записывает в RuntimeProjectRootDir значение DirectoryReference.Combine(StageDirectory, RelativeProjectRootForStage.Name)
566   Записывает в ProjectArgForCommandLines значение string.Format("-project={0}", CommandUtils.MakePathSafeToUseWithCommandLine(UProjectCommandLineArgInternalRoot + RelativeProjectRootForStage.Name + "/" + ShortProjectName + ".uproject"))
568 Если Archive
570   Вызывает CommandUtils.CreateDirectory(ArchiveDirectory.FullName)
572 Записывает в ProjectArgForCommandLines значение ProjectArgForCommandLines.Replace("\\", "/")
573 Записывает в ProjectBinariesFolder значение DirectoryReference.Combine(ProjectUtils.GetClientProjectBinariesRootPath(RawProjectPath, TargetType.Game, IsCodeBasedProject), PlatformDir)
575 Объявляет — Dictionary<string,string> SubstitutionVariables = new() { { "ProjectName", ShortProjectName } };
581 Вызывает RestrictedFolderNames.UnionWith(PlatformExports.GetPlatformFolderNames())
582 Вызывает RestrictedFolderNames.UnionWith(RestrictedFolder.GetNames())
583 Перебор — foreach (UnrealTargetPlatform StagePlatform in StageTargetPlatform.GetStagePlatforms())
585   Вызывает RestrictedFolderNames.ExceptWith(PlatformExports.GetIncludedFolderNames(StagePlatform))
587 Вызывает RestrictedFolderNames.Remove(StageTargetPlatform.IniPlatformType.ToString())
590 Объявляет — ConfigHierarchy GameConfig = ConfigCache.ReadHierarchy(ConfigHierarchyType.Game, ProjectRoot, InTargetPlatform.PlatformType, CustomConfig);
593 Объявляет — List<string> RemapDirectoriesList;
594 Если GameConfig.GetArray("Staging", "RemapDirectories", out RemapDirectoriesList)
596   Перебор — foreach (string RemapDirectory in RemapDirectoriesList)
598     Объявляет — Dictionary<string, string> Properties;
599     Если !ConfigHierarchy.TryParse(RemapDirectory, out Properties)
601       Выбрасывает исключение — throw new AutomationException("Unable to parse '{0}'", RemapDirectory);
604     Объявляет — string FromDir;
605     Если !Properties.TryGetValue("From", out FromDir)
607       Выбрасывает исключение — throw new AutomationException("Missing 'From' property in '{0}'", RemapDirectory);
609     Записывает в FromDir значение Utils.ExpandVariables(FromDir, SubstitutionVariables, bUseAdditionalVariablesOnly:true)
611     Объявляет — string ToDir;
612     Если !Properties.TryGetValue("To", out ToDir)
614       Выбрасывает исключение — throw new AutomationException("Missing 'To' property in '{0}'", RemapDirectory);
616     Записывает в ToDir значение Utils.ExpandVariables(ToDir, SubstitutionVariables, bUseAdditionalVariablesOnly:true)
618     Вызывает RemapDirectories.Add(Tuple.Create(new StagedDirectoryReference(FromDir), new StagedDirectoryReference(ToDir)))
623 Объявляет — List<string> DirectoriesAllowListStrings;
624 Если GameConfig.GetArray("Staging", "AllowedDirectories", out DirectoriesAllowListStrings)
626   Перебор — foreach (string AllowedDir in DirectoriesAllowListStrings)
628     Объявляет — string AllowedDirAdjusted = Utils.ExpandVariables(AllowedDir, SubstitutionVariables, bUseAdditionalVariablesOnly:true);
630     Вызывает DirectoriesAllowList.Add(new StagedDirectoryReference(AllowedDirAdjusted))
634 Объявляет — List<string> LocTargetsDenyListStrings;
635 Если GameConfig.GetArray("Staging", "DisallowedLocalizationTargets", out LocTargetsDenyListStrings)
637   Перебор — foreach (string DeniedLocTarget in LocTargetsDenyListStrings)
639     Вызывает LocalizationTargetsDenyList.Add(DeniedLocTarget)
644 Вызывает ReadAllowDenyFileList(GameConfig, "Staging", "AllowedConfigFiles", ConfigFilesAllowList)
645 Вызывает ReadAllowDenyFileList(GameConfig, "Staging", "DisallowedConfigFiles", ConfigFilesDenyList)
646 Вызывает ReadAllowDenyFileList(GameConfig, "Staging", "ExtraAllowedFiles", ExtraFilesAllowList)
649 Объявляет — String PackagingIniPath = "/Script/UnrealEd.ProjectPackagingSettings";
652 Вызывает GameConfig.GetArray(PackagingIniPath, "IniKeyDenylist", out IniKeyDenyList)
653 Вызывает GameConfig.GetArray(PackagingIniPath, "IniSectionDenylist", out IniSectionDenyList)
656 Записывает в IniSuffixAllowList значение new List<string> { ".ini", "compat.ini", "deviceprofiles.ini", "engine.ini", "enginechunkoverrides.ini", "game.ini", "gameplaytags.ini", "gameusersettings.ini", "hardware.ini", "input.ini", "materialexpressions.ini", "scalability.ini", "runtimeoptions.ini", "installbundle.ini" }
674 Записывает в IniSuffixDenyList значение new List<string> { "crypto.ini", "editor.ini", "editorgameagnostic.ini", "editorkeybindings.ini", "editorlayout.ini", "editorperprojectusersettings.ini", "editorsettings.ini", "editorusersettings.ini", "lightmass.ini", "pakfilerules.ini", "sourcecontrolsettings.ini" }
690 Если InProgram
692   Вызывает IniSuffixAllowList.Add("unrealinsightssettings.ini")
695 Иначе
696   Вызывает IniSuffixDenyList.Add("unrealinsightssettings.ini")
701 Если InForceChunkManifests
703   Записывает в PlatformUsesChunkManifests значение true
705 Иначе
705   Если DLCRoot != null
707     Записывает в PlatformUsesChunkManifests значение false
710   Иначе
711     Объявляет — bool bSetting = false;
712     Если GameConfig.GetBool(PackagingIniPath, "bGenerateChunks", out bSetting)
714       Записывает в PlatformUsesChunkManifests значение bSetting
```

<a id="sym-3648"></a>

## ReadAllowDenyFileList

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 726 · method

```
ReadAllowDenyFileList(ConfigHierarchy Config, string SectionName, string KeyName, HashSet<StagedFileReference> FilesRef)
```

AST · строки 726–736

```
728 Объявляет — List<string> FileNames;
729 Если Config.GetArray(SectionName, KeyName, out FileNames)
731   Перебор — foreach (string FileName in FileNames)
733     Вызывает FilesRef.Add(new StagedFileReference(FileName))
```

<a id="sym-3649"></a>

## FindFilesToStage

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 744 · method

```
FindFilesToStage(DirectoryReference BaseDir, StageFilesSearch Option)
```

AST · строки 744–747

```
746 Возвращает FindFilesToStage(BaseDir, "*", Option)
```

<a id="sym-3650"></a>

## FindFilesToStage

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 756 · method

```
FindFilesToStage(DirectoryReference BaseDir, string Pattern, StageFilesSearch Option)
```

AST · строки 756–761

```
758 Объявляет — List<FileReference> Files = new List<FileReference>();
759 Вызывает FindFilesToStageInternal(BaseDir, Pattern, Option, Files)
760 Возвращает Files
```

<a id="sym-3651"></a>

## FindFilesToStageInternal

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 770 · method

```
FindFilesToStageInternal(DirectoryReference BaseDir, string Pattern, StageFilesSearch Option, List<FileReference> Files)
```

AST · строки 770–793

```
773 Если !DirectoryReference.Exists(BaseDir)
775   Завершает вызов без значения
779 Вызывает Files.AddRange(DirectoryReference.EnumerateFiles(BaseDir, Pattern))
782 Если Option == StageFilesSearch.AllDirectories
784   Перебор — foreach (DirectoryReference SubDir in DirectoryReference.EnumerateDirectories(BaseDir))
786     Объявляет — string Name = SubDir.GetDirectoryName();
787     Если !RestrictedFolderNames.Contains(Name)
789       Вызывает FindFilesToStageInternal(SubDir, Pattern, Option, Files)
```

<a id="sym-3652"></a>

## GetStagedFileLocation

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 800 · method

```
GetStagedFileLocation(FileReference InputFile)
```

AST · строки 800–832

```
802 Объявляет — StagedFileReference OutputFile;
803 Перебор — foreach (DirectoryReference AdditionalPluginDir in AdditionalPluginDirectories)
805   Если InputFile.IsUnderDirectory(AdditionalPluginDir)
809     Записывает в OutputFile значение new StagedFileReference( String.Format("RemappedPlugins/{0}", InputFile.MakeRelativeTo(AdditionalPluginDir)))
811     Возвращает OutputFile
815 Если InputFile.IsUnderDirectory(ProjectRoot)
817   Записывает в OutputFile значение StagedFileReference.Combine(RelativeProjectRootForStage, InputFile.MakeRelativeTo(ProjectRoot))
819 Иначе
819   Если InputFile.IsUnderDirectory(LocalRoot)
821     Записывает в OutputFile значение new StagedFileReference(InputFile.MakeRelativeTo(LocalRoot))
823   Иначе
823     Если DLCRoot != null && InputFile.IsUnderDirectory(DLCRoot)
825       Записывает в OutputFile значение new StagedFileReference(InputFile.MakeRelativeTo(DLCRoot))
828     Иначе
829       Выбрасывает исключение — throw new AutomationException("Can't deploy {0} because it doesn't start with {1} or {2}", InputFile, ProjectRoot, LocalRoot);
831 Возвращает OutputFile
```

<a id="sym-3653"></a>

## StageFile

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 839 · method

```
StageFile(StagedFileType FileType, FileReference InputFile)
```

AST · строки 839–843

```
841 Объявляет — StagedFileReference OutputFile = GetStagedFileLocation(InputFile);
842 Вызывает StageFile(FileType, InputFile, OutputFile)
```

<a id="sym-3654"></a>

## StageFile

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 851 · method

```
StageFile(StagedFileType FileType, FileReference InputFile, StagedFileReference OutputFile)
```

AST · строки 851–854

```
853 Вызывает FilesToStage.Add(FileType, OutputFile, InputFile)
```

<a id="sym-3655"></a>

## StageFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 861 · method

```
StageFiles(StagedFileType FileType, IEnumerable<FileReference> Files)
```

AST · строки 861–867

```
863 Перебор — foreach (FileReference File in Files)
865   Вызывает StageFile(FileType, File)
```

<a id="sym-3656"></a>

## StageFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 876 · method

```
StageFiles(StagedFileType FileType, DirectoryReference InputDir, IEnumerable<FileReference> Files, StagedDirectoryReference OutputDir)
```

AST · строки 876–883

```
878 Перебор — foreach (FileReference File in Files)
880   Объявляет — StagedFileReference OutputFile = StagedFileReference.Combine(OutputDir, File.MakeRelativeTo(InputDir));
881   Вызывает StageFile(FileType, File, OutputFile)
```

<a id="sym-3657"></a>

## StageFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 891 · method

```
StageFiles(StagedFileType FileType, DirectoryReference InputDir, StageFilesSearch Option)
```

AST · строки 891–894

```
893 Вызывает StageFiles(FileType, InputDir, "*", Option)
```

<a id="sym-3658"></a>

## StageFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 903 · method

```
StageFiles(StagedFileType FileType, DirectoryReference InputDir, StageFilesSearch Option, StagedDirectoryReference OutputDir)
```

AST · строки 903–906

```
905 Вызывает StageFiles(FileType, InputDir, "*", Option, OutputDir)
```

<a id="sym-3659"></a>

## StageFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 915 · method

```
StageFiles(StagedFileType FileType, DirectoryReference InputDir, string Pattern, StageFilesSearch Option)
```

AST · строки 915–922

```
917 Объявляет — List<FileReference> InputFiles = FindFilesToStage(InputDir, Pattern, Option);
918 Перебор — foreach (FileReference InputFile in InputFiles)
920   Вызывает StageFile(FileType, InputFile)
```

<a id="sym-3660"></a>

## StageFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 932 · method

```
StageFiles(StagedFileType FileType, DirectoryReference InputDir, string Pattern, StageFilesSearch Option, StagedDirectoryReference OutputDir)
```

AST · строки 932–940

```
934 Объявляет — List<FileReference> InputFiles = FindFilesToStage(InputDir, Pattern, Option);
935 Перебор — foreach (FileReference InputFile in InputFiles)
937   Объявляет — StagedFileReference OutputFile = StagedFileReference.Combine(OutputDir, InputFile.MakeRelativeTo(InputDir));
938   Вызывает StageFile(FileType, InputFile, OutputFile)
```

<a id="sym-3661"></a>

## StageCrashReporterFile

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 948 · method

```
StageCrashReporterFile(StagedFileType FileType, FileReference InputFile, StagedFileReference StagedFile)
```

AST · строки 948–958

```
950 Если FileType == StagedFileType.UFS
952   Записывает в CrashReporterUFSFiles[StagedFile] значение InputFile
955 Иначе
956   Вызывает StageFile(FileType, InputFile, StagedFile)
```

<a id="sym-3662"></a>

## StageCrashReporterFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 966 · method

```
StageCrashReporterFiles(StagedFileType FileType, DirectoryReference InputDir, StageFilesSearch Option)
```

AST · строки 966–969

```
968 Вызывает StageCrashReporterFiles(FileType, InputDir, Option, new StagedDirectoryReference(InputDir.MakeRelativeTo(LocalRoot)))
```

<a id="sym-3663"></a>

## StageCrashReporterFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 978 · method

```
StageCrashReporterFiles(StagedFileType FileType, DirectoryReference InputDir, StageFilesSearch Option, StagedDirectoryReference OutputDir)
```

AST · строки 978–986

```
980 Объявляет — List<FileReference> InputFiles = FindFilesToStage(InputDir, Option);
981 Перебор — foreach (FileReference InputFile in InputFiles)
983   Объявляет — StagedFileReference StagedFile = StagedFileReference.Combine(OutputDir, InputFile.MakeRelativeTo(InputDir));
984   Вызывает StageCrashReporterFile(FileType, InputFile, StagedFile)
```

<a id="sym-3664"></a>

## StageVulkanValidationLayerFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 988 · method

```
StageVulkanValidationLayerFiles(ProjectParams Params, StagedFileType FileType, DirectoryReference InputDir, StageFilesSearch Option)
```

AST · строки 988–991

```
990 Вызывает StageVulkanValidationLayerFiles(Params, FileType, InputDir, Option, new StagedDirectoryReference(InputDir.MakeRelativeTo(LocalRoot)))
```

<a id="sym-3665"></a>

## StageVulkanValidationLayerFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 993 · method

```
StageVulkanValidationLayerFiles(ProjectParams Params, StagedFileType FileType, DirectoryReference InputDir, StageFilesSearch Option, StagedDirectoryReference OutputDir)
```

AST · строки 993–1006

```
996 Объявляет — bool bShouldStageVulkanLayers = !Params.IsProgramTarget && (StageTargetConfigurations.Contains(UnrealTargetConfiguration.Debug) || StageTargetConfigurations.Contains(UnrealTargetConfiguration.Development));
997 Если bShouldStageVulkanLayers
999   Объявляет — List<FileReference> InputFiles = FindFilesToStage(InputDir, Option);
1000   Перебор — foreach (FileReference InputFile in InputFiles)
1002     Объявляет — StagedFileReference StagedFile = StagedFileReference.Combine(OutputDir, InputFile.MakeRelativeTo(InputDir));
1003     Вызывает StageFile(FileType, InputFile, StagedFile)
```

<a id="sym-3666"></a>

## StageBuildProductsFromReceipt

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1008 · method

```
StageBuildProductsFromReceipt(TargetReceipt Receipt, bool RequireDependenciesToExist, bool TreatNonShippingBinariesAsDebugFiles)
```

AST · строки 1008–1038

```
1011 Перебор — foreach (BuildProduct BuildProduct in Receipt.BuildProducts)
1014   Если RequireDependenciesToExist == false && FileReference.Exists(BuildProduct.Path) == false
1016     Переходит к следующей итерации — continue;
1019   Если BuildProduct.Type == BuildProductType.Executable || BuildProduct.Type == BuildProductType.DynamicLibrary || BuildProduct.Type == BuildProductType.RequiredResource
1021     Объявляет — StagedFileType FileTypeToUse = StagedFileType.NonUFS;
1022     Если TreatNonShippingBinariesAsDebugFiles && Receipt.Configuration != UnrealTargetConfiguration.Shipping
1024       Записывает в FileTypeToUse значение StagedFileType.DebugNonUFS
1027     Вызывает StageFile(FileTypeToUse, BuildProduct.Path)
1029   Иначе
1029     Если BuildProduct.Type == BuildProductType.SymbolFile || BuildProduct.Type == BuildProductType.MapFile
1032       Если FileReference.Exists(BuildProduct.Path)
1034         Вызывает StageFile(StagedFileType.DebugNonUFS, BuildProduct.Path)
```

<a id="sym-3667"></a>

## StageRuntimeDependenciesFromReceipt

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1040 · method

```
StageRuntimeDependenciesFromReceipt(TargetReceipt Receipt, bool RequireDependenciesToExist, bool bUsingPakFile)
```

AST · строки 1040–1056

```
1043 Объявляет — List<string> ExcludePatterns = new List<string>();
1044 Вызывает ExcludePatterns.Add(".../*.umap")
1045 Вызывает ExcludePatterns.Add(".../*.uasset")
1048 Перебор — foreach (RuntimeDependency RuntimeDependency in Receipt.RuntimeDependencies)
1051   Если (RequireDependenciesToExist && RuntimeDependency.Type != StagedFileType.DebugNonUFS) || FileReference.Exists(RuntimeDependency.Path)
1053     Вызывает StageFile(RuntimeDependency.Type, RuntimeDependency.Path)
```

<a id="sym-3668"></a>

## ArchiveFiles

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1058 · method

```
ArchiveFiles(string InPath, string Wildcard = "*", bool bRecursive = true, string[] ExcludeWildcard = null, string NewPath = null, UnrealTargetPlatform[] AdditionalPlatforms = null)
```

AST · строки 1058–1167

```
1060 Объявляет — int FilesAdded = 0;
1062 Если CommandUtils.DirectoryExists(InPath)
1064   Объявляет — List<string> All = new();
1065   Вызывает CommandUtils.FindFilesAndSymlinks(InPath, Wildcard, bRecursive, All)
1067   Объявляет — HashSet<string> Exclude = new HashSet<string>();
1068   Если ExcludeWildcard != null
1070     Перебор — foreach (var Excl in ExcludeWildcard)
1072       Объявляет — var Remove = CommandUtils.FindFiles(Excl, bRecursive, InPath);
1073       Перебор — foreach (var File in Remove)
1075         Вызывает Exclude.Add(CommandUtils.CombinePaths(File))
1079   Перебор — foreach (var AllFile in All)
1081     Объявляет — var FileToCopy = CommandUtils.CombinePaths(AllFile);
1082     Если Exclude.Contains(FileToCopy)
1084       Переходит к следующей итерации — continue;
1087     Если !bIsCombiningMultiplePlatforms
1089       Объявляет — FileReference InputFile = new FileReference(FileToCopy);
1091       Объявляет — bool OtherPlatform = false;
1092       Перебор — foreach (UnrealTargetPlatform Plat in UnrealTargetPlatform.GetValidPlatforms())
1094         Если Plat != StageTargetPlatform.PlatformType
1096           Если AdditionalPlatforms != null && AdditionalPlatforms.Contains(Plat)
1098             Выходит из ближайшего цикла или switch — break;
1101           Объявляет — var Search = FileToCopy;
1102           Если InputFile.IsUnderDirectory(LocalRoot)
1104             Записывает в Search значение InputFile.MakeRelativeTo(LocalRoot)
1106           Иначе
1106             Если InputFile.IsUnderDirectory(ProjectRoot)
1108               Записывает в Search значение InputFile.MakeRelativeTo(ProjectRoot)
1110           Если Search.IndexOf(CommandUtils.CombinePaths("/" + Plat.ToString() + "/"), 0, StringComparison.InvariantCultureIgnoreCase) >= 0
1112             Записывает в OtherPlatform значение true
1113             Выходит из ближайшего цикла или switch — break;
1117       Если OtherPlatform
1119         Переходит к следующей итерации — continue;
1123     Объявляет — string Dest;
1124     Если !FileToCopy.StartsWith(InPath)
1126       Выбрасывает исключение — throw new AutomationException("Can't archive {0}; it was supposed to start with {1}", FileToCopy, InPath);
1131     Если NewPath != null
1133       Записывает в Dest значение FileToCopy.Substring(InPath.Length)
1134       Если Dest.StartsWith("/") || Dest.StartsWith("\\")
1136         Записывает в Dest значение Dest.Substring(1)
1138       Записывает в Dest значение CommandUtils.CombinePaths(NewPath, Dest)
1141     Иначе
1142       Записывает в Dest значение FileToCopy.Substring(InPath.Length)
1145     Если Dest.StartsWith("/") || Dest.StartsWith("\\")
1147       Записывает в Dest значение Dest.Substring(1)
1150     Если ArchivedFiles.ContainsKey(FileToCopy)
1152       Если ArchivedFiles[FileToCopy] != Dest
1154         Выбрасывает исключение — throw new AutomationException("Can't archive {0}: it was already in the files to archive with a different destination '{1}'", FileToCopy, Dest);
1158     Иначе
1159       Вызывает ArchivedFiles.Add(FileToCopy, Dest)
1162     Операция — FilesAdded++
1166 Возвращает FilesAdded
```

<a id="sym-3669"></a>

## GetSanitizedDeviceNameSuffix

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1169 · method

```
GetSanitizedDeviceNameSuffix(string DeviceName)
```

AST · строки 1169–1180

```
1171 Если string.IsNullOrWhiteSpace(DeviceName)
1172   Возвращает string.Empty
1174 Возвращает "_" + DeviceName .Replace(":", "") .Replace("/", "") .Replace("\\", "") .Replace("-", "") .Replace(".exe", "")
```

<a id="sym-3670"></a>

## GetUFSDeploymentDeltaPath

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1182 · method

```
GetUFSDeploymentDeltaPath(string DeviceName)
```

AST · строки 1182–1185

```
1184 Возвращает Path.Combine(StageDirectory.FullName, string.Format("Manifest_DeltaUFSFiles{0}.txt", GetSanitizedDeviceNameSuffix(DeviceName)))
```

<a id="sym-3671"></a>

## GetNonUFSDeploymentDeltaPath

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1187 · method

```
GetNonUFSDeploymentDeltaPath(string DeviceName)
```

AST · строки 1187–1190

```
1189 Возвращает Path.Combine(StageDirectory.FullName, string.Format("Manifest_DeltaNonUFSFiles{0}.txt", GetSanitizedDeviceNameSuffix(DeviceName)))
```

<a id="sym-3672"></a>

## GetUFSDeploymentObsoletePath

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1192 · method

```
GetUFSDeploymentObsoletePath(string DeviceName)
```

AST · строки 1192–1195

```
1194 Возвращает Path.Combine(StageDirectory.FullName, string.Format("Manifest_ObsoleteUFSFiles{0}.txt", GetSanitizedDeviceNameSuffix(DeviceName)))
```

<a id="sym-3673"></a>

## GetNonUFSDeploymentObsoletePath

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1197 · method

```
GetNonUFSDeploymentObsoletePath(string DeviceName)
```

AST · строки 1197–1200

```
1199 Возвращает Path.Combine(StageDirectory.FullName, string.Format("Manifest_ObsoleteNonUFSFiles{0}.txt", GetSanitizedDeviceNameSuffix(DeviceName)))
```

<a id="sym-3674"></a>

## GetNonUFSDeployedManifestFileName

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1202 · method

```
GetNonUFSDeployedManifestFileName(string DeviceName)
```

AST · строки 1202–1205

```
1204 Возвращает string.Format("Manifest_NonUFSFiles_{0}{1}.txt", StageTargetPlatform.PlatformType, GetSanitizedDeviceNameSuffix(DeviceName))
```

<a id="sym-3675"></a>

## GetUFSDeployedManifestFileName

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1207 · method

```
GetUFSDeployedManifestFileName(string DeviceName)
```

AST · строки 1207–1210

```
1209 Возвращает string.Format("Manifest_UFSFiles_{0}{1}.txt", StageTargetPlatform.PlatformType, GetSanitizedDeviceNameSuffix(DeviceName))
```

<a id="sym-3676"></a>

## ApplyDirectoryRemap

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1212 · method

```
ApplyDirectoryRemap(DeploymentContext SC, StagedFileReference InputFile)
```

AST · строки 1212–1224

```
1214 Объявляет — StagedFileReference CurrentFile = InputFile;
1215 Перебор — foreach (Tuple<StagedDirectoryReference, StagedDirectoryReference> RemapDirectory in SC.RemapDirectories)
1217   Объявляет — StagedFileReference NewFile;
1218   Если StagedFileReference.TryRemap(CurrentFile, RemapDirectory.Item1, RemapDirectory.Item2, out NewFile)
1220     Записывает в CurrentFile значение NewFile
1223 Возвращает CurrentFile
```

<a id="sym-3677"></a>

## MakeRelativeStagedReference

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1226 · method

```
MakeRelativeStagedReference(DeploymentContext SC, FileSystemReference Ref)
```

AST · строки 1226–1229

```
1228 Возвращает MakeRelativeStagedReference(SC, Ref, out _)
```

<a id="sym-3678"></a>

## MakeRelativeStagedReference

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1231 · method

```
MakeRelativeStagedReference(DeploymentContext SC, FileSystemReference Ref, out DirectoryReference RootDir)
```

AST · строки 1231–1265

```
1233 Перебор — foreach (DirectoryReference AdditionalPluginDir in SC.AdditionalPluginDirectories)
1235   Если Ref.IsUnderDirectory(AdditionalPluginDir)
1239     Объявляет — string RemainingPath = Ref.MakeRelativeTo(AdditionalPluginDir).Replace('\\', '/');
1240     Объявляет — int PluginEndIndex = RemainingPath.IndexOf("/");
1241     Если PluginEndIndex >= 0 && PluginEndIndex < RemainingPath.Length - 1
1243       Объявляет — string PluginName = RemainingPath.Substring(0, PluginEndIndex);
1244       Записывает в RemainingPath значение RemainingPath.Substring(PluginEndIndex + 1)
1245       Записывает в RootDir значение DirectoryReference.Combine(AdditionalPluginDir, PluginName)
1246       Объявляет — StagedFileReference StagedFile = new StagedFileReference(String.Format("RemappedPlugins/{0}/{1}", PluginName, RemainingPath));
1247       Возвращает ApplyDirectoryRemap(SC, StagedFile)
1252 Если Ref.IsUnderDirectory(SC.ProjectRoot)
1254   Записывает в RootDir значение SC.ProjectRoot
1255   Возвращает ApplyDirectoryRemap(SC, new StagedFileReference(SC.ShortProjectName + "/" + Ref.MakeRelativeTo(SC.ProjectRoot).Replace('\\', '/')))
1258 Если Ref.IsUnderDirectory(SC.EngineRoot)
1260   Записывает в RootDir значение SC.EngineRoot
1261   Возвращает ApplyDirectoryRemap(SC, new StagedFileReference("Engine/" + Ref.MakeRelativeTo(SC.EngineRoot).Replace('\\', '/')))
1264 Выбрасывает исключение — throw new Exception();
```

<a id="sym-3679"></a>

## UnmakeRelativeStagedReference

Source/Programs/AutomationTool/AutomationUtils/DeploymentContext.cs, строка 1266 · method

```
UnmakeRelativeStagedReference(DeploymentContext SC, StagedFileReference Ref)
```

AST · строки 1266–1303

```
1273 Объявляет — string RemappedPluginsStr = "RemappedPlugins/";
1274 Если Ref.Name.StartsWith(RemappedPluginsStr, StringComparison.CurrentCultureIgnoreCase)
1276   Объявляет — int PluginEndIndex = Ref.Name.IndexOf("/", RemappedPluginsStr.Length);
1277   Если PluginEndIndex >= 0 && PluginEndIndex < Ref.Name.Length - 1
1279     Объявляет — string PluginName = Ref.Name.Substring(RemappedPluginsStr.Length, PluginEndIndex - RemappedPluginsStr.Length);
1280     Перебор — foreach (DirectoryReference AdditionalPluginDir in SC.AdditionalPluginDirectories)
1282       Объявляет — DirectoryReference PossiblePluginDir = DirectoryReference.Combine(AdditionalPluginDir, PluginName);
1283       Если System.IO.Directory.Exists(PossiblePluginDir.FullName)
1285         Возвращает FileReference.Combine(PossiblePluginDir, Ref.Name.Substring(PluginEndIndex + 1))
1291 Если Ref.Name.StartsWith("Engine/", StringComparison.CurrentCultureIgnoreCase)
1294   Возвращает FileReference.Combine(SC.EngineRoot, Ref.Name.Substring(7))
1297 Если Ref.Name.StartsWith(SC.ShortProjectName + "/", StringComparison.CurrentCultureIgnoreCase)
1299   Возвращает FileReference.Combine(SC.ProjectRoot, Ref.Name.Substring(SC.ShortProjectName.Length + 1))
1302 Выбрасывает исключение — throw new Exception($"Don't know how to convert staged file {Ref.Name} to its original editor path, because it is not in a recognized root directory.");
```

<a id="sym-3680"></a>

## DeviceReservationAutoRenew

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 71 · method

```
DeviceReservationAutoRenew(string InReservationBaseUri, int RetryMax, string PoolID, params string[] InDeviceTypes)
```

Границы Ctags · строки 71–80

```
73 Записывает в ReservationBaseUri значение new Uri(InReservationBaseUri)
77 Записывает в ActiveReservation значение Reservation.Create(ReservationBaseUri, InDeviceTypes, ReserveTime, RetryMax, PoolID)
79 Вызывает StartRenewThread()
```

<a id="sym-3681"></a>

## DeviceReservationAutoRenew

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 88 · method

```
DeviceReservationAutoRenew(string InReservationBaseUri, Reservation Reservation)
```

Границы Ctags · строки 88–93

```
90 Записывает в ReservationBaseUri значение new Uri(InReservationBaseUri)
91 Записывает в ActiveReservation значение Reservation
92 Вызывает StartRenewThread()
```

<a id="sym-3682"></a>

## StartRenewThread

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 95 · method

```
StartRenewThread()
```

AST · строки 95–106

```
98 Записывает в ReservedDevices значение new List<Device>()
99 Перебор — foreach (string DeviceName in ActiveReservation.DeviceNames)
101   Вызывает ReservedDevices.Add(Device.Get(ReservationBaseUri, DeviceName))
104 Записывает в RenewThread значение new Thread(DoAutoRenew)
105 Вызывает RenewThread.Start()
```

<a id="sym-3683"></a>

## DoAutoRenew

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 108 · method

```
DoAutoRenew()
```

AST · строки 108–149

```
110 Объявляет — int RetryCurrent = 0;
111 Объявляет — TimeSpan RenewTimeCurrent = RenewTime;
113 Цикл с условием — while (!WaitEvent.WaitOne(RenewTimeCurrent))
115   Защищённый блок — try
118     Если RetryCurrent <= RenewRetryMax
120       Вызывает ActiveReservation.Renew(ReservationBaseUri, ReserveTime)
121       Записывает в RetryCurrent значение 0
122       Записывает в RenewTimeCurrent значение RenewTime
125     Обработчик исключения — catch (Exception Ex)
128       Если RetryCurrent == RenewRetryMax
130         Вызывает Utils.Logger.LogWarning(KnownLogEvents.Horde_BuildHealth_Ignore, "Reservation renewal returned bad status: {Exception}", Ex.Message)
134       Операция — RetryCurrent++
135       Записывает в RenewTimeCurrent значение RenewRetryTime
140 Защищённый блок — try
142   Вызывает ActiveReservation.Delete(ReservationBaseUri, ForceDelete)
144   Обработчик исключения — catch (Exception Ex)
146     Вызывает Utils.Logger.LogWarning(KnownLogEvents.Horde_BuildHealth_Ignore, "Reservation delete returned bad status: {Exception}", Ex.Message)
```

<a id="sym-3684"></a>

## StopAutoRenew

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 151 · method

```
StopAutoRenew()
```

AST · строки 151–159

```
153 Если RenewThread != null
155   Вызывает WaitEvent.Set()
156   Вызывает RenewThread.Join()
157   Записывает в RenewThread значение null
```

<a id="sym-3685"></a>

## ~DeviceReservationAutoRenew

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 161 · method

```
~DeviceReservationAutoRenew()
```

Границы Ctags · строки 161–164

```
163 Вызывает StopAutoRenew()
```

<a id="sym-3686"></a>

## Dispose

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 166 · method

```
Dispose()
```

AST · строки 166–170

```
168 Вызывает StopAutoRenew()
169 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-3687"></a>

## AppendPath

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 178 · method

```
AppendPath(this Uri BaseUri, string NewPath)
```

AST · строки 178–183

```
180 Объявляет — UriBuilder Builder = new UriBuilder(BaseUri);
181 Обновляет Builder.Path операцией += с NewPath
182 Возвращает Builder.Uri
```

<a id="sym-3688"></a>

## AppendQuery

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 185 · method

```
AppendQuery(this Uri BaseUri, string NewQuery)
```

AST · строки 185–190

```
187 Объявляет — UriBuilder Builder = new UriBuilder(BaseUri);
188 Обновляет Builder.Query операцией += с NewQuery
189 Возвращает Builder.Uri
```

<a id="sym-3689"></a>

## InvokeAPI

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 192 · method

```
InvokeAPI(Uri UriToRequest, string Method, object ObjectToSerialize)
```

AST · строки 192–223

```
194 Объявляет — JsonSerializerOptions SerializeOptions = new JsonSerializerOptions() { PropertyNameCaseInsensitive = true };
195 Вызывает SerializeOptions.Converters.Add(new TimeSpanJsonConverter())
197 Объявляет — HttpWebRequest Request = (HttpWebRequest)WebRequest.Create(UriToRequest);
198 Записывает в Request.UseDefaultCredentials значение true
199 Записывает в Request.Method значение Method
201 Если ObjectToSerialize != null
203   Записывает в Request.ContentType значение "application/json"
205   Область использования — using (Stream RequestStream = Request.GetRequestStream())
207     Объявляет — var JsonString = JsonSerializer.Serialize(ObjectToSerialize, SerializeOptions);
208     Объявляет — StreamWriter Writer = new StreamWriter(RequestStream);
209     Вызывает Writer.Write(JsonString)
210     Вызывает Writer.Flush()
211     Вызывает RequestStream.Flush()
215 Область использования — using (HttpWebResponse Response = (HttpWebResponse)Request.GetResponse())
216   Область использования — using (Stream ResponseStream = Response.GetResponseStream())
218     Объявляет — MemoryStream MemoryStream = new MemoryStream();
219     Вызывает ResponseStream.CopyTo(MemoryStream)
220     Объявляет — string JsonString = Encoding.UTF8.GetString(MemoryStream.ToArray());
221     Возвращает JsonSerializer.Deserialize<T>(JsonString, SerializeOptions )
```

<a id="sym-3690"></a>

## InvokeAPI

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 225 · method

```
InvokeAPI(Uri UriToRequest, string Method, object ObjectToSerialize = null)
```

AST · строки 225–254

```
227 Объявляет — HttpWebRequest Request = (HttpWebRequest)WebRequest.Create(UriToRequest);
228 Записывает в Request.UseDefaultCredentials значение true
229 Записывает в Request.Method значение Method
231 Если ObjectToSerialize != null
233   Записывает в Request.ContentType значение "application/json"
235   Область использования — using (Stream RequestStream = Request.GetRequestStream())
237     Объявляет — var JsonString = JsonSerializer.Serialize(ObjectToSerialize, new JsonSerializerOptions());
238     Объявляет — StreamWriter Writer = new StreamWriter(RequestStream);
239     Вызывает Writer.Write(JsonString)
240     Вызывает Writer.Flush()
241     Вызывает RequestStream.Flush()
244 Иначе
244   Если Method == "PUT"
246     Записывает в Request.ContentLength значение 0
249 Область использования — using (HttpWebResponse Response = (HttpWebResponse)Request.GetResponse())
250   Область использования — using (Stream ResponseStream = Response.GetResponseStream())
```

<a id="sym-3691"></a>

## AddTag

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 298 · method

```
AddTag(string Tag, Type TagType)
```

AST · строки 298–317

```
300 Выбор ветви — switch (TagType)
301   Операция — { case Type.Required: Add(Tag, Required); break; case Type.Preferred: Add(Tag, Preferred); break; case Type.Undesired: Add(Tag, Undesired); break; case Type.Blocked: Add(Tag, Blocked); break; default: throw new NotImplementedException($"Missing AddTag case for {TagType.ToString()}"); }
```

<a id="sym-3692"></a>

## AddTags

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 325 · method

```
AddTags(IEnumerable<string> Tags, Type TagType)
```

AST · строки 325–331

```
327 Перебор — foreach(string Tag in Tags)
329   Вызывает AddTag(Tag, TagType)
```

<a id="sym-3693"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 373 · method

```
ToString()
```

AST · строки 373–379

```
375 Возвращает $"\n\tRequired: {(RequiredTags == null || !RequiredTags.Any() ? string.Empty : string.Join(", ", RequiredTags))}" + $"\n\tPreferred: {(PreferredTags == null || !PreferredTags.Any() ? string.Empty : string.Join(", ", PreferredTags))}" + $"\n\tUndesired: {(UndesiredTags == null || !UndesiredTags.Any() ? string.Empty : string.Join(", ", UndesiredTags))}" + $"\n\tBlocked: {(BlockedTags == null || !BlockedTags.Any() ? string.Empty : string.Join(", ", BlockedTags))}"
```

<a id="sym-3694"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 381 · method

```
Equals(object OtherObj)
```

AST · строки 381–394

```
383 Если ReferenceEquals(OtherObj, null)
385   Возвращает false
388 Если ReferenceEquals(this, OtherObj)
390   Возвращает true
393 Возвращает OtherObj is Tags Other && Other.ToString().Equals(ToString(), StringComparison.OrdinalIgnoreCase)
```

<a id="sym-3695"></a>

## GetHashCode

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 396 · method

```
GetHashCode()
```

AST · строки 396–399

```
398 Возвращает ToString().GetHashCode()
```

<a id="sym-3696"></a>

## ICloneable.Clone

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 401 · method

```
ICloneable.Clone()
```

AST C# · строки 401–401

```
401 Результат выражения — Clone()
```

<a id="sym-3697"></a>

## Clone

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 402 · method

```
Clone()
```

AST · строки 402–410

```
404 Объявляет — Tags Other = (Tags)MemberwiseClone();
405 Записывает в Other.Required значение new List<string>(Required)
406 Записывает в Other.Preferred значение new List<string>(Preferred)
407 Записывает в Other.Undesired значение new List<string>(Undesired)
408 Записывает в Other.Blocked значение new List<string>(Blocked)
409 Возвращает Other
```

<a id="sym-3698"></a>

## Any

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 416 · method

```
Any()
```

AST · строки 416–419

```
418 Возвращает RequiredTags?.Count > 0 || PreferredTags?.Count > 0 || Undesired?.Count > 0 || BlockedTags?.Count > 0
```

<a id="sym-3699"></a>

## Add

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 421 · method

```
Add(string Tag, List<string> TagList)
```

AST · строки 421–427

```
423 Если !string.IsNullOrWhiteSpace(Tag)
425   Вызывает TagList.Add(FormatTag(Tag))
```

<a id="sym-3700"></a>

## FormatTag

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 429 · method

```
FormatTag(string Tag)
```

AST · строки 429–434

```
432 Объявляет — string[] TagWords = Tag.Trim().Split(' ').Select(Word => string.Concat(Word[0].ToString().ToUpper(), Word.AsSpan(1))).ToArray();
433 Возвращает string.Join(' ', TagWords)
```

<a id="sym-3701"></a>

## Create

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 442 · method

```
Create(Uri BaseUri, string[] DeviceTypes, TimeSpan Duration, int RetryMax = 5, string PoolID = "", string DeviceName = "", Tags Tags = null)
```

AST · строки 442–516

```
444 Объявляет — bool bFirst = true;
445 Объявляет — TimeSpan RetryTime = TimeSpan.FromMinutes(1);
446 Объявляет — int RetryCount = 0;
448 Цикл с условием — while (true)
450   Если !bFirst
452     Вызывает Thread.Sleep(RetryTime)
455   Записывает в bFirst значение false
457   Вызывает Utils.Logger.LogInformation("Requesting device reservation...")
459   Объявляет — Exception UnknownException;
461   Защищённый блок — try
463     Возвращает Utils.InvokeAPI<Reservation>(BaseUri.AppendPath("api/v1/reservations"), "POST", new CreateReservationData() { DeviceTypes = DeviceTypes, Hostname = Unreal.MachineName, Duration = Duration, ReservationDetails = ReservationDetails, PoolId = PoolID, JobId = Environment.GetEnvironmentVariable("UE_HORDE_JOBID"), StepId = Environment.GetEnvironmentVariable("UE_HORDE_STEPID"), DeviceName = DeviceName, Tags = Tags })
476     Обработчик исключения — catch (WebException WebEx)
479       Если RetryCount == RetryMax
481         Вызывает Utils.Logger.LogWarning(KnownLogEvents.Horde_BuildHealth_Ignore, "Device reservation unsuccessful")
482         Объявляет — string PoolName = string.IsNullOrEmpty(PoolID) ? "default" : PoolID;
483         Объявляет — string FinalMessage = $"Device reservation for {string.Join(", ", DeviceTypes)} from {PoolName} pool unsuccessful";
484         Объявляет — string MaxRetryWebExMessage = GetReservationErrorMessage(WebEx);
485         Если !string.IsNullOrEmpty(MaxRetryWebExMessage)
487           Записывает в FinalMessage значение string.Format("{0} - Caused by: {1}", FinalMessage, MaxRetryWebExMessage)
490         Иначе
491           Записывает в FinalMessage значение string.Format("{0} - Request returned status {1}", FinalMessage, WebEx.Status.ToString())
493         Выбрасывает исключение — throw new AutomationException(WebEx, FinalMessage);
496       Объявляет — string RetryMessage = String.Format("retry {0} of {1} in {2} minutes", RetryCount + 1, RetryMax, RetryTime.Minutes);
497       Объявляет — string Message = String.Format("Unknown device server error, {0}", RetryMessage);
499       Объявляет — string WebExMessage = GetReservationErrorMessage(WebEx, RetryMessage);
501       Если !string.IsNullOrEmpty(WebExMessage)
503         Записывает в Message значение WebExMessage
506       Вызывает Utils.Logger.LogWarning(KnownLogEvents.Horde_BuildHealth_Ignore, Message)
507       Операция — RetryCount++
508       Записывает в UnknownException значение WebEx
510     Обработчик исключения — catch (Exception Ex)
512       Записывает в UnknownException значение Ex
513       Вызывает Utils.Logger.LogWarning(KnownLogEvents.Horde_BuildHealth_Ignore, "Device reservation unsuccessful: {Exception}", UnknownException.Message)
```

<a id="sym-3702"></a>

## GetReservationErrorMessage

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 518 · method

```
GetReservationErrorMessage(WebException WebEx, string RetryMessage = "")
```

AST · строки 518–542

```
520 Объявляет — string Message = string.Empty;
521 Объявляет — string RetryMessageEx = string.IsNullOrEmpty(RetryMessage) ? string.Empty : (", " + RetryMessage);
523 Если WebEx.Response == null
525   Записывает в Message значение String.Format("Devices service currently not available{0}", RetryMessageEx)
527 Иначе
527   Если (WebEx.Response as HttpWebResponse).StatusCode == HttpStatusCode.Conflict
529     Записывает в Message значение String.Format("No devices currently available{0}", RetryMessageEx)
532   Иначе
533     Область использования — using (HttpWebResponse Response = (HttpWebResponse)WebEx.Response)
535       Область использования — using (StreamReader Reader = new StreamReader(Response.GetResponseStream()))
537         Записывает в Message значение String.Format("WebException on reservation request: {0} : {1} : {2}", WebEx.Message, WebEx.Status, Reader.ReadToEnd())
541 Возвращает Message
```

<a id="sym-3703"></a>

## Renew

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 544 · method

```
Renew(Uri BaseUri, TimeSpan NewDuration)
```

AST · строки 544–547

```
546 Вызывает Utils.InvokeAPI(BaseUri.AppendPath("api/v1/reservations/" + Guid.ToString()), "PUT", NewDuration)
```

<a id="sym-3704"></a>

## Delete

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 549 · method

```
Delete(Uri BaseUri, bool Force = false)
```

AST · строки 549–559

```
551 Объявляет — string Path = $"api/v1/reservations/{Guid}";
552 Объявляет — Uri DeleteUri = BaseUri.AppendPath(Path);
553 Если Force
555   Записывает в DeleteUri значение DeleteUri.AppendQuery("force=true")
557 Вызывает Utils.InvokeAPI(DeleteUri, "DELETE")
558 Вызывает Utils.Logger.LogInformation("Successfully deleted device reservation \"{GUID}\".", Guid)
```

<a id="sym-3705"></a>

## ReportDeviceError

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 561 · method

```
ReportDeviceError(string InBaseUri, string DeviceName, string Error)
```

AST · строки 561–580

```
563 Если String.IsNullOrEmpty(InBaseUri) || String.IsNullOrEmpty(DeviceName)
565   Завершает вызов без значения
568 Объявляет — LogValue DeviceId = new LogValue(DeviceIdAnnotation, DeviceName);
570 Защищённый блок — try
572   Объявляет — Uri BaseUri = new Uri(InBaseUri);
573   Вызывает Utils.InvokeAPI(BaseUri.AppendPath("api/v1/deviceerror/" + DeviceName), "PUT", new DeviceErrorRequest() { Message = Error })
574   Вызывает Utils.Logger.LogInformation("Reported device problem {DeviceName}: {Error}", DeviceId, Error)
576   Обработчик исключения — catch (Exception Ex)
578     Вызывает Utils.Logger.LogWarning(KnownLogEvents.Horde_BuildHealth_Ignore, "Failed to report device {DeviceName}: {Exception}", DeviceId, Ex.Message)
```

<a id="sym-3706"></a>

## Clone

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 597 · method

```
Clone()
```

AST · строки 597–597

```
597 Возвращает (Device)MemberwiseClone()
```

<a id="sym-3707"></a>

## Get

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 599 · method

```
Get(Uri BaseUri, string DeviceName)
```

AST · строки 599–602

```
601 Возвращает Utils.InvokeAPI<Device>(BaseUri.AppendPath("api/v1/devices/" + DeviceName), "GET", null)
```

<a id="sym-3708"></a>

## CanConvert

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 607 · method

```
CanConvert(Type ObjectType)
```

AST · строки 607–610

```
609 Возвращает ObjectType == typeof(TimeSpan)
```

<a id="sym-3709"></a>

## Read

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 612 · method

```
Read(ref Utf8JsonReader Reader, Type TypeToConvert, JsonSerializerOptions Options)
```

AST · строки 612–615

```
614 Возвращает TimeSpan.Parse(Reader.GetString())
```

<a id="sym-3710"></a>

## Write

Source/Programs/AutomationTool/AutomationUtils/DeviceReservation.cs, строка 617 · method

```
Write(Utf8JsonWriter Writer, TimeSpan Value, JsonSerializerOptions Options)
```

AST · строки 617–621

```
619 Объявляет — var StrValue = Value.ToString();
620 Вызывает Writer.WriteStringValue(Options.PropertyNamingPolicy?.ConvertName(StrValue) ?? StrValue)
```

<a id="sym-3711"></a>

## StripBaseDirectory

Source/Programs/AutomationTool/AutomationUtils/Distiller.cs, строка 19 · method

```
StripBaseDirectory(string InFilePath, string InBaseDirectory)
```

AST · строки 19–32

```
21 Объявляет — var FilePath = CombinePaths(InFilePath);
22 Объявляет — var BaseDirectory = CombinePaths(InBaseDirectory);
23 Если !FilePath.StartsWith(BaseDirectory, StringComparison.InvariantCultureIgnoreCase)
25   Выбрасывает исключение — throw new AutomationException("Cannot strip the base directory {0} from {1} because it doesn't start with the base directory.", BaseDirectory, FilePath);
27 Если BaseDirectory.EndsWith("/") || BaseDirectory.EndsWith("\\")
29   Возвращает FilePath.Substring(BaseDirectory.Length)
31 Возвращает FilePath.Substring(BaseDirectory.Length + 1)
```

<a id="sym-3712"></a>

## MakeRerootedFilePath

Source/Programs/AutomationTool/AutomationUtils/Distiller.cs, строка 42 · method

```
MakeRerootedFilePath(string FilePath, string BaseDirectory, string NewBaseDirectory)
```

AST · строки 42–47

```
44 Объявляет — var RelativeFile = StripBaseDirectory(FilePath, BaseDirectory);
45 Объявляет — var DestFile = CombinePaths(NewBaseDirectory, RelativeFile);
46 Возвращает DestFile
```

<a id="sym-3713"></a>

## ReadRegionsFromFile

Source/Programs/AutomationTool/AutomationUtils/FileRegions.cs, строка 35 · method

```
ReadRegionsFromFile(string Filename)
```

AST · строки 35–60

```
38 Защищённый блок — try
40   Область использования — using (BinaryReader Reader = new BinaryReader(File.OpenRead(Filename)))
42     Объявляет — int NumRegions = Reader.ReadInt32();
43     Объявляет — List<FileRegion> Results = new List<FileRegion>(NumRegions);
44     Цикл — for (int Index = 0; Index < NumRegions; ++Index)
46       Объявляет — FileRegion Region;
47       Записывает в Region.Offset значение Reader.ReadUInt64()
48       Записывает в Region.Length значение Reader.ReadUInt64()
49       Записывает в Region.Type значение (FileRegionType)Reader.ReadByte()
50       Вызывает Results.Add(Region)
53     Возвращает Results
56   Обработчик исключения — catch (Exception Ex)
58     Выбрасывает исключение — throw new AutomationException(Ex, "Failed to read regions from file \"{0}\".", Filename);
```

<a id="sym-3714"></a>

## PrintSummaryTable

Source/Programs/AutomationTool/AutomationUtils/FileRegions.cs, строка 62 · method

```
PrintSummaryTable(IEnumerable<FileRegion> Regions)
```

AST · строки 62–92

```
64 Объявляет — Dictionary<FileRegionType, List<FileRegion>> RegionsByType = (from Region in Regions group Region by Region.Type).ToDictionary(g => g.Key, g => g.ToList());
66 Вызывает Logger.LogInformation(" +-------------------+----------------------------------+---------------+")
67 Вызывает Logger.LogInformation(" |        Type       |           Total Length           |  Num Regions  |")
68 Вызывает Logger.LogInformation(" +-------------------+----------------------------------+---------------+")
69 Перебор — foreach (KeyValuePair<FileRegionType, List<FileRegion>> Pair in RegionsByType)
72   Объявляет — long TotalSizeInBytes = Pair.Value.Sum(r => (long)r.Length);
74   Объявляет — var Suffixes = new[] { "  B", "KiB", "MiB", "GiB", "TiB" };
75   Объявляет — int Suffix = 0;
77   Объявляет — double TotalSizeInUnits = TotalSizeInBytes;
78   Цикл с условием — while (TotalSizeInUnits > 1024 && (Suffix + 1) < Suffixes.Length)
80     Записывает в TotalSizeInUnits значение (double)TotalSizeInBytes / (1024L << (Suffix * 10))
81     Операция — Suffix++
84   Вызывает Logger.LogInformation("{Message}", String.Format(" | {0,-17} | {1,18:#,##} ({2,7:0.00} {3}) | {4,13:#,##} |", Pair.Key.ToString().ToUpperInvariant(), TotalSizeInBytes, TotalSizeInUnits, Suffixes[Suffix], Pair.Value.Count))
91 Вызывает Logger.LogInformation(" +-------------------+----------------------------------+---------------+")
```

<a id="sym-3715"></a>

## ToMimeString

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 87 · method

```
ToMimeString(this MIMETypes Type)
```

AST · строки 87–189

```
89 Выбор ветви — switch (Type)
90   Операция — { case MIMETypes.Audio: return "application/vnd.google-apps.audio"; case MIMETypes.Photo: return "application/vnd.google-apps.photo"; case MIMETypes.Video: return "application/vnd.google-apps.video"; case MIMETypes.Unknown: return "application/vnd.google-apps.unknown"; case MIMETypes.GoogleAppScripts: return "application/vnd.google-apps.script"; case MIMETypes.GoogleDocs: return "application/vnd.google-apps.document"; case MIMETypes.GoogleDrawing: return "application/vnd.google-apps.drawing"; case MIMETypes.GoogleForms: return "application/vnd.google-apps.form"; case MIMETypes.GoogleFusionTables: return "application/vnd.google-apps.fusiontable"; case MIMETypes.GoogleMyMaps: return "application/vnd.google-apps.map"; case MIMETypes.GoogleSites: return "application/vnd.google-apps.site"; case MIMETypes.GoogleSlides: return "application/vnd.google-apps.presentation"; case MIMETypes.GoogleSheets: return "application/vnd.google-apps.spreadsheet"; case MIMETypes.GoogleDriveFile: return "application/vnd.google-apps.file"; case MIMETypes.GoogleDriveFolder: return "application/vnd.google-apps.folder"; case MIMETypes.ThirdPartyShortcut: return "application/vnd.google-apps.drive-sdk"; case MIMETypes.MSExcel_XLS: return "application/vnd.ms-excel"; case MIMETypes.MSExcel_XLSX: return "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"; case MIMETypes.MSPowerPoint: return "application/vnd.openxmlformats-officedocument.presentationml.presentation"; case MIMETypes.MSWord_DOC: return "application/msword"; case MIMETypes.MSWord_DOCX: return "application/vnd.openxmlformats-officedocument.wordprocessingml.document"; case MIMETypes.OpenOfficeDoc: return "application/vnd.oasis.opendocument.text"; case MIMETypes.OpenOfficePresentation: return "application/vnd.oasis.opendocument.presentation"; case MIMETypes.OpenOfficeSheet: return "application/x-vnd.oasis.opendocument.spreadsheet"; case MIMETypes.PlainText: return "text/plain"; case MIMETypes.RichText: return "application/rtf"; case MIMETypes.HTML: return "text/html"; case MIMETypes.ZippedHTML: return "application/zip"; case MIMETypes.XML: return "text/xml"; case MIMETypes.JS: return "text/js"; case MIMETypes.PHP: return "application/x-httpd-php"; case MIMETypes.PDF: return "application/pdf"; case MIMETypes.EPUB: return "application/epub+zip"; case MIMETypes.CSV: return "text/csv"; case MIMETypes.TSV: return "text/tab-separated-values"; case MIMETypes.JPEG: return "image/jpeg"; case MIMETypes.PNG: return "image/png"; case MIMETypes.SVG: return "image/svg+xml"; case MIMETypes.GIF: return "image/gif"; case MIMETypes.BMP: return "image/bmp"; case MIMETypes.ZIP: return "application/zip"; case MIMETypes.RAR: return "application/rar"; case MIMETypes.TAR: return "application/tar"; case MIMETypes.ARJ: return "application/arj"; case MIMETypes.CAB: return "application/cab"; case MIMETypes.MP3: return "audio/mpeg"; case MIMETypes.BinaryDefault: return "application/octet-stream"; default: Logger.LogError("Called ToString() on an unsupported MIME type! Did you forget to add a return case when adding a new type?"); return ""; }
```

<a id="sym-3716"></a>

## DriveServiceHelper

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 205 · method

```
DriveServiceHelper(string AppName, string SecretKeyPath, string CredentialPath)
```

Границы Ctags · строки 205–232

```
207 Защищённый блок — try
209   Объявляет — UserCredential Credential;
211   Область использования — using (FileStream stream = new FileStream(SecretKeyPath, FileMode.Open, FileAccess.Read))
213     Записывает в Credential значение GoogleWebAuthorizationBroker.AuthorizeAsync( GoogleClientSecrets.Load(stream).Secrets, Scopes, "user", CancellationToken.None, new FileDataStore(CredentialPath, true)).Result
221   Записывает в Service значение new DriveService(new BaseClientService.Initializer() { HttpClientInitializer = Credential, ApplicationName = AppName, })
227   Обработчик исключения — catch (System.Exception ex)
229     Вызывает Console.WriteLine("Error: Failed to create DriveServiceHelper.\r\n\r\nException={0}\r\n\r\nInnerException={1}", ex, ex.InnerException)
230     Выбрасывает исключение — throw ex.InnerException;
```

<a id="sym-3717"></a>

## CreateFolder

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 239 · method

```
CreateFolder(string FolderName, string ParentFolderId = "")
```

AST · строки 239–268

```
241 Объявляет — Google.Apis.Drive.v3.Data.File FileMetaData = new Google.Apis.Drive.v3.Data.File();
242 Записывает в FileMetaData.Name значение FolderName
243 Записывает в FileMetaData.MimeType значение MIMETypes.GoogleDriveFolder.ToMimeString()
244 Если ParentFolderId != ""
246   Записывает в FileMetaData.Parents значение new List<string> { ParentFolderId }
249 Объявляет — FilesResource.CreateRequest NewFolderRequest = Service.Files.Create(FileMetaData);
250 Записывает в NewFolderRequest.Fields значение "id"
251 Если ParentFolderId != ""
253   Обновляет NewFolderRequest.Fields операцией += с ", parents"
256 Объявляет — Google.Apis.Drive.v3.Data.File NewFolder;
257 Защищённый блок — try
259   Записывает в NewFolder значение NewFolderRequest.Execute()
261   Обработчик исключения — catch (System.Exception ex)
263     Вызывает Console.WriteLine("Error: Failed to execute new folder request.\r\n\r\nException={0}\r\n\r\nInnerException={1}", ex, ex.InnerException)
264     Выбрасывает исключение — throw ex.InnerException;
267 Возвращает NewFolder.Id
```

<a id="sym-3718"></a>

## DoesFileExist

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 273 · method

```
DoesFileExist(string FileID)
```

AST · строки 273–278

```
276 Объявляет — Google.Apis.Drive.v3.Data.File NewFile = GetFile(FileID, new string[] { "id" });
277 Возвращает NewFile != null
```

<a id="sym-3719"></a>

## DownloadFile

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 283 · method

```
DownloadFile(string FileID, string DestinationFilePathAndName)
```

AST · строки 283–304

```
285 Если !DoesFileExist(FileID)
287   Вызывает Logger.LogWarning("Attempted to download file that does not exist in Google Drive to {Arg0} with FileID {Arg1}.", DestinationFilePathAndName, FileID)
288   Завершает вызов без значения
291 Объявляет — FilesResource.GetRequest Request = Service.Files.Get(FileID);
292 Записывает в Request.SupportsTeamDrives значение true
293 Записывает в Request.Fields значение "size"
294 Объявляет — Google.Apis.Drive.v3.Data.File Response = Request.Execute();
295 Объявляет — long FileSize = (Response.Size != null) ? (long)Response.Size : 0;
296 Область использования — using (FileStream Stream = System.IO.File.Create(DestinationFilePathAndName + ".tmp"))
298   Объявляет — DateTime TimeStamp = DateTime.Now;
299   Объявляет — long Percent = 0;
300   Обновляет Request.MediaDownloader.ProgressChanged операцией += с (Google.Apis.Download.IDownloadProgress progress) => HandleDownloadProgressAndCreateFileOnComplete(ref TimeStamp, ref Percent, Stream, FileSize, progress, DestinationFilePathAndName)
301   Вызывает Console.WriteLine("Beginning download...")
302   Вызывает Request.Download(Stream)
```

<a id="sym-3720"></a>

## DownloadGoogleDoc

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 310 · method

```
DownloadGoogleDoc(string FileID, string DestinationFilePathAndName, MIMETypes ExportFormat)
```

AST · строки 310–331

```
312 Если !DoesFileExist(FileID)
314   Вызывает Logger.LogWarning("Attempted to download doc that does not exist in Google Drive to {Arg0} with FileID {Arg1}.", DestinationFilePathAndName, FileID)
315   Завершает вызов без значения
318 Объявляет — FilesResource.GetRequest Request = Service.Files.Get(FileID);
319 Записывает в Request.SupportsTeamDrives значение true
320 Записывает в Request.Fields значение "size"
321 Объявляет — Google.Apis.Drive.v3.Data.File Response = Request.Execute();
322 Объявляет — long FileSize = (Response.Size != null) ? (long)Response.Size : 0;
323 Область использования — using (FileStream Stream = System.IO.File.Create(DestinationFilePathAndName + ".tmp"))
325   Объявляет — DateTime TimeStamp = DateTime.Now;
326   Объявляет — long Percent = 0;
327   Обновляет Request.MediaDownloader.ProgressChanged операцией += с (Google.Apis.Download.IDownloadProgress Progress) => HandleDownloadProgressAndCreateFileOnComplete(ref TimeStamp, ref Percent, Stream, FileSize, Progress, DestinationFilePathAndName)
328   Вызывает Console.WriteLine("Beginning download...")
329   Вызывает Request.Download(Stream)
```

<a id="sym-3721"></a>

## HandleDownloadProgressAndCreateFileOnComplete

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 334 · method

```
HandleDownloadProgressAndCreateFileOnComplete(ref DateTime TimeStamp, ref long Percent, FileStream FileStream, long FileSize, Google.Apis.Download.IDownloadProgress Progress, string DestinationFilePathAndName)
```

AST · строки 334–381

```
336 Выбор ветви — switch (Progress.Status)
337   Операция — { case Google.Apis.Download.DownloadStatus.Downloading: { DateTime Now = DateTime.Now; if ((Now - TimeStamp).TotalSeconds >= 5) { if (FileSize != 0) { long NewPercent = 100 * Progress.BytesDownloaded / FileSize; if (NewPercent != Percent) { Percent = NewPercent; Console.WriteLine($"{Percent}% Downloaded"); } } else { Console.WriteLine($"{Progress.BytesDownloaded / 1024}KB Downloaded"); } TimeStamp = Now; } break; } case Google.Apis.Download.DownloadStatus.Failed: { Logger.LogWarning("Download failed! New file will not be created at {DestinationFilePathAndName}. {Arg1}", DestinationFilePathAndName, Progress.Exception.Message); break; } case Google.Apis.Download.DownloadStatus.Completed: { Logger.LogInformation("Download completed. Attempting to create file at {DestinationFilePathAndName}.", DestinationFilePathAndName); try { FileStream.Close(); System.IO.File.Move(FileStream.Name, DestinationFilePathAndName); } catch (System.Exception ex) { Console.WriteLine("Error: Failed to rename new file from {0} to {1} !\r\n\r\nException={2}\r\n\r\nInnerException={3}", FileStream.Name, DestinationFilePathAndName, ex, ex.InnerException); throw ex.InnerException; } break; } }
```

<a id="sym-3722"></a>

## GetFile

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 386 · method

```
GetFile(string FileID, IList<string> Fields)
```

AST · строки 386–412

```
388 Объявляет — Google.Apis.Drive.v3.Data.File ReturnFile = null;
390 Защищённый блок — try
392   Объявляет — FilesResource.GetRequest Request = Service.Files.Get(FileID);
393   Записывает в Request.SupportsTeamDrives значение true
394   Если Fields.Count > 0
396     Перебор — foreach (string Field in Fields)
398       Обновляет Request.Fields операцией += с Field + ", "
400     Записывает в Request.Fields значение Request.Fields.TrimEnd(',', ' ')
402   Записывает в ReturnFile значение Request.Execute()
404   Обработчик исключения — catch (System.Exception ex)
406     Если !ex.Message.Contains("File not found:")
408       Выбрасывает исключение — throw;
411 Возвращает ReturnFile
```

<a id="sym-3723"></a>

## TryGetFileID

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 418 · method

```
TryGetFileID(string FileName, out string OutFileID)
```

AST · строки 418–429

```
420 Объявляет — List<Google.Apis.Drive.v3.Data.File> MatchingFiles = SearchFilesByName(FileName);
421 Если MatchingFiles.Count != 1
423   Записывает в OutFileID значение string.Empty
424   Вызывает Logger.LogWarning("Failed to get a file ID when searching for {Arg0}. Found {Arg1} results instead of 1.", FileName, MatchingFiles.Count.ToString())
425   Возвращает false
427 Записывает в OutFileID значение MatchingFiles[0].Id
428 Возвращает true
```

<a id="sym-3724"></a>

## GetNewFolderWrapper

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 435 · method

```
GetNewFolderWrapper(string FolderID)
```

AST · строки 435–438

```
437 Возвращает new DriveFolderWrapper(this, FolderID)
```

<a id="sym-3725"></a>

## MoveFile

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 443 · method

```
MoveFile(string FileID, string DestinationFolderID)
```

AST · строки 443–462

```
445 Если !DoesFileExist(FileID)
447   Вызывает Logger.LogWarning("Could not move file because no file exists with ID {FileID}.", FileID)
449 Если !DoesFileExist(DestinationFolderID)
451   Вызывает Logger.LogWarning("Could not move file because destination folder does not exist with ID {DestinationFolderID}.", DestinationFolderID)
453 Объявляет — FilesResource.GetRequest Request = Service.Files.Get(FileID);
454 Записывает в Request.Fields значение "parents"
455 Объявляет — Google.Apis.Drive.v3.Data.File MovingFile = Request.Execute();
456 Объявляет — string PreviousParents = String.Join(",", MovingFile.Parents);
457 Объявляет — FilesResource.UpdateRequest MoveRequest = Service.Files.Update(new Google.Apis.Drive.v3.Data.File(), FileID);
458 Записывает в MoveRequest.Fields значение "id, parents"
459 Записывает в MoveRequest.AddParents значение DestinationFolderID
460 Записывает в MoveRequest.RemoveParents значение PreviousParents
461 Записывает в MovingFile значение MoveRequest.Execute()
```

<a id="sym-3726"></a>

## SearchFiles

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 468 · method

```
SearchFiles(string SearchQuery)
```

AST · строки 468–490

```
470 Объявляет — List<Google.Apis.Drive.v3.Data.File> FoundFiles = new List<Google.Apis.Drive.v3.Data.File>();
471 Объявляет — string PageToken = null;
472 Тело цикла — do
474   Объявляет — FilesResource.ListRequest ListRequest = Service.Files.List();
475   Записывает в ListRequest.Q значение SearchQuery
476   Записывает в ListRequest.Spaces значение "drive"
477   Записывает в ListRequest.Fields значение "nextPageToken, files(id, name, parents, mimeType, version)"
478   Записывает в ListRequest.PageToken значение PageToken
479   Записывает в ListRequest.SupportsTeamDrives значение true
480   Записывает в ListRequest.IncludeTeamDriveItems значение true
481   Объявляет — FileList PageResult = ListRequest.Execute();
482   Перебор — foreach (Google.Apis.Drive.v3.Data.File File in PageResult.Files)
484     Вызывает FoundFiles.Add(File)
486   Записывает в PageToken значение PageResult.NextPageToken
472 Условие продолжения — PageToken != null
489 Возвращает FoundFiles
```

<a id="sym-3727"></a>

## SearchFilesByName

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 495 · method

```
SearchFilesByName(string FileName)
```

AST · строки 495–498

```
497 Возвращает SearchFiles("name = '" + FileName + "'")
```

<a id="sym-3728"></a>

## SearchDrives

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 504 · method

```
SearchDrives(string SearchQuery)
```

AST · строки 504–519

```
506 Объявляет — List<Google.Apis.Drive.v3.Data.TeamDrive> FoundDrives = new List<Google.Apis.Drive.v3.Data.TeamDrive>();
507 Объявляет — string PageToken = null;
508 Тело цикла — do
510   Объявляет — TeamdrivesResource.ListRequest ListRequest = Service.Teamdrives.List();
511   Записывает в ListRequest.Q значение SearchQuery
512   Записывает в ListRequest.PageToken значение PageToken
513   Объявляет — TeamDriveList PageResult = ListRequest.Execute();
514   Вызывает FoundDrives.AddRange(PageResult.TeamDrives)
515   Записывает в PageToken значение PageResult.NextPageToken
508 Условие продолжения — PageToken != null
518 Возвращает FoundDrives
```

<a id="sym-3729"></a>

## SearchForDriveByName

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 524 · method

```
SearchForDriveByName(string DriveName)
```

AST · строки 524–530

```
528 Объявляет — List<Google.Apis.Drive.v3.Data.TeamDrive> AllDrives = SearchDrives("");
529 Возвращает AllDrives.Find(x => x.Name == DriveName)
```

<a id="sym-3730"></a>

## UploadFile

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 535 · method

```
UploadFile(FileInfo FileToUpload, string UploadedFileName, string DestinationFolderID, MIMETypes FileType)
```

AST · строки 535–568

```
537 Если FileToUpload == null || !FileToUpload.Exists
539   Вызывает Logger.LogWarning("Local file could not be uploaded to Google Drive as {UploadedFileName} because file does not exist!", UploadedFileName)
540   Возвращает string.Empty
543 Объявляет — DriveFolderWrapper OutputDriveFolder = GetNewFolderWrapper(DestinationFolderID);
544 Если !OutputDriveFolder.Exists
546   Вызывает Logger.LogWarning("Local file could not be uploaded to Google Drive because destination folder does not exist! Intended Drive folder ID: {DestinationFolderID}", DestinationFolderID)
547   Возвращает string.Empty
550 Объявляет — Google.Apis.Drive.v3.Data.File FileMetaData = new Google.Apis.Drive.v3.Data.File();
551 Записывает в FileMetaData.Name значение UploadedFileName
552 Записывает в FileMetaData.Parents значение new List<string> { DestinationFolderID }
554 Объявляет — FilesResource.CreateMediaUpload Request;
555 Область использования — using (FileStream Stream = new FileStream(FileToUpload.FullName, FileMode.Open))
557   Записывает в Request значение Service.Files.Create(FileMetaData, Stream, FileType.ToMimeString())
558   Записывает в Request.Fields значение "id"
559   Вызывает Request.Upload()
562 Если Request.ResponseBody == null
564   Вызывает Logger.LogWarning("Upload failed for {Arg0}!", FileToUpload.Name)
565   Возвращает string.Empty
567 Возвращает Request.ResponseBody.Id
```

<a id="sym-3731"></a>

## DriveFolderWrapper

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 597 · method

```
DriveFolderWrapper(DriveServiceHelper InServiceHelper, string ExistingFolderID)
```

Границы Ctags · строки 597–602

```
599 Записывает в ServiceHelper значение InServiceHelper
600 Записывает в FolderID значение ExistingFolderID
```

<a id="sym-3732"></a>

## DriveFolderWrapper

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 607 · method

```
DriveFolderWrapper(DriveServiceHelper InServiceHelper, string NewFolderName, string ParentFolderID)
```

Границы Ctags · строки 607–612

```
609 Записывает в ServiceHelper значение InServiceHelper
610 Записывает в FolderID значение ServiceHelper.CreateFolder(NewFolderName, ParentFolderID)
```

<a id="sym-3733"></a>

## CreateSubFolder

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 617 · method

```
CreateSubFolder(string FolderName)
```

AST · строки 617–620

```
619 Возвращает ServiceHelper.CreateFolder(FolderName, FolderID)
```

<a id="sym-3734"></a>

## Get

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 625 · method

```
Get()
```

AST · строки 625–628

```
627 Возвращает ServiceHelper.GetFile(FolderID, new string[] { "id", "name", "parents" })
```

<a id="sym-3735"></a>

## ContainsFileNamed

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 633 · method

```
ContainsFileNamed(string FileName)
```

AST · строки 633–644

```
635 Объявляет — List<Google.Apis.Drive.v3.Data.File> ContainedFiles = ListFiles();
636 Перебор — foreach (Google.Apis.Drive.v3.Data.File LocalFile in ContainedFiles)
638   Если LocalFile.Name == FileName
640     Возвращает true
643 Возвращает false
```

<a id="sym-3736"></a>

## ListFiles

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 649 · method

```
ListFiles()
```

AST · строки 649–652

```
651 Возвращает ServiceHelper.SearchFiles("'" + FolderID + "' in parents")
```

<a id="sym-3737"></a>

## UploadFile

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 657 · method

```
UploadFile(FileInfo FileToUpload, MIMETypes FileType)
```

AST · строки 657–660

```
659 Возвращает UploadFile(FileToUpload, FileToUpload.Name, FileType)
```

<a id="sym-3738"></a>

## UploadFile

Source/Programs/AutomationTool/AutomationUtils/GoogleDriveHelper.cs, строка 665 · method

```
UploadFile(FileInfo FileToUpload, string UploadedFileName, MIMETypes FileType)
```

AST · строки 665–668

```
667 Возвращает ServiceHelper.UploadFile(FileToUpload, UploadedFileName, FolderID, FileType)
```

<a id="sym-3739"></a>

## TryCheckQuotaSync

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 46 · method

```
TryCheckQuotaSync()
```

AST · строки 46–72

```
48 Объявляет — DateTime RequestStart = DateTime.Now;
49 Объявляет — TimeSpan DiffTime = RequestStart - QuotaTimeStart;
51 Операция — QuotaRequestCount++
52 Если DiffTime.TotalSeconds > MAX_QUERY_SECONDS
55   Записывает в QuotaTimeStart значение RequestStart
56   Записывает в QuotaRequestCount значение 1
59 Иначе
60   Если QuotaRequestCount > MAX_QUERY_COUNT
63     Объявляет — int RemainingMilliseconds = (101 * 1000) - (int)DiffTime.TotalMilliseconds;
64     Вызывает Console.Write(string.Format("Waiting on Google Sheets quota for {0} milliseconds...", RemainingMilliseconds))
65     Вызывает Thread.Sleep(RemainingMilliseconds)
66     Вызывает Console.WriteLine("Complete!")
67     Обновляет QuotaRequestCount операцией -= с MAX_QUERY_COUNT
71 Вызывает Console.WriteLine(string.Format("RequestCount: {0},  QuotaTime: {1}", QuotaRequestCount, (DateTime.Now - QuotaTimeStart).TotalSeconds))
```

<a id="sym-3740"></a>

## ColumnIndexToA1

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 77 · method

```
ColumnIndexToA1(int ColumnIndex)
```

AST · строки 77–90

```
79 Объявляет — string A1String = "";
80 Объявляет — int Base = 26;
81 Объявляет — int RemainingValue = ColumnIndex;
82 Цикл с условием — while (RemainingValue >= 0)
84   Объявляет — int RemainderDigit = RemainingValue % Base;
85   Записывает в A1String значение (char)(RemainderDigit + 65) + A1String
86   Записывает в RemainingValue значение (RemainingValue / Base) - 1
89 Возвращает A1String
```

<a id="sym-3741"></a>

## SpreadSheetWrapper

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 101 · method

```
SpreadSheetWrapper(string AppTitle, string SecretKeyPath, string CredentialPath, string InSpreadsheetID, EAuthTokenType TokenType = EAuthTokenType.UserToken)
```

Границы Ctags · строки 101–171

```
103 Объявляет — string[] Scopes = { SheetsService.Scope.Spreadsheets };
105 Если !File.Exists(SecretKeyPath)
107   Выбрасывает исключение — throw new FileNotFoundException($"Google auth credential file not found: {SecretKeyPath}");
112 Защищённый блок — try
114   Вызывает Console.Write("Using Google Auth Type: '{0}'\n", TokenType)
116   Выбор ветви — switch (TokenType)
117     Операция — { case EAuthTokenType.ServiceAccountToken: GoogleCredential ServiceAccount = GoogleCredential.FromFile(SecretKeyPath).CreateScoped(SheetsService.Scope.SpreadsheetsReadonly); // Create Google Sheets API service, using a Service Account token Service = new SheetsService(new BaseClientService.Initializer() { HttpClientInitializer = ServiceAccount, ApplicationName = AppTitle, }); break; case EAuthTokenType.UserToken: UserCredential UserAccount = null; using (var stream = new FileStream(SecretKeyPath, FileMode.Open, FileAccess.Read)) { Task<UserCredential> Tsk = GoogleWebAuthorizationBroker.AuthorizeAsync( GoogleClientSecrets.Load(stream).Secrets, Scopes, "user", CancellationToken.None, new FileDataStore(CredentialPath, true)); if (!Tsk.Wait(TimeSpan.FromMinutes(1))) { throw new TimeoutException("Google Sheets authorization timed out after 1 minute"); } UserAccount = Tsk.Result; // Create Google Sheets API service, using a User token Service = new SheetsService(new BaseClientService.Initializer() { HttpClientInitializer = UserAccount, ApplicationName = AppTitle, }); } break; default: throw new NotImplementedException($"Google Sheets authorization method {TokenType.ToString()} does not have an implementation."); }
158   Обработчик исключения — catch (System.Exception ex)
160     Вызывает Console.Write("Error: Failed to create Sheet.\r\n\r\nException={0}\r\n\r\nInnerException={1}", ex, ex.InnerException)
161     Выбрасывает исключение — throw ex.InnerException;
165 Записывает в SpreadsheetID значение InSpreadsheetID
167 Вызывает Refresh()
169 Записывает в UpdateSpreadsheetBatchRequest значение new BatchUpdateSpreadsheetRequest()
170 Записывает в UpdateValuesBatchRequest значение new BatchUpdateValuesRequest()
```

<a id="sym-3742"></a>

## Refresh

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 173 · method

```
Refresh()
```

AST · строки 173–177

```
175 Вызывает SheetsUtils.TryCheckQuotaSync()
176 Записывает в SourceSpreadsheet значение Service.Spreadsheets.Get(SpreadsheetID).Execute()
```

<a id="sym-3743"></a>

## GetSheet

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 180 · method

```
GetSheet(string Title)
```

AST · строки 180–190

```
182 Объявляет — SheetWrapper ResultSheet = GetSheetByName(Title);
184 Если ResultSheet == null
186   Записывает в ResultSheet значение AddSheet(Title)
189 Возвращает ResultSheet
```

<a id="sym-3744"></a>

## GetSheetByName

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 193 · method

```
GetSheetByName(string Title)
```

AST · строки 193–205

```
195 Вызывает Refresh()
197 Объявляет — Sheet Sheet = SourceSpreadsheet.Sheets.FirstOrDefault(S => S.Properties.Title == Title);
199 Если Sheet == null
201   Возвращает null
204 Возвращает new SheetWrapper(Service, SpreadsheetID, Sheet)
```

<a id="sym-3745"></a>

## SheetExists

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 208 · method

```
SheetExists(string Title)
```

AST · строки 208–214

```
210 Вызывает Refresh()
212 Объявляет — Sheet Sheet = SourceSpreadsheet.Sheets.FirstOrDefault(S => S.Properties.Title == Title);
213 Возвращает Sheet != null
```

<a id="sym-3746"></a>

## DeleteSheet

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 217 · method

```
DeleteSheet(string Title)
```

AST · строки 217–235

```
219 Вызывает Refresh()
221 Объявляет — Sheet Sheet = SourceSpreadsheet.Sheets.FirstOrDefault(S => S.Properties.Title == Title);
223 Если Sheet != null
225   Объявляет — Request Request = new Request();
226   Записывает в Request.DeleteSheet значение new DeleteSheetRequest()
227   Записывает в Request.DeleteSheet.SheetId значение Sheet.Properties.SheetId
228   Объявляет — BatchUpdateSpreadsheetRequest BatchRequest = new BatchUpdateSpreadsheetRequest();
230   Записывает в BatchRequest.Requests значение new List<Request> { Request }
232   Вызывает SheetsUtils.TryCheckQuotaSync()
233   Вызывает Service.Spreadsheets.BatchUpdate(BatchRequest, SpreadsheetID).Execute()
```

<a id="sym-3747"></a>

## AddSheet

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 238 · method

```
AddSheet(string Title, int Index = 0)
```

AST · строки 238–254

```
240 Объявляет — Request Request = new Request();
241 Записывает в Request.AddSheet значение new AddSheetRequest()
242 Записывает в Request.AddSheet.Properties значение new SheetProperties()
243 Записывает в Request.AddSheet.Properties.Title значение Title
244 Записывает в Request.AddSheet.Properties.Index значение Index
246 Объявляет — BatchUpdateSpreadsheetRequest BatchRequest = new BatchUpdateSpreadsheetRequest();
248 Записывает в BatchRequest.Requests значение new List<Request> { Request }
250 Вызывает SheetsUtils.TryCheckQuotaSync()
251 Вызывает Service.Spreadsheets.BatchUpdate(BatchRequest, SpreadsheetID).Execute()
253 Возвращает GetSheetByName(Title)
```

<a id="sym-3748"></a>

## AddSheetAtNextIndexAlphabetically

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 256 · method

```
AddSheetAtNextIndexAlphabetically(string Title, int StartIndex = 0)
```

AST · строки 256–272

```
258 Вызывает Refresh()
259 Объявляет — List<Sheet> Sheets = SourceSpreadsheet.Sheets.OrderBy(sheet => sheet.Properties.Index).ToList();
261 Объявляет — int SheetIndex = StartIndex;
262 Цикл с условием — while (SheetIndex < Sheets.Count)
264   Если string.Compare(Title, Sheets[SheetIndex].Properties.Title) < 0
266     Выходит из ближайшего цикла или switch — break;
268   Операция — SheetIndex++
271 Возвращает AddSheet(Title, SheetIndex)
```

<a id="sym-3749"></a>

## BatchAddSheet

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 277 · method

```
BatchAddSheet(string Title, int index = 0)
```

AST · строки 277–290

```
279 Объявляет — Request Request = new Request();
280 Записывает в Request.AddSheet значение new AddSheetRequest()
281 Записывает в Request.AddSheet.Properties значение new SheetProperties()
282 Записывает в Request.AddSheet.Properties.Title значение Title
283 Записывает в Request.AddSheet.Properties.Index значение index
285 Если UpdateSpreadsheetBatchRequest.Requests == null
287   Записывает в UpdateSpreadsheetBatchRequest.Requests значение new List<Request>()
289 Вызывает UpdateSpreadsheetBatchRequest.Requests.Add(Request)
```

<a id="sym-3750"></a>

## BatchAppendDimension

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 295 · method

```
BatchAppendDimension(SheetWrapper Sheet, int RowsOrColumnsToAppend = 1, ESheetsDimension Dimension = ESheetsDimension.ROWS)
```

AST · строки 295–317

```
297 Объявляет — Request Request = new Request();
298 Записывает в Request.AppendDimension значение new AppendDimensionRequest()
299 Записывает в Request.AppendDimension.SheetId значение Sheet.SheetID
300 Записывает в Request.AppendDimension.Length значение RowsOrColumnsToAppend
301 Записывает в Request.AppendDimension.Dimension значение Enum.GetName(typeof(ESheetsDimension), Dimension)
303 Если UpdateSpreadsheetBatchRequest.Requests == null
305   Записывает в UpdateSpreadsheetBatchRequest.Requests значение new List<Request>()
307 Вызывает UpdateSpreadsheetBatchRequest.Requests.Add(Request)
309 Если Dimension == ESheetsDimension.ROWS
311   Обновляет Sheet.Properties.GridProperties.RowCount операцией += с RowsOrColumnsToAppend
313 Иначе
313   Если Dimension == ESheetsDimension.COLUMNS
315     Обновляет Sheet.Properties.GridProperties.ColumnCount операцией += с RowsOrColumnsToAppend
```

<a id="sym-3751"></a>

## BatchInsertDimension

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 322 · method

```
BatchInsertDimension(SheetWrapper Sheet, int RowsOrColumnsToAppend = 1, int StartIndex = 0, ESheetsDimension Dimension = ESheetsDimension.ROWS, bool? bInheritFromBefore = null)
```

AST · строки 322–351

```
324 Объявляет — DimensionRange Range = new DimensionRange();
325 Записывает в Range.SheetId значение Sheet.SheetID
326 Записывает в Range.StartIndex значение StartIndex
327 Записывает в Range.EndIndex значение StartIndex + RowsOrColumnsToAppend
328 Записывает в Range.Dimension значение Enum.GetName(typeof(ESheetsDimension), Dimension)
331 Объявляет — Request Request = new Request();
332 Записывает в Request.InsertDimension значение new InsertDimensionRequest()
333 Записывает в Request.InsertDimension.Range значение Range
334 Записывает в Request.InsertDimension.InheritFromBefore значение bInheritFromBefore
336 Если UpdateSpreadsheetBatchRequest.Requests == null
338   Записывает в UpdateSpreadsheetBatchRequest.Requests значение new List<Request>()
340 Вызывает UpdateSpreadsheetBatchRequest.Requests.Add(Request)
343 Если Dimension == ESheetsDimension.ROWS
345   Обновляет Sheet.Properties.GridProperties.RowCount операцией += с RowsOrColumnsToAppend
347 Иначе
347   Если Dimension == ESheetsDimension.COLUMNS
349     Обновляет Sheet.Properties.GridProperties.ColumnCount операцией += с RowsOrColumnsToAppend
```

<a id="sym-3752"></a>

## BatchUpdateValueRange

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 356 · method

```
BatchUpdateValueRange(SheetWrapper Sheet, string A1Range, IList<IList<object>> Values, ESheetsDimension MajorDimensions = ESheetsDimension.ROWS)
```

AST · строки 356–370

```
358 Объявляет — string RefRange = string.Format("\'{0}\'!{1}", Sheet.Title, A1Range);
360 Объявляет — ValueRange EntryRange = new ValueRange();
361 Записывает в EntryRange.Range значение RefRange
362 Записывает в EntryRange.MajorDimension значение Enum.GetName(typeof(ESheetsDimension), MajorDimensions)
363 Записывает в EntryRange.Values значение Values
365 Если UpdateValuesBatchRequest.Data == null
367   Записывает в UpdateValuesBatchRequest.Data значение new List<ValueRange>()
369 Вызывает UpdateValuesBatchRequest.Data.Add(EntryRange)
```

<a id="sym-3753"></a>

## BatchUpdateCellValue

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 375 · method

```
BatchUpdateCellValue(SheetWrapper Sheet, string A1Cell, object Value)
```

AST · строки 375–378

```
377 Вызывает BatchUpdateValueRange(Sheet, A1Cell, new List<IList<object>> { new List<object> { Value } })
```

<a id="sym-3754"></a>

## FlushBatchRequests

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 384 · method

```
FlushBatchRequests()
```

AST · строки 384–388

```
386 Вызывает FlushSpreadsheetBatchRequest()
387 Вызывает FlushValuesBatchRequest()
```

<a id="sym-3755"></a>

## FlushSpreadsheetBatchRequest

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 393 · method

```
FlushSpreadsheetBatchRequest()
```

AST · строки 393–407

```
395 Если UpdateSpreadsheetBatchRequest.Requests == null || UpdateSpreadsheetBatchRequest.Requests.Count() < 1
397   Возвращает null
400 Записывает в UpdateSpreadsheetBatchRequest.IncludeSpreadsheetInResponse значение true
401 Вызывает SheetsUtils.TryCheckQuotaSync()
402 Объявляет — BatchUpdateSpreadsheetResponse Response = Service.Spreadsheets.BatchUpdate(UpdateSpreadsheetBatchRequest, SpreadsheetID).Execute();
403 Записывает в SourceSpreadsheet значение Response.UpdatedSpreadsheet
405 Записывает в UpdateSpreadsheetBatchRequest значение new BatchUpdateSpreadsheetRequest()
406 Возвращает Response
```

<a id="sym-3756"></a>

## FlushValuesBatchRequest

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 412 · method

```
FlushValuesBatchRequest(ESheetsValueInputOption ValueInputOption = ESheetsValueInputOption.USER_ENTERED)
```

AST · строки 412–424

```
414 Если UpdateValuesBatchRequest.Data == null || UpdateValuesBatchRequest.Data.Count() < 1
416   Возвращает null
418 Записывает в UpdateValuesBatchRequest.ValueInputOption значение Enum.GetName(typeof(ESheetsValueInputOption), ValueInputOption)
419 Вызывает SheetsUtils.TryCheckQuotaSync()
420 Объявляет — BatchUpdateValuesResponse Response = Service.Spreadsheets.Values.BatchUpdate(UpdateValuesBatchRequest, SpreadsheetID).Execute();
422 Записывает в UpdateValuesBatchRequest значение new BatchUpdateValuesRequest()
423 Возвращает Response
```

<a id="sym-3757"></a>

## SheetWrapper

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 460 · method

```
SheetWrapper(SheetsService InService, string InSpreadsheetID, Sheet InSheet)
```

Границы Ctags · строки 460–465

```
462 Записывает в Service значение InService
463 Записывает в SpreadsheetID значение InSpreadsheetID
464 Записывает в SourceSheet значение InSheet
```

<a id="sym-3758"></a>

## Refresh

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 467 · method

```
Refresh()
```

AST · строки 467–472

```
469 Вызывает SheetsUtils.TryCheckQuotaSync()
470 Объявляет — Spreadsheet Response = Service.Spreadsheets.Get(SpreadsheetID).Execute();
471 Записывает в SourceSheet значение Response.Sheets.FirstOrDefault(S => S.Properties.SheetId == SheetID)
```

<a id="sym-3759"></a>

## GetCellValues

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 475 · method

```
GetCellValues(string A1Range, SpreadsheetsResource.ValuesResource.GetRequest.MajorDimensionEnum MajorDimension = SpreadsheetsResource.ValuesResource.GetRequest.MajorDimensionEnum.ROWS)
```

AST · строки 475–487

```
477 Объявляет — string Range = A1Range;
478 Если !Range.Contains("!")
480   Записывает в Range значение string.Format("'{0}'!{1}", Title, Range)
482 Объявляет — SpreadsheetsResource.ValuesResource.GetRequest Request = Service.Spreadsheets.Values.Get(SpreadsheetID, Range);
483 Записывает в Request.MajorDimension значение MajorDimension
484 Вызывает SheetsUtils.TryCheckQuotaSync()
485 Объявляет — ValueRange Values = Request.Execute();
486 Возвращает Values.Values != null ? Values.Values : new List<IList<object>>()
```

<a id="sym-3760"></a>

## InsertRows

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 489 · method

```
InsertRows(int RowIndex, int RowCount)
```

AST · строки 489–516

```
496 Объявляет — DimensionRange Range = new DimensionRange();
497 Записывает в Range.SheetId значение SheetID
498 Записывает в Range.StartIndex значение RowIndex
499 Записывает в Range.EndIndex значение RowIndex + RowCount
500 Записывает в Range.Dimension значение "ROWS"
503 Объявляет — Request Request = new Request();
504 Записывает в Request.InsertDimension значение new InsertDimensionRequest()
505 Записывает в Request.InsertDimension.Range значение Range
506 Записывает в Request.InsertDimension.InheritFromBefore значение false
509 Объявляет — BatchUpdateSpreadsheetRequest BatchRequest = new BatchUpdateSpreadsheetRequest();
510 Записывает в BatchRequest.Requests значение new List<Request> { Request }
512 Вызывает SheetsUtils.TryCheckQuotaSync()
513 Вызывает Service.Spreadsheets.BatchUpdate(BatchRequest, SpreadsheetID).Execute()
515 Обновляет Properties.GridProperties.RowCount операцией += с RowCount
```

<a id="sym-3761"></a>

## AppendColumns

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 518 · method

```
AppendColumns(int ColumnCount)
```

AST · строки 518–538

```
525 Объявляет — Request Request = new Request();
526 Записывает в Request.AppendDimension значение new AppendDimensionRequest()
527 Записывает в Request.AppendDimension.Length значение ColumnCount
528 Записывает в Request.AppendDimension.Dimension значение "Columns"
531 Объявляет — BatchUpdateSpreadsheetRequest BatchRequest = new BatchUpdateSpreadsheetRequest();
532 Записывает в BatchRequest.Requests значение new List<Request> { Request }
534 Вызывает SheetsUtils.TryCheckQuotaSync()
535 Вызывает Service.Spreadsheets.BatchUpdate(BatchRequest, SpreadsheetID).Execute()
537 Обновляет Properties.GridProperties.ColumnCount операцией += с ColumnCount
```

<a id="sym-3762"></a>

## AppendRows

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 540 · method

```
AppendRows(int RowCount)
```

AST · строки 540–560

```
547 Объявляет — Request Request = new Request();
548 Записывает в Request.AppendDimension значение new AppendDimensionRequest()
549 Записывает в Request.AppendDimension.Length значение RowCount
550 Записывает в Request.AppendDimension.Dimension значение "Rows"
553 Объявляет — BatchUpdateSpreadsheetRequest BatchRequest = new BatchUpdateSpreadsheetRequest();
554 Записывает в BatchRequest.Requests значение new List<Request> { Request }
556 Вызывает SheetsUtils.TryCheckQuotaSync()
557 Вызывает Service.Spreadsheets.BatchUpdate(BatchRequest, SpreadsheetID).Execute()
559 Обновляет Properties.GridProperties.RowCount операцией += с RowCount
```

<a id="sym-3763"></a>

## SetRow

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 562 · method

```
SetRow(object[] Fields, string StartingCell = "A1")
```

AST · строки 562–577

```
564 Объявляет — String RefRange = string.Format("\'{0}\'!{1}", this.Title, StartingCell);
566 Объявляет — ValueRange EntryRange = new ValueRange();
567 Записывает в EntryRange.MajorDimension значение "ROWS"
568 Записывает в EntryRange.Values значение new List<IList<object>> { Fields }
569 Записывает в EntryRange.Range значение RefRange
571 Объявляет — BatchUpdateValuesRequest batchRequest = new BatchUpdateValuesRequest();
572 Записывает в batchRequest.ValueInputOption значение "RAW"
573 Записывает в batchRequest.Data значение new List<ValueRange> { EntryRange }
575 Вызывает SheetsUtils.TryCheckQuotaSync()
576 Вызывает Service.Spreadsheets.Values.BatchUpdate(batchRequest, SpreadsheetID).Execute()
```

<a id="sym-3764"></a>

## SetRow

Source/Programs/AutomationTool/AutomationUtils/GoogleSheetsHelper.cs, строка 579 · method

```
SetRow(List<IList<object>> Fields)
```

AST · строки 579–592

```
581 Объявляет — ValueRange EntryRange = new ValueRange();
582 Записывает в EntryRange.MajorDimension значение "ROWS"
583 Записывает в EntryRange.Values значение Fields
584 Записывает в EntryRange.Range значение "A1"
586 Объявляет — BatchUpdateValuesRequest batchRequest = new BatchUpdateValuesRequest();
587 Записывает в batchRequest.ValueInputOption значение "RAW"
588 Записывает в batchRequest.Data значение new List<ValueRange> { EntryRange }
590 Вызывает SheetsUtils.TryCheckQuotaSync()
591 Вызывает Service.Spreadsheets.Values.BatchUpdate(batchRequest, SpreadsheetID).Execute()
```

<a id="sym-3765"></a>

## HashEntry

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 36 · method

```
HashEntry(string InName, ContentHash InHash, string InMeta)
```

Границы Ctags · строки 36–41

```
38 Записывает в Name значение InName
39 Записывает в Hash значение InHash
40 Записывает в MetaData значение InMeta
```

<a id="sym-3766"></a>

## HashEntry

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 44 · method

```
HashEntry()
```

Границы Ctags · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-3767"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 49 · method

```
Equals(HashEntry RHS)
```

AST · строки 49–52

```
51 Возвращает Hash == RHS.Hash
```

<a id="sym-3768"></a>

## GetHashCode

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 54 · method

```
GetHashCode()
```

AST · строки 54–57

```
56 Возвращает Hash.GetHashCode()
```

<a id="sym-3769"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 59 · method

```
ToString()
```

AST · строки 59–62

```
61 Возвращает Hash.ToString()
```

<a id="sym-3770"></a>

## HashCollection

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 80 · method

```
HashCollection()
```

Границы Ctags · строки 80–83

```
82 Записывает в Hashes значение new HashSet<HashEntry>()
```

<a id="sym-3771"></a>

## AddFile

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 91 · method

```
AddFile(FileReference InPath, HashCollection.HashType HashType)
```

AST · строки 91–110

```
93 Объявляет — FileInfo Fi = new FileInfo(InPath.FullName);
95 Если !Fi.Exists
97   Возвращает false
100 Объявляет — string MetaData = string.Format("File={0} Size={1} LastWrite={2}", InPath, Fi.Length, Fi.LastWriteTimeUtc.ToString());
103 Объявляет — ContentHash Hash = HashType == HashCollection.HashType.MetaData ? ContentHash.SHA1(MetaData) : ContentHash.SHA1(InPath);
105 Объявляет — HashEntry Entry = new HashEntry(InPath.FullName, Hash, MetaData);
107 Вызывает Hashes.Add(Entry)
109 Возвращает true
```

<a id="sym-3772"></a>

## AddFiles

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 117 · method

```
AddFiles(IEnumerable<FileReference> Files, HashCollection.HashType HashType)
```

AST · строки 117–128

```
119 Перебор — foreach (FileReference File in Files)
121   Если !AddFile(File, HashType)
123     Возвращает false
127 Возвращает true
```

<a id="sym-3773"></a>

## Equals

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 135 · method

```
Equals(object obj)
```

AST · строки 135–145

```
137 Объявляет — HashCollection RHS = obj as HashCollection;
139 Если RHS == null
141   Возвращает false
144 Возвращает Hashes.SetEquals(RHS.Hashes)
```

<a id="sym-3774"></a>

## HasEntryForName

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 152 · method

```
HasEntryForName(string Name)
```

AST · строки 152–155

```
154 Возвращает Hashes.Where(E => E.Name == Name).Any()
```

<a id="sym-3775"></a>

## GetEntryForName

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 162 · method

```
GetEntryForName(string Input)
```

AST · строки 162–165

```
164 Возвращает Hashes.Where(E => E.Name == Input).FirstOrDefault()
```

<a id="sym-3776"></a>

## LogDifferences

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 171 · method

```
LogDifferences(HashCollection RHS)
```

AST · строки 171–188

```
173 Объявляет — ILogger Logger = Log.Logger;
174 Перебор — foreach (HashEntry Entry in Hashes)
176   Если !RHS.HasEntryForName(Entry.Name)
178     Вызывает Logger.LogInformation("RHS does not have an entry for {Name}", Entry.Name)
180   Иначе
180     Если !RHS.Hashes.Contains(Entry)
182       Объявляет — HashEntry RHSEntry = RHS.GetEntryForName(Entry.Name);
183       Вызывает Logger.LogInformation("RHS hash mismatch for {Name}", Entry.Name)
184       Вызывает Logger.LogInformation("LHS:\n\t{Hash}\n\t{Name}\n\t{MetaData}", Entry.Hash, Entry.Name, Entry.MetaData)
185       Вызывает Logger.LogInformation("RHS:\n\t{Hash}\n\t{Name}\n\t{MetaData}", RHSEntry.Hash, RHSEntry.Name, RHSEntry.MetaData)
```

<a id="sym-3777"></a>

## GetHashCode

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 194 · method

```
GetHashCode()
```

AST · строки 194–197

```
196 Возвращает EqualityComparer<HashSet<HashEntry>>.Default.GetHashCode(Hashes)
```

<a id="sym-3778"></a>

## CreateFromFile

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 204 · method

```
CreateFromFile(string InPath)
```

AST · строки 204–220

```
206 Защищённый блок — try
208   Область использования — using (FileStream stream = System.IO.File.OpenRead(InPath))
210     Объявляет — XmlSerializer Serializer = new XmlSerializer(typeof(HashCollection));
211     Возвращает Serializer.Deserialize(stream) as HashCollection
214   Обработчик исключения — catch (Exception Ex)
216     Вызывает Log.Logger.LogWarning(Ex, "Failed to load HashCollection from {InPath}. {Message}", InPath, Ex.Message)
219 Возвращает null
```

<a id="sym-3779"></a>

## SaveToFile

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 226 · method

```
SaveToFile(string OutPath)
```

AST · строки 226–252

```
228 Объявляет — XmlSerializer XS = new XmlSerializer(this.GetType());
232 Область использования — using (MemoryStream MS = new MemoryStream())
234   Объявляет — XmlWriterSettings Settings = new XmlWriterSettings();
235   Записывает в Settings.Indent значение true
236   Записывает в Settings.IndentChars значение ("\t")
237   Записывает в Settings.Encoding значение Encoding.UTF8
239   Область использования — using (XmlWriter Writer = XmlWriter.Create(MS, Settings))
241     Вызывает XS.Serialize(Writer, this)
244   Вызывает MS.Flush()
246   Объявляет — string String = Encoding.UTF8.GetString(MS.ToArray());
248   Вызывает Directory.CreateDirectory(Path.GetDirectoryName(OutPath))
250   Вызывает File.WriteAllText(OutPath, String)
```

<a id="sym-3780"></a>

## AddCsProjectInfo

Source/Programs/AutomationTool/AutomationUtils/HashCollection.cs, строка 267 · method

```
AddCsProjectInfo(this HashCollection Hasher, IDotnetProjectInfo Project, HashCollection.HashType HashType)
```

AST · строки 267–288

```
270 Объявляет — FileReference OutputFile;
271 Если !Project.TryGetOutputFile(out OutputFile)
273   Выбрасывает исключение — throw new Exception(String.Format("Unable to get output file for {0}", Project.ProjectPath));
275 Объявляет — FileReference DebugFile = OutputFile.ChangeExtension("pdb");
278 Объявляет — List<FileReference> DependentFiles = new List<FileReference> { Project.ProjectPath, OutputFile, DebugFile };
280 Вызывает DependentFiles.AddRange(Project.CompileReferences)
282 Если !Hasher.AddFiles(DependentFiles, HashType)
284   Возвращает false
287 Возвращает true
```

<a id="sym-3781"></a>

## HelpAttribute

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 34 · method

```
HelpAttribute(string Description)
```

Границы Ctags · строки 34–38

```
37 Записывает в IsParamHelp значение false
```

<a id="sym-3782"></a>

## HelpAttribute

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 45 · method

```
HelpAttribute(string ParamName, string Description)
```

Границы Ctags · строки 45–49

```
48 Записывает в IsParamHelp значение true
```

<a id="sym-3783"></a>

## HelpAttribute

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 55 · method

```
HelpAttribute(Type AdditionalType)
```

Границы Ctags · строки 55–59

```
57 Записывает в IsParamHelp значение false
58 Записывает в AdditionalHelp значение AdditionalType
```

<a id="sym-3784"></a>

## FormatDescription

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 61 · method

```
FormatDescription(string Name, string Description)
```

AST · строки 61–64

```
63 Возвращает String.Format("-{0} {1}", Name, Description)
```

<a id="sym-3785"></a>

## ParamHelpAttribute

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 90 · method

```
ParamHelpAttribute(string Description)
```

Границы Ctags · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-3786"></a>

## ParamHelpAttribute

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 94 · method

```
ParamHelpAttribute()
```

Границы Ctags · строки 94–97

```
95 Пустое тело функции.
```

<a id="sym-3787"></a>

## ParamHelpAttribute

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 99 · method

```
ParamHelpAttribute(string Name, string Description)
```

Границы Ctags · строки 99–114

```
101 Записывает в ParamName значение Name.TrimStart('-')
102 Объявляет — int EqualsInParamNameIndex = ParamName.IndexOf("=");
103 Если EqualsInParamNameIndex > 0
105   Записывает в ParamName значение ParamName.Substring(0, EqualsInParamNameIndex)
107 Записывает в _Action значение ParamAction.Store
108 Записывает в Required значение false
109 Записывает в ParamType значение typeof(string)
110 Записывает в DefaultValue значение null
111 Записывает в _Choices значение null
112 Записывает в MultiSelectSeparator значение null
113 Записывает в Deprecated значение false
```

<a id="sym-3788"></a>

## Help

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 270 · method

```
Help(Type Command)
```

AST · строки 270–276

```
272 Объявляет — string Description;
273 Объявляет — List<string> Params;
274 Вызывает GetTypeHelp(Command, out Description, out Params)
275 Вызывает LogHelp(Command, Description, Params)
```

<a id="sym-3789"></a>

## LogHelp

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 282 · method

```
LogHelp(Type Command)
```

AST · строки 282–288

```
284 Объявляет — string Description;
285 Объявляет — List<string> Params;
286 Вызывает GetTypeHelp(Command, out Description, out Params)
287 Вызывает LogHelp(Command, Description, Params)
```

<a id="sym-3790"></a>

## LogHelp

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 296 · method

```
LogHelp(Type Command, string Description, List<string> Params)
```

AST · строки 296–335

```
298 Объявляет — Dictionary<string, string> ParamDict = new Dictionary<string, string>(StringComparer.InvariantCultureIgnoreCase);
301 Перебор — foreach (var Param in Params)
304   Если !String.IsNullOrWhiteSpace(Param)
306     Объявляет — var ParamName = String.Empty;
307     Объявляет — var ParamDesc = String.Empty;
309     Объявляет — var SplitPoint = Param.IndexOf(' ');
310     Если SplitPoint > 0
313       Записывает в ParamName значение Param.Substring(0, SplitPoint)
314       Записывает в ParamDesc значение Param.Substring(SplitPoint + 1, Param.Length - (SplitPoint + 1))
317     Иначе
318       Записывает в ParamName значение Param
322     Если !ParamDict.ContainsKey(ParamName)
324       Вызывает ParamDict.Add(ParamName, ParamDesc)
327     Иначе
328       Вызывает Logger.LogWarning("Duplicated help parameter \"{ParamName}\"", ParamName)
333 Вызывает Logger.LogInformation("")
334 Вызывает HelpUtils.PrintHelp(String.Format("{0} Help:", Command.Name), Description, ParamDict.ToList())
```

<a id="sym-3791"></a>

## GetTypeHelp

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 343 · method

```
GetTypeHelp(Type ObjType, out string ObjectDescription, out List<string> Params)
```

AST · строки 343–389

```
345 Записывает в ObjectDescription значение String.Empty
346 Записывает в Params значение new List<string>()
348 Объявляет — var AllAttributes = ObjType.GetCustomAttributes(false);
349 Перебор — foreach (var CustomAttribute in AllAttributes)
351   Объявляет — HelpAttribute HelpAttribute = CustomAttribute as HelpAttribute;
352   Если HelpAttribute != null
354     Если HelpAttribute.IsParam
356       Вызывает Params.Add(HelpAttribute.Description)
358     Иначе
358       Если HelpAttribute.AdditionalHelp != null
360         Объявляет — string DummyDescription;
361         Объявляет — List<string> AdditionalParams;
362         Вызывает GetTypeHelp(HelpAttribute.AdditionalHelp, out DummyDescription, out AdditionalParams)
363         Вызывает Params.AddRange(AdditionalParams)
366       Иначе
367         Если !String.IsNullOrEmpty(ObjectDescription)
369           Обновляет ObjectDescription операцией += с Environment.NewLine
371         Обновляет ObjectDescription операцией += с HelpAttribute.Description
376 Объявляет — List<MemberInfo> AllMembers = GetAllMemebers(ObjType);
377 Перебор — foreach (MemberInfo Member in AllMembers)
379   Объявляет — var AllMemeberAtributes = Member.GetCustomAttributes(false);
380   Перебор — foreach (var CustomAttribute in AllMemeberAtributes)
382     Объявляет — HelpAttribute HelpAttribute = CustomAttribute as HelpAttribute;
383     Если HelpAttribute != null && HelpAttribute.IsParam
385       Вызывает Params.Add(HelpAttribute.Description)
```

<a id="sym-3792"></a>

## GetAllMemebers

Source/Programs/AutomationTool/AutomationUtils/HelpUtils.cs, строка 391 · method

```
GetAllMemebers(Type ObjType)
```

AST · строки 391–400

```
393 Объявляет — List<MemberInfo> Members = new List<MemberInfo>();
394 Цикл — for (; ObjType != null; ObjType = ObjType.BaseType)
396   Объявляет — MemberInfo[] ObjMembers = ObjType.GetMembers(BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance | BindingFlags.Static);
397   Вызывает Members.AddRange(ObjMembers)
399 Возвращает Members
```

<a id="sym-3793"></a>

## GetHordeSecretAsync

Source/Programs/AutomationTool/AutomationUtils/HordeUtils.cs, строка 32 · method

```
GetHordeSecretAsync(SecretId secretId, CancellationToken cancellationToken = default)
```

AST · строки 32–59

```
34 Объявляет — IReadOnlyDictionary<string, string>? secret;
35 Если !_cachedSecrets.TryGetValue(secretId, out secret)
37   Объявляет — IHordeClient hordeClient = ServiceProvider.GetRequiredService<IHordeClient>();
39   Объявляет — using HordeHttpClient hordeHttpClient = hordeClient.CreateHttpClient();
41   Объявляет — GetSecretResponse response;
42   Защищённый блок — try
44     Записывает в response значение await hordeHttpClient.GetSecretAsync(secretId)
46     Обработчик исключения — catch (HttpRequestException ex) when (ex.StatusCode == System.Net.HttpStatusCode.NotFound)
48       Выбрасывает исключение — throw new AutomationException(ex, $"Secret '{secretId}' was not found on {hordeClient.ServerUrl}");
50     Обработчик исключения — catch (HttpRequestException ex) when (ex.StatusCode == System.Net.HttpStatusCode.Forbidden)
52       Выбрасывает исключение — throw new AutomationException(ex, $"User does not have permissions to read '{secretId}' on {hordeClient.ServerUrl}");
55   Записывает в secret значение response.Data
56   Вызывает _cachedSecrets.TryAdd(secretId, secret)
58 Возвращает secret
```

<a id="sym-3794"></a>

## GetHordeSecretAsync

Source/Programs/AutomationTool/AutomationUtils/HordeUtils.cs, строка 68 · method

```
GetHordeSecretAsync(SecretId secretId, string propertyName, CancellationToken cancellationToken = default)
```

AST · строки 68–76

```
70 Объявляет — IReadOnlyDictionary<string, string> secrets = await GetHordeSecretAsync(secretId, cancellationToken);
71 Если !secrets.TryGetValue(propertyName, out string? propertyValue)
73   Выбрасывает исключение — throw new AutomationException("Secret '{secretId}' does not contain a value for '{propertyName}'");
75 Возвращает propertyValue
```

<a id="sym-3795"></a>

## AddHordeJobMetadata

Source/Programs/AutomationTool/AutomationUtils/HordeUtils.cs, строка 78 · method

```
AddHordeJobMetadata(JobId id, IEnumerable<string>? jobMetaData = null, Dictionary<string, List<string>>? stepMetaData = null, CancellationToken cancellationToken = default)
```

AST · строки 78–93

```
80 Объявляет — IHordeClient hordeClient = ServiceProvider.GetRequiredService<IHordeClient>();
82 Объявляет — using HordeHttpClient hordeHttpClient = hordeClient.CreateHttpClient();
84 Объявляет — bool bConnected = hordeHttpClient.CheckConnectionAsync(cancellationToken).Result;
86 Если !bConnected
88   Вызывает Logger.LogWarning("No connection to the Horde Server when tagging job metadata")
89   Завершает вызов без значения
92 Операция — await hordeHttpClient.PutJobMetadataAsync(id, jobMetaData, stepMetaData, cancellationToken)
```

<a id="sym-3796"></a>

## Initialize

Source/Programs/AutomationTool/AutomationUtils/HostPlatform.cs, строка 30 · method

```
Initialize()
```

AST · строки 30–39

```
32 Выбор ветви — switch (RuntimePlatform.Current)
33   Операция — { case RuntimePlatform.Type.Windows: return new WindowsHostPlatform(); case RuntimePlatform.Type.Mac: return new MacHostPlatform(); case RuntimePlatform.Type.Linux: return new LinuxHostPlatform(); }
38 Выбрасывает исключение — throw new Exception ("Unhandled runtime platform " + Environment.OSVersion.Platform);
```

<a id="sym-3797"></a>

## GetFrameworkMsbuildExe

Source/Programs/AutomationTool/AutomationUtils/HostPlatform.cs, строка 45 · method

```
GetFrameworkMsbuildExe()
```

Явное объявление · строки 45–45

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3798"></a>

## GetUnrealExePath

Source/Programs/AutomationTool/AutomationUtils/HostPlatform.cs, строка 57 · method

```
GetUnrealExePath(string UnrealExe)
```

Явное объявление · строки 57–57

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3799"></a>

## CreateProcess

Source/Programs/AutomationTool/AutomationUtils/HostPlatform.cs, строка 74 · method

```
CreateProcess(string AppName)
```

Явное объявление · строки 74–74

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3800"></a>

## SetupOptionsForRun

Source/Programs/AutomationTool/AutomationUtils/HostPlatform.cs, строка 82 · method

```
SetupOptionsForRun(ref string AppName, ref CommandUtils.ERunOptions Options, ref string CommandLine)
```

Явное объявление · строки 82–82

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3801"></a>

## SetConsoleCtrlHandler

Source/Programs/AutomationTool/AutomationUtils/HostPlatform.cs, строка 88 · method

```
SetConsoleCtrlHandler(ProcessManager.CtrlHandlerDelegate Handler)
```

Явное объявление · строки 88–88

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3802"></a>

## ImagePipelineBuilder

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 21 · method

```
ImagePipelineBuilder(string ImagePath)
```

Границы Ctags · строки 21–31

```
23 Защищённый блок — try
25   Записывает в image значение new MagickImage(ImagePath)
27   Обработчик исключения — catch (MagickException ex)
29     Вызывает Logger.LogError(ex, "Failed to create new MagickImage from {Path}", ImagePath)
```

<a id="sym-3803"></a>

## Dispose

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 34 · method

```
Dispose()
```

AST · строки 34–38

```
36 Вызывает image?.Dispose()
37 Записывает в image значение null
```

<a id="sym-3804"></a>

## Rotate

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 45 · method

```
Rotate(double degrees)
```

AST · строки 45–49

```
47 Вызывает image?.Rotate(degrees)
48 Возвращает this
```

<a id="sym-3805"></a>

## FlipVertically

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 55 · method

```
FlipVertically()
```

AST · строки 55–59

```
57 Вызывает image?.Flip()
58 Возвращает this
```

<a id="sym-3806"></a>

## FlipHorizontally

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 65 · method

```
FlipHorizontally()
```

AST · строки 65–69

```
67 Вызывает image?.Flop()
68 Возвращает this
```

<a id="sym-3807"></a>

## Scale

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 76 · method

```
Scale(float Scale)
```

AST · строки 76–92

```
78 Если image is null
80   Возвращает this
83 Защищённый блок — try
85   Вызывает image.Scale((uint)(image!.Width * Scale), (uint)(image!.Height * Scale))
87   Обработчик исключения — catch (MagickException ex)
89     Вызывает Logger.LogError(ex, "Exception encountered when trying to scale the image {Width}x{Height} by {Scale}", image.Width, image.Height, Scale)
91 Возвращает this
```

<a id="sym-3808"></a>

## CompressionLevel

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 99 · method

```
CompressionLevel(uint Quality)
```

AST · строки 99–107

```
101 Если image is not null
103   Записывает в image.Quality значение Quality
106 Возвращает this
```

<a id="sym-3809"></a>

## SaveAsJpeg

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 114 · method

```
SaveAsJpeg(string OutputPath)
```

AST · строки 114–123

```
116 Если image is null
118   Возвращает false
121 Записывает в image.Format значение MagickFormat.Jpeg
122 Возвращает Save(OutputPath)
```

<a id="sym-3810"></a>

## SaveAsPng

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 130 · method

```
SaveAsPng(string OutputPath)
```

AST · строки 130–139

```
132 Если image is null
134   Возвращает false
137 Записывает в image.Format значение MagickFormat.Png
138 Возвращает Save(OutputPath)
```

<a id="sym-3811"></a>

## Save

Source/Programs/AutomationTool/AutomationUtils/ImagePipelineBuilder.cs, строка 146 · method

```
Save(string OutputPath)
```

AST · строки 146–164

```
148 Если image is null
150   Возвращает false
153 Защищённый блок — try
155   Вызывает image.Write(OutputPath)
156   Возвращает true
158   Обработчик исключения — catch (MagickException ex)
160     Вызывает Logger.LogError(ex, "Failed to save image to {Path}", OutputPath)
163 Возвращает false
```

<a id="sym-3812"></a>

## ResaveImageAsJpgWithScaleAndQuality

Source/Programs/AutomationTool/AutomationUtils/ImageUtils.cs, строка 13 · method

```
ResaveImageAsJpgWithScaleAndQuality(string SrcImagePath, string DstImagePath, float Scale, int JpgQuality)
```

AST · строки 13–16

```
15 Вызывает ResaveImageScaleAndQuality(SrcImagePath, DstImagePath, MagickFormat.Jpeg, Scale, (uint)JpgQuality)
```

<a id="sym-3813"></a>

## ResaveImageAsPngWithScaleAndQuality

Source/Programs/AutomationTool/AutomationUtils/ImageUtils.cs, строка 21 · method

```
ResaveImageAsPngWithScaleAndQuality(string SrcImagePath, string DstImagePath, float Scale, int PngQuality)
```

AST · строки 21–24

```
23 Вызывает ResaveImageScaleAndQuality(SrcImagePath, DstImagePath, MagickFormat.Png, Scale, (uint)PngQuality)
```

<a id="sym-3814"></a>

## ResaveImageScaleAndQuality

Source/Programs/AutomationTool/AutomationUtils/ImageUtils.cs, строка 26 · method

```
ResaveImageScaleAndQuality(string SrcImagePath, string DstImagePath, MagickFormat Format, float Scale, uint Quality)
```

AST · строки 26–35

```
28 Область использования — using (MagickImage image = new MagickImage(SrcImagePath))
30   Записывает в image.Format значение Format
31   Записывает в image.Quality значение Quality
32   Вызывает image.Scale((uint)(image.Width * Scale), (uint)(image.Height * Scale))
33   Вызывает image.Write(DstImagePath)
```

<a id="sym-3815"></a>

## SetIASGloballyEnabled

Source/Programs/AutomationTool/AutomationUtils/IoStoreOnDemandUtils.cs, строка 11 · method

```
SetIASGloballyEnabled()
```

AST · строки 11–16

```
13 Записывает в IASSettings значение new IASSpecificSettings()
14 Записывает в IASSettings.Mode значение IASSpecificSettings.RuleMode.Default
15 Записывает в IASSettings.ApplyToStagingManifest значение true
```

<a id="sym-3816"></a>

## ReadFromCommandLine

Source/Programs/AutomationTool/AutomationUtils/IoStoreOnDemandUtils.cs, строка 18 · method

```
ReadFromCommandLine(BuildCommand Command)
```

AST · строки 18–37

```
20 Если Command.ParseParam("ApplyIoStoreOnDemand")
22   Обновляет IASSettings операцией ??= с new IASSpecificSettings()
23   Записывает в IASSettings.Mode значение IASSpecificSettings.RuleMode.Default
26 Если Command.ParseParam("CreateDefaultOnDemandPakRule")
28   Обновляет IASSettings операцией ??= с new IASSpecificSettings()
29   Записывает в IASSettings.Mode значение IASSpecificSettings.RuleMode.Default
32 Если Command.ParseParam("GenerateOnDemandPakForNonChunkedBuild")
34   Обновляет IASSettings операцией ??= с new IASSpecificSettings()
35   Записывает в IASSettings.ApplyToStagingManifest значение true
```

<a id="sym-3817"></a>

## IsIASEnabled

Source/Programs/AutomationTool/AutomationUtils/IoStoreOnDemandUtils.cs, строка 39 · method

```
IsIASEnabled()
```

AST · строки 39–42

```
41 Возвращает IASSettings != null && IASSettings.Mode != IASSpecificSettings.RuleMode.None
```

<a id="sym-3818"></a>

## ShouldCreateDefaultOnDemandPakRule

Source/Programs/AutomationTool/AutomationUtils/IoStoreOnDemandUtils.cs, строка 44 · method

```
ShouldCreateDefaultOnDemandPakRule()
```

AST · строки 44–47

```
46 Возвращает IASSettings != null && IASSettings.Mode == IASSpecificSettings.RuleMode.Default
```

<a id="sym-3819"></a>

## ShouldCreateAssetTypeOnDemandPakRule

Source/Programs/AutomationTool/AutomationUtils/IoStoreOnDemandUtils.cs, строка 49 · method

```
ShouldCreateAssetTypeOnDemandPakRule()
```

AST · строки 49–52

```
51 Возвращает IASSettings != null && IASSettings.Mode == IASSpecificSettings.RuleMode.AssetType
```

<a id="sym-3820"></a>

## GetEnabledAssetList

Source/Programs/AutomationTool/AutomationUtils/IoStoreOnDemandUtils.cs, строка 54 · method

```
GetEnabledAssetList()
```

AST · строки 54–64

```
56 Если IASSettings != null
58   Возвращает IASSettings.Assets
61 Иначе
62   Возвращает new Dictionary<string, List<string>>()
```

<a id="sym-3821"></a>

## ApplyRulesForStagingManifest

Source/Programs/AutomationTool/AutomationUtils/IoStoreOnDemandUtils.cs, строка 72 · method

```
ApplyRulesForStagingManifest()
```

AST · строки 72–75

```
74 Возвращает IASSettings != null && IASSettings.ApplyToStagingManifest
```

<a id="sym-3822"></a>

## GetFrameworkMsbuildExe

Source/Programs/AutomationTool/AutomationUtils/LinuxHostPlatform.cs, строка 16 · method

```
GetFrameworkMsbuildExe()
```

AST · строки 16–34

```
19 Если string.IsNullOrEmpty(CachedFrameworkMsbuildExe)
21   Объявляет — FileReference dotnet = FileReference.FromString(CommandUtils.WhichApp("dotnet"));
22   Если dotnet != null && FileReference.Exists(dotnet)
24     Вызывает Logger.LogInformation("Using {DotNet}", dotnet.FullName)
25     Записывает в CachedFrameworkMsbuildExe значение "dotnet msbuild"
28   Иначе
29     Выбрасывает исключение — throw new BuildException("Unable to find installation of dotnet.");
33 Возвращает CachedFrameworkMsbuildExe
```

<a id="sym-3823"></a>

## GetUnrealExePath

Source/Programs/AutomationTool/AutomationUtils/LinuxHostPlatform.cs, строка 41 · method

```
GetUnrealExePath(string UnrealExe)
```

AST · строки 41–62

```
43 Если Path.IsPathRooted(UnrealExe)
45   Возвращает CommandUtils.CombinePaths(UnrealExe)
48 Объявляет — int CmdExeIndex = UnrealExe.IndexOf("-Cmd.exe");
49 Если CmdExeIndex != -1
51   Записывает в UnrealExe значение UnrealExe.Substring (0, CmdExeIndex)
54 Иначе
55   Записывает в CmdExeIndex значение UnrealExe.IndexOf (".exe")
56   Если CmdExeIndex != -1
58     Записывает в UnrealExe значение UnrealExe.Substring (0, CmdExeIndex)
61 Возвращает CommandUtils.CombinePaths(CommandUtils.CmdEnv.LocalRoot, RelativeBinariesFolder, UnrealExe)
```

<a id="sym-3824"></a>

## CreateProcess

Source/Programs/AutomationTool/AutomationUtils/LinuxHostPlatform.cs, строка 75 · method

```
CreateProcess(string AppName)
```

AST · строки 75–79

```
77 Объявляет — Process NewProcess = new Process();
78 Возвращает NewProcess
```

<a id="sym-3825"></a>

## SetupOptionsForRun

Source/Programs/AutomationTool/AutomationUtils/LinuxHostPlatform.cs, строка 81 · method

```
SetupOptionsForRun(ref string AppName, ref CommandUtils.ERunOptions Options, ref string CommandLine)
```

AST · строки 81–109

```
83 Если AppName == "sh" || AppName == "codesign"
85   Обновляет Options операцией &= с ~CommandUtils.ERunOptions.AppMustExist
87 Если AppName.EndsWith(".exe") || ((AppName.Contains("/Binaries/Win64/") || AppName.Contains("/Binaries/Linux/")) && string.IsNullOrEmpty(Path.GetExtension(AppName)))
89   Если AppName.Contains("/Binaries/Win64/") || AppName.Contains("/Binaries/Linux/")
91     Записывает в AppName значение AppName.Replace("/Binaries/Win64/", "/Binaries/Linux/")
92     Записывает в AppName значение AppName.Replace("-cmd.exe", "")
93     Записывает в AppName значение AppName.Replace("-Cmd.exe", "")
94     Записывает в AppName значение AppName.Replace(".exe", "")
97   Иначе
97     Если AppName.Contains("UnrealBuildTool") || AppName.Contains("AutomationTool")
99       Обновляет Options операцией &= с ~CommandUtils.ERunOptions.AppMustExist
102     Иначе
104       Записывает в CommandLine значение "\"" + AppName + "\" " + (String.IsNullOrEmpty(CommandLine) ? "" : CommandLine)
105       Записывает в AppName значение "dotnet"
106       Обновляет Options операцией &= с ~CommandUtils.ERunOptions.AppMustExist
```

<a id="sym-3826"></a>

## SetConsoleCtrlHandler

Source/Programs/AutomationTool/AutomationUtils/LinuxHostPlatform.cs, строка 111 · method

```
SetConsoleCtrlHandler(ProcessManager.CtrlHandlerDelegate Handler)
```

AST · строки 111–114

```
112 Пустое тело функции.
```

<a id="sym-3827"></a>

## AddLogFileListener

Source/Programs/AutomationTool/AutomationUtils/LogUtils.cs, строка 40 · method

```
AddLogFileListener(DirectoryReference LogFolder, DirectoryReference FinalLogFolder)
```

AST · строки 40–64

```
42 Объявляет — int NumAttempts = 0;
43 Цикл — for (; ; )
45   Защищённый блок — try
47     Объявляет — string Name = (NumAttempts == 0) ? "Log.txt" : string.Format("Log_{0}.txt", NumAttempts + 1);
49     Объявляет — FileReference LogFileName = FileReference.Combine(LogFolder, Name);
50     Вызывает Log.AddFileWriterWithoutBackup("AutomationFileLogListener", LogFileName)
52     Записывает в LogUtils.LogFileName значение LogFileName
53     Записывает в LogUtils.FinalLogFileName значение FileReference.Combine(FinalLogFolder, Name)
54     Выходит из ближайшего цикла или switch — break;
56     Обработчик исключения — catch (Exception Ex)
58       Если NumAttempts++ >= 10
60         Выбрасывает исключение — throw new AutomationException(Ex, "Unable to create log file after {0} attempts.", NumAttempts);
```

<a id="sym-3828"></a>

## FormatException

Source/Programs/AutomationTool/AutomationUtils/LogUtils.cs, строка 71 · method

```
FormatException(Exception Ex)
```

AST · строки 71–79

```
73 Объявляет — var Message = String.Format("Exception in {0}: {1}{2}Stacktrace: {3}", Ex.Source, Ex.Message, Environment.NewLine, Ex.StackTrace);
74 Если Ex.InnerException != null
76   Обновляет Message операцией += с String.Format("InnerException in {0}: {1}{2}Stacktrace: {3}", Ex.InnerException.Source, Ex.InnerException.Message, Environment.NewLine, Ex.InnerException.StackTrace)
78 Возвращает Message
```

<a id="sym-3829"></a>

## GetUniqueLogName

Source/Programs/AutomationTool/AutomationUtils/LogUtils.cs, строка 86 · method

```
GetUniqueLogName(string Base)
```

AST · строки 86–125

```
88 Объявляет — const int MaxAttempts = 1000;
90 Объявляет — DateTime Now = DateTime.Now;
91 Объявляет — int Attempt = 0;
93 Объявляет — string LogFilename;
94 Цикл — for (;;)
96   Объявляет — var NowStr = Now.ToString("yyyy.MM.dd-HH.mm.ss");
98   Записывает в LogFilename значение String.Format("{0}-{1}.txt", Base, NowStr)
100   Если !File.Exists(LogFilename)
102     Защищённый блок — try
104       Вызывает Directory.CreateDirectory(Path.GetDirectoryName(LogFilename))
105       Область использования — using (FileStream Stream = File.Open(LogFilename, FileMode.CreateNew, FileAccess.Write, FileShare.None))
108       Выходит из ближайшего цикла или switch — break;
110       Обработчик исключения — catch (IOException)
115   Операция — ++Attempt
116   Если Attempt == MaxAttempts
118     Выбрасывает исключение — throw new AutomationException(String.Format("Failed to create logfile {0}.", LogFilename));
121   Записывает в Now значение Now.AddSeconds(1)
124 Возвращает LogFilename
```

<a id="sym-3830"></a>

## Commit

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 44 · method

```
Commit()
```

AST · строки 44–47

```
46 Записывает в IsCommitted значение true
```

<a id="sym-3831"></a>

## CommitRollbackTransaction

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 53 · method

```
CommitRollbackTransaction(System.Action InRollbackAction)
```

Границы Ctags · строки 53–56

```
55 Записывает в RollbackAction значение InRollbackAction
```

<a id="sym-3832"></a>

## Dispose

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 61 · method

```
Dispose()
```

AST · строки 61–67

```
63 Если !IsCommitted
65   Вызывает RollbackAction()
```

<a id="sym-3833"></a>

## GetUniqueStringRegistry

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 87 · method

```
GetUniqueStringRegistry()
```

AST · строки 87–94

```
89 Если StringRegistry == null
91   Записывает в StringRegistry значение new UniqueStringRegistry()
93 Возвращает StringRegistry
```

<a id="sym-3834"></a>

## MCPPlatform

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 96 · method

```
MCPPlatform(string Name)
```

Границы Ctags · строки 96–99

```
98 Записывает в Id значение GetUniqueStringRegistry().FindOrAddByName(Name)
```

<a id="sym-3835"></a>

## MCPPlatform

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 101 · method

```
MCPPlatform(int InId)
```

Границы Ctags · строки 101–104

```
103 Записывает в Id значение InId
```

<a id="sym-3836"></a>

## FindOrAddByName

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 106 · method

```
FindOrAddByName(string Name)
```

AST · строки 106–109

```
108 Возвращает new MCPPlatform(GetUniqueStringRegistry().FindOrAddByName(Name))
```

<a id="sym-3837"></a>

## operator ==

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 117 · method

```
operator ==(MCPPlatform A, MCPPlatform B)
```

Границы Ctags · строки 117–120

```
119 Возвращает A.Id == B.Id
```

<a id="sym-3838"></a>

## operator !=

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 128 · method

```
operator !=(MCPPlatform A, MCPPlatform B)
```

Границы Ctags · строки 128–131

```
130 Возвращает A.Id != B.Id
```

<a id="sym-3839"></a>

## GetHashCode

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 152 · method

```
GetHashCode()
```

AST · строки 152–155

```
154 Возвращает Id
```

<a id="sym-3840"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 163 · method

```
ToString()
```

AST · строки 163–166

```
165 Возвращает GetUniqueStringRegistry().GetStringForId(Id)
```

<a id="sym-3841"></a>

## TryParse

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 174 · method

```
TryParse(string Name, out MCPPlatform Platform)
```

AST · строки 174–183

```
176 Если GetUniqueStringRegistry().HasString(Name)
178   Записывает в Platform.Id значение GetUniqueStringRegistry().FindOrAddByName(Name)
179   Возвращает true
181 Записывает в Platform.Id значение -1
182 Возвращает false
```

<a id="sym-3842"></a>

## Parse

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 190 · method

```
Parse(string Name)
```

AST · строки 190–199

```
192 Если GetUniqueStringRegistry().HasString(Name)
194   Возвращает new MCPPlatform(Name)
197 Выбрасывает исключение — throw new BuildException(string.Format("The platform name {0} is not a valid platform name. Valid names are ({1})", Name, string.Join(",", GetUniqueStringRegistry().GetStringNames())));
```

<a id="sym-3843"></a>

## GetValidPlatforms

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 205 · method

```
GetValidPlatforms()
```

AST · строки 205–208

```
207 Возвращает Array.ConvertAll(GetUniqueStringRegistry().GetStringIds(), x => new MCPPlatform(x))
```

<a id="sym-3844"></a>

## GetValidPlatformNames

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 214 · method

```
GetValidPlatformNames()
```

AST · строки 214–217

```
216 Возвращает GetUniqueStringRegistry().GetStringNames()
```

<a id="sym-3845"></a>

## CanConvertFrom

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 284 · method

```
CanConvertFrom(ITypeDescriptorContext context, Type sourceType)
```

AST · строки 284–290

```
286 Если sourceType == typeof(string)
287   Возвращает true
289 Возвращает base.CanConvertFrom(context, sourceType)
```

<a id="sym-3846"></a>

## CanConvertTo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 292 · method

```
CanConvertTo(ITypeDescriptorContext context, Type destinationType)
```

AST · строки 292–298

```
294 Если destinationType == typeof(string)
295   Возвращает true
297 Возвращает base.CanConvertTo(context, destinationType)
```

<a id="sym-3847"></a>

## ConvertFrom

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 300 · method

```
ConvertFrom(ITypeDescriptorContext context, CultureInfo culture, object value)
```

AST · строки 300–307

```
302 Если value.GetType() == typeof(string)
304   Возвращает MCPPlatform.Parse((string)value)
306 Возвращает base.ConvertFrom(context, culture, value)
```

<a id="sym-3848"></a>

## ConvertTo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 309 · method

```
ConvertTo(ITypeDescriptorContext context, CultureInfo culture, object value, Type destinationType)
```

AST · строки 309–317

```
311 Если destinationType == typeof(string)
313   Объявляет — MCPPlatform Platform = (MCPPlatform)value;
314   Возвращает Platform.ToString()
316 Возвращает base.ConvertTo(context, culture, value, destinationType)
```

<a id="sym-3849"></a>

## ToMCPPlatform

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 417 · method

```
ToMCPPlatform(UnrealTargetPlatform TargetPlatform)
```

AST · строки 417–428

```
419 Если TargetPlatform == UnrealTargetPlatform.Win64
421   Возвращает MCPPlatform.Windows
423 Иначе
423   Если MCPPlatform.TryParse(TargetPlatform.ToString(), out MCPPlatform Platform)
425     Возвращает Platform
427 Выбрасывает исключение — throw new AutomationException("Platform {0} is not properly supported by the MCP backend yet", TargetPlatform);
```

<a id="sym-3850"></a>

## FromMCPPlatform

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 433 · method

```
FromMCPPlatform(MCPPlatform TargetPlatform)
```

AST · строки 433–444

```
435 Если TargetPlatform == MCPPlatform.Windows
437   Возвращает UnrealTargetPlatform.Win64
439 Иначе
439   Если UnrealTargetPlatform.TryParse(TargetPlatform.ToString(), out UnrealTargetPlatform ReturnValue)
441     Возвращает ReturnValue
443 Выбрасывает исключение — throw new AutomationException("Platform {0} is not properly supported by the MCP backend yet", TargetPlatform);
```

<a id="sym-3851"></a>

## GetBuildRootPath

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 450 · method

```
GetBuildRootPath()
```

AST · строки 450–455

```
452 Возвращает CommandUtils.P4Enabled && CommandUtils.AllowSubmit ? CommandUtils.RootBuildStorageDirectory() : CommandUtils.CombinePaths(CommandUtils.CmdEnv.LocalRoot, "LocalBuilds")
```

<a id="sym-3852"></a>

## BuildPatchToolStagingInfo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 467 · method

```
BuildPatchToolStagingInfo(BuildCommand InOwnerCommand, string InAppName, string InMcpConfigKey, int InAppID, string InBuildVersion, MCPPlatform platform, string stagingDirRelativePath)
```

Границы Ctags · строки 467–481

```
469 Записывает в OwnerCommand значение InOwnerCommand
470 Записывает в AppName значение InAppName
471 Записывает в _ManifestFilename значение null
472 Записывает в McpConfigKey значение InMcpConfigKey
473 Записывает в AppID значение InAppID
474 Записывает в BuildVersion значение InBuildVersion
475 Записывает в Platform значение platform
476 Объявляет — string BuildRootPath = GetBuildRootPath();
477 Записывает в StagingDir значение CommandUtils.CombinePaths(BuildRootPath, stagingDirRelativePath, BuildVersion, Platform.ToString())
478 Записывает в CloudDirRelativePath значение CommandUtils.CombinePaths(stagingDirRelativePath, "CloudDir")
479 Записывает в CloudDir значение CommandUtils.CombinePaths(BuildRootPath, CloudDirRelativePath)
480 Записывает в Metadata значение null
```

<a id="sym-3853"></a>

## BuildPatchToolStagingInfo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 486 · method

```
BuildPatchToolStagingInfo(BuildCommand InOwnerCommand, string InAppName, string InMcpConfigKey, int InAppID, string InBuildVersion, UnrealTargetPlatform InPlatform, string StagingDirRelativePath, string StagingDirSuffix, string InManifestFilename)
```

Границы Ctags · строки 486–489

```
488 Пустое тело функции.
```

<a id="sym-3854"></a>

## BuildPatchToolStagingInfo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 503 · method

```
BuildPatchToolStagingInfo(BuildCommand InOwnerCommand, string InAppName, string InMcpConfigKey, int InAppID, string InBuildVersion, MCPPlatform InPlatform, string StagingDirRelativePath, string StagingDirSuffix, string InManifestFilename)
```

Границы Ctags · строки 503–518

```
505 Записывает в OwnerCommand значение InOwnerCommand
506 Записывает в AppName значение InAppName
507 Записывает в McpConfigKey значение InMcpConfigKey
508 Записывает в AppID значение InAppID
509 Записывает в BuildVersion значение InBuildVersion
510 Записывает в Platform значение InPlatform
511 Записывает в _ManifestFilename значение InManifestFilename
513 Объявляет — string BuildRootPath = GetBuildRootPath();
514 Записывает в StagingDir значение CommandUtils.CombinePaths(BuildRootPath, StagingDirRelativePath, BuildVersion, StagingDirSuffix)
515 Записывает в CloudDirRelativePath значение CommandUtils.CombinePaths(StagingDirRelativePath, "CloudDir")
516 Записывает в CloudDir значение CommandUtils.CombinePaths(BuildRootPath, CloudDirRelativePath)
517 Записывает в Metadata значение null
```

<a id="sym-3855"></a>

## BuildPatchToolStagingInfo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 523 · method

```
BuildPatchToolStagingInfo(BuildCommand InOwnerCommand, string InAppName, int InAppID, string InBuildVersion, MCPPlatform InPlatform, string InCloudDir)
```

Границы Ctags · строки 523–532

```
525 Записывает в OwnerCommand значение InOwnerCommand
526 Записывает в AppName значение InAppName
527 Записывает в AppID значение InAppID
528 Записывает в BuildVersion значение InBuildVersion
529 Записывает в Platform значение InPlatform
530 Записывает в CloudDir значение InCloudDir
531 Записывает в Metadata значение null
```

<a id="sym-3856"></a>

## BuildPatchToolStagingInfo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 537 · method

```
BuildPatchToolStagingInfo(BuildCommand InOwnerCommand, string InAppName, int InAppID, string InBuildVersion, MCPPlatform InPlatform, DirectoryReference InStagingDir, DirectoryReference InCloudDir, string InManifestFilename = null)
```

Границы Ctags · строки 537–563

```
539 Записывает в OwnerCommand значение InOwnerCommand
540 Записывает в AppName значение InAppName
541 Записывает в AppID значение InAppID
542 Записывает в BuildVersion значение InBuildVersion
543 Записывает в Platform значение InPlatform
544 Записывает в Metadata значение null
545 Если InStagingDir != null
547   Записывает в StagingDir значение InStagingDir.FullName
549 Если InCloudDir != null
551   Объявляет — DirectoryReference BuildRootDir = new DirectoryReference(GetBuildRootPath());
552   Если !InCloudDir.IsUnderDirectory(BuildRootDir)
554     Выбрасывает исключение — throw new AutomationException("Cloud directory must be under build root path ({0})", BuildRootDir.FullName);
556   Записывает в CloudDir значение InCloudDir.FullName
557   Записывает в CloudDirRelativePath значение InCloudDir.MakeRelativeTo(BuildRootDir).Replace('\\', '/')
559 Если !string.IsNullOrEmpty(InManifestFilename)
561   Записывает в _ManifestFilename значение InManifestFilename
```

<a id="sym-3857"></a>

## WithMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 572 · method

```
WithMetadata(string Key, string Value, bool bClobber = true)
```

AST · строки 572–576

```
574 Объявляет — BuildMetadataBase NewMeta = BuildInfoPublisherBase.Get().CreateBuildMetadata(string.Format(@"{{""{0}"":""{1}""}}", Key, Value));
575 Возвращает WithMetadata(NewMeta, bClobber)
```

<a id="sym-3858"></a>

## WithMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 584 · method

```
WithMetadata(BuildMetadataBase NewMetadata, bool bClobber = true)
```

AST · строки 584–595

```
586 Если Metadata != null
588   Вызывает Metadata.MergeWith(NewMetadata, bClobber)
591 Иначе
592   Записывает в Metadata значение NewMetadata
594 Возвращает this
```

<a id="sym-3859"></a>

## RetrieveManifestFilename

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 605 · method

```
RetrieveManifestFilename(string McpConfigName, bool bForce = false)
```

AST · строки 605–619

```
607 Если bForce || string.IsNullOrEmpty(_ManifestFilename)
609   Объявляет — BuildInfoPublisherBase BI = BuildInfoPublisherBase.Get();
610   Объявляет — string ManifestUrl = BI.GetBuildManifestUrl(this, McpConfigName);
611   Если string.IsNullOrEmpty(ManifestUrl)
613     Выбрасывает исключение — throw new AutomationException("Could not determine manifest Url for {0} version {1} from {2} environment.", this.AppName, this.BuildVersion, McpConfigName);
615   Записывает в _ManifestFilename значение ManifestUrl.Split(new char[] { '/', '\\' }).Last()
618 Возвращает _ManifestFilename
```

<a id="sym-3860"></a>

## RetrieveBuildMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 627 · method

```
RetrieveBuildMetadata(string McpConfigName = null, bool bClobber = false)
```

AST · строки 627–631

```
629 Объявляет — BuildInfoPublisherBase BI = BuildInfoPublisherBase.Get();
630 Возвращает BI.GetBuildMetaData(this, McpConfigName ?? McpConfigKey, bClobber)
```

<a id="sym-3861"></a>

## FileExists

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 687 · method

```
FileExists(string Filename)
```

Комментарий исходника

```
<summary>
Check a file exists in Perforce.
</summary>
<param name="Filename">Filename to check.</param>
<returns>True if the file exists in P4.</returns>
```

<a id="sym-3862"></a>

## PrintToFile

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 695 · method

```
PrintToFile(string DepotPath, string Filename)
```

Комментарий исходника

```
<summary>
Gets the contents of a particular file in the depot and writes it to a local file without syncing it.
</summary>
<param name="DepotPath">Depot path to the file (with revision/range if necessary).</param>
<param name="Filename">Output file to write to.</param>
<returns>True if successful.</returns>
```

<a id="sym-3863"></a>

## GetLatestChange

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 703 · method

```
GetLatestChange(string Filename, out int ChangeList)
```

Комментарий исходника

```
<summary>
Retrieve the latest CL number for the given file.
</summary>
<param name="Filename">The filename for the file to check.</param>
<param name="ChangeList">Receives the CL number.</param>
<returns>True if the file exists and ChangeList was set.</returns>
```

<a id="sym-3864"></a>

## PatchGenerationOptions

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 713 · method

```
PatchGenerationOptions()
```

Границы Ctags · строки 713–718

```
715 Записывает в DataAgeThreshold значение DEFAULT_DATA_AGE_THRESHOLD
716 Записывает в ChunkWindowSize значение 1048576
717 Записывает в ResaveKnownChunks значение false
```

<a id="sym-3865"></a>

## UploadBinaryOptions

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 836 · method

```
UploadBinaryOptions()
```

Границы Ctags · строки 836–840

```
838 Записывает в DataAgeThreshold значение DEFAULT_DATA_AGE_THRESHOLD
839 Записывает в ChunkWindowSize значение 1048576
```

<a id="sym-3866"></a>

## LabelBinaryOptions

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 964 · method

```
LabelBinaryOptions()
```

Границы Ctags · строки 964–966

```
965 Пустое тело функции.
```

<a id="sym-3867"></a>

## BinaryDeltaOptimizeOptions

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1013 · method

```
BinaryDeltaOptimizeOptions()
```

Границы Ctags · строки 1013–1015

```
1014 Пустое тело функции.
```

<a id="sym-3868"></a>

## ListBinariesOptions

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1063 · method

```
ListBinariesOptions()
```

Границы Ctags · строки 1063–1065

```
1064 Пустое тело функции.
```

<a id="sym-3869"></a>

## ListBinariesOutput

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1111 · method

```
ListBinariesOutput()
```

Границы Ctags · строки 1111–1112

```
1112 Пустое тело функции.
```

<a id="sym-3870"></a>

## ConvertToOutputBinary

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1158 · method

```
ConvertToOutputBinary()
```

AST · строки 1158–1185

```
1160 Объявляет — ListBinariesOutput.ListBinariesOutputBinary Result = new ListBinariesOutput.ListBinariesOutputBinary();
1161 Записывает в Result.Labels значение new List<ListBinariesOutput.ListBinariesOutputBinary.ListBinariesOutputLabel>()
1162 Перебор — foreach (ListBinariesOutputLabelJsonFormat Label in Labels)
1164   Объявляет — ListBinariesOutput.ListBinariesOutputBinary.ListBinariesOutputLabel NewLabel = new ListBinariesOutput.ListBinariesOutputBinary.ListBinariesOutputLabel();
1165   Если MCPPlatform.TryParse(Label.Platform, out NewLabel.Platform) == false
1168     Вызывает Logger.LogWarning("Unable to resolve MCP platform for Label {Arg0} platform string is {Arg1}", Label.LabelName, Label.Platform)
1169     Переходит к следующей итерации — continue;
1171   Записывает в NewLabel.LabelName значение Label.LabelName
1172   Вызывает Result.Labels.Add(NewLabel)
1175 Записывает в Result.ArtifactId значение ArtifactId
1176 Записывает в Result.BuildVersion значение BuildVersion
1177 Записывает в Result.Created значение Created
1178 Записывает в Result.Updated значение Updated
1179 Записывает в Result.ManifestHash значение ManifestHash
1180 Записывает в Result.Rvn значение Rvn
1181 Записывает в Result.ManifestLocation значение ManifestLocation
1182 Записывает в Result.IsResuable значение IsResuable
1184 Возвращает Result
```

<a id="sym-3871"></a>

## CopyBinaryOptions

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1191 · method

```
CopyBinaryOptions()
```

Границы Ctags · строки 1191–1193

```
1192 Пустое тело функции.
```

<a id="sym-3872"></a>

## BuildPatchToolException

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1247 · method

```
BuildPatchToolException(string StdOutLogFileName, AutomationTool.AutomationException Exception)
```

Границы Ctags · строки 1247–1281

```
1249 Записывает в ResolvedErrorCode значение BPTErrorCode.Success
1250 Записывает в LogFileLines значение null
1252 Вызывает Logger.LogInformation("Parsing log for build patch tool exception")
1253 Если File.Exists(StdOutLogFileName)
1255   Записывает в LogFileLines значение CommandUtils.ReadAllLines(StdOutLogFileName)
1256   Объявляет — System.Text.RegularExpressions.Regex ErrorCodeRegex = new System.Text.RegularExpressions.Regex(@".*errors\.com\.epicgames\.artifact\.(?<errorCode>[A-Za-z_]*);");
1258   Перебор — foreach (string Line in LogFileLines)
1260     Объявляет — System.Text.RegularExpressions.Match Match = ErrorCodeRegex.Match(Line);
1261     Если Match.Success
1265       Если ResolvedErrorCode == BPTErrorCode.Success
1267         Записывает в ResolvedErrorCode значение BPTErrorCode.Unknown
1269       Объявляет — string ErrorCodeString = Match.Groups[@"errorCode"].Value;
1270       Вызывает Logger.LogInformation("Found match for build patch tool exception \"{ErrorCodeString}\"", ErrorCodeString)
1271       Если string.IsNullOrEmpty(ErrorCodeString) == false
1273         Если Enum.TryParse<BPTErrorCode>(ErrorCodeString, true, out ResolvedErrorCode)
1275           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-3873"></a>

## DumpLogFile

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1283 · method

```
DumpLogFile()
```

AST · строки 1283–1291

```
1285 Вызывает Log.WriteLine(LogEventType.Console, "Dumping log file from last exception {0}", ToString())
1287 Перебор — foreach (string LogFileLine in LogFileLines)
1289   Вызывает Log.WriteLine(LogEventType.Console, LogFileLine)
```

<a id="sym-3874"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1292 · method

```
ToString()
```

AST · строки 1292–1295

```
1294 Возвращает string.Format("{0}, ResolvedErrorCode: {1}", base.ToString(), ResolvedErrorCode.ToString())
```

<a id="sym-3875"></a>

## CompactifyOptions

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1310 · method

```
CompactifyOptions()
```

Границы Ctags · строки 1310–1313

```
1312 Записывает в DataAgeThreshold значение DEFAULT_DATA_AGE_THRESHOLD
```

<a id="sym-3876"></a>

## Get

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1733 · method

```
Get()
```

AST · строки 1733–1756

```
1735 Если Handler == null
1737   Объявляет — Assembly[] LoadedAssemblies = AppDomain.CurrentDomain.GetAssemblies();
1738   Перебор — foreach (Assembly Dll in LoadedAssemblies)
1740     Объявляет — Type[] AllTypes = Dll.SafeGetLoadedTypes();
1741     Перебор — foreach (Type PotentialConfigType in AllTypes)
1743       Если PotentialConfigType != typeof(BuildPatchToolBase) && typeof(BuildPatchToolBase).IsAssignableFrom(PotentialConfigType)
1745         Записывает в Handler значение Activator.CreateInstance(PotentialConfigType) as BuildPatchToolBase
1746         Выходит из ближайшего цикла или switch — break;
1750   Если Handler == null
1752     Выбрасывает исключение — throw new AutomationException("Attempt to use BuildPatchToolBase.Get() and it doesn't appear that there are any modules that implement this class.");
1755 Возвращает Handler
```

<a id="sym-3877"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1759 · method

```
Execute(ManifestMetadataOptions Opts, out ManifestMetadataOutput Output, ToolVersion Version = ToolVersion.Live)
```

Явное объявление · строки 1759–1759

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3878"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1767 · method

```
Execute(PatchGenerationOptions Opts, ToolVersion Version = ToolVersion.Live, bool bAllowManifestClobbering = false)
```

Явное объявление · строки 1767–1767

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3879"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1775 · method

```
Execute(UploadBinaryOptions Opts, ToolVersion Version = ToolVersion.Online_Live)
```

Явное объявление · строки 1775–1775

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3880"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1784 · method

```
Execute(ListBinariesOptions Opts, out ListBinariesOutput Output, ToolVersion Version = ToolVersion.Online_Live)
```

Явное объявление · строки 1784–1784

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3881"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1791 · method

```
Execute(LabelBinaryOptions Opts, ToolVersion Version = ToolVersion.Online_Live)
```

Явное объявление · строки 1791–1791

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3882"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1798 · method

```
Execute(CopyBinaryOptions Opts, ToolVersion Version = ToolVersion.Online_Live)
```

Явное объявление · строки 1798–1798

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3883"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1805 · method

```
Execute(BinaryDeltaOptimizeOptions Opts, ToolVersion Version = ToolVersion.Online_Live)
```

Явное объявление · строки 1805–1805

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3884"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1812 · method

```
Execute(CompactifyOptions Opts, ToolVersion Version = ToolVersion.Live)
```

Явное объявление · строки 1812–1812

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3885"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1819 · method

```
Execute(DataEnumerationOptions Opts, ToolVersion Version = ToolVersion.Live)
```

Явное объявление · строки 1819–1819

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3886"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1826 · method

```
Execute(ManifestMergeOptions Opts, ToolVersion Version = ToolVersion.Live)
```

Явное объявление · строки 1826–1826

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3887"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1834 · method

```
Execute(ManifestDiffOptions Opts, out ManifestDiffOutput Output, ToolVersion Version = ToolVersion.Live)
```

Явное объявление · строки 1834–1834

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3888"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1842 · method

```
Execute(BinaryDiffOptions Opts, out ManifestDiffOutput Output, ToolVersion Version = ToolVersion.Live)
```

Явное объявление · строки 1842–1842

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3889"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1849 · method

```
Execute(AutomationTestsOptions Opts, ToolVersion Version = ToolVersion.Live)
```

Явное объявление · строки 1849–1849

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3890"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1857 · method

```
Execute(PackageChunksOptions Opts, out PackageChunksOutput Output, ToolVersion Version = ToolVersion.Live)
```

Явное объявление · строки 1857–1857

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3891"></a>

## Execute

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1864 · method

```
Execute(ChunkDeltaOptimiseOptions Opts, ToolVersion Version = ToolVersion.Live)
```

Явное объявление · строки 1864–1864

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3892"></a>

## MergeWith

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1879 · method

```
MergeWith(BuildMetadataBase Other, bool bClobber = true)
```

Явное объявление · строки 1879–1879

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3893"></a>

## Get

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1889 · method

```
Get()
```

AST · строки 1889–1912

```
1891 Если Handler == null
1893   Объявляет — Assembly[] LoadedAssemblies = AppDomain.CurrentDomain.GetAssemblies();
1894   Перебор — foreach (Assembly Dll in LoadedAssemblies)
1896     Объявляет — Type[] AllTypes = Dll.SafeGetLoadedTypes();
1897     Перебор — foreach (Type PotentialConfigType in AllTypes)
1899       Если PotentialConfigType != typeof(BuildInfoPublisherBase) && typeof(BuildInfoPublisherBase).IsAssignableFrom(PotentialConfigType)
1901         Записывает в Handler значение Activator.CreateInstance(PotentialConfigType) as BuildInfoPublisherBase
1902         Выходит из ближайшего цикла или switch — break;
1906   Если Handler == null
1908     Выбрасывает исключение — throw new AutomationException("Attempt to use BuildInfoPublisherBase.Get() and it doesn't appear that there are any modules that implement this class.");
1911 Возвращает Handler
```

<a id="sym-3894"></a>

## CreateBuildMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1919 · method

```
CreateBuildMetadata(string JsonRepresentation)
```

Явное объявление · строки 1919–1919

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3895"></a>

## BuildExists

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1927 · method

```
BuildExists(BuildPatchToolStagingInfo StagingInfo, string McpConfigName)
```

Явное объявление · строки 1927–1927

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3896"></a>

## PostBuildInfo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1933 · method

```
PostBuildInfo(BuildPatchToolStagingInfo stagingInfo)
```

Явное объявление · строки 1933–1933

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3897"></a>

## PostBuildInfo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1940 · method

```
PostBuildInfo(BuildPatchToolStagingInfo StagingInfo, string McpConfigName)
```

Явное объявление · строки 1940–1940

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3898"></a>

## SetMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1949 · method

```
SetMetadata(BuildPatchToolStagingInfo StagingInfo, string Key, string Value, string McpConfigName)
```

Явное объявление · строки 1949–1949

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3899"></a>

## GetBuildLabels

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1957 · method

```
GetBuildLabels(BuildPatchToolStagingInfo StagingInfo, string McpConfigName)
```

Явное объявление · строки 1957–1957

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3900"></a>

## GetBuildManifestUrl

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1965 · method

```
GetBuildManifestUrl(BuildPatchToolStagingInfo StagingInfo, string McpConfigName)
```

Явное объявление · строки 1965–1965

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3901"></a>

## GetBuildManifestUrl

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1974 · method

```
GetBuildManifestUrl(string AppName, string BuildVersionWithPlatform, string McpConfigName)
```

Явное объявление · строки 1974–1974

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3902"></a>

## GetBuildManifestHash

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1982 · method

```
GetBuildManifestHash(BuildPatchToolStagingInfo StagingInfo, string McpConfigName)
```

Явное объявление · строки 1982–1982

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3903"></a>

## GetBuildMetaData

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1991 · method

```
GetBuildMetaData(BuildPatchToolStagingInfo StagingInfo, string McpConfigName, bool bClobber = false)
```

Явное объявление · строки 1991–1991

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3904"></a>

## GetLabelWithPlatform

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 1999 · method

```
GetLabelWithPlatform(string DestinationLabel, MCPPlatform Platform)
```

Явное объявление · строки 1999–1999

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3905"></a>

## GetBuildVersionWithPlatform

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2006 · method

```
GetBuildVersionWithPlatform(BuildPatchToolStagingInfo StagingInfo)
```

Явное объявление · строки 2006–2006

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3906"></a>

## GetLabeledBuildVersion

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2015 · method

```
GetLabeledBuildVersion(string AppName, string LabelName, string McpConfigName)
```

Явное объявление · строки 2015–2015

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3907"></a>

## LabelBuild

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2023 · method

```
LabelBuild(BuildPatchToolStagingInfo StagingInfo, string DestinationLabelWithPlatform, string McpConfigName)
```

Явное объявление · строки 2023–2023

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3908"></a>

## BuildPromotionCompleted

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2035 · method

```
BuildPromotionCompleted(BuildPatchToolStagingInfo stagingInfo, string AppName, string BuildVersion, string ManifestRelativePath, string PlatformName, string LabelName)
```

Явное объявление · строки 2035–2035

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3909"></a>

## Get

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2048 · method

```
Get()
```

AST · строки 2048–2071

```
2050 Если Handler == null
2052   Объявляет — Assembly[] LoadedAssemblies = AppDomain.CurrentDomain.GetAssemblies();
2053   Перебор — foreach (Assembly Dll in LoadedAssemblies)
2055     Объявляет — Type[] AllTypes = Dll.SafeGetLoadedTypes();
2056     Перебор — foreach (Type PotentialConfigType in AllTypes)
2058       Если PotentialConfigType != typeof(McpAccountServiceBase) && typeof(McpAccountServiceBase).IsAssignableFrom(PotentialConfigType)
2060         Записывает в Handler значение Activator.CreateInstance(PotentialConfigType) as McpAccountServiceBase
2061         Выходит из ближайшего цикла или switch — break;
2065   Если Handler == null
2067     Выбрасывает исключение — throw new AutomationException("Attempt to use McpAccountServiceBase.Get() and it doesn't appear that there are any modules that implement this class.");
2070 Возвращает Handler
```

<a id="sym-3910"></a>

## GetClientToken

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2079 · method

```
GetClientToken(McpConfigData McpConfig, bool bSuppressLogs = false)
```

AST · строки 2079–2116

```
2081 Под блокировкой — lock(CachedTokensLock)
2083   Если CachedTokens.ContainsKey(McpConfig.Name)
2085     Объявляет — Tuple<string, DateTime> TokenWithExpiry = CachedTokens[McpConfig.Name];
2086     Если TokenWithExpiry.Item2 > DateTime.UtcNow
2088       Если !bSuppressLogs
2090         Вызывает Logger.LogInformation("Reusing client token for {Arg0} with expiry {1:yyyy-MM-dd HH:mm:ss}", McpConfig.Name, TokenWithExpiry.Item2)
2092       Возвращает TokenWithExpiry.Item1
2097 Объявляет — DateTime Expiry;
2098 Объявляет — string Result = GetClientToken(McpConfig, McpConfig.ClientId, McpConfig.ClientSecret.Invoke(), out Expiry);
2100 Под блокировкой — lock(CachedTokensLock)
2102   Если CachedTokens.ContainsKey(McpConfig.Name)
2104     Записывает в CachedTokens[McpConfig.Name] значение new Tuple<string, DateTime>(Result, Expiry)
2107   Иначе
2108     Вызывает CachedTokens.Add(McpConfig.Name, new Tuple<string, DateTime>(Result, Expiry))
2110   Если !bSuppressLogs
2112     Вызывает Logger.LogInformation("Obtained new client token for {Arg0} with expiry {1:yyyy-MM-dd HH:mm:ss}", McpConfig.Name, Expiry)
2115 Возвращает Result
```

<a id="sym-3911"></a>

## GetClientToken

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2123 · method

```
GetClientToken(BuildPatchToolStagingInfo StagingInfo)
```

AST · строки 2123–2127

```
2125 Объявляет — McpConfigData McpConfig = McpConfigMapper.FromStagingInfo(StagingInfo);
2126 Возвращает GetClientToken(McpConfig)
```

<a id="sym-3912"></a>

## GetClientToken

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2136 · method

```
GetClientToken(McpConfigData McpConfig, string ClientId, string ClientSecret)
```

AST · строки 2136–2140

```
2138 Объявляет — DateTime ThrowAway;
2139 Возвращает GetClientToken(McpConfig, ClientId, ClientSecret, out ThrowAway)
```

<a id="sym-3913"></a>

## GetClientToken

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2150 · method

```
GetClientToken(McpConfigData McpConfig, string ClientId, string ClientSecret, out DateTime Expiry)
```

Явное объявление · строки 2150–2150

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3914"></a>

## SendWebRequest

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2152 · method

```
SendWebRequest(WebRequest Upload, string Method, string ContentType, byte[] Data)
```

Явное объявление · строки 2152–2152

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3915"></a>

## Get

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2168 · method

```
Get()
```

AST · строки 2168–2171

```
2170 Возвращает GetByNameImpl(DEFAULT_INSTANCE_NAME)
```

<a id="sym-3916"></a>

## GetByName

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2179 · method

```
GetByName(string InstanceName)
```

AST · строки 2179–2186

```
2181 Если InstanceName == DEFAULT_INSTANCE_NAME
2183   Вызывает Logger.LogWarning("CloudStorageBase.GetByName called with {DEFAULT_INSTANCE_NAME}. This will return the same instance as Get().", DEFAULT_INSTANCE_NAME)
2185 Возвращает GetByNameImpl(InstanceName)
```

<a id="sym-3917"></a>

## GetByNameImpl

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2188 · method

```
GetByNameImpl(string InstanceName)
```

AST · строки 2188–2223

```
2190 Объявляет — CloudStorageBase Result = null;
2191 Если !Handlers.TryGetValue(InstanceName, out Result)
2193   Под блокировкой — lock (LockObj)
2195     Если Handlers.ContainsKey(InstanceName)
2197       Записывает в Result значение Handlers[InstanceName]
2200     Иначе
2201       Объявляет — Assembly[] LoadedAssemblies = AppDomain.CurrentDomain.GetAssemblies();
2202       Перебор — foreach (Assembly Dll in LoadedAssemblies)
2204         Объявляет — Type[] AllTypes = Dll.SafeGetLoadedTypes();
2205         Перебор — foreach (Type PotentialConfigType in AllTypes)
2207           Если PotentialConfigType != typeof(CloudStorageBase) && typeof(CloudStorageBase).IsAssignableFrom(PotentialConfigType)
2209             Записывает в Result значение Activator.CreateInstance(PotentialConfigType) as CloudStorageBase
2210             Вызывает Handlers.Add(InstanceName, Result)
2211             Выходит из ближайшего цикла или switch — break;
2217   Если Result == null
2219     Выбрасывает исключение — throw new AutomationException("Could not find any modules which provide an implementation of CloudStorageBase.");
2222 Возвращает Result
```

<a id="sym-3918"></a>

## Init

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2230 · method

```
Init(Dictionary<string,object> Config, bool bForce = false)
```

Явное объявление · строки 2230–2230

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3919"></a>

## FileExists

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2239 · method

```
FileExists(string Container, string Identifier, bool bQuiet = false)
```

Явное объявление · строки 2239–2239

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3920"></a>

## DownloadFile

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2250 · method

```
DownloadFile(string Container, string Identifier, string OutputFile, out string ContentType, bool bOverwrite = false)
```

Явное объявление · строки 2250–2250

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3921"></a>

## GetFile

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2259 · method

```
GetFile(string Container, string Identifier, out string ContentType)
```

Явное объявление · строки 2259–2259

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3922"></a>

## PostFile

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2274 · method

```
PostFile(string Container, string Identifier, byte[] Contents, string ContentType = null, bool bGzip = false, bool bOverwrite = true, bool bMakePublic = false, bool bQuiet = false, IDictionary<string, object> Metadata = null)
```

Явное объявление · строки 2274–2274

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3923"></a>

## PostFileAsync

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2289 · method

```
PostFileAsync(string Container, string Identifier, byte[] Contents, string ContentType = null, bool bGzip = false, bool bOverwrite = true, bool bMakePublic = false, bool bQuiet = false, IDictionary<string, object> Metadata = null)
```

Явное объявление · строки 2289–2289

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3924"></a>

## PostFile

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2304 · method

```
PostFile(string Container, string Identifier, string SourceFilePath, string ContentType = null, bool bGzip = false, bool bOverwrite = true, bool bMakePublic = false, bool bQuiet = false, IDictionary<string, object> Metadata = null)
```

Явное объявление · строки 2304–2304

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3925"></a>

## PostFileAsync

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2319 · method

```
PostFileAsync(string Container, string Identifier, string SourceFilePath, string ContentType = null, bool bGzip = false, bool bOverwrite = true, bool bMakePublic = false, bool bQuiet = false, IDictionary<string, object> Metadata = null)
```

Явное объявление · строки 2319–2319

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3926"></a>

## PostMultipartFile

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2336 · method

```
PostMultipartFile(string Container, string Identifier, string SourceFilePath, int NumConcurrentConnections, decimal PartSizeMegabytes = 5.0m, string ContentType = null, bool bGzip = false, bool bOverwrite = true, bool bMakePublic = false, bool bQuiet = false, IDictionary<string, object> Metadata = null)
```

AST · строки 2336–2339

```
2338 Возвращает PostMultipartFileAsync(Container, Identifier, SourceFilePath, NumConcurrentConnections, PartSizeMegabytes, ContentType, bGzip, bOverwrite, bMakePublic, bQuiet, Metadata).Result
```

<a id="sym-3927"></a>

## PostMultipartFileAsync

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2356 · method

```
PostMultipartFileAsync(string Container, string Identifier, string SourceFilePath, int NumConcurrentConnections, decimal PartSizeMegabytes = 5.0m, string ContentType = null, bool bGzip = false, bool bOverwrite = true, bool bMakePublic = false, bool bQuiet = false, IDictionary<string, object> Metadata = null)
```

Явное объявление · строки 2356–2356

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3928"></a>

## DeleteFile

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2365 · method

```
DeleteFile(string Container, string Identifier)
```

Явное объявление · строки 2365–2365

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3929"></a>

## DeleteFolder

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2372 · method

```
DeleteFolder(string Container, string FolderIdentifier)
```

Явное объявление · строки 2372–2372

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3930"></a>

## ListFolders

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2381 · method

```
ListFolders(string Container, string Prefix, Action<ListOptions> Options)
```

AST · строки 2381–2389

```
2383 Объявляет — ListOptions Opts = new ListOptions();
2384 Если Options != null
2386   Вызывает Options(Opts)
2388 Возвращает ListFolders(Container, Prefix, Opts)
```

<a id="sym-3931"></a>

## ListFolders

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2398 · method

```
ListFolders(string Container, string Prefix, ListOptions Options)
```

Явное объявление · строки 2398–2398

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3932"></a>

## ListFiles

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2408 · method

```
ListFiles(string Container, string Prefix = null, bool bRecursive = true, bool bQuiet = false)
```

AST · строки 2408–2415

```
2410 Возвращает ListFiles(Container, Prefix, opts => { opts.bRecursive = bRecursive; opts.bQuiet = bQuiet; })
```

<a id="sym-3933"></a>

## ListFiles

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2424 · method

```
ListFiles(string Container, string Prefix, Action<ListOptions> Options)
```

AST · строки 2424–2432

```
2426 Объявляет — ListOptions Opts = new ListOptions();
2427 Если Options != null
2429   Вызывает Options(Opts)
2431 Возвращает ListFiles(Container, Prefix, Opts)
```

<a id="sym-3934"></a>

## ListFiles

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2441 · method

```
ListFiles(string Container, string Prefix, ListOptions Options)
```

Явное объявление · строки 2441–2441

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3935"></a>

## ListFilesWithMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2450 · method

```
ListFilesWithMetadata(string Container, string Prefix, Action<ListOptions> Options)
```

AST · строки 2450–2458

```
2452 Объявляет — ListOptions Opts = new ListOptions();
2453 Если Options != null
2455   Вызывает Options(Opts)
2457 Возвращает ListFilesWithMetadata(Container, Prefix, Opts)
```

<a id="sym-3936"></a>

## ListFilesWithMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2467 · method

```
ListFilesWithMetadata(string Container, string Prefix, ListOptions Options)
```

Явное объявление · строки 2467–2467

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3937"></a>

## SetMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2476 · method

```
SetMetadata(string Container, string Identifier, IDictionary<string, object> Metadata, bool bMerge = true)
```

Явное объявление · строки 2476–2476

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3938"></a>

## GetMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2483 · method

```
GetMetadata(string Container, string Identifier)
```

Явное объявление · строки 2483–2483

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3939"></a>

## GetMetadata

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2491 · method

```
GetMetadata(string Container, string Identifier, string MetadataKey)
```

Комментарий исходника

```
<summary>
Gets an item of metadata from an object in cloud storage. The object is casted to the specified type.
</summary>
<param name="Container">The name of the folder or container in which the file is stored.</param>
<param name="Identifier">The identifier of filename of the file to get metadata.</param>
<param name="MetadataKey">The key of the item of metadata to retrieve.</param>
```

<a id="sym-3940"></a>

## TouchFile

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2498 · method

```
TouchFile(string Container, string Identifier)
```

Явное объявление · строки 2498–2498

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3941"></a>

## CopyChunksToCloudStorage

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2507 · method

```
CopyChunksToCloudStorage(string Container, BuildPatchToolStagingInfo StagingInfo, bool bForce = false)
```

Явное объявление · строки 2507–2507

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3942"></a>

## CopyChunksToCloudStorage

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2517 · method

```
CopyChunksToCloudStorage(string Container, string RemoteCloudDir, string ManifestFilePath, bool bForce = false)
```

Явное объявление · строки 2517–2517

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3943"></a>

## IsManifestOnCloudStorage

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2525 · method

```
IsManifestOnCloudStorage(string Container, BuildPatchToolStagingInfo StagingInfo)
```

Явное объявление · строки 2525–2525

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3944"></a>

## ListOptions

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2550 · method

```
ListOptions()
```

Границы Ctags · строки 2550–2555

```
2552 Записывает в bQuiet значение false
2553 Записывает в bRecursive значение false
2554 Записывает в bReturnURLs значение true
```

<a id="sym-3945"></a>

## Get

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2587 · method

```
Get()
```

AST · строки 2587–2610

```
2589 Если Handler == null
2591   Объявляет — Assembly[] LoadedAssemblies = AppDomain.CurrentDomain.GetAssemblies();
2592   Перебор — foreach (Assembly Dll in LoadedAssemblies)
2594     Объявляет — Type[] AllTypes = Dll.SafeGetLoadedTypes();
2595     Перебор — foreach (Type PotentialConfigType in AllTypes)
2597       Если PotentialConfigType != typeof(CatalogServiceBase) && typeof(CatalogServiceBase).IsAssignableFrom(PotentialConfigType)
2599         Записывает в Handler значение Activator.CreateInstance(PotentialConfigType) as CatalogServiceBase
2600         Выходит из ближайшего цикла или switch — break;
2604   Если Handler == null
2606     Выбрасывает исключение — throw new AutomationException("Attempt to use McpCatalogServiceBase.Get() and it doesn't appear that there are any modules that implement this class.");
2609 Возвращает Handler
```

<a id="sym-3946"></a>

## GetAppName

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2612 · method

```
GetAppName(string ItemId, string[] EngineVersions, string McpConfigName)
```

Явное объявление · строки 2612–2612

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3947"></a>

## GetNamespaces

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2613 · method

```
GetNamespaces(string McpConfigName)
```

Явное объявление · строки 2613–2613

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3948"></a>

## GetItemById

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2614 · method

```
GetItemById(string Namespace, string ItemId, string McpConfigName)
```

Явное объявление · строки 2614–2614

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3949"></a>

## GetAllItems

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2615 · method

```
GetAllItems(string Namespace, string McpConfigName)
```

Явное объявление · строки 2615–2615

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-3950"></a>

## Find

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2651 · method

```
Find(string ConfigName)
```

AST · строки 2651–2702

```
2653 Если Configs == null
2657   Записывает в Configs значение new Dictionary<string, McpConfigData>()
2658   Объявляет — Assembly[] LoadedAssemblies = AppDomain.CurrentDomain.GetAssemblies();
2659   Перебор — foreach (Assembly Dll in LoadedAssemblies)
2661     Объявляет — Type[] AllTypes = Dll.SafeGetLoadedTypes();
2662     Перебор — foreach (Type PotentialConfigType in AllTypes)
2665       Если PotentialConfigType.IsAbstract
2667         Переходит к следующей итерации — continue;
2670       Если PotentialConfigType != typeof(McpConfigData) && typeof(McpConfigData).IsAssignableFrom(PotentialConfigType)
2672         Защищённый блок — try
2674           Объявляет — McpConfigData Config = Activator.CreateInstance(PotentialConfigType) as McpConfigData;
2675           Если Config != null
2677             Вызывает Config.Initialize(PotentialConfigType.Name)
2678             Вызывает Configs.Add(Config.Name, Config)
2681           Обработчик исключения — catch (Exception Ex)
2683             Объявляет — Exception Inner = Ex.InnerException;
2684             Цикл с условием — while(null != Inner)
2686               Вызывает Logger.LogWarning("Exception encountered creating McpConfig [{Name}] with error: {Message}", PotentialConfigType.Name, Inner.Message)
2687               Записывает в Inner значение Inner.InnerException
2689             Вызывает Logger.LogWarning("Unable to create McpConfig [{Name}] with error: {Message} \n {Trace}", PotentialConfigType.Name, Ex.Message, Ex.StackTrace)
2695 Объявляет — McpConfigData LoadedConfig;
2696 Вызывает Configs.TryGetValue(ConfigName, out LoadedConfig)
2697 Если LoadedConfig == null
2699   Выбрасывает исключение — throw new AutomationException("Unable to find requested McpConfig: {0}", ConfigName);
2701 Возвращает LoadedConfig
```

<a id="sym-3951"></a>

## McpConfigData

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2708 · method

```
McpConfigData()
```

Границы Ctags · строки 2708–2708

```
2708 Пустое тело функции.
```

<a id="sym-3952"></a>

## McpConfigData

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2711 · method

```
McpConfigData(string InName, string InAccountBaseUrl, string InFortniteBaseUrl, string InLauncherBaseUrl, string InBuildInfoV2BaseUrl, string InLauncherV2BaseUrl, string InCatalogBaseUrl, string InArtifactBaseUrl, string InClientId, string InClientSecret)
```

Границы Ctags · строки 2711–2714

```
2713 Пустое тело функции.
```

<a id="sym-3953"></a>

## McpConfigData

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2716 · method

```
McpConfigData(string InName, string InAccountBaseUrl, string InFortniteBaseUrl, string InLauncherBaseUrl, string InBuildInfoV2BaseUrl, string InLauncherV2BaseUrl, string InCatalogBaseUrl, string InArtifactBaseUrl, string InClientId, Func<string> InClientSecret)
```

Границы Ctags · строки 2716–2728

```
2718 Записывает в Name значение InName
2719 Записывает в AccountBaseUrl значение InAccountBaseUrl
2720 Записывает в FortniteBaseUrl значение InFortniteBaseUrl
2721 Записывает в LauncherBaseUrl значение InLauncherBaseUrl
2722 Записывает в BuildInfoV2BaseUrl значение InBuildInfoV2BaseUrl
2723 Записывает в LauncherV2BaseUrl значение InLauncherV2BaseUrl
2724 Записывает в CatalogBaseUrl значение InCatalogBaseUrl
2725 Записывает в ArtifactBaseUrl значение InArtifactBaseUrl
2726 Записывает в ClientId значение InClientId
2727 Записывает в ClientSecret значение InClientSecret
```

<a id="sym-3954"></a>

## Initialize

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2741 · method

```
Initialize(string ConfigName)
```

AST · строки 2741–2743

```
2742 Пустое тело функции.
```

<a id="sym-3955"></a>

## SpewValues

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2745 · method

```
SpewValues()
```

AST · строки 2745–2757

```
2747 Вызывает Logger.LogDebug("Name : {Name}", Name)
2748 Вызывает Logger.LogDebug("AccountBaseUrl : {AccountBaseUrl}", AccountBaseUrl)
2749 Вызывает Logger.LogDebug("FortniteBaseUrl : {FortniteBaseUrl}", FortniteBaseUrl)
2750 Вызывает Logger.LogDebug("LauncherBaseUrl : {LauncherBaseUrl}", LauncherBaseUrl)
2751 Вызывает Logger.LogDebug("BuildInfoV2BaseUrl : {BuildInfoV2BaseUrl}", BuildInfoV2BaseUrl)
2752 Вызывает Logger.LogDebug("LauncherV2BaseUrl : {LauncherV2BaseUrl}", LauncherV2BaseUrl)
2753 Вызывает Logger.LogDebug("CatalogBaseUrl : {CatalogBaseUrl}", CatalogBaseUrl)
2754 Вызывает Logger.LogDebug("ArtifactBaseUrl : {ArtifactBaseUrl}", ArtifactBaseUrl)
2755 Вызывает Logger.LogDebug("ClientId : {ClientId}", ClientId)
```

<a id="sym-3956"></a>

## FromMcpConfigKey

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2762 · method

```
FromMcpConfigKey(string McpConfigKey)
```

AST · строки 2762–2765

```
2764 Возвращает McpConfigHelper.Find("MainGameDevNet")
```

<a id="sym-3957"></a>

## FromStagingInfo

Source/Programs/AutomationTool/AutomationUtils/MCPPublic.cs, строка 2767 · method

```
FromStagingInfo(EpicGames.MCP.Automation.BuildPatchToolStagingInfo StagingInfo)
```

AST · строки 2767–2779

```
2769 Объявляет — string McpConfigNameToLookup = null;
2770 Если StagingInfo.OwnerCommand != null
2772   Записывает в McpConfigNameToLookup значение StagingInfo.OwnerCommand.ParseParamValue("MCPConfig")
2774 Если String.IsNullOrEmpty(McpConfigNameToLookup)
2776   Возвращает FromMcpConfigKey(StagingInfo.McpConfigKey)
2778 Возвращает McpConfigHelper.Find(McpConfigNameToLookup)
```

<a id="sym-3958"></a>

## GetFrameworkMsbuildExe

Source/Programs/AutomationTool/AutomationUtils/MacHostPlatform.cs, строка 16 · method

```
GetFrameworkMsbuildExe()
```

AST · строки 16–34

```
19 Если string.IsNullOrEmpty(CachedFrameworkMsbuildExe)
21   Объявляет — FileReference dotnet = FileReference.FromString(CommandUtils.WhichApp("dotnet"));
22   Если dotnet != null && FileReference.Exists(dotnet)
24     Вызывает Logger.LogInformation("Using {DotNet}", dotnet.FullName)
25     Записывает в CachedFrameworkMsbuildExe значение "dotnet msbuild"
28   Иначе
29     Выбрасывает исключение — throw new BuildException("Unable to find installation of dotnet.");
33 Возвращает CachedFrameworkMsbuildExe
```

<a id="sym-3959"></a>

## GetUnrealExePath

Source/Programs/AutomationTool/AutomationUtils/MacHostPlatform.cs, строка 41 · method

```
GetUnrealExePath(string UnrealExe)
```

AST · строки 41–70

```
43 Если Path.IsPathRooted(UnrealExe)
45   Возвращает CommandUtils.CombinePaths(UnrealExe)
48 Объявляет — int CmdExeIndex = UnrealExe.IndexOf("-Cmd.exe");
49 Если CmdExeIndex != -1
51   Записывает в UnrealExe значение UnrealExe.Substring(0, CmdExeIndex + 4)
54 Иначе
55   Записывает в CmdExeIndex значение UnrealExe.IndexOf(".exe")
56   Если CmdExeIndex != -1
58     Записывает в UnrealExe значение UnrealExe.Substring(0, CmdExeIndex)
62 Если UnrealExe.EndsWith("-Cmd", StringComparison.OrdinalIgnoreCase)
64   Возвращает CommandUtils.CombinePaths(CommandUtils.CmdEnv.LocalRoot, RelativeBinariesFolder, UnrealExe)
67 Иначе
68   Возвращает CommandUtils.CombinePaths(CommandUtils.CmdEnv.LocalRoot, RelativeBinariesFolder, UnrealExe + ".app/Contents/MacOS", UnrealExe)
```

<a id="sym-3960"></a>

## CreateProcess

Source/Programs/AutomationTool/AutomationUtils/MacHostPlatform.cs, строка 104 · method

```
CreateProcess(string AppName)
```

AST · строки 104–108

```
106 Объявляет — Process NewProcess = new Process();
107 Возвращает NewProcess
```

<a id="sym-3961"></a>

## SetupOptionsForRun

Source/Programs/AutomationTool/AutomationUtils/MacHostPlatform.cs, строка 110 · method

```
SetupOptionsForRun(ref string AppName, ref CommandUtils.ERunOptions Options, ref string CommandLine)
```

AST · строки 110–143

```
112 Если AppName == "sh" || AppName == "codesign"
114   Обновляет Options операцией &= с ~CommandUtils.ERunOptions.AppMustExist
116 Если AppName.EndsWith(".exe") || ((AppName.Contains("/Binaries/Win64/") || AppName.Contains("/Binaries/Mac/")) && string.IsNullOrEmpty(Path.GetExtension(AppName)))
118   Если AppName.Contains("/Binaries/Win64/") || AppName.Contains("/Binaries/Mac/")
120     Записывает в AppName значение AppName.Replace("/Binaries/Win64/", "/Binaries/Mac/")
121     Записывает в AppName значение AppName.Replace("-cmd.exe", "")
122     Записывает в AppName значение AppName.Replace("-Cmd.exe", "")
123     Записывает в AppName значение AppName.Replace(".exe", "")
124     Объявляет — string AppFilename = Path.GetFileName(AppName);
125     Если !CommandUtils.FileExists(AppName) && AppName.IndexOf("/Contents/MacOS/") == -1
127       Записывает в AppName значение AppName + ".app/Contents/MacOS/" + AppFilename
131   Иначе
131     Если AppName.Contains("UnrealBuildTool") || AppName.Contains("AutomationTool")
133       Обновляет Options операцией &= с ~CommandUtils.ERunOptions.AppMustExist
136     Иначе
138       Записывает в CommandLine значение "\"" + AppName + "\" " + (String.IsNullOrEmpty(CommandLine) ? "" : CommandLine)
139       Записывает в AppName значение "dotnet"
140       Обновляет Options операцией &= с ~CommandUtils.ERunOptions.AppMustExist
```

<a id="sym-3962"></a>

## SetConsoleCtrlHandler

Source/Programs/AutomationTool/AutomationUtils/MacHostPlatform.cs, строка 145 · method

```
SetConsoleCtrlHandler(ProcessManager.CtrlHandlerDelegate Handler)
```

AST · строки 145–148

```
146 Пустое тело функции.
```

<a id="sym-3963"></a>

## P4Environment

Source/Programs/AutomationTool/AutomationUtils/P4Environment.cs, строка 122 · method

```
P4Environment(CommandEnvironment CmdEnv)
```

Границы Ctags · строки 122–269

```
125 Записывает в ServerAndPort значение CommandUtils.ParseParamValue(Environment.GetCommandLineArgs(), "-p4port", null)
126 Если String.IsNullOrEmpty(ServerAndPort)
129   Записывает в ServerAndPort значение CommandUtils.GetEnvVar(EnvVarNames.P4Port)
131   Если String.IsNullOrEmpty(ServerAndPort)
133     Записывает в ServerAndPort значение DetectP4Port()
135   Вызывает CommandUtils.SetEnvVar(EnvVarNames.P4Port, ServerAndPort)
139 Записывает в User значение CommandUtils.ParseParamValue(Environment.GetCommandLineArgs(), "-p4user", null)
140 Если String.IsNullOrEmpty(User)
142   Записывает в User значение CommandUtils.GetEnvVar(EnvVarNames.User)
143   Если String.IsNullOrEmpty(User)
145     Объявляет — P4Connection DefaultConnection = new P4Connection(User: null, Client: null, ServerAndPort: ServerAndPort);
146     Записывает в User значение DetectUserName(DefaultConnection)
148   Вызывает CommandUtils.SetEnvVar(EnvVarNames.User, User)
152 Записывает в Client значение CommandUtils.GetEnvVar(EnvVarNames.Client)
153 Записывает в Branch значение CommandUtils.GetEnvVar(EnvVarNames.BuildRootP4)
154 Записывает в ClientRoot значение CommandUtils.GetEnvVar(EnvVarNames.ClientRoot)
155 Если String.IsNullOrEmpty(Client) || String.IsNullOrEmpty(Branch) || String.IsNullOrEmpty(ClientRoot)
158   Объявляет — P4Connection DefaultConnection = new P4Connection(User: User, Client: null, ServerAndPort: ServerAndPort);
161   Объявляет — P4ClientInfo ThisClient;
162   Если String.IsNullOrEmpty(Client)
164     Объявляет — string HostName = Unreal.MachineName;
165     Записывает в ThisClient значение DetectClient(DefaultConnection, User, HostName, CmdEnv.AutomationToolDll)
166     Вызывает Logger.LogInformation("Using user {User} clientspec {ClientName} {ClientPath}", User, ThisClient.Name, ThisClient.RootPath)
167     Записывает в Client значение ThisClient.Name
168     Вызывает CommandUtils.SetEnvVar(EnvVarNames.Client, Client)
171   Иначе
172     Записывает в ThisClient значение DefaultConnection.GetClientInfo(Client)
176   Если String.IsNullOrEmpty(Branch) || String.IsNullOrEmpty(ClientRoot)
178     Объявляет — P4Connection ClientConnection = new P4Connection(User: User, Client: ThisClient.Name, ServerAndPort: ServerAndPort);
180     Объявляет — string BranchPath;
181     Объявляет — string ClientRootPath;
182     Вызывает DetectRootPaths(ClientConnection, CmdEnv.LocalRoot, ThisClient, out BranchPath, out ClientRootPath)
184     Если String.IsNullOrEmpty(Branch)
186       Записывает в Branch значение BranchPath
187       Вызывает CommandUtils.SetEnvVar(EnvVarNames.BuildRootP4, Branch)
190     Если String.IsNullOrEmpty(ClientRoot)
192       Записывает в ClientRoot значение ClientRootPath
193       Вызывает CommandUtils.SetEnvVar(EnvVarNames.ClientRoot, ClientRootPath)
199 Если Branch.EndsWith("/")
201   Записывает в Branch значение Branch.TrimEnd('/')
202   Вызывает CommandUtils.SetEnvVar(EnvVarNames.BuildRootP4, Branch)
206 Объявляет — string ChangelistString = CommandUtils.GetEnvVar(EnvVarNames.Changelist, null);
207 Если String.IsNullOrEmpty(ChangelistString) && CommandUtils.P4CLRequired
209   Объявляет — P4Connection Connection = new P4Connection(User, Client, ServerAndPort);
210   Записывает в ChangelistString значение DetectCurrentCL(Connection, ClientRoot)
211   Вызывает CommandUtils.SetEnvVar(EnvVarNames.Changelist, ChangelistString)
213 Если !String.IsNullOrEmpty(ChangelistString)
215   Записывает в Changelist значение int.Parse(ChangelistString)
219 Объявляет — string CodeChangelistString = CommandUtils.GetEnvVar(EnvVarNames.CodeChangelist);
220 Если String.IsNullOrEmpty(CodeChangelistString) && CommandUtils.P4CLRequired
222   Объявляет — Stopwatch Timer = Stopwatch.StartNew();
223   Объявляет — using PerforceConnection Connection = new PerforceConnection(new PerforceSettings(ServerAndPort, User) { ClientName = Client }, Log.Logger);
224   Записывает в CodeChangelistString значение DetectCurrentCodeCL(Connection, Changelist).Result.ToString()
225   Вызывает CommandUtils.SetEnvVar(EnvVarNames.CodeChangelist, CodeChangelistString)
226   Вызывает Logger.LogDebug("Took {ElapsedMs}ms to query last code change", Timer.ElapsedMilliseconds)
228 Если !String.IsNullOrEmpty(CodeChangelistString)
230   Записывает в CodeChangelist значение int.Parse(CodeChangelistString)
234 Вызывает CommandUtils.SetEnvVar("P4PORT", ServerAndPort)
235 Вызывает CommandUtils.SetEnvVar("P4USER", User)
236 Вызывает CommandUtils.SetEnvVar("P4CLIENT", Client)
239 Если !CommandUtils.CmdEnv.IsChildInstance
241   Вызывает Logger.LogInformation("Detected Perforce Settings:")
242   Вызывает Logger.LogInformation("  Server: {ServerAndPort}", ServerAndPort)
243   Вызывает Logger.LogInformation("  User: {User}", User)
244   Вызывает Logger.LogInformation("  Client: {Client}", Client)
245   Вызывает Logger.LogInformation("  Branch: {Branch}", Branch)
246   Если ChangelistInternal != -1
248     Вызывает Logger.LogInformation("  Last Change: {Changelist}", Changelist)
250   Если CodeChangelistInternal != -1
252     Вызывает Logger.LogInformation("  Last Code Change: {CodeChangelist}", CodeChangelist)
257 Вызывает Logger.LogDebug("Perforce Environment Variables:")
258 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", EnvVarNames.P4Port, InternalUtils.GetEnvironmentVariable(EnvVarNames.P4Port, "", true))
259 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", EnvVarNames.User, InternalUtils.GetEnvironmentVariable(EnvVarNames.User, "", true))
260 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", EnvVarNames.Client, InternalUtils.GetEnvironmentVariable(EnvVarNames.Client, "", true))
261 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", EnvVarNames.BuildRootP4, InternalUtils.GetEnvironmentVariable(EnvVarNames.BuildRootP4, "", true))
262 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", EnvVarNames.BuildRootEscaped, InternalUtils.GetEnvironmentVariable(EnvVarNames.BuildRootEscaped, "", true))
263 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", EnvVarNames.ClientRoot, InternalUtils.GetEnvironmentVariable(EnvVarNames.ClientRoot, "", true))
264 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", EnvVarNames.Changelist, InternalUtils.GetEnvironmentVariable(EnvVarNames.Changelist, "", true))
265 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", EnvVarNames.CodeChangelist, InternalUtils.GetEnvironmentVariable(EnvVarNames.CodeChangelist, "", true))
266 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", "P4PORT", InternalUtils.GetEnvironmentVariable("P4PORT", "", true))
267 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", "P4USER", InternalUtils.GetEnvironmentVariable("P4USER", "", true))
268 Вызывает Logger.LogDebug("  {Arg0}={Arg1}", "P4CLIENT", InternalUtils.GetEnvironmentVariable("P4CLIENT", "", true))
```

<a id="sym-3964"></a>

## DetectP4Port

Source/Programs/AutomationTool/AutomationUtils/P4Environment.cs, строка 275 · method

```
DetectP4Port()
```

AST · строки 275–303

```
277 Объявляет — string P4Port = null;
280 Объявляет — IProcessResult Result = CommandUtils.Run(HostPlatform.Current.P4Exe, "set P4PORT", null, CommandUtils.ERunOptions.NoLoggingOfRunCommand);
281 Если Result.ExitCode == 0
283   Объявляет — const string KeyName = "P4PORT=";
284   Если Result.Output.StartsWith(KeyName)
286     Объявляет — int LastIdx = Result.Output.IndexOfAny(new char[] { ' ', '\n', '\r' });
287     Если LastIdx == -1
289       Записывает в LastIdx значение Result.Output.Length
291     Записывает в P4Port значение Result.Output.Substring(KeyName.Length, LastIdx - KeyName.Length)
296 Если String.IsNullOrEmpty(P4Port)
298   Вызывает Logger.LogWarning("P4PORT is not set. Using perforce:1666")
299   Записывает в P4Port значение "perforce:1666"
302 Возвращает P4Port
```

<a id="sym-3965"></a>

## DetectUserName

Source/Programs/AutomationTool/AutomationUtils/P4Environment.cs, строка 309 · method

```
DetectUserName(P4Connection Connection)
```

AST · строки 309–333

```
311 Объявляет — var UserName = String.Empty;
312 Объявляет — IProcessResult P4Result = Connection.P4("info", AllowSpew: false);
313 Если P4Result.ExitCode != 0
315   Выбрасывает исключение — throw new AutomationException("Perforce command failed: {0}. Please make sure your P4PORT or {1} is set properly.", P4Result.Output, EnvVarNames.P4Port);
319 Объявляет — Dictionary<string, string> Tags = Connection.ParseTaggedP4Output(P4Result.Output);
320 Если !Tags.TryGetValue("User name", out UserName) || String.IsNullOrEmpty(UserName)
322   Если !String.IsNullOrEmpty(UserName)
324     Вызывает Logger.LogWarning("Unable to retrieve perforce user name. Trying to fall back to {UserNameEnvVar} which is set to {UserName}.", EnvVarNames.User, UserName)
327   Иначе
328     Выбрасывает исключение — throw new AutomationException("Failed to retrieve user name.");
332 Возвращает UserName
```

<a id="sym-3966"></a>

## DetectClient

Source/Programs/AutomationTool/AutomationUtils/P4Environment.cs, строка 343 · method

```
DetectClient(P4Connection Connection, string UserName, string HostName, string AutomationToolDll)
```

AST · строки 343–405

```
345 Вызывает Logger.LogDebug("uebp_CLIENT not set, detecting current client...")
348 Объявляет — IProcessResult Result = CommandUtils.Run(HostPlatform.Current.P4Exe, "set -q P4CLIENT", null, CommandUtils.ERunOptions.NoLoggingOfRunCommand);
349 Если Result.ExitCode == 0
351   Объявляет — const string KeyName = "P4CLIENT=";
352   Если Result.Output.StartsWith(KeyName)
354     Объявляет — string ClientName = Result.Output.Substring(KeyName.Length).Trim();
355     Объявляет — P4ClientInfo ClientInfo = Connection.GetClientInfo(ClientName, true);
356     Если ClientInfo != null && Connection.IsValidClientForFile(ClientInfo, AutomationToolDll)
358       Возвращает ClientInfo
364 Объявляет — List<P4ClientInfo> MatchingClients = new List<P4ClientInfo>();
365 Объявляет — P4ClientInfo[] P4Clients = Connection.GetClientsForUser(UserName, AutomationToolDll);
366 Перебор — foreach (P4ClientInfo Client in P4Clients)
368   Если !String.IsNullOrEmpty(Client.Host) && String.Compare(Client.Host, HostName, true) != 0
370     Вызывает Logger.LogInformation("Rejecting client because of different Host {ClientName} \"{ClientHost}\" != \"{HostName}\"", Client.Name, Client.Host, HostName)
371     Переходит к следующей итерации — continue;
374   Вызывает MatchingClients.Add(Client)
377 Объявляет — P4ClientInfo ClientToUse = null;
378 Если MatchingClients.Count == 0
380   Выбрасывает исключение — throw new AutomationException("No matching clientspecs found!");
382 Иначе
382   Если MatchingClients.Count == 1
384     Записывает в ClientToUse значение MatchingClients[0]
387   Иначе
389     Перебор — foreach (P4ClientInfo Client in MatchingClients)
391       Если !String.IsNullOrEmpty(Client.Host) && String.Compare(Client.Host, HostName, true) == 0
393         Записывает в ClientToUse значение Client
394         Выходит из ближайшего цикла или switch — break;
397     Если ClientToUse == null
399       Вызывает Logger.LogWarning("{NumClients} clients found that match the current host and root path. The most recently accessed client will be used.", MatchingClients.Count)
400       Записывает в ClientToUse значение GetMostRecentClient(MatchingClients)
404 Возвращает ClientToUse
```

<a id="sym-3967"></a>

## GetMostRecentClient

Source/Programs/AutomationTool/AutomationUtils/P4Environment.cs, строка 412 · method

```
GetMostRecentClient(List<P4ClientInfo> Clients)
```

AST · строки 412–430

```
414 Вызывает Logger.LogDebug("Detecting the most recent client.")
415 Объявляет — P4ClientInfo MostRecentClient = null;
416 Объявляет — DateTime MostRecentAccessTime = DateTime.MinValue;
417 Перебор — foreach (P4ClientInfo ClientInfo in Clients)
419   Если ClientInfo.Access.Ticks > MostRecentAccessTime.Ticks
421     Записывает в MostRecentAccessTime значение ClientInfo.Access
422     Записывает в MostRecentClient значение ClientInfo
425 Если MostRecentClient == null
427   Выбрасывает исключение — throw new AutomationException("Failed to determine the most recent client in {0}", Clients[0].RootPath);
429 Возвращает MostRecentClient
```

<a id="sym-3968"></a>

## DetectCurrentCL

Source/Programs/AutomationTool/AutomationUtils/P4Environment.cs, строка 438 · method

```
DetectCurrentCL(P4Connection Connection, string ClientRootPath)
```

AST · строки 438–460

```
440 Вызывает Logger.LogDebug("uebp_CL not set, detecting 'have' CL...")
443 Объявляет — IProcessResult P4Result = Connection.P4("changes -m 1 " + CommandUtils.CombinePaths(PathSeparator.Depot, ClientRootPath, "/...#have"), AllowSpew: false);
445 Объявляет — string[] CLTokens = P4Result.Output.Split(new char[] { ' ' }, StringSplitOptions.RemoveEmptyEntries);
446 Если CLTokens.Length == 0
448   Выбрасывает исключение — throw new AutomationException("Unable to find current changelist (no output from 'p4 changes' command)");
451 Объявляет — string CLString = CLTokens[1];
453 Объявляет — int CL;
454 Если !Int32.TryParse(CLString, out CL) || CLString != CL.ToString()
456   Выбрасывает исключение — throw new AutomationException("Unable to parse current changelist from Perforce output:\n{0}", P4Result.Output);
459 Возвращает CLString
```

<a id="sym-3969"></a>

## DetectCurrentCodeCL

Source/Programs/AutomationTool/AutomationUtils/P4Environment.cs, строка 466 · method

```
DetectCurrentCodeCL(PerforceConnection Connection, int Changelist)
```

AST · строки 466–509

```
468 Вызывает Logger.LogDebug("uebp_CodeCL not set, detecting last code CL...")
471 Объявляет — int[] Changes = new[] { Changelist };
472 Цикл с условием — while (Changes.Length > 0)
474   Объявляет — const int NumChangesPerDescribeCall = 10;
475   Перебор — foreach (IReadOnlyList<int> ChangeBatch in Changes.Batch(NumChangesPerDescribeCall))
477     Объявляет — const int InitialMaxFiles = 50;
479     Объявляет — List<DescribeRecord> Descriptions = await Connection.DescribeAsync(DescribeOptions.None, InitialMaxFiles, ChangeBatch.ToArray());
480     Перебор — foreach (DescribeRecord Description in Descriptions)
482       Объявляет — DescribeRecord CurrentDescription = Description;
486       Цикл — for (int MaxFiles = InitialMaxFiles; ;)
488         Если CurrentDescription.Files.Any(x => x.DepotFile != null && PerforceUtils.IsCodeFile(x.DepotFile))
490           Возвращает CurrentDescription.Number
492         Если CurrentDescription.Files.Count < MaxFiles
494           Выходит из ближайшего цикла или switch — break;
497         Обновляет MaxFiles операцией *= с 10
498         Записывает в CurrentDescription значение await Connection.DescribeAsync(DescribeOptions.None, MaxFiles, CurrentDescription.Number)
504   Объявляет — const int NumChanges = 30;
505   Объявляет — List<ChangesRecord> NextChanges = await Connection.GetChangesAsync(ChangesOptions.None, NumChanges, ChangeStatus.Submitted, $"//{Connection.ClientName}/...@<{Changes.Min()}");
506   Записывает в Changes значение NextChanges.Select(x => x.Number).ToArray()
508 Возвращает 0
```

<a id="sym-3970"></a>

## DetectRootPaths

Source/Programs/AutomationTool/AutomationUtils/P4Environment.cs, строка 519 · method

```
DetectRootPaths(P4Connection Connection, string LocalRootPath, P4ClientInfo ThisClient, out string BuildRootPath, out string ClientRootPath)
```

AST · строки 519–555

```
521 Если !String.IsNullOrEmpty(ThisClient.Stream)
523   Записывает в BuildRootPath значение ThisClient.Stream
524   Записывает в ClientRootPath значение String.Format("//{0}", ThisClient.Name)
527 Иначе
529   Объявляет — string KnownFilePathFromRoot = CommandEnvironment.KnownFileRelativeToRoot;
530   Объявляет — string KnownLocalPath = CommandUtils.MakePathSafeToUseWithCommandLine(CommandUtils.CombinePaths(PathSeparator.Slash, LocalRootPath, KnownFilePathFromRoot));
531   Объявляет — IProcessResult P4Result = Connection.P4(String.Format("files -m 1 {0}", KnownLocalPath), AllowSpew: false);
533   Объявляет — string KnownFileDepotMapping = P4Result.Output;
536   Вызывает Logger.LogDebug("Looking for {KnownFilePathFromRoot} in {KnownFileDepotMapping}", KnownFilePathFromRoot, KnownFileDepotMapping)
537   Объявляет — int EndIdx = KnownFileDepotMapping.IndexOf(KnownFilePathFromRoot, StringComparison.CurrentCultureIgnoreCase);
538   Если EndIdx < 0
540     Записывает в EndIdx значение KnownFileDepotMapping.IndexOf(CommandUtils.ConvertSeparators(PathSeparator.Slash, KnownFilePathFromRoot), StringComparison.CurrentCultureIgnoreCase)
543   Записывает в BuildRootPath значение KnownFileDepotMapping.Substring(0, EndIdx - 1)
546   Если LocalRootPath.StartsWith(CommandUtils.CombinePaths(PathSeparator.Slash, ThisClient.RootPath, "/"), StringComparison.InvariantCultureIgnoreCase) || LocalRootPath == CommandUtils.CombinePaths(PathSeparator.Slash, ThisClient.RootPath)
548     Записывает в ClientRootPath значение CommandUtils.CombinePaths(PathSeparator.Depot, String.Format("//{0}", ThisClient.Name), LocalRootPath.Substring(ThisClient.RootPath.Length))
551   Иначе
552     Выбрасывает исключение — throw new AutomationException("LocalRootPath ({0}) does not start with the client root path ({1})", LocalRootPath, ThisClient.RootPath);
```

<a id="sym-3971"></a>

## P4Exception

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 38 · method

```
P4Exception(string Msg)
```

Границы Ctags · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-3972"></a>

## P4Exception

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 40 · method

```
P4Exception(string Msg, Exception InnerException)
```

Границы Ctags · строки 40–41

```
41 Пустое тело функции.
```

<a id="sym-3973"></a>

## P4Exception

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 43 · method

```
P4Exception(string Format, params object[] Args)
```

Границы Ctags · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-3974"></a>

## Matches

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 98 · method

```
Matches(P4ClientInfo Other)
```

AST · строки 98–109

```
100 Возвращает Name == Other.Name && RootPath == Other.RootPath && Host == Other.Host && Owner == Other.Owner && Stream == Other.Stream && LineEnd == Other.LineEnd && Options == Other.Options && SubmitOptions == Other.SubmitOptions && (!String.IsNullOrEmpty(Stream) || Enumerable.SequenceEqual(View, Other.View))
```

<a id="sym-3975"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 111 · method

```
ToString()
```

AST · строки 111–114

```
113 Возвращает Name
```

<a id="sym-3976"></a>

## P4FileStat

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 206 · method

```
P4FileStat(P4FileType Type, P4FileAttributes Attributes, P4Action Action)
```

Границы Ctags · строки 206–213

```
208 Записывает в this.Type значение Type
209 Записывает в this.Attributes значение Attributes
210 Записывает в this.Action значение Action
211 Записывает в this.Change значение String.Empty
212 Записывает в this.IsOldType значение false
```

<a id="sym-3977"></a>

## P4HaveRecord

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 234 · method

```
P4HaveRecord(string DepotFile, string ClientFile, int Revision)
```

Границы Ctags · строки 234–239

```
236 Записывает в this.DepotFile значение DepotFile
237 Записывает в this.ClientFile значение ClientFile
238 Записывает в this.Revision значение Revision
```

<a id="sym-3978"></a>

## P4Spec

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 249 · method

```
P4Spec()
```

Границы Ctags · строки 249–252

```
251 Записывает в Sections значение new List<KeyValuePair<string,string>>()
```

<a id="sym-3979"></a>

## GetField

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 259 · method

```
GetField(string Name)
```

AST · строки 259–263

```
261 Объявляет — int Idx = Sections.FindIndex(x => x.Key == Name);
262 Возвращает (Idx == -1)? null : Sections[Idx].Value
```

<a id="sym-3980"></a>

## SetField

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 270 · method

```
SetField(string Name, string Value)
```

AST · строки 270–281

```
272 Объявляет — int Idx = Sections.FindIndex(x => x.Key == Name);
273 Если Idx == -1
275   Вызывает Sections.Add(new KeyValuePair<string,string>(Name, Value))
278 Иначе
279   Записывает в Sections[Idx] значение new KeyValuePair<string,string>(Name, Value)
```

<a id="sym-3981"></a>

## FromString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 288 · method

```
FromString(string Text)
```

AST · строки 288–333

```
290 Объявляет — P4Spec Spec = new P4Spec();
292 Объявляет — string[] Lines = Text.Split('\n');
293 Цикл — for(int LineIdx = 0; LineIdx < Lines.Length; LineIdx++)
295   Если Lines[LineIdx].EndsWith("\r")
297     Записывает в Lines[LineIdx] значение Lines[LineIdx].Substring(0, Lines[LineIdx].Length - 1)
299   Если !String.IsNullOrWhiteSpace(Lines[LineIdx]) && !Lines[LineIdx].StartsWith("#")
302     Объявляет — int SeparatorIdx = Lines[LineIdx].IndexOf(':');
303     Если SeparatorIdx == -1 || !Char.IsLetter(Lines[LineIdx][0])
305       Выбрасывает исключение — throw new P4Exception("Invalid spec format at line {0}: \"{1}\"", LineIdx, Lines[LineIdx]);
309     Объявляет — string SectionName = Lines[LineIdx].Substring(0, SeparatorIdx);
312     Объявляет — StringBuilder Value = new StringBuilder(Lines[LineIdx].Substring(SeparatorIdx + 1));
313     Цикл — for(; LineIdx + 1 < Lines.Length; LineIdx++)
315       Если Lines[LineIdx + 1].Length == 0
317         Вызывает Value.AppendLine()
319       Иначе
319         Если Lines[LineIdx + 1][0] == '\t'
321           Вызывает Value.AppendLine(Lines[LineIdx + 1].Substring(1))
324         Иначе
325           Выходит из ближайшего цикла или switch — break;
328     Вызывает Spec.Sections.Add(new KeyValuePair<string,string>(SectionName, Value.ToString().TrimEnd()))
332 Возвращает Spec
```

<a id="sym-3982"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 339 · method

```
ToString()
```

AST · строки 339–355

```
341 Объявляет — StringBuilder Result = new StringBuilder();
342 Перебор — foreach(KeyValuePair<string, string> Section in Sections)
344   Если Section.Value.Contains('\n')
346     Вызывает Result.AppendLine(Section.Key + ":\n\t" + Section.Value.Replace("\n", "\n\t"))
349   Иначе
350     Вызывает Result.AppendLine(Section.Key + ":\t" + Section.Value)
352   Вызывает Result.AppendLine()
354 Возвращает Result.ToString()
```

<a id="sym-3983"></a>

## P4IntegrationRecord

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 505 · method

```
P4IntegrationRecord(P4IntegrateAction Action, string OtherFile, int StartRevisionNumber, int EndRevisionNumber)
```

Границы Ctags · строки 505–511

```
507 Записывает в this.Action значение Action
508 Записывает в this.OtherFile значение OtherFile
509 Записывает в this.StartRevisionNumber значение StartRevisionNumber
510 Записывает в this.EndRevisionNumber значение EndRevisionNumber
```

<a id="sym-3984"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 517 · method

```
ToString()
```

AST · строки 517–527

```
519 Если StartRevisionNumber + 1 == EndRevisionNumber
521   Возвращает String.Format("{0} {1}#{2}", Action, OtherFile, EndRevisionNumber)
524 Иначе
525   Возвращает String.Format("{0} {1}#{2},#{3}", Action, OtherFile, StartRevisionNumber + 1, EndRevisionNumber)
```

<a id="sym-3985"></a>

## P4RevisionRecord

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 604 · method

```
P4RevisionRecord(int RevisionNumber, int ChangeNumber, P4Action Action, string Type, DateTime DateTime, string UserName, string ClientName, long FileSize, string Digest, string Description, P4IntegrationRecord[] Integrations)
```

Границы Ctags · строки 604–617

```
606 Записывает в this.RevisionNumber значение RevisionNumber
607 Записывает в this.ChangeNumber значение ChangeNumber
608 Записывает в this.Action значение Action
609 Записывает в this.Type значение Type
610 Записывает в this.DateTime значение DateTime
611 Записывает в this.UserName значение UserName
612 Записывает в this.ClientName значение ClientName
613 Записывает в this.Description значение Description
614 Записывает в this.FileSize значение FileSize
615 Записывает в this.Digest значение Digest
616 Записывает в this.Integrations значение Integrations
```

<a id="sym-3986"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 623 · method

```
ToString()
```

AST · строки 623–626

```
625 Возвращает String.Format("#{0} change {1} {2} on {3} by {4}@{5}", RevisionNumber, ChangeNumber, Action, DateTime, UserName, ClientName)
```

<a id="sym-3987"></a>

## P4FileRecord

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 649 · method

```
P4FileRecord(string DepotPath, P4RevisionRecord[] Revisions)
```

Границы Ctags · строки 649–653

```
651 Записывает в this.DepotPath значение DepotPath
652 Записывает в this.Revisions значение Revisions
```

<a id="sym-3988"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 659 · method

```
ToString()
```

AST · строки 659–662

```
661 Возвращает DepotPath
```

<a id="sym-3989"></a>

## P4StreamRecord

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 857 · method

```
P4StreamRecord(string Stream, DateTime Update, DateTime Access, string Owner, string Name, string Parent, P4StreamType Type, string Description, P4StreamOptions Options, Nullable<bool> FirmerThanParent, bool ChangeFlowsToParent, bool ChangeFlowsFromParent, string BaseParent)
```

Границы Ctags · строки 857–871

```
859 Записывает в this.Stream значение Stream
860 Записывает в this.Update значение Update
861 Записывает в this.Owner значение Owner
862 Записывает в this.Name значение Name
863 Записывает в this.Parent значение Parent
864 Записывает в this.Type значение Type
865 Записывает в this.Description значение Description
866 Записывает в this.Options значение Options
867 Записывает в this.FirmerThanParent значение FirmerThanParent
868 Записывает в this.ChangeFlowsToParent значение ChangeFlowsToParent
869 Записывает в this.ChangeFlowsFromParent значение ChangeFlowsFromParent
870 Записывает в this.BaseParent значение BaseParent
```

<a id="sym-3990"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 877 · method

```
ToString()
```

AST · строки 877–880

```
879 Возвращает Stream
```

<a id="sym-3991"></a>

## P4ReturnCode

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 949 · method

```
P4ReturnCode(string Code, P4SeverityCode Severity, P4GenericCode Generic, string Message)
```

Границы Ctags · строки 949–955

```
951 Записывает в this.Code значение Code
952 Записывает в this.Severity значение Severity
953 Записывает в this.Generic значение Generic
954 Записывает в this.Message значение Message
```

<a id="sym-3992"></a>

## ToString

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 961 · method

```
ToString()
```

AST · строки 961–964

```
963 Возвращает String.Format("{0}: {1} (Generic={2})", Code, Message, Generic)
```

<a id="sym-3993"></a>

## InitP4Environment

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1013 · method

```
InitP4Environment()
```

AST · строки 1013–1022

```
1016 Записывает в PerforceEnvironment значение new P4Environment(CmdEnv)
1018 Объявляет — PerforceSettings Settings = new PerforceSettings(PerforceEnvironment.ServerAndPort, PerforceEnvironment.User);
1019 Записывает в Settings.PreferNativeClient значение true
1020 Записывает в Settings.ClientName значение PerforceEnvironment.Client
1021 Записывает в PerforceSettings значение Settings
```

<a id="sym-3994"></a>

## InitDefaultP4Connection

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1027 · method

```
InitDefaultP4Connection()
```

AST · строки 1027–1030

```
1029 Записывает в PerforceConnection значение new P4Connection(User: P4Env.User, Client: P4Env.Client, ServerAndPort: P4Env.ServerAndPort)
```

<a id="sym-3995"></a>

## InitP4Support

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1098 · method

```
InitP4Support(List<CommandInfo> CommandsToExecute, Dictionary<string, Type> Commands)
```

AST · строки 1098–1132

```
1103 Вызывает Logger.LogDebug("Initializing AllowSubmit.")
1104 Если GlobalCommandLine.Submit || GlobalCommandLine.NoSubmit
1106   Записывает в AllowSubmit значение GlobalCommandLine.Submit
1109 Иначе
1110   Записывает в AllowSubmit значение Automation.IsBuildMachine
1112 Вызывает Logger.LogDebug("AllowSubmit={AllowSubmit}", AllowSubmit)
1115 Вызывает Logger.LogDebug("Initializing P4Enabled.")
1116 Если Automation.IsBuildMachine
1118   Записывает в P4Enabled значение !GlobalCommandLine.NoP4
1119   Записывает в P4CLRequired значение P4Enabled
1122 Иначе
1123   Объявляет — bool bRequireP4;
1124   Объявляет — bool bRequireCL;
1125   Вызывает CheckIfCommandsRequireP4(CommandsToExecute, Commands, out bRequireP4, out bRequireCL)
1127   Записывает в P4Enabled значение GlobalCommandLine.P4 || bRequireP4
1128   Записывает в P4CLRequired значение GlobalCommandLine.P4 || bRequireCL
1130 Вызывает Logger.LogDebug("P4Enabled={P4Enabled}", P4Enabled)
1131 Вызывает Logger.LogDebug("P4CLRequired={P4CLRequired}", P4CLRequired)
```

<a id="sym-3996"></a>

## CheckIfCommandsRequireP4

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1141 · method

```
CheckIfCommandsRequireP4(List<CommandInfo> CommandsToExecute, Dictionary<string, Type> Commands, out bool bRequireP4, out bool bRequireCL)
```

AST · строки 1141–1168

```
1143 Записывает в bRequireP4 значение false
1144 Записывает в bRequireCL значение false
1146 Перебор — foreach (CommandInfo CommandInfo in CommandsToExecute)
1148   Объявляет — Type Command;
1149   Если Commands.TryGetValue(CommandInfo.CommandName, out Command)
1151     Объявляет — var RequireP4Attributes = Command.GetCustomAttributes(typeof(RequireP4Attribute), true);
1152     Если !CommandUtils.IsNullOrEmpty(RequireP4Attributes)
1154       Если !GlobalCommandLine.P4
1156         Вызывает Logger.LogInformation("Command {CommandName} requires P4 functionality.", Command.Name)
1158       Записывает в bRequireP4 значение true
1160       Объявляет — var DoesNotNeedP4CLAttributes = Command.GetCustomAttributes(typeof(DoesNotNeedP4CLAttribute), true);
1161       Если CommandUtils.IsNullOrEmpty(DoesNotNeedP4CLAttributes)
1163         Записывает в bRequireCL значение true
```

<a id="sym-3997"></a>

## P4Label

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1182 · method

```
P4Label(string Name, DateTime Date)
```

Границы Ctags · строки 1182–1186

```
1184 Записывает в this.Name значение Name
1185 Записывает в this.Date значение Date
```

<a id="sym-3998"></a>

## P4Connection

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1215 · method

```
P4Connection(string User, string Client, string ServerAndPort = null, string P4LogPath = null, string AdditionalOpts = null)
```

Границы Ctags · строки 1215–1232

```
1217 Объявляет — var UserOpts = String.IsNullOrEmpty(User) ? "" : ("-u" + User + " ");
1218 Объявляет — var ClientOpts = String.IsNullOrEmpty(Client) ? "" : ("-c" + Client + " ");
1219 Объявляет — var ServerOpts = String.IsNullOrEmpty(ServerAndPort) ? "" : ("-p" + ServerAndPort + " ");
1220 Записывает в AdditionalOpts значение String.IsNullOrEmpty(AdditionalOpts) ? "" : AdditionalOpts + " "
1221 Записывает в GlobalOptions значение UserOpts + ClientOpts + ServerOpts + AdditionalOpts
1222 Записывает в GlobalOptionsWithoutClient значение UserOpts + ServerOpts + AdditionalOpts
1224 Если P4LogPath == null
1226   Записывает в LogPath значение CommandUtils.CombinePaths(CommandUtils.CmdEnv.LogFolder, String.Format("p4.log", Client))
1229 Иначе
1230   Записывает в LogPath значение P4LogPath
```

<a id="sym-3999"></a>

## NoSpewFilter

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1239 · method

```
NoSpewFilter(string Message)
```

AST · строки 1239–1242

```
1241 Возвращает null
```

<a id="sym-4000"></a>

## P4

Source/Programs/AutomationTool/AutomationUtils/P4Utils.cs, строка 1253 · method

```
P4(string CommandLine, string Input = null, bool AllowSpew = true, bool WithClient = true, bool SpewIsVerbose = false)
```

AST · строки 1253–1256

```
1255 Возвращает P4("", CommandLine, Input, AllowSpew, WithClient, SpewIsVerbose)
```

