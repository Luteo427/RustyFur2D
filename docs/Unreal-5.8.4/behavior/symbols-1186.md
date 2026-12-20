# Записи 1185001–1186000

[По модулям](README.md) · [Предыдущий том](symbols-1185.md) · [Следующий том](symbols-1187.md)

<a id="sym-1185001"></a>

## IMPLEMENT_MODULE

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(FAutomationWorkerModule,AutomationWorker)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1185002"></a>

## FAutomationWorkerModule::StartupModule

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 42 · function

```
void FAutomationWorkerModule::StartupModule()
```

AST · строки 42–48

```
44 Вызывает Initialize()
46 Вызывает FAutomationTestFramework::Get().PreTestingEvent.AddRaw(this, &FAutomationWorkerModule::HandlePreTestingEvent)
47 Вызывает FAutomationTestFramework::Get().PostTestingEvent.AddRaw(this, &FAutomationWorkerModule::HandlePostTestingEvent)
```

<a id="sym-1185003"></a>

## FAutomationWorkerModule::ShutdownModule

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 50 · function

```
void FAutomationWorkerModule::ShutdownModule()
```

AST · строки 50–54

```
52 Вызывает FAutomationTestFramework::Get().PreTestingEvent.RemoveAll(this)
53 Вызывает FAutomationTestFramework::Get().PostTestingEvent.RemoveAll(this)
```

<a id="sym-1185004"></a>

## FAutomationWorkerModule::SupportsDynamicReloading

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 56 · function

```
bool FAutomationWorkerModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-1185005"></a>

## FAutomationWorkerModule::Tick

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 65 · function

```
void FAutomationWorkerModule::Tick()
```

AST · строки 65–100

```
68 Объявляет — bool bAllLatentCommandsComplete = ExecuteLatentCommands();
69 Если (bAllLatentCommandsComplete)
72   Если (bExecutingNetworkCommandResults)
74     Вызывает ReportNetworkCommandComplete()
75     Записывает в bExecutingNetworkCommandResults значение false
79   Если (bExecuteNextNetworkCommand)
82     Объявляет — bool bAllNetworkCommandsComplete = ExecuteNetworkCommands();
83     Если (bAllNetworkCommandsComplete)
85       Вызывает ReportTestComplete()
89     Записывает в bExecutingNetworkCommandResults значение true
92     Записывает в bExecuteNextNetworkCommand значение false
96 Если (MessageEndpoint.IsValid())
98   Вызывает MessageEndpoint->ProcessInbox()
```

<a id="sym-1185006"></a>

## FAutomationWorkerModule::ExecuteLatentCommands

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 106 · function

```
bool FAutomationWorkerModule::ExecuteLatentCommands()
```

AST · строки 106–117

```
108 Объявляет — bool bAllLatentCommandsComplete = false;
110 Если (GIsAutomationTesting)
113   Записывает в bAllLatentCommandsComplete значение FAutomationTestFramework::Get().ExecuteLatentCommands()
116 Возвращает bAllLatentCommandsComplete
```

<a id="sym-1185007"></a>

## FAutomationWorkerModule::ExecuteNetworkCommands

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 120 · function

```
bool FAutomationWorkerModule::ExecuteNetworkCommands()
```

AST · строки 120–131

```
122 Объявляет — bool bAllLatentCommandsComplete = false;
124 Если (GIsAutomationTesting)
127   Записывает в bAllLatentCommandsComplete значение FAutomationTestFramework::Get().ExecuteNetworkCommands()
130 Возвращает bAllLatentCommandsComplete
```

<a id="sym-1185008"></a>

## FAutomationWorkerModule::Initialize

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 134 · function

```
void FAutomationWorkerModule::Initialize()
```

AST · строки 134–168

```
136 Если (FPlatformProcess::SupportsMultithreading())
139   Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FAutomationWorkerModule") .Handling<FAutomationWorkerFindWorkers>(this, &FAutomationWorkerModule::HandleFindWorkersMessage) .Handling<FAutomationWorkerNextNetworkCommandReply>(this, &FAutomationWorkerModule::HandleNextNetworkCommandReplyMessage) .Handling<FAutomationWorkerPing>(this, &FAutomationWorkerModule::HandlePingMessage) .Handling<FAutomationWorkerStartTestSession>(this, &FAutomationWorkerModule::HandleStartTestSession) .Handling<FAutomationWorkerStopTestSession>(this, &FAutomationWorkerModule::HandleStopTestSession) .Handling<FAutomationWorkerRequestTests>(this, &FAutomationWorkerModule::HandleRequestTestsMessage) .Handling<FAutomationWorkerRunTests>(this, &FAutomationWorkerModule::HandleRunTestsMessage) .Handling<FAutomationWorkerImageComparisonResults>(this, &FAutomationWorkerModule::HandleScreenShotCompared) .Handling<FAutomationWorkerTestDataResponse>(this, &FAutomationWorkerModule::HandleTestDataRetrieved) .Handling<FAutomationWorkerStopTests>(this, &FAutomationWorkerModule::HandleStopTestsMessage) .WithInbox()
152   Если (MessageEndpoint.IsValid())
154     Вызывает MessageEndpoint->Subscribe<FAutomationWorkerFindWorkers>()
157   Записывает в bExecuteNextNetworkCommand значение true
159 Иначе
161   Записывает в bExecuteNextNetworkCommand значение false
163 Записывает в ExecutionCount значение INDEX_NONE
164 Записывает в bExecutingNetworkCommandResults значение false
165 Записывает в bSendAnalytics значение false
167 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-DeviceTag="), DeviceTag)
```

<a id="sym-1185009"></a>

## FAutomationWorkerModule::ReportNetworkCommandComplete

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 170 · function

```
void FAutomationWorkerModule::ReportNetworkCommandComplete()
```

AST · строки 170–184

```
172 Если (GIsAutomationTesting)
174   Вызывает SendMessage( FMessageEndpoint::MakeMessage<FAutomationWorkerRequestNextNetworkCommand>(ExecutionCount), FAutomationWorkerRequestNextNetworkCommand::StaticStruct(), TestRequesterAddress)
178   Если (StopTestEvent.IsBound())
181     Записывает в bExecuteNextNetworkCommand значение true
```

<a id="sym-1185010"></a>

## FAutomationWorkerModule::ReportTestComplete

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 186 · function

```
void FAutomationWorkerModule::ReportTestComplete()
```

AST · строки 186–245

```
188 Если (GIsAutomationTesting)
191   Объявляет — bool bAllLatentCommandsComplete = FAutomationTestFramework::Get().ExecuteLatentCommands();
194   Объявляет — FAutomationTestExecutionInfo ExecutionInfo;
196   Объявляет — bool bSuccess = FAutomationTestFramework::Get().StopTest(ExecutionInfo);
198   Если (StopTestEvent.IsBound())
200     Вызывает StopTestEvent.Execute(bSuccess, TestName, ExecutionInfo)
202   Иначе
205     Объявляет — FAutomationWorkerRunTestsReply* Message = FMessageEndpoint::MakeMessage<FAutomationWorkerRunTestsReply>();
207     Записывает в Message->TestName значение TestName
208     Записывает в Message->ExecutionCount значение ExecutionCount
209     Записывает в Message->State значение bSuccess ? EAutomationState::Success : EAutomationState::Fail
210     Записывает в Message->Duration значение ExecutionInfo.Duration
212     Записывает в Message->Entries значение bPruneLogsOnSuccess && bSuccess ? ExecutionInfo.GetEntries().FilterByPredicate([](const FAutomationExecutionEntry& Entry) { return Entry.Event.Context != TEXT("log") || Entry.Event.Type != EAutomationEventType::Info ; }) : ExecutionInfo.GetEntries()
214     Записывает в Message->WarningTotal значение ExecutionInfo.GetWarningTotal()
215     Записывает в Message->ErrorTotal значение ExecutionInfo.GetErrorTotal()
218     Если (bSendAnalytics)
220       Если (!FAutomationAnalytics::IsInitialized())
222         Вызывает FAutomationAnalytics::Initialize()
224       Вызывает FAutomationAnalytics::FireEvent_AutomationTestResults(Message, BeautifiedTestName)
225       Вызывает SendAnalyticsEvents(ExecutionInfo.AnalyticsItems)
228     Если (ExecutionInfo.TelemetryItems.Num() > 0)
230       Вызывает HandleTelemetryData(ExecutionInfo.TelemetryStorage, FullTestPath, ExecutionInfo.TelemetryItems)
233     Вызывает SendMessage(Message, Message->StaticStruct(), TestRequesterAddress)
238   Вызывает TestRequesterAddress.Invalidate()
239   Записывает в ExecutionCount значение INDEX_NONE
240   Вызывает TestName.Empty()
241   Вызывает FullTestPath.Empty()
242   Вызывает BeautifiedTestName.Empty()
243   Вызывает StopTestEvent.Unbind()
```

<a id="sym-1185011"></a>

## FAutomationWorkerModule::ReportTestComplete::__anon94aa29fe0102

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 213 · function

```
FAutomationWorkerModule::ReportTestComplete::__anon94aa29fe0102(const FAutomationExecutionEntry& Entry)
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — []
213 Возвращает Entry.Event.Context != TEXT("log") || Entry.Event.Type != EAutomationEventType::Info
```

<a id="sym-1185012"></a>

## FAutomationWorkerModule::SendTests

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 248 · function

```
void FAutomationWorkerModule::SendTests(const FMessageAddress & ControllerAddress)
```

AST · строки 248–260

```
250 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Worker"))
251 Объявляет — FAutomationWorkerRequestTestsReplyComplete* Reply = FMessageEndpoint::MakeMessage<FAutomationWorkerRequestTestsReplyComplete>();
252 Цикл — for( int32 TestIndex = 0; TestIndex < TestInfo.Num(); TestIndex++ )
254   Вызывает Reply->Tests.Emplace(FAutomationWorkerSingleTestReply(TestInfo[TestIndex]))
257 Вызывает UE_LOGF(LogAutomationWorker, Log, "Set %d tests to %ls", TestInfo.Num(), *ControllerAddress.ToString())
259 Вызывает SendMessage(Reply, Reply->StaticStruct(), ControllerAddress)
```

<a id="sym-1185013"></a>

## FAutomationWorkerModule::SendMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 262 · function

```
void FAutomationWorkerModule::SendMessage(FAutomationWorkerMessageBase * Message,UScriptStruct * TypeInfo,const FMessageAddress & ControllerAddress)
```

AST · строки 262–275

```
264 Вызывает check(nullptr != Message)
266 Записывает в Message->InstanceId значение FApp::GetInstanceId()
267 Вызывает MessageEndpoint->Send( Message, TypeInfo, EMessageFlags::None, nullptr, TArrayBuilder<FMessageAddress>().Add(ControllerAddress), FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1185014"></a>

## FAutomationWorkerModule::HandleFindWorkersMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 280 · function

```
void FAutomationWorkerModule::HandleFindWorkersMessage(const FAutomationWorkerFindWorkers & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 280–308

```
282 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received FindWorkersMessage from %ls", *Context->GetSender().ToString())
285 Если ((Message.SessionId == FApp::GetSessionId()) && (Message.Changelist == 10000))
287   Ветка препроцессора — #if WITH_EDITOR
289     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
290     Если (AssetRegistryModule.Get().IsLoadingAssets())
292       Если (!AssetRegistryModule.Get().OnFilesLoaded().IsBoundToObject(this))
294         Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddLambda([this, Context] { SendWorkerFound(Context->GetSender()); } )
298         Вызывает GLog->Logf(ELogVerbosity::Log, TEXT("...Forcing Asset Registry Load For Automation"))
301     Фрагмент с неоднозначным синтаксисом — else
305   Вызывает SendWorkerFound(Context->GetSender())
```

<a id="sym-1185015"></a>

## FAutomationWorkerModule::HandleFindWorkersMessage::__anon94aa29fe0202

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 294 · function

```
FAutomationWorkerModule::HandleFindWorkersMessage::__anon94aa29fe0202
```

Лямбда AST · строки 294–296

```
294 Захват лямбды — [this, Context]
295 Вызывает SendWorkerFound(Context->GetSender())
```

<a id="sym-1185016"></a>

## FAutomationWorkerModule::SendWorkerFound

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 311 · function

```
void FAutomationWorkerModule::SendWorkerFound(const FMessageAddress & ControllerAddress)
```

AST · строки 311–340

```
313 Объявляет — FAutomationWorkerFindWorkersResponse* Response = FMessageEndpoint::MakeMessage<FAutomationWorkerFindWorkersResponse>();
315 Объявляет — FString OSMajorVersionString, OSSubVersionString;
316 Вызывает FPlatformMisc::GetOSVersions(OSMajorVersionString, OSSubVersionString)
318 Объявляет — FString OSVersionString = OSMajorVersionString + TEXT(" ") + OSSubVersionString;
319 Объявляет — FString CPUModelString = FPlatformMisc::GetCPUBrand().TrimStart();
321 Объявляет — FString DeviceName = DeviceTag.IsEmpty() ? FPlatformProcess::ComputerName() : DeviceTag;
323 Записывает в Response->DeviceName значение DeviceName
324 Записывает в Response->InstanceName значение FApp::GetInstanceName()
325 Записывает в Response->Platform значение FPlatformProperties::PlatformName()
326 Записывает в Response->SessionId значение FApp::GetSessionId()
327 Записывает в Response->OSVersionName значение OSVersionString
328 Записывает в Response->ModelName значение FPlatformMisc::GetDefaultDeviceProfileName()
329 Записывает в Response->GPUName значение FPlatformMisc::GetPrimaryGPUBrand()
330 Записывает в Response->CPUModelName значение CPUModelString
331 Записывает в Response->RAMInGB значение FPlatformMemory::GetPhysicalGBRam()
332 Записывает в Response->RHIName значение FApp::GetGraphicsRHI()
333 Ветка препроцессора — #if WITH_ENGINE && WITH_AUTOMATION_TESTS
334   Записывает в Response->RenderModeName значение AutomationCommon::GetRenderDetailsString()
335   Ветка препроцессора — #else
336     Записывает в Response->RenderModeName значение TEXT("Unknown")
339 Вызывает SendMessage(Response, Response->StaticStruct(), ControllerAddress)
```

<a id="sym-1185017"></a>

## FAutomationWorkerModule::HandleNextNetworkCommandReplyMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 343 · function

```
void FAutomationWorkerModule::HandleNextNetworkCommandReplyMessage(const FAutomationWorkerNextNetworkCommandReply & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 343–352

```
345 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received NextNetworkCommandReplyMessage from %ls", *Context->GetSender().ToString())
348 Записывает в bExecuteNextNetworkCommand значение true
351 Вызывает check(bExecutingNetworkCommandResults == false)
```

<a id="sym-1185018"></a>

## FAutomationWorkerModule::HandlePingMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 355 · function

```
void FAutomationWorkerModule::HandlePingMessage(const FAutomationWorkerPing & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 355–358

```
357 Вызывает SendMessage(FMessageEndpoint::MakeMessage<FAutomationWorkerPong>(), FAutomationWorkerPong::StaticStruct(), Context->GetSender())
```

<a id="sym-1185019"></a>

## FAutomationWorkerModule::HandleStartTestSession

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 361 · function

```
void FAutomationWorkerModule::HandleStartTestSession(const FAutomationWorkerStartTestSession & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 361–368

```
363 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received StartTestSession from %ls", *Context->GetSender().ToString())
365 Вызывает FAutomationTestFramework::Get().ResetTests()
366 Вызывает ActiveSection.Empty()
367 Вызывает FAutomationTestFramework::Get().OnBeforeAllTestsEvent.Broadcast()
```

<a id="sym-1185020"></a>

## FAutomationWorkerModule::HandleStopTestSession

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 370 · function

```
void FAutomationWorkerModule::HandleStopTestSession(const FAutomationWorkerStopTestSession & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 370–378

```
372 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received StopTestSession from %ls", *Context->GetSender().ToString())
375 Вызывает TriggerSectionNotifications()
377 Вызывает FAutomationTestFramework::Get().OnAfterAllTestsEvent.Broadcast()
```

<a id="sym-1185021"></a>

## FAutomationWorkerModule::HandleRequestTestsMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 381 · function

```
void FAutomationWorkerModule::HandleRequestTestsMessage(const FAutomationWorkerRequestTests & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 381–391

```
383 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received RequestTestsMessage from %ls", *Context->GetSender().ToString())
385 Вызывает FAutomationTestFramework::Get().LoadTestModules()
386 Вызывает FAutomationTestFramework::Get().SetDeveloperDirectoryIncluded(Message.DeveloperDirectoryIncluded)
387 Вызывает FAutomationTestFramework::Get().SetRequestedTestFilter((EAutomationTestFlags)Message.RequestedTestFlags)
388 Вызывает FAutomationTestFramework::Get().GetValidTestNames( TestInfo )
390 Вызывает SendTests(Context->GetSender())
```

<a id="sym-1185022"></a>

## FAutomationWorkerModule::HandlePreTestingEvent

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 394 · function

```
void FAutomationWorkerModule::HandlePreTestingEvent()
```

AST · строки 394–401

```
396 Ветка препроцессора — #if WITH_ENGINE
397   Вызывает FAutomationTestFramework::Get().OnScreenshotCaptured().BindRaw(this, &FAutomationWorkerModule::HandleScreenShotCapturedWithName)
398   Вызывает FAutomationTestFramework::Get().OnScreenshotAndTraceCaptured().BindRaw(this, &FAutomationWorkerModule::HandleScreenShotAndTraceCapturedWithName)
399   Вызывает FAutomationTestFramework::Get().OnScreenshotComparisonReport.AddRaw(this, &FAutomationWorkerModule::HandleScreenShotComparisonReport)
```

<a id="sym-1185023"></a>

## FAutomationWorkerModule::HandlePostTestingEvent

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 404 · function

```
void FAutomationWorkerModule::HandlePostTestingEvent()
```

AST · строки 404–411

```
406 Ветка препроцессора — #if WITH_ENGINE
407   Вызывает FAutomationTestFramework::Get().OnScreenshotAndTraceCaptured().Unbind()
408   Вызывает FAutomationTestFramework::Get().OnScreenshotCaptured().Unbind()
409   Вызывает FAutomationTestFramework::Get().OnScreenshotComparisonReport.RemoveAll(this)
```

<a id="sym-1185024"></a>

## FAutomationWorkerModule::HandleScreenShotCompared

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 414 · function

```
void FAutomationWorkerModule::HandleScreenShotCompared(const FAutomationWorkerImageComparisonResults & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 414–435

```
416 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received ScreenShotCompared from %ls", *Context->GetSender().ToString())
418 Если (Message.UniqueId != ActiveScreenshotComparisonId)
420   Вызывает UE_LOGF(LogAutomationWorker, Log, "Ignoring unexpected screenshot comparison result for %ls", *Message.ScreenshotPath)
421   Завершает вызов без значения
425 Объявляет — FAutomationScreenshotCompareResults CompareResults;
426 Записывает в CompareResults.UniqueId значение Message.UniqueId
427 Записывает в CompareResults.ScreenshotPath значение Message.ScreenshotPath
428 Записывает в CompareResults.bWasNew значение Message.bNew
429 Записывает в CompareResults.bWasSimilar значение Message.bSimilar
430 Записывает в CompareResults.MaxLocalDifference значение Message.MaxLocalDifference
431 Записывает в CompareResults.GlobalDifference значение Message.GlobalDifference
432 Записывает в CompareResults.ErrorMessage значение Message.ErrorMessage
434 Вызывает FAutomationTestFramework::Get().NotifyScreenshotComparisonComplete(CompareResults)
```

<a id="sym-1185025"></a>

## FAutomationWorkerModule::HandleTestDataRetrieved

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 437 · function

```
void FAutomationWorkerModule::HandleTestDataRetrieved(const FAutomationWorkerTestDataResponse & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 437–442

```
439 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received TestDataRetrieved from %ls", *Context->GetSender().ToString())
441 Вызывает FAutomationTestFramework::Get().NotifyTestDataRetrieved(Message.bIsNew, Message.JsonData)
```

<a id="sym-1185026"></a>

## FAutomationWorkerModule::HandlePerformanceDataRetrieved

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 444 · function

```
void FAutomationWorkerModule::HandlePerformanceDataRetrieved(const FAutomationWorkerPerformanceDataResponse & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 444–449

```
446 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received PerformanceDataRetrieved from %ls", *Context->GetSender().ToString())
448 Вызывает FAutomationTestFramework::Get().NotifyPerformanceDataRetrieved(Message.bSuccess, Message.ErrorMessage)
```

<a id="sym-1185027"></a>

## FAutomationWorkerModule::HandleScreenShotComparisonReport

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 452 · function

```
void FAutomationWorkerModule::HandleScreenShotComparisonReport(const FAutomationScreenshotCompareResults & Results)
```

AST · строки 452–469

```
454 Объявляет — FAutomationWorkerImageComparisonResults* Message = FMessageEndpoint::MakeMessage<FAutomationWorkerImageComparisonResults>();
456 Записывает в Message->ScreenshotPath значение Results.ScreenshotPath
457 Записывает в Message->UniqueId значение Results.UniqueId
458 Записывает в Message->bNew значение Results.bWasNew
459 Записывает в Message->bSimilar значение Results.bWasSimilar
460 Записывает в Message->ErrorMessage значение Results.ErrorMessage
461 Записывает в Message->MaxLocalDifference значение Results.MaxLocalDifference
462 Записывает в Message->GlobalDifference значение Results.GlobalDifference
463 Записывает в Message->IncomingFilePath значение Results.IncomingFilePath
464 Записывает в Message->ReportComparisonFilePath значение Results.ReportComparisonFilePath
465 Записывает в Message->ReportApprovedFilePath значение Results.ReportApprovedFilePath
466 Записывает в Message->ReportIncomingFilePath значение Results.ReportIncomingFilePath
468 Вызывает SendMessage(Message, Message->StaticStruct(), TestRequesterAddress)
```

<a id="sym-1185028"></a>

## FAutomationWorkerModule::HandleScreenShotCapturedWithName

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 471 · function

```
void FAutomationWorkerModule::HandleScreenShotCapturedWithName(const TArray<FColor> & RawImageData,const FAutomationScreenshotData & Data)
```

AST · строки 471–474

```
473 Вызывает HandleScreenShotAndTraceCapturedWithName(RawImageData, TArray<uint8>(), Data)
```

<a id="sym-1185029"></a>

## FAutomationWorkerModule::HandleScreenShotAndTraceCapturedWithName

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 476 · function

```
void FAutomationWorkerModule::HandleScreenShotAndTraceCapturedWithName(const TArray<FColor> & RawImageData,const TArray<uint8> & CapturedFrameTrace,const FAutomationScreenshotData & Data)
```

AST · строки 476–549

```
478 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
479   Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/ImageCompare"))
480   Объявляет — int32 NewHeight = Data.Height;
481   Объявляет — int32 NewWidth = Data.Width;
483   Объявляет — TArray64<uint8> CompressedBitmap;
484   Вызывает FImageUtils::PNGCompressImageArray(NewWidth, NewHeight, TArrayView64<const FColor>(RawImageData.GetData(), RawImageData.Num()), CompressedBitmap)
486   Объявляет — FAutomationScreenshotMetadata Metadata(Data);
489   Если (TestRequesterAddress.IsValid())
491     Объявляет — FAutomationWorkerScreenImage* Message = FMessageEndpoint::MakeMessage<FAutomationWorkerScreenImage>();
493     Записывает в Message->ScreenShotName значение Data.ScreenshotPath
494     Записывает в Message->ScreenImage значение CompressedBitmap
495     Записывает в Message->FrameTrace значение CapturedFrameTrace
496     Записывает в Message->Metadata значение Metadata
498     Вызывает UE_LOGF(LogAutomationWorker, Log, "Sending screenshot %ls to %ls", *Message->ScreenShotName, *TestRequesterAddress.ToString())
500     Записывает в ActiveScreenshotComparisonId значение Metadata.Id
502     Вызывает SendMessage(Message, Message->StaticStruct(), TestRequesterAddress)
504   Иначе
507     Объявляет — const bool bTree = true;
509     Объявляет — FString LocalFile = AutomationCommon::GetLocalPathForScreenshot(Data.ScreenshotPath);
510     Объявляет — FString LocalTraceFile = FPaths::ChangeExtension(LocalFile, TEXT(".rdc"));
511     Объявляет — FString DirectoryPath = FPaths::GetPath(LocalFile);
513     Вызывает UE_LOGF(LogAutomationWorker, Log, "Saving screenshot %ls as %ls",*Data.ScreenshotPath, *LocalFile)
515     Если (!IFileManager::Get().MakeDirectory(*DirectoryPath, bTree))
517       Вызывает UE_LOGF(LogAutomationWorker, Error, "Failed to create directory %ls for incoming screenshot", *DirectoryPath)
518       Завершает вызов без значения
521     Если (!FFileHelper::SaveArrayToFile(CompressedBitmap, *LocalFile))
523       Объявляет — uint32 WriteErrorCode = FPlatformMisc::GetLastError();
524       Объявляет — TCHAR WriteErrorBuffer[2048];
525       Вызывает FPlatformMisc::GetSystemErrorMessage(WriteErrorBuffer, 2048, WriteErrorCode)
526       Вызывает UE_LOGF(LogAutomationWorker, Warning, "Fail to save screenshot to %ls. WriteError: %u (%ls)", *LocalFile, WriteErrorCode, WriteErrorBuffer)
527       Завершает вызов без значения
530     Если (CapturedFrameTrace.Num() > 0)
532       Если (!FFileHelper::SaveArrayToFile(CapturedFrameTrace, *LocalTraceFile))
534         Объявляет — uint32 WriteErrorCode = FPlatformMisc::GetLastError();
535         Объявляет — TCHAR WriteErrorBuffer[2048];
536         Вызывает FPlatformMisc::GetSystemErrorMessage(WriteErrorBuffer, 2048, WriteErrorCode)
537         Вызывает UE_LOGF(LogAutomationWorker, Warning, "Failed to save frame trace to %ls. WriteError: %u (%ls)", *LocalTraceFile, WriteErrorCode, WriteErrorBuffer)
541     Объявляет — FString Json;
542     Если ( FJsonObjectConverter::UStructToJsonObjectString(Metadata, Json) )
544       Объявляет — FString MetadataPath = FPaths::ChangeExtension(LocalFile, TEXT("json"));
545       Вызывает FFileHelper::SaveStringToFile(Json, *MetadataPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
```

<a id="sym-1185030"></a>

## GetRHIForAutomation

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 552 · function

```
TSet<FName> GetRHIForAutomation()
```

AST · строки 552–576

```
554 Объявляет — FString RHI = FApp::GetGraphicsRHI();
555 Ветка препроцессора — #if WITH_ENGINE
556   Объявляет — FString FeatureLevel = LexToString(GMaxRHIFeatureLevel);
557   Ветка препроцессора — #else
558     Объявляет — FString FeatureLevel = "N/A";
561 Если (RHI.IsEmpty())
563   Записывает в RHI значение FParse::Param(FCommandLine::Get(), TEXT("nullrhi"))? LexToString(ETEST_RHI_Options::Null) : TEXT("N/A")
565 Иначе
568   Объявляет — int Pos;
569   Если (RHI.FindChar(*TEXT("("), Pos))
571     Записывает в RHI значение RHI.Left(Pos).TrimEnd()
575 Возвращает TSet<FName> {FName(RHI), FName(FeatureLevel)}
```

<a id="sym-1185031"></a>

## FAutomationWorkerModule::IsTestExcluded

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 578 · function

```
bool FAutomationWorkerModule::IsTestExcluded(const FString & InTestToRun,FString * OutReason,bool * OutWarn) const
```

AST · строки 578–620

```
580 Объявляет — FName SkipReason;
581 Объявляет — UAutomationTestExcludelist* Excludelist = UAutomationTestExcludelist::Get();
582 Вызывает check(nullptr != Excludelist)
584 Объявляет — static const TSet<FName> RHI = GetRHIForAutomation();
585 Объявляет — static const FName Platform = FPlatformProperties::IniPlatformName();
586 Если (Excludelist->IsTestExcluded(InTestToRun, Platform, RHI, &SkipReason, OutWarn))
588   Если (OutReason)
590     Записывает в (*OutReason) значение (SkipReason.IsNone() ? TEXT("unknown reason") : SkipReason.ToString())
591     Обновляет (*OutReason) операцией += с TEXT(" [config]")
593     Если (const FAutomationTestExcludelistEntry* Entry = Excludelist->GetExcludeTestEntry(InTestToRun))
595       Если (!Entry->Platforms.IsEmpty())
597         Обновляет (*OutReason) операцией += с TEXT(" [")
598         Обновляет (*OutReason) операцией += с Platform.ToString()
599         Обновляет (*OutReason) операцией += с TEXT("]")
602       Объявляет — FString Filename = Excludelist->GetConfigFilenameForEntry(*Entry, Platform);
604       Если (!Filename.IsEmpty())
606         Записывает в Filename значение FPaths::ConvertRelativePathToFull(Filename)
607         Вызывает FPaths::MakePlatformFilename(Filename)
608         Обновляет *OutReason операцией += с TEXT(" [")
609         Обновляет *OutReason операцией += с Filename
611         Обновляет *OutReason операцией += с TEXT("(1)]")
616   Возвращает true
619 Возвращает false
```

<a id="sym-1185032"></a>

## FAutomationWorkerModule::HandleRunTestsMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 622 · function

```
void FAutomationWorkerModule::HandleRunTestsMessage(const FAutomationWorkerRunTests & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 622–700

```
624 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received RunTests %ls from %ls", *Message.BeautifiedTestName, *Context->GetSender().ToString())
626 Вызывает LLM_SCOPE_BYNAME(TEXT("AutomationTest/Worker"))
628 Если (TestRequesterAddress.IsValid() && !TestName.IsEmpty())
630   Если (TestRequesterAddress == Context->GetSender())
632     Вызывает UE_LOGF(LogAutomationWorker, Log, "Worker is already running test '%ls' from %ls. Request is ignored.", *BeautifiedTestName, *TestRequesterAddress.ToString())
633     Завершает вызов без значения
636   Объявляет — FString LogMessage = FString::Format(TEXT("Worker is already running test '{0}' from {1}. '{2}' won't be run."), { *BeautifiedTestName, *TestRequesterAddress.ToString(), *Message.BeautifiedTestName });
638   Вызывает UE_LOGF(LogAutomationWorker, Warning, "%ls", *LogMessage)
641   Объявляет — FAutomationWorkerRunTestsReply* OutMessage = FMessageEndpoint::MakeMessage<FAutomationWorkerRunTestsReply>();
642   Записывает в OutMessage->TestName значение Message.TestName
643   Записывает в OutMessage->ExecutionCount значение Message.ExecutionCount
644   Записывает в OutMessage->State значение EAutomationState::Skipped
645   Вызывает OutMessage->Entries.Add(FAutomationExecutionEntry(FAutomationEvent(EAutomationEventType::Error, LogMessage)))
646   Записывает в OutMessage->ErrorTotal значение 1
647   Вызывает SendMessage(OutMessage, OutMessage->StaticStruct(), Context->GetSender())
649   Завершает вызов без значения
653 Объявляет — FString SkipReason;
654 Объявляет — bool bWarn(false);
655 Объявляет — FAutomationTestFramework& AutomationTestFramework = FAutomationTestFramework::Get();
656 Если (!AutomationTestFramework.CanRunTestInEnvironment(Message.TestName, &SkipReason, &bWarn) || IsTestExcluded(Message.FullTestPath, &SkipReason, &bWarn))
659   Объявляет — FString SkippingMessage = FString::Format(TEXT("Test Skipped. Name={{0}} Reason={{1}} Path={{2}}"), { *Message.BeautifiedTestName, *SkipReason, *Message.FullTestPath });
662   Если (bWarn)
664     Вызывает UE_LOGF(LogAutomationWorker, Warning, "%ls", *SkippingMessage)
666   Иначе
668     Вызывает UE_LOGF(LogAutomationWorker, Display, "%ls", *SkippingMessage)
671   Объявляет — FAutomationWorkerRunTestsReply* OutMessage = FMessageEndpoint::MakeMessage<FAutomationWorkerRunTestsReply>();
672   Записывает в OutMessage->TestName значение Message.TestName
673   Записывает в OutMessage->ExecutionCount значение Message.ExecutionCount
674   Записывает в OutMessage->State значение EAutomationState::Skipped
675   Вызывает OutMessage->Entries.Add(FAutomationExecutionEntry(FAutomationEvent(EAutomationEventType::Info, FString::Printf(TEXT("Skipping test: %s"), *SkipReason))))
676   Вызывает SendMessage(OutMessage, OutMessage->StaticStruct(), Context->GetSender())
678   Завершает вызов без значения
681 Записывает в ExecutionCount значение Message.ExecutionCount
682 Записывает в TestName значение Message.TestName
683 Записывает в BeautifiedTestName значение Message.BeautifiedTestName
684 Записывает в FullTestPath значение Message.FullTestPath
685 Записывает в bSendAnalytics значение Message.bSendAnalytics
686 Записывает в bPruneLogsOnSuccess значение Message.bPruneLogsOnSuccess
687 Записывает в TestRequesterAddress значение Context->GetSender()
688 Записывает в ActiveScreenshotComparisonId значение FGuid()
691 Записывает в bExecuteNextNetworkCommand значение true
694 Записывает в bExecutingNetworkCommandResults значение false
697 Вызывает TriggerSectionNotifications()
699 Вызывает FAutomationTestFramework::Get().StartTestByName(Message.TestName, Message.RoleIndex, Message.FullTestPath)
```

<a id="sym-1185033"></a>

## FAutomationWorkerModule::TriggerSectionNotifications

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 702 · function

```
void FAutomationWorkerModule::TriggerSectionNotifications()
```

AST · строки 702–774

```
704 Если (FullTestPath.IsEmpty())
707   Если (!ActiveSection.IsEmpty())
709     Если (FAutomationTestFramework::Get().IsAnyOnLeavingTestSectionBound())
711       Вызывает FAutomationTestFramework::Get().TriggerOnLeavingTestSection(ActiveSection)
712       Объявляет — int32 Pos;
713       Цикл с условием — while (ActiveSection.FindLastChar('.', Pos))
715         Вызывает ActiveSection.LeftInline(Pos)
716         Вызывает FAutomationTestFramework::Get().TriggerOnLeavingTestSection(ActiveSection)
719     Вызывает ActiveSection.Empty()
721   Завершает вызов без значения
724 Если (!FAutomationTestFramework::Get().IsAnyOnEnteringTestSectionBound() && !FAutomationTestFramework::Get().IsAnyOnLeavingTestSectionBound())
727   Завершает вызов без значения
731 Объявляет — TArray<FString> NestingSections;
733 Объявляет — int32 Pos;
734 Объявляет — FString Section = FullTestPath;
735 Цикл с условием — while (Section.FindLastChar('.', Pos))
737   Вызывает Section.LeftInline(Pos)
738   Если (ActiveSection.IsEmpty() || !ActiveSection.StartsWith(Section))
740     Вызывает NestingSections.Add(Section)
742   Иначе
744     Выходит из ближайшего цикла или switch — break;
749 Если (NestingSections.Num() > 0)
752   Если (!ActiveSection.IsEmpty() && FAutomationTestFramework::Get().IsAnyOnLeavingTestSectionBound())
754     Объявляет — const FString TargetSection = NestingSections[0];
755     Объявляет — int32 Pos;
756     Цикл с условием — while (!TargetSection.StartsWith(ActiveSection) && ActiveSection.FindLastChar('.', Pos))
758       Вызывает FAutomationTestFramework::Get().TriggerOnLeavingTestSection(ActiveSection)
759       Вызывает ActiveSection.LeftInline(Pos)
764   Записывает в ActiveSection значение NestingSections[0]
765   Если (FAutomationTestFramework::Get().IsAnyOnEnteringTestSectionBound())
767     Вызывает Algo::Reverse(NestingSections)
768     Перебор — for (const FString& Section : NestingSections)
770       Вызывает FAutomationTestFramework::Get().TriggerOnEnteringTestSection(Section)
```

<a id="sym-1185034"></a>

## FAutomationWorkerModule::HandleStopTestsMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 776 · function

```
void FAutomationWorkerModule::HandleStopTestsMessage(const FAutomationWorkerStopTests & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 776–785

```
778 Вызывает UE_LOGF(LogAutomationWorker, Log, "Received StopTests from %ls", *Context->GetSender().ToString())
780 Если (GIsAutomationTesting)
782   Вызывает FAutomationTestFramework::Get().DequeueAllCommands()
784 Вызывает ReportTestComplete()
```

<a id="sym-1185035"></a>

## FAutomationWorkerModule::SendAnalyticsEvents

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 789 · function

```
void FAutomationWorkerModule::SendAnalyticsEvents(TArray<FString> & InAnalyticsItems)
```

AST · строки 789–805

```
791 Цикл — for (int32 i = 0; i < InAnalyticsItems.Num(); ++i)
793   Объявляет — FString EventString = InAnalyticsItems[i];
794   Если ( EventString.EndsWith( TEXT( ",PERF" ) ) )
797     Вызывает EventString.LeftInline( EventString.Len() - 5, EAllowShrinking::No)
799     Объявляет — FAutomationPerformanceSnapshot PerfSnapshot;
800     Вызывает PerfSnapshot.FromCommaDelimitedString( EventString )
802     Вызывает RecordPerformanceAnalytics( PerfSnapshot )
```

<a id="sym-1185036"></a>

## FAutomationWorkerModule::HandleTelemetryData

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 807 · function

```
void FAutomationWorkerModule::HandleTelemetryData(const FString & StorageName,const FString & InTestName,const TArray<FAutomationTelemetryData> & InItems)
```

AST · строки 807–823

```
809 Объявляет — FAutomationWorkerTelemetryData* Message = FMessageEndpoint::MakeMessage<FAutomationWorkerTelemetryData>();
811 Записывает в Message->Storage значение StorageName
812 Записывает в Message->Platform значение FPlatformProperties::PlatformName()
813 Записывает в Message->Configuration значение LexToString(FApp::GetBuildConfiguration())
814 Записывает в Message->TestName значение InTestName
815 Перебор — for (const FAutomationTelemetryData& Item : InItems)
817   Вызывает Message->Items.Add(FAutomationWorkerTelemetryItem(Item))
820 Вызывает UE_LOGF(LogAutomationWorker, Log, "Sending Telemetry Data for %ls", *Message->TestName)
822 Вызывает SendMessage(Message, Message->StaticStruct(), TestRequesterAddress)
```

<a id="sym-1185037"></a>

## FAutomationWorkerModule::RecordPerformanceAnalytics

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.cpp, строка 825 · function

```
void FAutomationWorkerModule::RecordPerformanceAnalytics(const FAutomationPerformanceSnapshot & PerfSnapshot)
```

Передаёт управление FAutomationAnalytics::FireEvent_FPSCapture с аргументами PerfSnapshot. Сам вызов записан как отдельная инструкция.

AST · строки 825–830

```
829 Вызывает FAutomationAnalytics::FireEvent_FPSCapture(PerfSnapshot)
```

<a id="sym-1185038"></a>

## FAutomationWorkerModule::StartupModule

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 39 · prototype

```
void FAutomationWorkerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185002)

<a id="sym-1185039"></a>

## FAutomationWorkerModule::ShutdownModule

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 40 · prototype

```
void FAutomationWorkerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185003)

<a id="sym-1185040"></a>

## FAutomationWorkerModule::SupportsDynamicReloading

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 41 · prototype

```
bool FAutomationWorkerModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185004)

<a id="sym-1185041"></a>

## FAutomationWorkerModule::Tick

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 47 · prototype

```
void FAutomationWorkerModule::Tick()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185005)

<a id="sym-1185042"></a>

## FAutomationWorkerModule::ExecuteLatentCommands

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 52 · prototype

```
bool FAutomationWorkerModule::ExecuteLatentCommands()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185006)

Комментарий исходника

```
Execute all latent commands and when complete send results message back to the automation controller.
```

<a id="sym-1185043"></a>

## FAutomationWorkerModule::ExecuteNetworkCommands

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 55 · prototype

```
bool FAutomationWorkerModule::ExecuteNetworkCommands()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185007)

Комментарий исходника

```
Execute all network commands and when complete send results message back to the automation controller.
```

<a id="sym-1185044"></a>

## FAutomationWorkerModule::Initialize

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 58 · prototype

```
void FAutomationWorkerModule::Initialize()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185008)

Комментарий исходника

```
Initializes the automation worker.
```

<a id="sym-1185045"></a>

## FAutomationWorkerModule::ReportNetworkCommandComplete

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 61 · prototype

```
void FAutomationWorkerModule::ReportNetworkCommandComplete()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185009)

Комментарий исходника

```
Network phase is complete (if there were any network commands).  Send ping back to the controller.
```

<a id="sym-1185046"></a>

## FAutomationWorkerModule::ReportTestComplete

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 64 · prototype

```
void FAutomationWorkerModule::ReportTestComplete()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185010)

Комментарий исходника

```
Test is complete. Send results back to controller.
```

<a id="sym-1185047"></a>

## FAutomationWorkerModule::SendTests

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 71 · prototype

```
void FAutomationWorkerModule::SendTests(const FMessageAddress & ControllerAddress)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185012)

Комментарий исходника

```
Send a list of all the tests supported by the worker

@param ControllerAddress The message address of the controller that requested the tests.
```

<a id="sym-1185048"></a>

## FAutomationWorkerModule::SendMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 80 · prototype

```
void FAutomationWorkerModule::SendMessage(FAutomationWorkerMessageBase * Message,UScriptStruct * TypeInfo,const FMessageAddress & ControllerAddress)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185013)

Комментарий исходника

```
Send a message in an unified way with passing correct Instance Id into the message we are going to send.

@param Message The message to be sent.
@param TypeInfo The type information about the message to be sent.
@param ControllerAddress The message address of the receiver.
```

<a id="sym-1185049"></a>

## FAutomationWorkerModule::HandleFindWorkersMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 85 · prototype

```
void FAutomationWorkerModule::HandleFindWorkersMessage(const FAutomationWorkerFindWorkers & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185014)

Комментарий исходника

```
Handles FAutomationWorkerFindWorkers messages.
```

<a id="sym-1185050"></a>

## FAutomationWorkerModule::SendWorkerFound

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 88 · prototype

```
void FAutomationWorkerModule::SendWorkerFound(const FMessageAddress & ControllerAddress)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185016)

Комментарий исходника

```
Deferred handler for sending "find worker" response in case the asset registry isn't loaded yet.
```

<a id="sym-1185051"></a>

## FAutomationWorkerModule::HandleMessageEndpointShutdown

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 91 · prototype

```
void FAutomationWorkerModule::HandleMessageEndpointShutdown()
```

Комментарий исходника

```
Handles message endpoint shutdowns.
```

<a id="sym-1185052"></a>

## FAutomationWorkerModule::HandleNextNetworkCommandReplyMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 94 · prototype

```
void FAutomationWorkerModule::HandleNextNetworkCommandReplyMessage(const FAutomationWorkerNextNetworkCommandReply & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185017)

Комментарий исходника

```
Handles FAutomationWorkerNextNetworkCommandReply messages.
```

<a id="sym-1185053"></a>

## FAutomationWorkerModule::HandlePingMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 97 · prototype

```
void FAutomationWorkerModule::HandlePingMessage(const FAutomationWorkerPing & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185018)

Комментарий исходника

```
Handles FAutomationWorkerPing messages.
```

<a id="sym-1185054"></a>

## FAutomationWorkerModule::HandleStartTestSession

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 100 · prototype

```
void FAutomationWorkerModule::HandleStartTestSession(const FAutomationWorkerStartTestSession & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185019)

Комментарий исходника

```
Handles FAutomationWorkerStartTestSession messages.
```

<a id="sym-1185055"></a>

## FAutomationWorkerModule::HandleStopTestSession

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 103 · prototype

```
void FAutomationWorkerModule::HandleStopTestSession(const FAutomationWorkerStopTestSession & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185020)

Комментарий исходника

```
Handles FAutomationWorkerStopTestSession messages.
```

<a id="sym-1185056"></a>

## FAutomationWorkerModule::HandleRequestTestsMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 106 · prototype

```
void FAutomationWorkerModule::HandleRequestTestsMessage(const FAutomationWorkerRequestTests & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185021)

Комментарий исходника

```
Handles FAutomationWorkerRequestTests messages.
```

<a id="sym-1185057"></a>

## FAutomationWorkerModule::HandleRunTestsMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 109 · prototype

```
void FAutomationWorkerModule::HandleRunTestsMessage(const FAutomationWorkerRunTests & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185032)

Комментарий исходника

```
Handles FAutomationWorkerRunTests messages.
```

<a id="sym-1185058"></a>

## FAutomationWorkerModule::HandleStopTestsMessage

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 112 · prototype

```
void FAutomationWorkerModule::HandleStopTestsMessage(const struct FAutomationWorkerStopTests & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185034)

Комментарий исходника

```
Handles FAutomationWorkerStopTests messages.
```

<a id="sym-1185059"></a>

## FAutomationWorkerModule::HandleScreenShotCompared

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 115 · prototype

```
void FAutomationWorkerModule::HandleScreenShotCompared(const FAutomationWorkerImageComparisonResults & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185024)

Комментарий исходника

```
Handles FAutomationWorkerImageComparisonResults messages.
```

<a id="sym-1185060"></a>

## FAutomationWorkerModule::HandleTestDataRetrieved

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 118 · prototype

```
void FAutomationWorkerModule::HandleTestDataRetrieved(const FAutomationWorkerTestDataResponse & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185025)

Комментарий исходника

```
Handles FAutomationWorkerTestDataResponse messages.
```

<a id="sym-1185061"></a>

## FAutomationWorkerModule::HandlePerformanceDataRetrieved

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 121 · prototype

```
void FAutomationWorkerModule::HandlePerformanceDataRetrieved(const FAutomationWorkerPerformanceDataResponse & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185026)

Комментарий исходника

```
Handles FAutomationWorkerPerformanceDataResponse messages.
```

<a id="sym-1185062"></a>

## FAutomationWorkerModule::HandleTelemetryData

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 124 · prototype

```
void FAutomationWorkerModule::HandleTelemetryData(const FString & StorageName,const FString & InTestName,const TArray<FAutomationTelemetryData> & InItems)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185036)

Комментарий исходника

```
Dispatches telemetry data to data collector
```

<a id="sym-1185063"></a>

## FAutomationWorkerModule::HandlePreTestingEvent

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 127 · prototype

```
void FAutomationWorkerModule::HandlePreTestingEvent()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185022)

Комментарий исходника

```
Handles FAutomationTestFramework PreTestingEvents.
```

<a id="sym-1185064"></a>

## FAutomationWorkerModule::HandlePostTestingEvent

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 130 · prototype

```
void FAutomationWorkerModule::HandlePostTestingEvent()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185023)

Комментарий исходника

```
Handles FAutomationTestFramework PostTestingEvents.
```

<a id="sym-1185065"></a>

## FAutomationWorkerModule::HandleScreenShotCapturedWithName

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 134 · prototype

```
void FAutomationWorkerModule::HandleScreenShotCapturedWithName(const TArray<FColor> & RawImageData,const FAutomationScreenshotData & Data)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185028)

Комментарий исходника

```
Invoked when we have screen shot to send.
```

<a id="sym-1185066"></a>

## FAutomationWorkerModule::HandleScreenShotAndTraceCapturedWithName

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 137 · prototype

```
void FAutomationWorkerModule::HandleScreenShotAndTraceCapturedWithName(const TArray<FColor> & RawImageData,const TArray<uint8> & CapturedFrameTrace,const FAutomationScreenshotData & Data)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185029)

Комментарий исходника

```
Invoked when we have screen shot and frame trace to send.
```

<a id="sym-1185067"></a>

## FAutomationWorkerModule::HandleScreenShotComparisonReport

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 140 · prototype

```
void FAutomationWorkerModule::HandleScreenShotComparisonReport(const FAutomationScreenshotCompareResults & Results)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185027)

Комментарий исходника

```
Invoked when we have a screenshot comparison result to send.
```

<a id="sym-1185068"></a>

## FAutomationWorkerModule::SendAnalyticsEvents

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 144 · prototype

```
void FAutomationWorkerModule::SendAnalyticsEvents(TArray<FString> & InAnalyticsItems)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185035)

Комментарий исходника

```
Dispatches analytics events to the data collector.
```

<a id="sym-1185069"></a>

## FAutomationWorkerModule::RecordPerformanceAnalytics

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 147 · prototype

```
void FAutomationWorkerModule::RecordPerformanceAnalytics(const FAutomationPerformanceSnapshot & PerfSnapshot)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185037)

Комментарий исходника

```
Helper for Performance Capture Analytics.
```

<a id="sym-1185070"></a>

## FAutomationWorkerModule::IsTestExcluded

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 150 · prototype

```
bool FAutomationWorkerModule::IsTestExcluded(const FString & InTestToRun,FString * OutReason,bool * OutWarn) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185031)

Комментарий исходника

```
Checks whether the test is in exclusion list.
```

<a id="sym-1185071"></a>

## FAutomationWorkerModule::TriggerSectionNotifications

Source/Runtime/AutomationWorker/Private/AutomationWorkerModule.h, строка 153 · prototype

```
void FAutomationWorkerModule::TriggerSectionNotifications()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185033)

Комментарий исходника

```
Trigger Notifications when entering and leaving section
```

<a id="sym-1185072"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AutomationWorker/Private/AutomationWorkerPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAutomationAnalytics,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1185073"></a>

## FAutomationPerformanceSnapshot::ToCommaDelimetedString

Source/Runtime/AutomationWorker/Public/IAutomationWorkerModule.h, строка 28 · function

```
FString FAutomationPerformanceSnapshot::ToCommaDelimetedString() const
```

AST · строки 28–42

```
30 Возвращает Changelist + TEXT( "," ) + BuildConfiguration + TEXT( "," ) + MapName + TEXT( "," ) + SequenceName + TEXT( "," ) + AverageFPS + TEXT( "," ) + AverageFrameTime + TEXT( "," ) + AverageGameThreadTime + TEXT( "," ) + AverageRenderThreadTime + TEXT( "," ) + AverageGPUTime + TEXT( "," ) + PercentOfFramesAtLeast30FPS + TEXT( "," ) + PercentOfFramesAtLeast60FPS
```

<a id="sym-1185074"></a>

## FAutomationPerformanceSnapshot::FromCommaDelimitedString

Source/Runtime/AutomationWorker/Public/IAutomationWorkerModule.h, строка 45 · function

```
void FAutomationPerformanceSnapshot::FromCommaDelimitedString(const FString & CommaDelimitedString)
```

AST · строки 45–63

```
47 Объявляет — TArray<FString> Values;
48 Объявляет — const bool bCullEmpty = false;
49 Вызывает CommaDelimitedString.ParseIntoArray( Values, TEXT( "," ), bCullEmpty )
51 Объявляет — int32 NextValue = 0;
52 Записывает в Changelist значение Values[ NextValue++ ]
53 Записывает в BuildConfiguration значение Values[ NextValue++ ]
54 Записывает в MapName значение Values[ NextValue++ ]
55 Записывает в SequenceName значение Values[ NextValue++ ]
56 Записывает в AverageFPS значение Values[ NextValue++ ]
57 Записывает в AverageFrameTime значение Values[ NextValue++ ]
58 Записывает в AverageGameThreadTime значение Values[ NextValue++ ]
59 Записывает в AverageRenderThreadTime значение Values[ NextValue++ ]
60 Записывает в AverageGPUTime значение Values[ NextValue++ ]
61 Записывает в PercentOfFramesAtLeast30FPS значение Values[ NextValue++ ]
62 Записывает в PercentOfFramesAtLeast60FPS значение Values[ NextValue++ ]
```

<a id="sym-1185075"></a>

## IAutomationWorkerModule::DECLARE_DELEGATE_ThreeParams

Source/Runtime/AutomationWorker/Public/IAutomationWorkerModule.h, строка 75 · prototype

```
IAutomationWorkerModule::DECLARE_DELEGATE_ThreeParams(FStopTestEvent,bool,FString,class FAutomationTestExecutionInfo const &)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (FStopTestEvent,bool,FString,class FAutomationTestExecutionInfo const &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1185076"></a>

## IAutomationWorkerModule::Tick

Source/Runtime/AutomationWorker/Public/IAutomationWorkerModule.h, строка 80 · prototype

```
void IAutomationWorkerModule::Tick()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1185077"></a>

## IAutomationWorkerModule::IAutomationWorkerModule

Source/Runtime/AutomationWorker/Public/IAutomationWorkerModule.h, строка 92 · function

```
IAutomationWorkerModule::IAutomationWorkerModule()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1185078"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBinkAudioDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1185079"></a>

## BinkAudioInfo::LogOnce

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 31 · function

```
void BinkAudioInfo::LogOnce(BinkAudioFileHeader & Header)
```

AST · строки 31–49

```
33 Объявляет — static std::atomic<bool> bLogHeader = true;
34 Если (bLogHeader.exchange(false))
36   Вызывает UE_LOG(LogBinkAudioDecoder, Log, TEXT("FBinkAudioInfo::ParseHeader: BEGIN LOG HEADER"))
37   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.tag = %d", Header.tag)
38   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.version = %d", Header.version)
39   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.channels = %d", Header.channels)
40   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.PADDING = %d", Header.PADDING)
41   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.rate = %d", Header.rate)
42   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.sample_count = %d", Header.sample_count)
43   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.max_comp_space_needed = %d", Header.max_comp_space_needed)
44   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.flags = %d", Header.flags)
45   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.output_file_size = %d", Header.seek_table_entry_count)
46   Вызывает UE_LOGF(LogBinkAudioDecoder, Log, "Header.blocks_per_seek_table_entry = %d", Header.blocks_per_seek_table_entry)
47   Вызывает UE_LOG(LogBinkAudioDecoder, Log, TEXT("FBinkAudioInfo::ParseHeader: END LOG HEADER"))
```

<a id="sym-1185080"></a>

## BinkAudioDecoder::StreamChannels

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 85 · function

```
uint8 * BinkAudioDecoder::StreamChannels()
```

AST · строки 85–88

```
87 Возвращает (uint8*)(this + 1)
```

<a id="sym-1185081"></a>

## BinkAudioDecoder::Decoders

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 89 · function

```
void ** BinkAudioDecoder::Decoders()
```

AST · строки 89–92

```
91 Возвращает (void**)PTR_ADD(this, Align32(sizeof(uint8) * StreamCount + sizeof(BinkAudioDecoder)))
```

<a id="sym-1185082"></a>

## BinkAudioDecoder::SeekTable

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 93 · function

```
uint32 * BinkAudioDecoder::SeekTable()
```

AST · строки 93–96

```
95 Возвращает (uint32*)(PTR_ADD(this, ToSeekTableOffset32 * 32U))
```

<a id="sym-1185083"></a>

## FBinkAudioInfo::FBinkAudioInfo

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 101 · function

```
FBinkAudioInfo::FBinkAudioInfo()
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-1185084"></a>

## FBinkAudioInfo::~FBinkAudioInfo

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 107 · function

```
FBinkAudioInfo::~FBinkAudioInfo()
```

AST · строки 107–110

```
108 Пустое тело функции.
```

<a id="sym-1185085"></a>

## FBinkAudioInfo::NotifySeek

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 114 · function

```
void FBinkAudioInfo::NotifySeek()
```

AST · строки 114–124

```
116 Ветка препроцессора — #if WITH_BINK_AUDIO
117   Объявляет — UEBinkAudioDecodeInterface* BinkInterface = UnrealBinkAudioDecodeInterface();
118   Объявляет — void** Streams = Decoder->Decoders();
119   Цикл — for (uint8 i = 0; i < Decoder->StreamCount; i++)
121     Вызывает BinkInterface->ResetStartFn(Streams[i])
```

<a id="sym-1185086"></a>

## FBinkAudioInfo::SeekToTime

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 128 · function

```
void FBinkAudioInfo::SeekToTime(const float SeekTimeSeconds)
```

AST · строки 128–148

```
130 Вызывает NotifySeek()
132 Если (Decoder->SeekTableCount == 0)
134   Вызывает Super::SeekToTime(SeekTimeSeconds)
135   Завершает вызов без значения
141 Объявляет — uint32 SeekTimeFrames = 0;
142 Если (SeekTimeSeconds > 0)
144   Записывает в SeekTimeFrames значение (uint32)(SeekTimeSeconds * SampleRate)
147 Вызывает SeekToFrame(SeekTimeFrames)
```

<a id="sym-1185087"></a>

## FBinkAudioInfo::SeekToFrame

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 150 · function

```
void FBinkAudioInfo::SeekToFrame(const uint32 InFrameNum)
```

AST · строки 150–232

```
152 Вызывает NotifySeek()
154 Если (Decoder->SeekTableCount == 0)
156   Вызывает Super::SeekToFrame(InFrameNum)
157   Завершает вызов без значения
160 Объявляет — uint32 SeekTimeFrames = InFrameNum;
161 Объявляет — uint32 SeekTimeSamples = SeekTimeFrames * NumChannels;
163 Объявляет — uint32 SamplesInFrame = GetMaxFrameSizeSamples();
164 Если (SeekTimeSamples > this->TrueSampleCount)
166   Записывает в SeekTimeSamples значение this->TrueSampleCount - 1
167   Записывает в SeekTimeFrames значение (this->TrueSampleCount / NumChannels) - 1
169 Записывает в this->CurrentSampleCount значение SeekTimeSamples
171 Объявляет — uint32 SamplesPerBlock = SamplesInFrame * Decoder->FramesPerSeekTableEntry;
172 Объявляет — uint32 SeekTableIndex = SeekTimeFrames / SamplesPerBlock;
173 Объявляет — uint32 SeekTableOffset = SeekTimeFrames % SamplesPerBlock;
175 Объявляет — uint32 OffsetToBlock = Decoder->SeekTable()[SeekTableIndex] + sizeof(BinkAudioFileHeader) + Decoder->SeekTableCount * sizeof(uint16);
177 Записывает в Decoder->ConsumeFrameCount значение SeekTableOffset
178 Записывает в Decoder->OutputReservoirTotalBytes значение 0
179 Записывает в Decoder->OutputReservoirReadOffset значение 0
181 Ветка препроцессора — #if WITH_BINK_AUDIO
182   Объявляет — UEBinkAudioDecodeInterface* BinkInterface = UnrealBinkAudioDecodeInterface();
183   Объявляет — void** Streams = Decoder->Decoders();
184   Цикл — for (uint8 i = 0; i < Decoder->StreamCount; i++)
186     Вызывает BinkInterface->ResetStartFn(Streams[i])
193 Если (StreamingSoundWaveData == nullptr)
196   Записывает в this->SrcBufferOffset значение OffsetToBlock
198 Иначе
200   Объявляет — const uint32 TotalStreamingChunks = StreamingSoundWaveData->GetNumChunks();
201   Объявляет — uint32 RemnOffset = OffsetToBlock;
204   Цикл — for (uint32 BlockIndex = 0; BlockIndex < TotalStreamingChunks; ++BlockIndex)
206     Объявляет — const uint32 SizeOfChunk = StreamingSoundWaveData->GetSizeOfChunk(BlockIndex);
208     Если (SizeOfChunk > RemnOffset)
214       Если (this->CurrentChunkIndex != BlockIndex || this->SrcBufferData == nullptr)
218         Записывает в this->StreamSeekBlockIndex значение BlockIndex
219         Записывает в this->StreamSeekBlockOffset значение RemnOffset
221       Иначе
224         Записывает в this->SrcBufferOffset значение RemnOffset
226       Выходит из ближайшего цикла или switch — break;
229     Обновляет RemnOffset операцией -= с SizeOfChunk
```

<a id="sym-1185088"></a>

## FBinkAudioInfo::ParseHeader

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 236 · function

```
bool FBinkAudioInfo::ParseHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 236–291

```
238 Записывает в SrcBufferData значение InSrcBufferData
239 Записывает в SrcBufferDataSize значение InSrcBufferDataSize
240 Записывает в SrcBufferOffset значение 0
241 Записывает в CurrentSampleCount значение 0
243 Вызывает check(InSrcBufferDataSize >= sizeof(BinkAudioFileHeader))
244 Если (InSrcBufferDataSize < sizeof(BinkAudioFileHeader))
246   Вызывает UE_LOGF(LogBinkAudioDecoder, Error, "FBinkAudioInfo::ParseHeader: Failed: InSrcBufferDataSize < sizeof(BinkAudioFileHeader) : %d < %llu", InSrcBufferDataSize, sizeof(BinkAudioFileHeader))
247   Возвращает false
250 Объявляет — BinkAudioFileHeader* Header = (BinkAudioFileHeader*)InSrcBufferData;
251 Если (Header->tag != 'UEBA')
253   Вызывает UE_LOGF(LogBinkAudioDecoder, Error, "FBinkAudioInfo::ParseHeader: Failed: Header->tag != \'UEBA\' (%d): tag = %d", (uint32)('UEBA'), Header->tag)
254   Вызывает BinkAudioInfo::LogOnce(*Header)
255   Возвращает false
257 Если (Header->version != 1)
259   Вызывает UE_LOGF(LogBinkAudioDecoder, Error, "FBinkAudioInfo::ParseHeader: Failed: Header->version != 1: version = %d", Header->version)
260   Вызывает BinkAudioInfo::LogOnce(*Header)
261   Возвращает false
264 Записывает в SampleRate значение Header->rate
266 Записывает в TrueSampleCount значение Header->sample_count * Header->channels
267 Записывает в NumChannels значение Header->channels
268 Записывает в MaxCompSpaceNeeded значение Header->max_comp_space_needed
270 Объявляет — uint32 SeekTableSize = Header->seek_table_entry_count * sizeof(uint16);
271 Если (sizeof(BinkAudioFileHeader) + SeekTableSize > InSrcBufferDataSize)
273   Вызывает UE_LOGF(LogBinkAudioDecoder, Error, "BinkAudioInfo::ParseHeader Failed: Invalid SeekTableSize: SeekTableSize = %d; sizeof(BinkAudioFileHeader) = %llu; InSrcBufferDataSize = %d", SeekTableSize, SeekTableSize + sizeof(BinkAudioFileHeader), InSrcBufferDataSize)
274   Вызывает BinkAudioInfo::LogOnce(*Header)
275   Возвращает false
279 Записывает в AudioDataOffset значение sizeof(BinkAudioFileHeader) + SeekTableSize
282 Если (QualityInfo)
284   Записывает в QualityInfo->SampleRate значение Header->rate
285   Записывает в QualityInfo->NumChannels значение Header->channels
286   Записывает в QualityInfo->SampleDataSize значение Header->sample_count * QualityInfo->NumChannels * sizeof(int16)
287   Записывает в QualityInfo->Duration значение (float)Header->sample_count / QualityInfo->SampleRate
290 Возвращает true
```

<a id="sym-1185089"></a>

## FBinkAudioInfo::CreateDecoder

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 295 · function

```
bool FBinkAudioInfo::CreateDecoder()
```

AST · строки 295–404

```
297 Объявляет — UEBinkAudioDecodeInterface* BinkInterface = nullptr;
299 Ветка препроцессора — #if WITH_BINK_AUDIO
300   Записывает в BinkInterface значение UnrealBinkAudioDecodeInterface()
303 Если (BinkInterface == nullptr)
305   Вызывает UE_LOGF(LogBinkAudioDecoder, Error, "BinkAudioInfo::CreateDecoder Failed: BinkInterface does not exist for the current configuration")
306   Возвращает false
309 Объявляет — BinkAudioFileHeader* Header = (BinkAudioFileHeader*)SrcBufferData;
312 Объявляет — uint32 StreamCount = (NumChannels + 1) >> 1;
317 Объявляет — uint32 DecoderMemoryTotal = 0;
318 Объявляет — uint32 DecoderMemoryPerStream[MAX_BINK_AUDIO_CHANNELS / 2];
320 Объявляет — uint32 RemnChannels = NumChannels;
321 Цикл — for (uint32 StreamIndex = 0; StreamIndex < StreamCount; StreamIndex++)
323   Объявляет — uint32 StreamChannels = RemnChannels;
324   Если (StreamChannels > 2)
326     Записывает в StreamChannels значение 2
328   Обновляет RemnChannels операцией -= с StreamChannels
329   Записывает в DecoderMemoryPerStream[StreamIndex] значение BinkInterface->MemoryFn(SampleRate, StreamChannels)
330   Обновляет DecoderMemoryTotal операцией += с DecoderMemoryPerStream[StreamIndex]
335 Объявляет — uint32 PtrMemory = Align32(sizeof(void*) * StreamCount);
338 Объявляет — uint32 StructMemory = Align32(sizeof(BinkAudioDecoder) + sizeof(uint8)*StreamCount);
341 Объявляет — uint32 SeekTableMemory = 0;
342 Если (Header->seek_table_entry_count)
344   Записывает в SeekTableMemory значение Align32(sizeof(uint32) * (Header->seek_table_entry_count + 1))
347 Объявляет — uint32 TotalMemory = DecoderMemoryTotal + PtrMemory + StructMemory + SeekTableMemory;
352 Вызывает RawMemory.AddZeroed(TotalMemory)
353 Записывает в Decoder значение (BinkAudioDecoder*)RawMemory.GetData()
355 Записывает в Decoder->StreamCount значение StreamCount
356 Записывает в Decoder->SeekTableCount значение Header->seek_table_entry_count
357 Записывает в Decoder->FramesPerSeekTableEntry значение Header->blocks_per_seek_table_entry
360 Объявляет — void** Decoders = Decoder->Decoders();
361 Объявляет — uint8* CurrentMemory = (uint8*)PTR_ADD(Decoders, PtrMemory);
362 Объявляет — uint8* Channels = Decoder->StreamChannels();
366 Объявляет — uint8 RemnChannels = NumChannels;
367 Цикл — for (uint32 StreamIndex = 0; StreamIndex < StreamCount; StreamIndex++)
369   Объявляет — uint32 StreamChannels = RemnChannels;
370   Если (StreamChannels > 2)
372     Записывает в StreamChannels значение 2
374   Обновляет RemnChannels операцией -= с StreamChannels
376   Записывает в Channels[StreamIndex] значение StreamChannels
377   Записывает в Decoders[StreamIndex] значение (void**)CurrentMemory
378   Обновляет CurrentMemory операцией += с DecoderMemoryPerStream[StreamIndex]
379   Вызывает BinkInterface->OpenFn(Decoders[StreamIndex], SampleRate, StreamChannels, true, true)
383 Записывает в Decoder->ToSeekTableOffset32 значение (uint16)((CurrentMemory - RawMemory.GetData()) / 32)
384 Обновляет CurrentMemory операцией += с SeekTableMemory
387 Если (Decoder->SeekTableCount)
389   Объявляет — uint32* SeekTable = Decoder->SeekTable();
390   Объявляет — uint16* EncodedSeekTable = (uint16*)(SrcBufferData + sizeof(BinkAudioFileHeader));
391   Объявляет — uint32 CurrentSeekOffset = 0;
394   Цикл — for (uint32 i = 0; i < Decoder->SeekTableCount; i++)
396     Записывает в SeekTable[i] значение CurrentSeekOffset
397     Обновляет CurrentSeekOffset операцией += с EncodedSeekTable[i]
399   Записывает в SeekTable[Decoder->SeekTableCount] значение CurrentSeekOffset
402 Записывает в SrcBufferOffset значение sizeof(BinkAudioFileHeader) + Header->seek_table_entry_count * sizeof(uint16)
403 Возвращает true
```

<a id="sym-1185090"></a>

## FBinkAudioInfo::GetFrameSize

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 408 · function

```
int32 FBinkAudioInfo::GetFrameSize()
```

AST · строки 408–421

```
410 Объявляет — uint32 BlockSize;
411 Если (BinkAudioBlockSize(MaxCompSpaceNeeded, SrcBufferData + SrcBufferOffset, SrcBufferDataSize - SrcBufferOffset, &BlockSize) == false)
414   Записывает в bErrorStateLatch значение true
417   Возвращает 0
420 Возвращает (int32)BlockSize
```

<a id="sym-1185091"></a>

## FBinkAudioInfo::GetMaxFrameSizeSamples

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 425 · function

```
uint32 FBinkAudioInfo::GetMaxFrameSizeSamples() const
```

AST · строки 425–439

```
427 Если (SampleRate >= 44100)
429   Возвращает 1920
431 Иначе
431   Если (SampleRate >= 22050)
433     Возвращает 960
435   Иначе
437     Возвращает 480
```

<a id="sym-1185092"></a>

## FBinkAudioInfo::Decode

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 443 · function

```
FDecodeResult FBinkAudioInfo::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

AST с фрагментами · строки 443–723

```
445 Объявляет — UEBinkAudioDecodeInterface* BinkInterface = nullptr;
447 Ветка препроцессора — #if WITH_BINK_AUDIO
448   Записывает в BinkInterface значение UnrealBinkAudioDecodeInterface()
451 Если (BinkInterface == nullptr)
453   Возвращает FDecodeResult()
458 Объявляет — TArray<int16, TAlignedHeapAllocator<16>> DeinterleavedDecodeBuffer;
461 Объявляет — uint32 RemnOutputPCMDataSize = OutputPCMDataSize;
462 Объявляет — uint32 RemnCompressedDataSize = CompressedDataSize;
463 Объявляет — const uint8* CompressedDataEnd = CompressedData + CompressedDataSize;
470 Объявляет — uint8* StackBlockBuffer = (uint8*)alloca(MaxCompSpaceNeeded + BINK_UE_DECODER_END_INPUT_SPACE + 8);
472 Объявляет — const uint32 DecodeFrames = GetMaxFrameSizeSamples();
473 Объявляет — const uint32 FrameSize = NumChannels * sizeof(int16);
474 Объявляет — const uint32 AllStreamsDecodeSize = DecodeFrames * FrameSize;
475 Цикл с условием — while (RemnOutputPCMDataSize)
480   Если (Decoder->OutputReservoirTotalBytes > Decoder->OutputReservoirReadOffset)
482     Объявляет — uint32 CopyBytes = Decoder->OutputReservoirTotalBytes - Decoder->OutputReservoirReadOffset;
483     Если (CopyBytes > RemnOutputPCMDataSize)
485       Записывает в CopyBytes значение RemnOutputPCMDataSize
488     Вызывает FMemory::Memcpy(OutPCMData, OutputReservoir.GetData() + Decoder->OutputReservoirReadOffset, CopyBytes)
490     Обновляет Decoder->OutputReservoirReadOffset операцией += с CopyBytes
492     Обновляет RemnOutputPCMDataSize операцией -= с CopyBytes
493     Обновляет OutPCMData операцией += с CopyBytes
495     Если (RemnOutputPCMDataSize == 0)
498       Выходит из ближайшего цикла или switch — break;
502   Если (RemnCompressedDataSize == 0)
505     Выходит из ближайшего цикла или switch — break;
508   Если (BinkAudioValidateBlock(MaxCompSpaceNeeded, CompressedData, RemnCompressedDataSize) != BINK_AUDIO_BLOCK_VALID)
511     Вызывает UE_LOGF(LogBinkAudioDecoder, Warning, "Got weird buffer, validate returned %d", BinkAudioValidateBlock(MaxCompSpaceNeeded, CompressedData, RemnCompressedDataSize))
512     Выходит из ближайшего цикла или switch — break;
515   Объявляет — uint8 const* BlockStart = nullptr;
516   Объявляет — uint8 const* BlockEnd = nullptr;
517   Объявляет — uint32 TrimToFrameCount = 0;
518   Вызывает BinkAudioCrackBlock(CompressedData, &BlockStart, &BlockEnd, &TrimToFrameCount)
519   Объявляет — uint8 const* BlockBase = CompressedData;
521   Объявляет — uint32 DecodeFramesThisBlock = DecodeFrames;
522   Если (TrimToFrameCount != ~0U)
524     Если (TrimToFrameCount > DecodeFrames)
526       Записывает в bErrorStateLatch значение true
527       Возвращает FDecodeResult()
529     Записывает в DecodeFramesThisBlock значение TrimToFrameCount
533   Если (Decoder->ConsumeFrameCount >= DecodeFramesThisBlock)
535     Объявляет — uint32 InputConsumed = (uint32)(BlockEnd - CompressedData);
536     Обновляет CompressedData операцией += с InputConsumed
537     Обновляет RemnCompressedDataSize операцией -= с InputConsumed
539     Обновляет Decoder->ConsumeFrameCount операцией -= с DecodeFramesThisBlock
540     Переходит к следующей итерации — continue;
548   Объявляет — bool HasRoomForDecode = (CompressedDataEnd - BlockEnd) > BINK_UE_DECODER_END_INPUT_SPACE;
549   Если (HasRoomForDecode == false)
553     Объявляет — size_t BlockOffset = BlockStart - BlockBase;
554     Объявляет — size_t BlockSize = BlockEnd - BlockBase;
555     Если (BlockSize > MaxCompSpaceNeeded + 8)
557       Вызывает UE_LOG(LogBinkAudioDecoder, Error, TEXT("BAD! Validated block exceeds header max block size (%" SIZE_T_FMT " vs %d)"), BlockSize, MaxCompSpaceNeeded)
558       Записывает в bErrorStateLatch значение true
559       Выходит из ближайшего цикла или switch — break;
562     Вызывает FMemory::Memcpy(StackBlockBuffer, BlockBase, BlockSize)
566     Вызывает FMemory::Memset(StackBlockBuffer + BlockSize, 0, BINK_UE_DECODER_END_INPUT_SPACE)
568     Записывает в BlockBase значение StackBlockBuffer
569     Записывает в BlockStart значение StackBlockBuffer + BlockOffset
570     Записывает в BlockEnd значение StackBlockBuffer + BlockSize
582   Если (Decoder->StreamCount == 1 && AllStreamsDecodeSize <= RemnOutputPCMDataSize && (((size_t)OutPCMData)&0xf) == 0 && Decoder->ConsumeFrameCount == 0)
587     Объявляет — uint32 DecodedBytes = BinkInterface->DecodeFn(Decoder->Decoders()[0], OutPCMData, RemnOutputPCMDataSize, &BlockStart, BlockEnd);
588     Вызывает check (DecodedBytes == AllStreamsDecodeSize)
589     Если (DecodedBytes != AllStreamsDecodeSize)
591       Записывает в bErrorStateLatch значение true
592       Возвращает FDecodeResult()
596     Записывает в DecodedBytes значение DecodeFramesThisBlock * FrameSize
598     Если (BlockStart != BlockEnd)
601       Вызывает UE_LOGF(LogBinkAudioDecoder, Error, "BinkAudio consumed unexpected amount! BlockEnd = 0x%llx BlockStart = 0x%llx BlockBase = 0x%llx", (uint64)BlockEnd, (uint64)BlockStart, (uint64)BlockBase)
603       Записывает в bErrorStateLatch значение true
604       Возвращает FDecodeResult()
607     Объявляет — uint32 InputConsumed = (uint32)(BlockStart - BlockBase);
609     Обновляет OutPCMData операцией += с DecodedBytes
610     Обновляет CompressedData операцией += с InputConsumed
611     Обновляет RemnCompressedDataSize операцией -= с InputConsumed
612     Обновляет RemnOutputPCMDataSize операцией -= с DecodedBytes
613     Переходит к следующей итерации — continue;
618   Вызывает DeinterleavedDecodeBuffer.SetNumUninitialized(DecodeFrames * 2)
622   Объявляет — uint32 DecodedFramesStart = 0;
623   Объявляет — uint32 DecodedFramesEnd = DecodeFramesThisBlock;
625   Объявляет — uint32 FramesAvailable = DecodedFramesEnd - DecodedFramesStart;
628   Если (Decoder->ConsumeFrameCount)
630     Объявляет — uint32 ConsumedFrameCount = FMath::Min((uint32)Decoder->ConsumeFrameCount, FramesAvailable);
631     Обновляет DecodedFramesStart операцией += с ConsumedFrameCount
632     Записывает в FramesAvailable значение DecodedFramesEnd - DecodedFramesStart
633     Обновляет Decoder->ConsumeFrameCount операцией -= с ConsumedFrameCount
637   Объявляет — int16* InterleaveDestination = (int16*)OutPCMData;
641   Объявляет — bool bDirectDecode = true;
642   Если (FramesAvailable * FrameSize <= RemnOutputPCMDataSize)
646   Иначе
651     Вызывает OutputReservoir.SetNumUninitialized(DecodeFrames * FrameSize)
652     Записывает в InterleaveDestination значение (int16*)OutputReservoir.GetData()
653     Записывает в bDirectDecode значение false
656   Объявляет — uint32 ChannelIndex = 0;
657   Цикл — for (uint32 i = 0, StreamChannels = Decoder->StreamChannels()[i]; i < Decoder->StreamCount; i++, ChannelIndex += StreamChannels)
660     Объявляет — uint32 DecodedBytes = BinkInterface->DecodeFn( Decoder->Decoders()[i], (uint8*)DeinterleavedDecodeBuffer.GetData(), DecodeFrames * sizeof(int16) * StreamChannels, &BlockStart, BlockEnd);
666     Вызывает check(DecodedBytes == DecodeFrames * StreamChannels * sizeof(int16))
667     Если (DecodedBytes != DecodeFrames * StreamChannels * sizeof(int16))
670       Записывает в bErrorStateLatch значение true
671       Возвращает FDecodeResult()
675     Если (StreamChannels == 2)
677       Объявляет — const uint32* InBuffer = ((uint32*)DeinterleavedDecodeBuffer.GetData()) + DecodedFramesStart;
678       Объявляет — uint32* ChannelInterleaveDestination = (uint32*)(InterleaveDestination + ChannelIndex);
679       Цикл — for (uint32 SampleIdx = 0; SampleIdx < FramesAvailable; SampleIdx++)
685         Записывает в *(uint32*)(InterleaveDestination + (ChannelIndex + (SampleIdx * NumChannels))) значение InBuffer[SampleIdx]
688     Иначе
691       Объявляет — const int16* InBuffer = ((int16*)DeinterleavedDecodeBuffer.GetData()) + DecodedFramesStart;
692       Цикл — for (uint32 SampleIdx = 0; SampleIdx < FramesAvailable; SampleIdx++)
694         Записывает в InterleaveDestination[ChannelIndex + (SampleIdx * NumChannels)] значение InBuffer[SampleIdx]
699   Объявляет — uint32 InputConsumed = (uint32)(BlockStart - BlockBase);
700   Обновляет CompressedData операцией += с InputConsumed
701   Обновляет RemnCompressedDataSize операцией -= с InputConsumed
703   Если (bDirectDecode)
706     Обновляет OutPCMData операцией += с FramesAvailable * FrameSize
707     Обновляет RemnOutputPCMDataSize операцией -= с FramesAvailable * FrameSize
709   Иначе
711     Записывает в Decoder->OutputReservoirTotalBytes значение FramesAvailable * FrameSize
712     Записывает в Decoder->OutputReservoirReadOffset значение 0
718 Объявляет — FDecodeResult Result;
719 Записывает в Result.NumPcmBytesProduced значение OutputPCMDataSize - RemnOutputPCMDataSize
720 Записывает в Result.NumAudioFramesProduced значение Result.NumPcmBytesProduced / (sizeof(int16) * NumChannels)
721 Записывает в Result.NumCompressedBytesConsumed значение CompressedDataSize - RemnCompressedDataSize
722 Возвращает Result
```

<a id="sym-1185093"></a>

## FBinkAudioInfo::HasError

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 725 · function

```
bool FBinkAudioInfo::HasError() const
```

AST · строки 725–728

```
727 Возвращает Super::HasError() || bErrorStateLatch
```

<a id="sym-1185094"></a>

## FBinkAudioDecoderModule::StartupModule

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 735 · function

```
void FBinkAudioDecoderModule::StartupModule()
```

AST · строки 735–738

```
737 Записывает в Factory значение MakeUnique<FSimpleAudioInfoFactory>([] { return new FBinkAudioInfo(); }, Audio::NAME_BINKA)
```

<a id="sym-1185095"></a>

## FBinkAudioDecoderModule::StartupModule::__anon464639a50102

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 737 · function

```
FBinkAudioDecoderModule::StartupModule::__anon464639a50102
```

Лямбда AST · строки 737–737

```
737 Захват лямбды — []
737 Возвращает new FBinkAudioInfo()
```

<a id="sym-1185096"></a>

## FBinkAudioDecoderModule::ShutdownModule

Source/Runtime/BinkAudioDecoder/Module/Private/BinkAudioInfo.cpp, строка 740 · function

```
void FBinkAudioDecoderModule::ShutdownModule()
```

AST · строки 740–740

```
740 Пустое тело функции.
```

<a id="sym-1185097"></a>

## FBinkAudioInfo::FBinkAudioInfo

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 15 · prototype

```
FBinkAudioInfo::FBinkAudioInfo()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185083)

<a id="sym-1185098"></a>

## FBinkAudioInfo::~FBinkAudioInfo

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 16 · prototype

```
FBinkAudioInfo::~FBinkAudioInfo()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185084)

<a id="sym-1185099"></a>

## FBinkAudioInfo::ParseHeader

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 19 · prototype

```
bool FBinkAudioInfo::ParseHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185088)

Комментарий исходника

```
~ Begin IStreamedCompressedInfo Interface
```

<a id="sym-1185100"></a>

## FBinkAudioInfo::GetFrameSize

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 20 · prototype

```
int32 FBinkAudioInfo::GetFrameSize()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185090)

<a id="sym-1185101"></a>

## FBinkAudioInfo::GetMaxFrameSizeSamples

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 21 · prototype

```
uint32 FBinkAudioInfo::GetMaxFrameSizeSamples() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185091)

<a id="sym-1185102"></a>

## FBinkAudioInfo::CreateDecoder

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 22 · prototype

```
bool FBinkAudioInfo::CreateDecoder()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185089)

<a id="sym-1185103"></a>

## FBinkAudioInfo::SeekToTime

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 23 · prototype

```
void FBinkAudioInfo::SeekToTime(const float SeekToTimeSeconds)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185086)

<a id="sym-1185104"></a>

## FBinkAudioInfo::SeekToFrame

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 24 · prototype

```
void FBinkAudioInfo::SeekToFrame(const uint32 SeekTimeFrames)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185087)

<a id="sym-1185105"></a>

## FBinkAudioInfo::Decode

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 25 · prototype

```
FDecodeResult FBinkAudioInfo::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185092)

<a id="sym-1185106"></a>

## FBinkAudioInfo::HasError

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 26 · prototype

```
bool FBinkAudioInfo::HasError() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185093)

<a id="sym-1185107"></a>

## FBinkAudioInfo::NotifySeek

Source/Runtime/BinkAudioDecoder/Module/Public/BinkAudioInfo.h, строка 32 · prototype

```
void FBinkAudioInfo::NotifySeek()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185085)

<a id="sym-1185108"></a>

## UnrealBinkAudioDecodeInterface

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Include/binka_ue_decode.h, строка 71 · prototype

```
UEBinkAudioDecodeInterface * UnrealBinkAudioDecodeInterface()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185118)

<a id="sym-1185109"></a>

## UECompressBinkAudio

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Include/binka_ue_encode.h, строка 36 · prototype

```
uint8_t UECompressBinkAudio(void * PcmData,uint32_t PcmDataLen,uint32_t PcmRate,uint8_t PcmChannels,uint8_t Quality,uint8_t GenerateSeekTable,uint16_t SeekTableMaxEntries,BAUECompressAllocFnType * MemAlloc,BAUECompressFreeFnType * MemFree,void ** OutData,uint32_t * OutDataLen)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185139)

Комментарий исходника

```

Compresses a bink audio _file_. This is distinct from _blocks_, which is
what binka_ue_decode handles.

Compresses up to 16 channels. Sample rates above 48000 technically supported however
it doesn't really add anything.
Quality is between 0-9, with 0 being high quality. Below 4 is pretty bad.
PcmData should be interleaved 16 bit pcm data.
PcmDataLen is in bytes.
OutData will be filled with a buffer allocated by MemAlloc that contains the
compressed file data.
SeekTableMaxEntries is used to cap the amount of disk space used on the seek table.
Historically this has been capped at 4k, or 8k of data. If GenerateSeekTable is set,
this should be at least 1k or so to be useful.
```

<a id="sym-1185110"></a>

## BinkAudioBlockSize

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Include/binka_ue_file_header.h, строка 45 · function

```
bool BinkAudioBlockSize(uint32 header_max_comp_space_needed,uint8 const * input_reservoir,uint32 input_reservoir_len,uint32 * out_block_size)
```

AST · строки 45–87

```
50 Если (input_reservoir_len < 4)
53   Возвращает false
57 Объявляет — uint32 FrameHeaderSize = 4;
58 Объявляет — uint32 FrameCheck = *(uint32*)(input_reservoir);
60 Если ((FrameCheck & 0xffff) != BLOCK_HEADER_MAGIC)
62   Возвращает false
65 Объявляет — uint32 FrameSize = FrameCheck >> 16;
66 Если (FrameSize == 0xffff)
69   Если (input_reservoir_len < 8)
71     Возвращает false
74   Объявляет — uint32 TrimmedFrameHeader = *(uint32*)(input_reservoir + 4);
75   Записывает в FrameSize значение TrimmedFrameHeader & 0xffff
76   Записывает в FrameHeaderSize значение 8
79 Если (FrameSize > header_max_comp_space_needed)
82   Возвращает false
85 Записывает в *out_block_size значение FrameSize + FrameHeaderSize
86 Возвращает true
```

<a id="sym-1185111"></a>

## BinkAudioValidateBlock

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Include/binka_ue_file_header.h, строка 92 · function

```
uint8 BinkAudioValidateBlock(uint32 header_max_comp_space_needed,uint8 const * input_reservoir,uint32 input_reservoir_len)
```

AST · строки 92–148

```
98 Объявляет — uint8 const* input_buffer = input_reservoir;
99 Объявляет — uint8 const* input_end = input_reservoir + input_reservoir_len;
101 Если (input_reservoir_len < 4)
102   Возвращает BINK_AUDIO_BLOCK_INCOMPLETE
105 Объявляет — uint32 FrameCheck = *(uint32 const*)(input_buffer);
106 Обновляет input_buffer операцией += с 4
107 Если ((FrameCheck & 0xffff) != BLOCK_HEADER_MAGIC)
109   Возвращает BINK_AUDIO_BLOCK_INVALID
112 Объявляет — uint32 FrameSize = FrameCheck >> 16;
113 Если (FrameSize == 0xffff)
116   Если (input_reservoir_len < 8)
117     Возвращает BINK_AUDIO_BLOCK_INCOMPLETE
119   Объявляет — uint32 TrimmedFrameHeader = *(uint32 const*)(input_buffer);
120   Обновляет input_buffer операцией += с 4
121   Записывает в FrameSize значение TrimmedFrameHeader & 0xffff
124 Если (FrameSize > header_max_comp_space_needed)
127   Возвращает BINK_AUDIO_BLOCK_INVALID
130 Объявляет — uint8 const* frame_end = input_buffer + FrameSize;
131 Если (frame_end > input_end)
132   Возвращает BINK_AUDIO_BLOCK_INCOMPLETE
134 Если (frame_end == input_end)
135   Возвращает BINK_AUDIO_BLOCK_VALID
137 Если (frame_end + 4 <= input_end)
140   Если ((*(uint32 const*)(frame_end) & 0xffff) != BLOCK_HEADER_MAGIC)
143     Возвращает BINK_AUDIO_BLOCK_INVALID
147 Возвращает BINK_AUDIO_BLOCK_VALID
```

<a id="sym-1185112"></a>

## BinkAudioCrackBlock

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Include/binka_ue_file_header.h, строка 151 · function

```
void BinkAudioCrackBlock(uint8 const * input_reservoir,uint8 const ** out_block_start,uint8 const ** out_block_end,uint32 * out_trim_to_sample_count)
```

AST · строки 151–172

```
153 Объявляет — uint8 const* input_buffer = (uint8 const*)input_reservoir;
154 Объявляет — uint32 FrameCheck = *(uint32 const*)(input_buffer);
155 Обновляет input_buffer операцией += с 4
157 Объявляет — uint32 TrimToSampleCount = ~0U;
158 Объявляет — uint32 FrameBytes = FrameCheck >> 16;
159 Если (FrameBytes == 0xffff)
162   Объявляет — uint32 TrimmedFrameHeader = *(uint32 const*)(input_buffer);
163   Обновляет input_buffer операцией += с 4
165   Записывает в FrameBytes значение TrimmedFrameHeader & 0xffff
166   Записывает в TrimToSampleCount значение TrimmedFrameHeader >> 16
169 Записывает в *out_block_start значение input_buffer
170 Записывает в *out_block_end значение input_buffer + FrameBytes
171 Записывает в *out_trim_to_sample_count значение TrimToSampleCount
```

<a id="sym-1185113"></a>

## baue_ticks

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/android_ticks.cpp, строка 8 · function

```
U64 baue_ticks(void)
```

AST · строки 8–13

```
10 Объявляет — struct timeval t;
11 Вызывает gettimeofday(&t, 0)
12 Возвращает t.tv_sec * 1000000ULL + t.tv_usec
```

<a id="sym-1185114"></a>

## UEBinkAudioDecompressMemory

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_decode.cpp, строка 7 · function

```
uint32_t UEBinkAudioDecompressMemory(uint32_t rate,uint32_t chans)
```

Возвращает результат BinkAudioDecompressMemory с аргументами rate, chans, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает BinkAudioDecompressMemory(rate, chans, 0)
```

<a id="sym-1185115"></a>

## UEBinkAudioDecompressOpen

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_decode.cpp, строка 13 · function

```
uint32_t UEBinkAudioDecompressOpen(void * BinkAudioDecoderMemory,uint32_t rate,uint32_t chans,bool interleave_output,bool is_bink_audio_2)
```

AST · строки 13–21

```
15 Объявляет — uint32_t flags = 0;
16 Если (is_bink_audio_2)
17   Обновляет flags операцией |= с BINKAC20
18 Если (interleave_output == false)
19   Обновляет flags операцией |= с BINKACNODEINTERLACE
20 Возвращает BinkAudioDecompressOpen(BinkAudioDecoderMemory, rate, chans, flags)
```

<a id="sym-1185116"></a>

## UEBinkAudioDecompress

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_decode.cpp, строка 24 · function

```
uint32_t UEBinkAudioDecompress(void * BinkAudioDecoderMemory,uint8_t * OutputBuffer,uint32_t OutputBufferLen,uint8_t const ** InputBuffer,uint8_t const * InputBufferEnd)
```

AST · строки 24–45

```
26 Объявляет — BINKAC_OUT_RINGBUF out;
27 Объявляет — BINKAC_IN in;
29 Записывает в out.outptr значение (char*)OutputBuffer
30 Записывает в out.outstart значение (char*)OutputBuffer
31 Записывает в out.outend значение (char*)OutputBuffer + OutputBufferLen
32 Записывает в out.outlen значение OutputBufferLen
33 Записывает в out.eatfirst значение 0
35 Записывает в in.inptr значение (char*)*InputBuffer
36 Записывает в in.inend значение InputBufferEnd
38 Вызывает BinkAudioDecompress( BinkAudioDecoderMemory, &out, &in )
43 Записывает в *InputBuffer значение (uint8_t const*)in.inptr
44 Возвращает out.decoded_bytes
```

<a id="sym-1185117"></a>

## UEBinkAudioDecompressResetStartFrame

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_decode.cpp, строка 48 · function

```
void UEBinkAudioDecompressResetStartFrame(void * BinkAudioDecoderMemory)
```

Передаёт управление BinkAudioDecompressResetStartFrame с аргументами BinkAudioDecoderMemory. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает BinkAudioDecompressResetStartFrame(BinkAudioDecoderMemory)
```

<a id="sym-1185118"></a>

## UnrealBinkAudioDecodeInterface

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_decode.cpp, строка 61 · function

```
UEBinkAudioDecodeInterface * UnrealBinkAudioDecodeInterface()
```

Применяет унарный оператор & к Interface и возвращает результат.

AST · строки 61–64

```
63 Возвращает &Interface
```

<a id="sym-1185119"></a>

## BinkAudioDecompressTestReadChanData

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_decode_test.cpp, строка 12 · prototype

```
RADDEFFUNC bool RADLINK BinkAudioDecompressTestReadChanData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1185120"></a>

## CRC

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 87 · function

```
U32 CRC(const void * src,int n_bytes)
```

AST · строки 87–103

```
89 Объявляет — U32 C;
91 Записывает в C значение 0xFFFFFFFF
94 Объявляет — unsigned char const *S = (unsigned char const *) src;
95 Цикл с условием — while (n_bytes--)
97   Записывает в C значение CRC32Table[((int) (C) ^ (*S++)) & 0xFF] ^ ((C) >> 8)
101 Обновляет C операцией ^= с 0xFFFFFFFF
102 Возвращает C
```

<a id="sym-1185121"></a>

## MemBufferAdd

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 107 · function

```
void MemBufferAdd(MemBuffer * mem,void * data,U32 data_len)
```

AST · строки 107–125

```
109 Объявляет — MemBufferEntry* entry = (MemBufferEntry*)mem->memalloc(sizeof(MemBufferEntry) + data_len);
110 Записывает в entry->bytecount значение data_len
111 Записывает в entry->next значение 0
112 Вызывает memcpy(entry->bytes, data, data_len)
114 Обновляет mem->total_bytes операцией += с data_len
115 Если (mem->head == 0)
117   Записывает в mem->tail значение entry
118   Записывает в mem->head значение entry
120 Иначе
122   Записывает в mem->tail->next значение entry
123   Записывает в mem->tail значение entry
```

<a id="sym-1185122"></a>

## MemBufferFree

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 129 · function

```
void MemBufferFree(MemBuffer * mem)
```

AST · строки 129–141

```
131 Объявляет — MemBufferEntry* entry = mem->head;
132 Цикл с условием — while (entry)
134   Объявляет — MemBufferEntry* next = entry->next;
135   Вызывает mem->memfree(entry)
136   Записывает в entry значение next
138 Записывает в mem->total_bytes значение 0
139 Записывает в mem->head значение 0
140 Записывает в mem->tail значение 0
```

<a id="sym-1185123"></a>

## MemBufferWriteBuffer

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 146 · function

```
void MemBufferWriteBuffer(MemBuffer * mem,void * buffer)
```

AST · строки 146–157

```
148 Объявляет — char* write_cursor = (char*)buffer;
149 Объявляет — MemBufferEntry* entry = mem->head;
150 Цикл с условием — while (entry)
152   Объявляет — MemBufferEntry* next = entry->next;
153   Вызывает memcpy(write_cursor, entry->bytes, entry->bytecount)
154   Обновляет write_cursor операцией += с entry->bytecount
155   Записывает в entry значение next
```

<a id="sym-1185124"></a>

## SeekTableBufferAdd

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 173 · function

```
void SeekTableBufferAdd(SeekTableBuffer * seek,U16 entry)
```

AST · строки 173–183

```
175 Записывает в seek->current_stack[seek->current_index] значение entry
176 Операция — seek->current_index++
177 Если (seek->current_index >= SEEK_TABLE_BUFFER_CACHE)
179   Вызывает MemBufferAdd(&seek->buffer, seek->current_stack, sizeof(seek->current_stack))
180   Записывает в seek->current_index значение 0
182 Операция — seek->total_count++
```

<a id="sym-1185125"></a>

## SeekTableBufferFree

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 187 · function

```
void SeekTableBufferFree(SeekTableBuffer * seek)
```

AST · строки 187–193

```
189 Вызывает seek->buffer.memfree(seek->collapsed)
190 Вызывает MemBufferFree(&seek->buffer)
191 Записывает в seek->current_index значение 0
192 Записывает в seek->total_count значение 0
```

<a id="sym-1185126"></a>

## SeekTableBufferTrim

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 197 · function

```
U32 SeekTableBufferTrim(SeekTableBuffer * seek,U16 max_entry_count)
```

AST · строки 197–239

```
202 Объявляет — U16* table = (U16*)seek->buffer.memalloc(seek->total_count * sizeof(U16));
203 Вызывает MemBufferWriteBuffer(&seek->buffer, table)
204 Вызывает memcpy((char*)table + seek->buffer.total_bytes, seek->current_stack, sizeof(U16) * seek->current_index)
206 Объявляет — U32 frames_per_entry = 1;
207 Цикл с условием — while (seek->total_count > (U32)max_entry_count)
210   Обновляет frames_per_entry операцией <<= с 1
212   Объявляет — U32 read_index = 0;
213   Объявляет — U32 write_index = 0;
214   Цикл с условием — while (read_index < seek->total_count)
216     Объявляет — U32 total = table[read_index];
217     Если (read_index + 1 < seek->total_count)
219       Обновляет total операцией += с table[read_index + 1]
222     Если (total > 65535)
226       Возвращает ~0U
229     Записывает в table[write_index] значение (U16)total
230     Операция — write_index++
231     Обновляет read_index операцией += с 2
234   Записывает в seek->total_count значение write_index
237 Записывает в seek->collapsed значение table
238 Возвращает frames_per_entry
```

<a id="sym-1185127"></a>

## FPStateScope::FPStateScope

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 246 · prototype

```
FPStateScope::FPStateScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1185128"></a>

## FPStateScope::~FPStateScope

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 247 · prototype

```
FPStateScope::~FPStateScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1185129"></a>

## FPStateScope::FPStateScope

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 251 · function

```
FPStateScope::FPStateScope()
```

AST · строки 251–258

```
253 Записывает в saved_state значение _mm_getcsr()
257 Вызывает _mm_setcsr(_MM_MASK_MASK /* all exceptions masked */ | _MM_ROUND_NEAREST | _MM_FLUSH_ZERO_OFF)
```

<a id="sym-1185130"></a>

## FPStateScope::~FPStateScope

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 260 · function

```
FPStateScope::~FPStateScope()
```

Передаёт управление _mm_setcsr с аргументами saved_state. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает _mm_setcsr(saved_state)
```

<a id="sym-1185131"></a>

## read_fpcr

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 270 · function

```
U32 read_fpcr()
```

AST · строки 270–275

```
274 Возвращает (U32)_ReadStatusReg(ARM64_FPCR)
```

<a id="sym-1185132"></a>

## write_fpcr

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 277 · function

```
void write_fpcr(U32 state)
```

Передаёт управление _WriteStatusReg с аргументами ARM64_FPCR, state. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает _WriteStatusReg(ARM64_FPCR, state)
```

<a id="sym-1185133"></a>

## read_fpcr

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 284 · function

```
U32 read_fpcr()
```

AST · строки 284–291

```
288 Объявляет — U64 value;
289 Операция — __asm__ volatile("mrs %0, fpcr" : "=r"(value))
290 Возвращает (U32)value
```

<a id="sym-1185134"></a>

## write_fpcr

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 293 · function

```
void write_fpcr(U32 state)
```

AST · строки 293–297

```
295 Объявляет — U64 state64 = state;
296 Операция — __asm__ volatile("msr fpcr, %0" : : "r"(state64))
```

<a id="sym-1185135"></a>

## FPStateScope::FPStateScope

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 305 · function

```
FPStateScope::FPStateScope()
```

AST · строки 305–311

```
307 Записывает в saved_state значение read_fpcr()
310 Вызывает write_fpcr(0)
```

<a id="sym-1185136"></a>

## FPStateScope::~FPStateScope

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 313 · function

```
FPStateScope::~FPStateScope()
```

Передаёт управление write_fpcr с аргументами saved_state. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает write_fpcr(saved_state)
```

<a id="sym-1185137"></a>

## FPStateScope::FPStateScope

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 320 · function

```
FPStateScope::FPStateScope()
```

AST · строки 320–323

```
321 Инициализирует — : saved_state(0)
322 Пустое тело функции.
```

<a id="sym-1185138"></a>

## FPStateScope::~FPStateScope

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 325 · function

```
FPStateScope::~FPStateScope()
```

AST · строки 325–327

```
326 Пустое тело функции.
```

<a id="sym-1185139"></a>

## UECompressBinkAudio

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode.cpp, строка 333 · function

```
uint8_t UECompressBinkAudio(void * WavData,uint32_t WavDataLen,uint32_t WavRate,uint8_t WavChannels,uint8_t Quality,uint8_t GenerateSeekTable,uint16_t SeekTableMaxEntries,BAUECompressAllocFnType * MemAlloc,BAUECompressFreeFnType * MemFree,void ** OutData,uint32_t * OutDataLen)
```

AST · строки 333–582

```
338 Объявляет — FPStateScope FixFloatingPoint;
340 Если (WavChannels == 0)
341   Возвращает BINKA_COMPRESS_ERROR_CHANS
342 Если (WavRate > 256000 || WavRate < 2000)
343   Возвращает BINKA_COMPRESS_ERROR_RATE
344 Если (Quality > 9)
345   Возвращает BINKA_COMPRESS_ERROR_QUALITY
346 Если (MemAlloc == nullptr || MemFree == nullptr)
348   Возвращает BINKA_COMPRESS_ERROR_ALLOCATORS
349 Если (OutData == nullptr || OutDataLen == nullptr)
351   Возвращает BINKA_COMPRESS_ERROR_OUTPUT
352 Если (GenerateSeekTable && SeekTableMaxEntries < 2)
353   Возвращает BINKA_COMPRESS_ERROR_SEEKTABLE
358 Объявляет — U32 SamplesPerChannel = WavDataLen / (sizeof(S16) * WavChannels);
359 Объявляет — U8 NumBinkStreams = (WavChannels / 2) + (WavChannels & 1);
360 Если (SamplesPerChannel == 0)
361   Возвращает BINKA_COMPRESS_ERROR_SAMPLES
362 Если (NumBinkStreams > MAX_STREAMS)
363   Возвращает BINKA_COMPRESS_ERROR_CHANS
365 Объявляет — S32 ChannelsPerStream[MAX_STREAMS] = {};
366 Объявляет — char* SourceStreams[MAX_STREAMS] = {};
367 Объявляет — S32 BytesPerStream[MAX_STREAMS] = {};
368 Объявляет — S32 CurrentDeintChannel = 0;
369 Цикл — for (S32 i = 0; i < NumBinkStreams; i++)
371   Записывает в ChannelsPerStream[i] значение (WavChannels - CurrentDeintChannel) > 1 ? 2 : 1
372   Записывает в BytesPerStream[i] значение ChannelsPerStream[i] * sizeof(S16) * SamplesPerChannel
373   Записывает в SourceStreams[i] значение (char*)MemAlloc(BytesPerStream[i])
375   Объявляет — S32 InputStride = sizeof(S16) * WavChannels;
376   Объявляет — char* pInput = (char*)WavData + CurrentDeintChannel*sizeof(S16);
377   Объявляет — char* pOutput = SourceStreams[i];
378   Объявляет — char* pInputEnd = pInput + SamplesPerChannel*InputStride;
381   Если (ChannelsPerStream[i] == 2)
383     Цикл с условием — while (pInput < pInputEnd) // less than to protect against malformed wavs
385       Записывает в *(S32*)pOutput значение *(S32*)pInput
386       Обновляет pInput операцией += с InputStride
387       Обновляет pOutput операцией += с 2*sizeof(S16)
390   Иначе
392     Цикл с условием — while (pInput < pInputEnd) // less than to protect against malformed wavs
394       Записывает в *(S16*)pOutput значение *(S16*)pInput
395       Обновляет pInput операцией += с InputStride
396       Обновляет pOutput операцией += с sizeof(S16)
399   Обновляет CurrentDeintChannel операцией += с ChannelsPerStream[i]
405 Объявляет — char* StreamCursors[MAX_STREAMS];
406 Цикл — for (int i = 0; i < MAX_STREAMS; i++)
407   Записывает в StreamCursors[i] значение SourceStreams[i]
409 Объявляет — S32 StreamBytesGenerated[MAX_STREAMS] = {0};
411 Объявляет — HBINKAUDIOCOMP hBink[MAX_STREAMS] = {0};
412 Цикл — for (S32 i = 0; i < NumBinkStreams; i++)
417   Записывает в hBink[i] значение BinkAudioCompressOpen(WavRate, ChannelsPerStream[i], BINKAC20, (BinkAudioCompressAllocFnType*)MemAlloc, MemFree)
420 Объявляет — SeekTableBuffer SeekTable = {};
421 Объявляет — MemBuffer DataBuffer = {};
422 Записывает в DataBuffer.memalloc значение MemAlloc
423 Записывает в DataBuffer.memfree значение MemFree
424 Записывает в SeekTable.buffer.memalloc значение MemAlloc
425 Записывает в SeekTable.buffer.memfree значение MemFree
427 Объявляет — U32 LastFrameLocation = 0;
428 Объявляет — S32 MaxBlockSize = 0;
430 Цикл — for (;;)
432   Объявляет — void* InputBuffers[MAX_STREAMS];
433   Объявляет — U32 InputLens[MAX_STREAMS];
434   Объявляет — U32 OutputLens[MAX_STREAMS];
435   Объявляет — void* OutputBuffers[MAX_STREAMS];
436   Объявляет — U32 InputUseds[MAX_STREAMS];
441   Объявляет — U32 LimitedToSamples = ~0U;
442   Цикл — for (S32 StreamIndex = 0; StreamIndex < NumBinkStreams; StreamIndex++)
444     Вызывает BinkAudioCompressLock(hBink[StreamIndex], InputBuffers + StreamIndex, InputLens + StreamIndex)
447     Объявляет — U32 RemainingBytesInStream = (U32)(BytesPerStream[StreamIndex] - (StreamCursors[StreamIndex] - SourceStreams[StreamIndex]));
449     Объявляет — U32 CopyAmount;
451     Записывает в CopyAmount значение InputLens[StreamIndex]
452     Если (RemainingBytesInStream < CopyAmount)
453       Записывает в CopyAmount значение RemainingBytesInStream
456     Вызывает memcpy(InputBuffers[StreamIndex], StreamCursors[StreamIndex], CopyAmount)
459     Вызывает memset((char*)InputBuffers[StreamIndex] + CopyAmount, 0, InputLens[StreamIndex] - CopyAmount)
462     Вызывает BinkAudioCompressUnlock( hBink[StreamIndex], Quality, InputLens[StreamIndex], OutputBuffers + StreamIndex, OutputLens + StreamIndex, InputUseds + StreamIndex)
474   Объявляет — S32 AllDone = 1;
476   Цикл — for (S32 i = 0; i < NumBinkStreams; i++)
478     Обновляет StreamCursors[i] операцией += с InputLens[i]
479     Если (StreamCursors[i] > SourceStreams[i] + BytesPerStream[i])
480       Записывает в StreamCursors[i] значение SourceStreams[i] + BytesPerStream[i]
482     Обновляет StreamBytesGenerated[i] операцией += с InputUseds[i]
483     Если (StreamBytesGenerated[i] < BytesPerStream[i])
484       Записывает в AllDone значение 0
485     Иначе
485       Если (StreamBytesGenerated[i] > BytesPerStream[i])
492         Записывает в LimitedToSamples значение (BytesPerStream[i] - (StreamBytesGenerated[i] - InputUseds[i])) >> 1
493         Если (ChannelsPerStream[i] == 2)
494           Обновляет LimitedToSamples операцией >>= с 1
500   Объявляет — S32 TotalBytesUsedForBlock = 0;
501   Цикл — for (S32 i = 0; i < NumBinkStreams; i++)
502     Обновляет TotalBytesUsedForBlock операцией += с OutputLens[i]
505   Если (LimitedToSamples == ~0U)
507     Объявляет — U32 BlockHeader = (TotalBytesUsedForBlock << 16) | (0x9999);
508     Вызывает MemBufferAdd(&DataBuffer, &BlockHeader, 4)
510   Иначе
512     Объявляет — U32 BlockHeader = 0xffff0000 | 0x9999;
513     Вызывает MemBufferAdd(&DataBuffer, &BlockHeader, 4)
514     Объявляет — U32 LimitHeader = (LimitedToSamples << 16) | TotalBytesUsedForBlock;
515     Вызывает MemBufferAdd(&DataBuffer, &LimitHeader, 4)
519   Цикл — for (S32 i = 0; i < NumBinkStreams; i++)
520     Вызывает MemBufferAdd(&DataBuffer, OutputBuffers[i], OutputLens[i])
523   Если (TotalBytesUsedForBlock > MaxBlockSize)
524     Записывает в MaxBlockSize значение TotalBytesUsedForBlock
527   Если (GenerateSeekTable)
529     Вызывает SeekTableBufferAdd(&SeekTable, (U16)(DataBuffer.total_bytes - LastFrameLocation))
530     Записывает в LastFrameLocation значение DataBuffer.total_bytes
533   Если (AllDone)
534     Выходит из ближайшего цикла или switch — break;
537 Объявляет — uint8_t Result = BINKA_COMPRESS_SUCCESS;
539 Объявляет — U32 FramesPerEntry = SeekTableBufferTrim(&SeekTable, SeekTableMaxEntries);
540 Если (FramesPerEntry == ~0U)
543   Записывает в Result значение BINKA_COMPRESS_ERROR_SIZE
545 Иначе
547   Объявляет — BinkAudioFileHeader Header;
548   Записывает в Header.tag значение 'UEBA'
549   Записывает в Header.PADDING значение 0
550   Записывает в Header.channels значение (U8)WavChannels
551   Записывает в Header.rate значение WavRate
552   Записывает в Header.sample_count значение SamplesPerChannel
553   Записывает в Header.max_comp_space_needed значение (U16)MaxBlockSize
554   Записывает в Header.flags значение 1
555   Записывает в Header.version значение 1
556   Записывает в Header.output_file_size значение DataBuffer.total_bytes + sizeof(BinkAudioFileHeader) + SeekTable.total_count*sizeof(U16)
557   Записывает в Header.blocks_per_seek_table_entry значение (U16)FramesPerEntry
558   Записывает в Header.seek_table_entry_count значение (U16)SeekTable.total_count
561   Объявляет — char* Output = (char*)MemAlloc(Header.output_file_size);
562   Вызывает memcpy(Output, &Header, sizeof(BinkAudioFileHeader))
563   Вызывает memcpy(Output + sizeof(BinkAudioFileHeader), SeekTable.collapsed, SeekTable.total_count * sizeof(U16))
564   Вызывает MemBufferWriteBuffer(&DataBuffer, Output + sizeof(BinkAudioFileHeader) + SeekTable.total_count * sizeof(U16))
566   Записывает в *OutData значение Output
567   Записывает в *OutDataLen значение Header.output_file_size
569   Записывает в Result значение BINKA_COMPRESS_SUCCESS
572 Вызывает MemBufferFree(&DataBuffer)
573 Вызывает SeekTableBufferFree(&SeekTable)
574 Цикл — for (S32 i = 0; i < NumBinkStreams; i++)
576   Вызывает MemFree(SourceStreams[i])
577   Вызывает BinkAudioCompressClose(hBink[i])
581 Возвращает Result
```

<a id="sym-1185140"></a>

## allocator_thunk

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode_test.cpp, строка 8 · function

```
void * allocator_thunk(uintptr_t bytes)
```

Возвращает результат malloc с аргументами bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает malloc(bytes)
```

<a id="sym-1185141"></a>

## free_thunk

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode_test.cpp, строка 12 · function

```
void free_thunk(void * ptr)
```

Передаёт управление free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает free(ptr)
```

<a id="sym-1185142"></a>

## main

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binka_ue_encode_test.cpp, строка 17 · function

```
int main(int argc,char ** argv)
```

AST · строки 17–28

```
19 Объявляет — int16_t data[48000] = {};
21 Объявляет — void* Compressed;
22 Объявляет — uint32_t CompressedLen;
23 Вызывает UECompressBinkAudio(data, 48000*2, 48000, 1, 0, 1, 4096, allocator_thunk, free_thunk, &Compressed, &CompressedLen)
25 Вызывает printf("Compressed %d %d\n", 48000*2, CompressedLen)
27 Возвращает 0
```

<a id="sym-1185143"></a>

## fxptof

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 85 · function

```
F32 fxptof(U32 val)
```

AST · строки 85–91

```
87 Объявляет — F32 f;
89 Записывает в f значение (F32) ( ( (F32) (S32) ( ( val & ( ~0x10000000 ) ) >> 5 ) ) * bink_invertbins[ val & 31 ] )
90 Возвращает ( ( val & 0x10000000 ) ? -f : f )
```

<a id="sym-1185144"></a>

## ourmemcpy

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 162 · function

```
void ourmemcpy(void * destp,void const * srcp,U32 bytes)
```

AST · строки 162–195

```
164 Операция — #define PERLOOP (4*sizeof(bigreg))
165 Объявляет — U32 s = bytes/PERLOOP;
166 Объявляет — U8 const * src = (U8 const*)srcp;
167 Объявляет — U8 * dest = (U8*)destp;
168 Вызывает rrassert( (bytes&15)==0 )
169 Записывает в bytes значение ( bytes & 63 ) / 16
170 Вызывает rrassert( (((UINTa)srcp)&15)==0)
171 Вызывает rrassert( (((UINTa)destp)&15)==0)
172 Вызывает rrassert( srcp != destp )
173 Цикл с условием — while(s) // 64-byte chunks
175   Объявляет — bigreg a,b,c,d;
176   Ветка препроцессора — #ifdef __clang__
177     Операция — __asm__ __volatile__("")
179   Вызывает bigregloadaligned(a,((bigreg*)src))
179   Вызывает bigregloadaligned(b,((bigreg*)src)+1)
179   Вызывает bigregloadaligned(c,((bigreg*)src)+2)
179   Вызывает bigregloadaligned(d,((bigreg*)src)+3)
180   Вызывает bigregstorealigned(((bigreg*)dest),a)
180   Вызывает bigregstorealigned(((bigreg*)dest)+1,b)
180   Вызывает bigregstorealigned(((bigreg*)dest)+2,c)
180   Вызывает bigregstorealigned(((bigreg*)dest)+3,d)
181   Операция — --s
182   Обновляет src операцией += с PERLOOP
183   Обновляет dest операцией += с PERLOOP
184 Операция — ;
185 Операция — #undef PERLOOP
187 Цикл с условием — while ( bytes ) // 16-byte chunks
189   Объявляет — bigreg a;
190   Вызывает bigregloadaligned(a,((bigreg*)src))
190   Вызывает bigregstorealigned(((bigreg*)dest),a)
191   Обновляет src операцией += с 16
192   Обновляет dest операцией += с 16
193   Операция — --bytes
```

<a id="sym-1185145"></a>

## ourmemsetzero

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 199 · function

```
void ourmemsetzero(void * addr,size_t len)
```

AST · строки 199–217

```
201 Объявляет — bigreg z = bigregzero;
203 Операция — #define PERLOOP (2*sizeof(bigreg))
205 Записывает в len значение ( len + (PERLOOP-1) ) / PERLOOP
206 Тело цикла — do
208   Операция — --len
209   Ветка препроцессора — #ifdef __clang__
210     Операция — __asm__ __volatile__("")
212   Вызывает bigregstoreunaligned( ((float*)addr),z)
213   Вызывает bigregstoreunaligned( ((float*)addr)+4,z)
214   Записывает в addr значение ((float*)addr)+8
206 Условие продолжения — (len)
216 Операция — #undef PERLOOP
```

<a id="sym-1185146"></a>

## read_up_to_24_bits

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 222 · function

```
RADINLINE U32 read_up_to_24_bits(const U8 * buffer,size_t bit_position)
```

AST · строки 222–227

```
224 Объявляет — uint32_t x;
225 Вызывает memcpy(&x, buffer + (bit_position >> 3), sizeof(x))
226 Возвращает x >> (bit_position & 7)
```

<a id="sym-1185147"></a>

## decode_coeff

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 230 · function

```
RADINLINE void decode_coeff(unsigned char & current_sign_bit,U64 coeff_bits,U32 sign_bits,short * coeffs)
```

AST · строки 230–241

```
232 Объявляет — unsigned int need_negate;
233 Объявляет — short c;
236 Записывает в c значение (coeff_bits >> (index * bitlen)) & ((1 << bitlen) - 1)
237 Записывает в need_negate значение (sign_bits >> current_sign_bit) & 1
238 Обновляет current_sign_bit операцией += с (c != 0) ? 1 : 0
239 Записывает в c значение need_negate ? -c : c
240 Записывает в coeffs[index] значение c
```

<a id="sym-1185148"></a>

## decode_coeff_remnants

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 244 · function

```
RADINLINE size_t decode_coeff_remnants(size_t start,float * results,const uint8_t * buffer,size_t coeff_position,size_t sign_position,size_t count)
```

AST · строки 244–263

```
247 Цикл — for (; start < count; start++)
249   Объявляет — S16 c;
250   Объявляет — unsigned char current_sign_bit = 0;
252   Объявляет — U32 coeff_bits = read_up_to_24_bits(buffer, coeff_position);
253   Обновляет coeff_position операцией += с bitlen
254   Объявляет — U32 sign_bits = read_up_to_24_bits(buffer, sign_position);
256   Вызывает decode_coeff<bitlen, 0>(current_sign_bit, coeff_bits, sign_bits, &c)
257   Обновляет sign_position операцией += с current_sign_bit
259   Записывает в results[start] значение (float)c
262 Возвращает sign_position
```

<a id="sym-1185149"></a>

## validate_chunked_bit_read

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 266 · function

```
RADINLINE bool validate_chunked_bit_read(size_t bit_position,size_t end_bit_position,size_t need_bits)
```

AST · строки 266–277

```
274 Объявляет — size_t farthest_byte_to_read = (sizeof(chunk_type)/8) + ((bit_position + need_bits) >> 3);
275 Объявляет — size_t farthest_bit_to_read = farthest_byte_to_read * 8;
276 Возвращает farthest_bit_to_read <= end_bit_position
```

<a id="sym-1185150"></a>

## read_up_to_56_bits

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 284 · function

```
RADINLINE U64 read_up_to_56_bits(const U8 * buffer,size_t bit_position)
```

AST · строки 284–289

```
286 Объявляет — uint64_t x;
287 Вызывает memcpy(&x, buffer + (bit_position >> 3), sizeof(x))
288 Возвращает x >> (bit_position & 7)
```

<a id="sym-1185151"></a>

## load128u

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 299 · function

```
Vec128 load128u(const void * ptr)
```

AST · строки 299–299

```
299 Возвращает _mm_loadu_si128((const __m128i *) ptr)
```

<a id="sym-1185152"></a>

## determine_shuffle_and_mul

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 363 · function

```
RADINLINE void determine_shuffle_and_mul(Vec128 * out_shuffle,Vec128 * out_mul,int bitlen,size_t bitpos)
```

AST · строки 363–392

```
365 Объявляет — Vec128 extra_shift = _mm_cvtsi32_si128(bitpos & 7);
366 Объявляет — Vec128 shuffle = _mm_load_si128( (__m128i*)((unsigned char*)s_getbit_consts_table + sizeof(__m128i)*2*(bitlen - 1)));
367 Объявляет — Vec128 mul = _mm_load_si128((__m128i*)((unsigned char*)s_getbit_consts_table + sizeof(__m128i) * 2 * (bitlen - 1) + 1 * sizeof(__m128i)));
368 Объявляет — Vec128 mul_lobyte, mul_byte_advanced;
371 Записывает в mul значение _mm_srl_epi16(mul, extra_shift)
380 Записывает в mul_lobyte значение _mm_and_si128(mul, _mm_set1_epi16(0xff))
381 Записывает в mul_byte_advanced значение _mm_cmpeq_epi16(mul, mul_lobyte)
386 Записывает в shuffle значение _mm_sub_epi8(shuffle, mul_byte_advanced)
388 Записывает в *out_shuffle значение shuffle
391 Записывает в *out_mul значение _mm_add_epi16(mul_lobyte, mul_lobyte)
```

<a id="sym-1185153"></a>

## prefix_sum_u16

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 395 · function

```
RAD_USES_SSSE3 RADINLINE Vec128 prefix_sum_u16(Vec128 x)
```

AST · строки 395–403

```
399 Записывает в x значение _mm_add_epi16(x, _mm_slli_epi64(x, 16))
400 Записывает в x значение _mm_add_epi16(x, _mm_slli_epi64(x, 32))
401 Записывает в x значение _mm_add_epi16(x, _mm_shuffle_epi8(x, _mm_setr_epi8(-1,-1,-1,-1,-1,-1,-1,-1, 6,7,6,7,6,7,6,7)))
402 Возвращает x
```

<a id="sym-1185154"></a>

## decode_pfxsum_8

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 405 · function

```
RAD_USES_SSSE3 RADINLINE void decode_pfxsum_8(float * results,const uint8_t * buffer,Vec128 shuffle0,Vec128 shuffle1,Vec128 mul_vec,Vec128 mask_lut,Vec128 coeff_mask,Vec128 * last_prefix_sum,size_t bitpos_vals,size_t bitpos_signs,int bitlen)
```

AST · строки 405–462

```
407 Объявляет — const uint8_t* val_bytes = buffer + (bitpos_vals >> 3);
408 Объявляет — Vec128 packed_coeffs = load128u(val_bytes);
409 Объявляет — Vec128 coeff_bits;
412 Объявляет — Vec128 aligned = _mm_mullo_epi16(_mm_shuffle_epi8(packed_coeffs, shuffle0), mul_vec);
413 Записывает в coeff_bits значение _mm_srli_epi16(aligned, 8)
415 Если (bitlen > 8)
421   Записывает в aligned значение _mm_mullo_epi16(_mm_shuffle_epi8(packed_coeffs, shuffle1), mul_vec)
422   Записывает в coeff_bits значение _mm_or_si128(coeff_bits, aligned)
427 Объявляет — Vec128 unpacked_coeffs = _mm_and_si128(coeff_bits, coeff_mask);
430 Объявляет — Vec128 coeff_zero = _mm_cmpeq_epi16(unpacked_coeffs, _mm_setzero_si128());
431 Объявляет — Vec128 need_signs = _mm_add_epi16(coeff_zero, _mm_set1_epi16(1));
434 Объявляет — Vec128 pfx_sum = prefix_sum_u16(need_signs);
438 Объявляет — int sign_peek_bits = read_up_to_24_bits(buffer, bitpos_signs) & 0xff;
439 Объявляет — Vec128 vec_signs = _mm_shuffle_epi8(_mm_cvtsi32_si128(sign_peek_bits), _mm_setzero_si128());
442 Объявляет — Vec128 sign_masks = _mm_shuffle_epi8(mask_lut, pfx_sum);
445 Объявляет — Vec128 negate_mask = _mm_cmpeq_epi16(_mm_and_si128(vec_signs, sign_masks), sign_masks);
448 Объявляет — Vec128 signed_coeffs = _mm_sub_epi16(_mm_xor_si128(unpacked_coeffs, negate_mask), negate_mask);
451 Объявляет — Vec128 coeffs32_0 = _mm_srai_epi32(_mm_unpacklo_epi16(signed_coeffs, signed_coeffs), 16);
452 Объявляет — Vec128 coeffs32_1 = _mm_srai_epi32(_mm_unpackhi_epi16(signed_coeffs, signed_coeffs), 16);
455 Объявляет — __m128 coeffsf_0 = _mm_cvtepi32_ps(coeffs32_0);
456 Объявляет — __m128 coeffsf_1 = _mm_cvtepi32_ps(coeffs32_1);
458 Вызывает _mm_storeu_ps(results + 0, coeffsf_0)
459 Вызывает _mm_storeu_ps(results + 4, coeffsf_1)
460 Записывает в *last_prefix_sum значение pfx_sum
```

<a id="sym-1185155"></a>

## decode_pfxsum

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 464 · function

```
RADINLINE size_t decode_pfxsum(float * results,const uint8_t * buffer,size_t bitpos_vals,size_t bitpos_signs,size_t end_bit_position,size_t count,int bitlen)
```

AST · строки 464–535

```
466 Объявляет — Vec128 last_prefix_sum;
467 Объявляет — size_t i;
468 Объявляет — size_t run_count = count & ~7;
470 Объявляет — const Vec128 coeff_mask = _mm_set1_epi16((1 << bitlen) - 1);
474 Объявляет — const Vec128 mask_lut = _mm_setr_epi8(0, 1, 2, 4, 8, 16, 32, 64, -128, 0, 0, 0, 0, 0, 0, 0);
476 Объявляет — Vec128 shuffle0, shuffle1, mul_vec;
479 Вызывает determine_shuffle_and_mul(&shuffle0, &mul_vec, bitlen, bitpos_vals)
481 Записывает в shuffle1 значение _mm_add_epi8(shuffle0, _mm_set1_epi8(1))
483 Цикл — for (i = 0; i < run_count; i +=8)
485   Объявляет — size_t nsigns;
486   Вызывает decode_pfxsum_8(results + i, buffer, shuffle0, shuffle1, mul_vec, mask_lut, coeff_mask, &last_prefix_sum, bitpos_vals, bitpos_signs, bitlen)
489   Обновляет bitpos_vals операцией += с 8 * bitlen
504   Записывает в nsigns значение (size_t)(unsigned int)(_mm_extract_epi16(last_prefix_sum, 7) & 0xf)
505   Обновляет bitpos_signs операцией += с nsigns
507   Если (bitpos_signs > end_bit_position || bitpos_vals > end_bit_position)
510     Возвращает end_bit_position
516 Если (count & 7)
518   Объявляет — float stack_results[8];
519   Объявляет — unsigned short pfxsum[8];
521   Обновляет count операцией &= с 7
523   Вызывает decode_pfxsum_8(stack_results, buffer, shuffle0, shuffle1, mul_vec, mask_lut, coeff_mask, &last_prefix_sum, bitpos_vals, bitpos_signs, bitlen)
525   Вызывает _mm_storeu_si128((__m128i*)pfxsum, last_prefix_sum)
527   Записывает в bitpos_signs значение bitpos_signs + pfxsum[count-1]
528   Обновляет bitpos_vals операцией += с bitlen * (U32)count
530   Цикл — for (i = 0; i < count; i++)
531     Записывает в results[run_count + i] значение stack_results[i]
534 Возвращает bitpos_signs
```

<a id="sym-1185156"></a>

## short_to_float_4

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 540 · function

```
RADINLINE void short_to_float_4(float * output,short * input)
```

AST · строки 540–546

```
542 Объявляет — int16x4_t s16_low = vld1_s16(input);
543 Объявляет — int32x4_t s32_low = vmovl_s16(s16_low);
544 Объявляет — float32x4_t f32_low = vcvtq_f32_s32(s32_low);
545 Вызывает vst1q_f32(output, f32_low)
```

<a id="sym-1185157"></a>

## short_to_float_4

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 548 · function

```
RADINLINE void short_to_float_4(float * output,short * input)
```

AST · строки 548–553

```
550 Объявляет — size_t i = 0;
551 Цикл — for (i = 0; i < 4; i++)
552   Записывает в output[i] значение (float)input[i]
```

<a id="sym-1185158"></a>

## decode_coeffs_runlength_8

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 558 · function

```
RADINLINE size_t decode_coeffs_runlength_8(float * results,const uint8_t * buffer,size_t coeff_position,size_t sign_position,size_t count)
```

AST · строки 558–589

```
561 Объявляет — size_t run_count = count & ~7;
562 Объявляет — size_t run = 0;
564 Цикл — for (run = 0; run < run_count; run+=8)
566   Объявляет — S16 coeffs[8];
567   Объявляет — unsigned char current_sign_bit = 0;
568   Объявляет — U64 coeff_bits = read_up_to_56_bits(buffer, coeff_position);
569   Обновляет coeff_position операцией += с 8 * bitlen
571   Объявляет — U32 sign_bits = read_up_to_24_bits(buffer, sign_position);
573   Вызывает decode_coeff<bitlen, 0>(current_sign_bit, coeff_bits, sign_bits, coeffs)
574   Вызывает decode_coeff<bitlen, 1>(current_sign_bit, coeff_bits, sign_bits, coeffs)
575   Вызывает decode_coeff<bitlen, 2>(current_sign_bit, coeff_bits, sign_bits, coeffs)
576   Вызывает decode_coeff<bitlen, 3>(current_sign_bit, coeff_bits, sign_bits, coeffs)
577   Вызывает decode_coeff<bitlen, 4>(current_sign_bit, coeff_bits, sign_bits, coeffs)
578   Вызывает decode_coeff<bitlen, 5>(current_sign_bit, coeff_bits, sign_bits, coeffs)
579   Вызывает decode_coeff<bitlen, 6>(current_sign_bit, coeff_bits, sign_bits, coeffs)
580   Вызывает decode_coeff<bitlen, 7>(current_sign_bit, coeff_bits, sign_bits, coeffs)
582   Обновляет sign_position операцией += с current_sign_bit
584   Вызывает short_to_float_4(results + run, coeffs)
585   Вызывает short_to_float_4(results + run + 4, coeffs + 4)
588 Возвращает decode_coeff_remnants<bitlen>(run, results, buffer, coeff_position, sign_position, count)
```

<a id="sym-1185159"></a>

## decode_coeffs_runlength_4

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 593 · function

```
RADINLINE size_t decode_coeffs_runlength_4(float * results,const uint8_t * buffer,size_t coeff_position,size_t sign_position,size_t count)
```

AST · строки 593–619

```
596 Объявляет — size_t run_count = count & ~3;
597 Объявляет — size_t run = 0;
599 Цикл — for (run = 0; run < run_count; run+=4)
601   Объявляет — S16 coeffs[4];
602   Объявляет — unsigned char current_sign_bit = 0;
603   Объявляет — U64 coeff_bits = read_up_to_56_bits(buffer, coeff_position);
604   Обновляет coeff_position операцией += с 4 * bitlen
606   Объявляет — U32 sign_bits = read_up_to_24_bits(buffer, sign_position);
608   Вызывает decode_coeff<bitlen, 0>(current_sign_bit, coeff_bits, sign_bits, coeffs)
609   Вызывает decode_coeff<bitlen, 1>(current_sign_bit, coeff_bits, sign_bits, coeffs)
610   Вызывает decode_coeff<bitlen, 2>(current_sign_bit, coeff_bits, sign_bits, coeffs)
611   Вызывает decode_coeff<bitlen, 3>(current_sign_bit, coeff_bits, sign_bits, coeffs)
613   Обновляет sign_position операцией += с current_sign_bit
615   Вызывает short_to_float_4(results + run, coeffs)
618 Возвращает decode_coeff_remnants<bitlen>(run, results, buffer, coeff_position, sign_position, count)
```

<a id="sym-1185160"></a>

## decode_scalar

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 622 · function

```
U32 RADINLINE decode_scalar(float * results,const uint8_t * buffer,size_t coeff_position,size_t sign_position,size_t count,int bitlen)
```

AST · строки 622–648

```
624 Выбор ветви — switch (bitlen)
626   Ветка 1
626     Возвращает (U32)decode_coeffs_runlength_8<1>(results, buffer, coeff_position, sign_position, count)
627   Ветка 2
627     Возвращает (U32)decode_coeffs_runlength_8<2>(results, buffer, coeff_position, sign_position, count)
628   Ветка 3
628     Возвращает (U32)decode_coeffs_runlength_8<3>(results, buffer, coeff_position, sign_position, count)
629   Ветка 4
629     Возвращает (U32)decode_coeffs_runlength_8<4>(results, buffer, coeff_position, sign_position, count)
630   Ветка 5
630     Возвращает (U32)decode_coeffs_runlength_8<5>(results, buffer, coeff_position, sign_position, count)
631   Ветка 6
631     Возвращает (U32)decode_coeffs_runlength_8<6>(results, buffer, coeff_position, sign_position, count)
632   Ветка 7
632     Возвращает (U32)decode_coeffs_runlength_8<7>(results, buffer, coeff_position, sign_position, count)
633   Ветка 8
633     Возвращает (U32)decode_coeffs_runlength_4<8>(results, buffer, coeff_position, sign_position, count)
634   Ветка 9
634     Возвращает (U32)decode_coeffs_runlength_4<9>(results, buffer, coeff_position, sign_position, count)
635   Ветка 10
635     Возвращает (U32)decode_coeffs_runlength_4<10>(results, buffer, coeff_position, sign_position, count)
636   Ветка 11
636     Возвращает (U32)decode_coeffs_runlength_4<11>(results, buffer, coeff_position, sign_position, count)
637   Ветка 12
637     Возвращает (U32)decode_coeffs_runlength_4<12>(results, buffer, coeff_position, sign_position, count)
638   Ветка 13
638     Возвращает (U32)decode_coeffs_runlength_4<13>(results, buffer, coeff_position, sign_position, count)
639   Ветка 14
639     Возвращает (U32)decode_coeffs_runlength_4<14>(results, buffer, coeff_position, sign_position, count)
640   Ветка 15
643     Возвращает (U32)decode_coeff_remnants<15>(0, results, buffer, coeff_position, sign_position, count)
647 Возвращает (U32)sign_position
```

<a id="sym-1185161"></a>

## read_channel_data_2

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 652 · function

```
void read_channel_data_2(F32 * samps,U32 transform_size,U32 num_bands,BINKVARBITS * vbp,U32 * bands,void * padded_in_data_end)
```

AST с фрагментами · строки 652–870

```
659 Объявляет — size_t i = 0;
660 Объявляет — size_t b;
661 Объявляет — F32 threshold[TOTBANDS + 2];
664 Объявляет — U8* buffer = ((U8*)vbp->cur) - 8;
665 Объявляет — size_t bit_position = 64 - vbp->bitlen;
666 Объявляет — U32 end_bit_position = (U32)(((U8*)padded_in_data_end - buffer) * 8);
669 Объявляет — U32 bits_needed = num_bands * 8 + FXPBITS * 2;
670 Если (validate_chunked_bit_read<uint32_t>(bit_position, end_bit_position, bits_needed) == false)
673   Операция — read_chan_data_corrupted: ourmemsetzero(samps, transform_size * 4);
675   Завершает вызов без значения
681 Объявляет — U64 fxp = read_up_to_56_bits(buffer, bit_position);
682 Обновляет bit_position операцией += с FXPBITS
683 Обновляет fxp операцией &= с ((1 << FXPBITS) - 1)
685 Записывает в samps[0] значение fxptof((U32)fxp)
687 Записывает в fxp значение read_up_to_56_bits(buffer, bit_position)
688 Обновляет bit_position операцией += с FXPBITS
689 Обновляет fxp операцией &= с ((1 << FXPBITS) - 1)
691 Записывает в samps[1] значение fxptof((U32)fxp)
695 Записывает в threshold[0] значение 0
696 Цикл — for (; i < num_bands; i++)
699   Объявляет — U32 j = read_up_to_24_bits(buffer, bit_position);
700   Обновляет bit_position операцией += с 7
701   Обновляет j операцией &= с 0x7f
703   Если (j > 95)
704     Записывает в j значение 95
705   Записывает в threshold[i + 1] значение bink_Undecibel_table[j]
709 Записывает в b значение 0
710 Цикл — for (i = 2; i < transform_size; )
712   Объявляет — int bitlen;
713   Объявляет — size_t tmp;
714   Объявляет — size_t end;
716   Если (validate_chunked_bit_read<uint32_t>(bit_position, end_bit_position, 9) == false)
717     Переходит к метке — goto read_chan_data_corrupted;
720   Записывает в tmp значение read_up_to_24_bits(buffer, bit_position)
721   Если (tmp & 1)
725     Обновляет bit_position операцией += с 9
726     Записывает в end значение ((tmp >> 1) & 15)
727     Обновляет tmp операцией >>= с 5
728     Записывает в end значение i + (bink_rlelens_snd[end] * VQLENGTH)
730   Иначе
734     Обновляет bit_position операцией += с 5
735     Обновляет tmp операцией >>= с 1
736     Записывает в end значение i + VQLENGTH
739   Если (end > transform_size)
740     Записывает в end значение transform_size
743   Записывает в bitlen значение tmp & 15
744   Если (bitlen == 0)
746     Вызывает ourmemsetzero(samps + i, (end - i) * 4)
747     Записывает в i значение end
749   Иначе
751     Объявляет — size_t coeff_bits_needed = (bitlen * (end - i));
752     Объявляет — size_t sign_bit_position = bit_position + coeff_bits_needed;
765     Если (validate_chunked_bit_read<uint32_t>(sign_bit_position, end_bit_position, (end - i)) == false)
766       Переходит к метке — goto read_chan_data_corrupted;
768     Ветка препроцессора — #if defined(__RADX64__) && defined(RAD_USES_SSSE3)
769       Ветка препроцессора — #ifndef FORCE_SCALAR
770         Если (CPU_can_use(CPU_SSSE3))
772           Если (validate_chunked_bit_read<Vec128>(bit_position, end_bit_position, coeff_bits_needed) == false)
773             Переходит к метке — goto read_chan_data_corrupted;
774           Записывает в bit_position значение decode_pfxsum(samps + i, buffer, bit_position, sign_bit_position, end_bit_position, end - i, bitlen)
776         Фрагмент с неоднозначным синтаксисом — else
779       Если (validate_chunked_bit_read<uint64_t>(bit_position, end_bit_position, coeff_bits_needed) == false)
780         Переходит к метке — goto read_chan_data_corrupted;
781       Записывает в bit_position значение decode_scalar(samps + i, buffer, bit_position, sign_bit_position, end - i, bitlen)
783       Ветка препроцессора — #else
784         Если (validate_chunked_bit_read<uint64_t>(bit_position, end_bit_position, coeff_bits_needed) == false)
785           Переходит к метке — goto read_chan_data_corrupted;
786         Записывает в bit_position значение decode_scalar(samps + i, buffer, bit_position, sign_bit_position, end - i, bitlen)
791     Цикл с условием — while (i < end)
793       Объявляет — size_t bandend;
796       Цикл с условием — while (i >= (bands[b] * 2))
797         Операция — ++b
799       Записывает в bandend значение bands[b] * 2
800       Если (end < bandend)
801         Записывает в bandend значение end
803       Ветка препроцессора — #ifdef __RADX64__
806         Объявляет — size_t thresh_count = bandend - i;
807         Объявляет — size_t simd_runs_end = thresh_count & ~0x7;
808         Объявляет — __m128 threshold_vec = _mm_set_ps1(threshold[b]);
810         Объявляет — size_t t = 0;
811         Цикл — for (t = 0; t < simd_runs_end; t += 8)
813           Объявляет — __m128 svec1 = _mm_loadu_ps(samps + i + t);
814           Объявляет — __m128 svec2 = _mm_loadu_ps(samps + i + t + 4);
815           Записывает в svec1 значение _mm_mul_ps(svec1, threshold_vec)
816           Записывает в svec2 значение _mm_mul_ps(svec2, threshold_vec)
817           Вызывает _mm_storeu_ps(samps + i + t, svec1)
818           Вызывает _mm_storeu_ps(samps + i + t + 4, svec2)
825         Если ((thresh_count - t) < 8)
827           Цикл — for (; t < thresh_count; t++)
828             Записывает в samps[i + t] значение threshold[b] * samps[i + t]
831         Ветка препроцессора — #elif __RADARM__
833           Объявляет — size_t thresh_count = bandend - i;
834           Объявляет — size_t simd_runs_end = thresh_count & ~0x7;
835           Объявляет — float32x4_t threshold_vec = vdupq_n_f32(threshold[b]);
837           Объявляет — size_t t = 0;
838           Цикл — for (t = 0; t < simd_runs_end; t += 8)
840             Объявляет — float32x4_t one = vld1q_f32(samps + i + t);
841             Объявляет — float32x4_t two = vld1q_f32(samps + i + t + 4);
842             Записывает в one значение vmulq_f32(one, threshold_vec)
843             Записывает в two значение vmulq_f32(two, threshold_vec)
844             Вызывает vst1q_f32(samps + i + t, one)
845             Вызывает vst1q_f32(samps + i + t + 4, two)
848           Цикл — for (; t < thresh_count; t++)
849             Записывает в samps[i + t] значение threshold[b] * samps[i + t]
851           Ветка препроцессора — #else
852             Цикл — for (size_t t=i; t < bandend; t++)
853               Записывает в samps[t] значение threshold[b] * samps[t]
856       Записывает в i значение bandend
863 Обновляет buffer операцией += с 8 * (bit_position / 64)
864 Обновляет bit_position операцией &= с 63
866 Записывает в vbp->bits значение *(U64*)buffer
867 Записывает в vbp->cur значение (U64*)buffer + 1
868 Записывает в vbp->bitlen значение (U32)(64 - bit_position)
869 Обновляет vbp->bits операцией >>= с bit_position
```

<a id="sym-1185162"></a>

## short_to_float_4

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 875 · function

```
RADINLINE void short_to_float_4(float * output,short * input)
```

AST · строки 875–880

```
877 Объявляет — size_t i = 0;
878 Цикл — for (i = 0; i < 4; i++)
879   Записывает в output[i] значение (float)input[i]
```

<a id="sym-1185163"></a>

## decode_coeffs_runlength_4

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 883 · function

```
RADINLINE size_t decode_coeffs_runlength_4(float * results,const uint8_t * buffer,size_t coeff_position,size_t sign_position,size_t count)
```

AST · строки 883–909

```
886 Объявляет — size_t run_count = count & ~3;
887 Объявляет — size_t run = 0;
889 Цикл — for (run = 0; run < run_count; run+=4)
891   Объявляет — S16 coeffs[4];
892   Объявляет — unsigned char current_sign_bit = 0;
893   Объявляет — U32 coeff_bits = read_up_to_24_bits(buffer, coeff_position);
894   Обновляет coeff_position операцией += с 4 * bitlen
896   Объявляет — U32 sign_bits = read_up_to_24_bits(buffer, sign_position);
898   Вызывает decode_coeff<bitlen, 0>(current_sign_bit, coeff_bits, sign_bits, coeffs)
899   Вызывает decode_coeff<bitlen, 1>(current_sign_bit, coeff_bits, sign_bits, coeffs)
900   Вызывает decode_coeff<bitlen, 2>(current_sign_bit, coeff_bits, sign_bits, coeffs)
901   Вызывает decode_coeff<bitlen, 3>(current_sign_bit, coeff_bits, sign_bits, coeffs)
903   Обновляет sign_position операцией += с current_sign_bit
905   Вызывает short_to_float_4(results + run, coeffs)
908 Возвращает decode_coeff_remnants<bitlen>(run, results, buffer, coeff_position, sign_position, count)
```

<a id="sym-1185164"></a>

## decode_scalar

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 912 · function

```
U32 RADINLINE decode_scalar(float * results,const uint8_t * buffer,size_t coeff_position,size_t sign_position,size_t count,int bitlen)
```

AST · строки 912–934

```
914 Выбор ветви — switch (bitlen)
916   Ветка 1
916     Возвращает (U32)decode_coeffs_runlength_4<1>(results, buffer, coeff_position, sign_position, count)
917   Ветка 2
917     Возвращает (U32)decode_coeffs_runlength_4<2>(results, buffer, coeff_position, sign_position, count)
918   Ветка 3
918     Возвращает (U32)decode_coeffs_runlength_4<3>(results, buffer, coeff_position, sign_position, count)
919   Ветка 4
919     Возвращает (U32)decode_coeffs_runlength_4<4>(results, buffer, coeff_position, sign_position, count)
920   Ветка 5
920     Возвращает (U32)decode_coeffs_runlength_4<5>(results, buffer, coeff_position, sign_position, count)
921   Ветка 6
921     Возвращает (U32)decode_coeffs_runlength_4<6>(results, buffer, coeff_position, sign_position, count)
922   Ветка 7
922     Возвращает (U32)decode_coeff_remnants<7>(0, results, buffer, coeff_position, sign_position, count)
923   Ветка 8
923     Возвращает (U32)decode_coeff_remnants<8>(0, results, buffer, coeff_position, sign_position, count)
924   Ветка 9
924     Возвращает (U32)decode_coeff_remnants<9>(0, results, buffer, coeff_position, sign_position, count)
925   Ветка 10
925     Возвращает (U32)decode_coeff_remnants<10>(0, results, buffer, coeff_position, sign_position, count)
926   Ветка 11
926     Возвращает (U32)decode_coeff_remnants<11>(0, results, buffer, coeff_position, sign_position, count)
927   Ветка 12
927     Возвращает (U32)decode_coeff_remnants<12>(0, results, buffer, coeff_position, sign_position, count)
928   Ветка 13
928     Возвращает (U32)decode_coeff_remnants<13>(0, results, buffer, coeff_position, sign_position, count)
929   Ветка 14
929     Возвращает (U32)decode_coeff_remnants<14>(0, results, buffer, coeff_position, sign_position, count)
930   Ветка 15
930     Возвращает (U32)decode_coeff_remnants<15>(0, results, buffer, coeff_position, sign_position, count)
933 Возвращает (U32)sign_position
```

<a id="sym-1185165"></a>

## read_up_to_32_bits

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 937 · function

```
RADINLINE U32 read_up_to_32_bits(const U8 * buffer,size_t bit_position)
```

AST · строки 937–949

```
939 Объявляет — uint32_t x1;
940 Объявляет — uint32_t x2;
941 Вызывает memcpy(&x1, buffer + (bit_position >> 3), sizeof(x1))
942 Если ((bit_position & 7) == 0)
943   Возвращает x1
945 Вызывает memcpy(&x2, buffer + (bit_position >> 3) + 4, sizeof(x2))
946 Объявляет — uint32_t x1_aligned = x1 >> (bit_position & 7);
947 Объявляет — uint32_t x2_aligned = x2 << (32 - (bit_position & 7));
948 Возвращает x1_aligned | x2_aligned
```

<a id="sym-1185166"></a>

## read_channel_data_2

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 951 · function

```
void read_channel_data_2(F32 * samps,U32 transform_size,U32 num_bands,BINKVARBITS * vbp,U32 * bands,void * padded_in_data_end)
```

AST · строки 951–1104

```
958 Объявляет — size_t i = 0;
959 Объявляет — size_t b;
960 Объявляет — F32 threshold[TOTBANDS + 2];
963 Объявляет — U8* buffer = ((U8*)vbp->cur) - 4;
964 Объявляет — size_t bit_position = 32 - vbp->bitlen;
965 Объявляет — U32 end_bit_position = (U32)(((U8*)padded_in_data_end - buffer) * 8);
968 Объявляет — U32 bits_needed = num_bands * 8 + FXPBITS * 2;
969 Если (validate_chunked_bit_read<uint32_t>(bit_position, end_bit_position, bits_needed) == false)
972   Операция — read_chan_data_corrupted: ourmemsetzero(samps, transform_size * 4);
974   Завершает вызов без значения
980 Объявляет — U32 fxp = read_up_to_32_bits(buffer, bit_position);
981 Обновляет bit_position операцией += с FXPBITS
982 Обновляет fxp операцией &= с ((1 << FXPBITS) - 1)
984 Записывает в samps[0] значение fxptof((U32)fxp)
986 Записывает в fxp значение read_up_to_32_bits(buffer, bit_position)
987 Обновляет bit_position операцией += с FXPBITS
988 Обновляет fxp операцией &= с ((1 << FXPBITS) - 1)
990 Записывает в samps[1] значение fxptof((U32)fxp)
994 Записывает в threshold[0] значение 0
995 Цикл — for (; i < num_bands; i++)
998   Объявляет — U32 j = read_up_to_24_bits(buffer, bit_position);
999   Обновляет bit_position операцией += с 7
1000   Обновляет j операцией &= с 0x7f
1002   Если (j > 95)
1003     Записывает в j значение 95
1004   Записывает в threshold[i + 1] значение bink_Undecibel_table[j]
1008 Записывает в b значение 0
1009 Цикл — for (i = 2; i < transform_size; )
1011   Объявляет — int bitlen;
1012   Объявляет — size_t tmp;
1013   Объявляет — size_t end;
1015   Если (validate_chunked_bit_read<uint32_t>(bit_position, end_bit_position, 9) == false)
1016     Переходит к метке — goto read_chan_data_corrupted;
1019   Записывает в tmp значение read_up_to_24_bits(buffer, bit_position)
1020   Если (tmp & 1)
1024     Обновляет bit_position операцией += с 9
1025     Записывает в end значение ((tmp >> 1) & 15)
1026     Обновляет tmp операцией >>= с 5
1027     Записывает в end значение i + (bink_rlelens_snd[end] * VQLENGTH)
1029   Иначе
1033     Обновляет bit_position операцией += с 5
1034     Обновляет tmp операцией >>= с 1
1035     Записывает в end значение i + VQLENGTH
1038   Если (end > transform_size)
1039     Записывает в end значение transform_size
1042   Записывает в bitlen значение tmp & 15
1043   Если (bitlen == 0)
1045     Вызывает ourmemsetzero(samps + i, (end - i) * 4)
1046     Записывает в i значение end
1048   Иначе
1050     Объявляет — size_t coeff_bits_needed = (bitlen * (end - i));
1051     Объявляет — size_t sign_bit_position = bit_position + coeff_bits_needed;
1064     Если (validate_chunked_bit_read<uint32_t>(sign_bit_position, end_bit_position, (end - i)) == false)
1065       Переходит к метке — goto read_chan_data_corrupted;
1068     Если (validate_chunked_bit_read<uint32_t>(bit_position, end_bit_position, coeff_bits_needed) == false)
1069       Переходит к метке — goto read_chan_data_corrupted;
1070     Записывает в bit_position значение decode_scalar(samps + i, buffer, bit_position, sign_bit_position, end - i, bitlen)
1075     Цикл с условием — while (i < end)
1077       Объявляет — size_t bandend;
1080       Цикл с условием — while (i >= (bands[b] * 2))
1081         Операция — ++b
1083       Записывает в bandend значение bands[b] * 2
1084       Если (end < bandend)
1085         Записывает в bandend значение end
1087       Цикл — for (size_t t=i; t < bandend; t++)
1088         Записывает в samps[t] значение threshold[b] * samps[t]
1090       Записывает в i значение bandend
1097 Обновляет buffer операцией += с 4 * (bit_position / 32)
1098 Обновляет bit_position операцией &= с 31
1100 Записывает в vbp->bits значение *(U32*)buffer
1101 Записывает в vbp->cur значение (U32*)buffer + 1
1102 Записывает в vbp->bitlen значение (U32)(32 - bit_position)
1103 Обновляет vbp->bits операцией >>= с bit_position
```

<a id="sym-1185167"></a>

## read_channel_data

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1109 · function

```
void read_channel_data(F32 * samps,U32 transform_size,U32 num_bands,BINKVARBITS * vbp,U32 * bands,void * padded_in_data_end)
```

AST · строки 1109–1284

```
1117 Объявляет — U32 i, b;
1118 Объявляет — F32 threshold[ TOTBANDS + 2 ];
1119 Объявляет — void * init;
1121 Вызывает BINKBITSLOCALS( lvb )
1123 Вызывает VarBitsCopyToBinkBits( lvb, *vbp )
1124 Записывает в init значение lvbcur
1127 Вызывает BinkBitsGet( i, U32, lvb, FXPBITS, ((1<<FXPBITS)-1) )
1128 Записывает в samps[ 0 ] значение fxptof( i )
1129 Вызывает BinkBitsGet( i, U32, lvb, FXPBITS, ((1<<FXPBITS)-1) )
1130 Записывает в samps[ 1 ] значение fxptof( i )
1133 Записывает в threshold[ 0 ] значение 0
1134 Цикл — for ( i = 0 ; i < num_bands ; i++ )
1136   Объявляет — U32 j;
1138   Вызывает BinkBitsGet( j, U32, lvb, 8, ((1<<8)-1) )
1139   Если (j > 95)
1140     Записывает в j значение 95
1141   Записывает в threshold[ i + 1 ] значение bink_Undecibel_table[ j ]
1144 Записывает в b значение 0
1145 Цикл — for( i = 2 ; i < transform_size ; )
1147   Объявляет — U32 bitlen;
1148   Объявляет — U32 tmp;
1149   Объявляет — U32 end;
1151   Вызывает BinkBitsPeek( tmp, U32, lvb, 1+4+4 )
1152   Если ( tmp & 1 )
1154     Вызывает BinkBitsUse( lvb, 9 )
1155     Записывает в end значение ( ( tmp >> 1 ) & 15 )
1156     Обновляет tmp операцией >>= с 5
1157     Записывает в end значение i + ( bink_rlelens_snd[ end ] * VQLENGTH )
1159   Иначе
1161     Вызывает BinkBitsUse( lvb, 5 )
1162     Обновляет tmp операцией >>= с 1
1163     Записывает в end значение i + VQLENGTH
1166   Если ( end > transform_size )
1167     Записывает в end значение transform_size
1169   Записывает в bitlen значение tmp & 15
1170   Если ( bitlen == 0 )
1172     Операция — clear: ourmemsetzero( samps+i, (end-i)*4 );
1174     Записывает в i значение end
1176   Иначе
1178     Объявляет — U32 bitmask = ( 1 << bitlen ) - 1;
1181     Объявляет — U32 bp1 = bitlen + 1;
1183     Если ( ( ((U8*)lvbcur) + (((( end - i )*bp1)+9)/8) ) > (U8*)padded_in_data_end )
1189       Записывает в end значение transform_size
1190       Записывает в lvbcur значение init
1191       Переходит к метке — goto clear;
1194     Цикл с условием — while ( i < end )
1196       Объявляет — U32 bandend;
1197       Объявляет — F32 q[2];
1198       Объявляет — F32 * s, * s_end;
1200       Объявляет — U32 used;
1201       Объявляет — S32 val;
1204       Цикл с условием — while ( i >= ( bands[ b ] * 2 ) )
1205         Операция — ++b
1209       Записывает в bandend значение bands[ b ] * 2
1210       Если ( end < bandend )
1211         Записывает в bandend значение end
1213       Записывает в s значение samps + i
1214       Записывает в s_end значение samps + bandend
1216       Записывает в q[0] значение threshold[b]
1217       Записывает в q[1] значение -threshold[b]
1220       Если ( ( ( i + 4 ) <= bandend ) && ( bp1 <= (MAX_AT_LEAST_BITS/4) ) )
1222         Объявляет — U32 bp14 = bp1*4;
1224         Обновляет s_end операцией -= с 4
1225         Тело цикла — do
1227           Вызывает BinkBitsAtLeastStart( lvb, bp14 )
1229           Записывает в val значение ((S32)BinkBitsInAtLeastPeek(lvb)) & bitmask
1230           Вызывает BinkBitsInAtLeastUse( lvb, bitlen )
1231           Записывает в s[0] значение ((F32)val)*q[BinkBitsInAtLeastPeek(lvb)&1]
1232           Записывает в used значение val != 0
1233           Вызывает BinkBitsInAtLeastUse( lvb, used )
1235           Записывает в val значение ((S32)BinkBitsInAtLeastPeek(lvb)) & bitmask
1236           Вызывает BinkBitsInAtLeastUse( lvb, bitlen )
1237           Записывает в s[1] значение ((F32)val)*q[BinkBitsInAtLeastPeek(lvb)&1]
1238           Записывает в used значение val != 0
1239           Вызывает BinkBitsInAtLeastUse( lvb, used )
1241           Записывает в val значение ((S32)BinkBitsInAtLeastPeek(lvb)) & bitmask
1242           Вызывает BinkBitsInAtLeastUse( lvb, bitlen )
1243           Записывает в s[2] значение ((F32)val)*q[BinkBitsInAtLeastPeek(lvb)&1]
1244           Записывает в used значение val != 0
1245           Вызывает BinkBitsInAtLeastUse( lvb, used )
1247           Записывает в val значение ((S32)BinkBitsInAtLeastPeek(lvb)) & bitmask
1248           Вызывает BinkBitsInAtLeastUse( lvb, bitlen )
1249           Записывает в s[3] значение ((F32)val)*q[BinkBitsInAtLeastPeek(lvb)&1]
1250           Записывает в used значение val != 0
1251           Вызывает BinkBitsInAtLeastUse( lvb, used )
1253           Вызывает BinkBitsAtLeastEnd( lvb )
1254           Обновляет s операцией += с 4
1225         Условие продолжения — ( s <= s_end )
1257         Обновляет s_end операцией += с 4
1258         Записывает в i значение (U32)( s_end - s )
1259         Если ( i >= bandend )
1260           Переходит к следующей итерации — continue;
1264       Вызывает RADASSUME( ( s_end - s ) < 4 )
1265       Цикл с условием — while ( s < s_end )
1267         Вызывает BinkBitsAtLeastStart( lvb, bp1 )
1269         Записывает в val значение ((S32)BinkBitsInAtLeastPeek(lvb)) & bitmask
1270         Вызывает BinkBitsInAtLeastUse( lvb, bitlen )
1271         Записывает в *s значение ((F32)val)*q[BinkBitsInAtLeastPeek(lvb)&1]
1272         Записывает в used значение val != 0
1273         Вызывает BinkBitsInAtLeastUse( lvb, used )
1274         Вызывает BinkBitsAtLeastEnd(lvb)
1275         Операция — ++s
1278       Записывает в i значение bandend
1283 Вызывает BinkBitsCopyToVarBits( *vbp, lvb )
```

<a id="sym-1185168"></a>

## have_room

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1287 · function

```
int have_room(void ** out_ptr,BINKAC_OUT_RINGBUF * out,U32 need)
```

AST · строки 1287–1309

```
1289 Объявляет — U32 have;
1291 Записывает в have значение (U32)( ((U8*)out->outend) - ((U8*)out->outptr) )
1292 Если ( have > out->outlen )
1292   Записывает в have значение out->outlen
1295 Записывает в *out_ptr значение out->outptr
1298 Если ( need > have )
1301   Записывает в have значение out->outlen - have
1302   Если ( need > have )
1303     Возвращает 0
1305   Записывает в *out_ptr значение out->outstart
1308 Возвращает 1
```

<a id="sym-1185169"></a>

## update_ring

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1311 · function

```
void update_ring(BINKAC_OUT_RINGBUF * out,S16 const * from,U32 bytes)
```

AST · строки 1311–1363

```
1313 Объявляет — U32 left;
1315 Обновляет out->decoded_bytes операцией += с bytes
1318 Если ( out->eatfirst )
1320   Если ( out->eatfirst > bytes )
1322     Обновляет out->eatfirst операцией -= с bytes
1323     Записывает в bytes значение 0
1324     Записывает в out->outlen значение 0
1325     Завершает вызов без значения
1327   Иначе
1329     Обновляет bytes операцией -= с out->eatfirst
1330     Записывает в from значение (S16*)( ((U8*)from) + out->eatfirst )
1331     Записывает в out->eatfirst значение 0
1336 Если ( bytes > out->outlen )
1336   Записывает в bytes значение out->outlen
1337 Записывает в out->outlen значение bytes
1340 Записывает в left значение (U32) ( ((U8*)out->outend) - ((U8*)out->outptr) )
1343 Если ( left > bytes )
1343   Записывает в left значение bytes
1346 Если ( from != out->outptr )
1348   Вызывает ourmemcpy( (S16*)out->outptr, from, left )
1349   Записывает в from значение (S16*)( ((U8*)from) + left )
1350   Записывает в out->outptr значение (S16*)( ((U8*)out->outptr) + left )
1351   Обновляет bytes операцией -= с left
1352   Если ( bytes )
1354     Записывает в out->outptr значение out->outstart
1355     Вызывает ourmemcpy( out->outptr, from, bytes )
1356     Записывает в out->outptr значение (S16*)( ((U8*)out->outptr) + bytes )
1359 Иначе
1361   Записывает в out->outptr значение (S16*)( ((U8*)out->outptr) + bytes )
```

<a id="sym-1185170"></a>

## linear_inverse_transform_to_s16

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1365 · function

```
void linear_inverse_transform_to_s16(U32 flags,S16 * buf,F32 * decoded_coeffs,U32 transform_size,F32 transform_size_root,S16 * overlap,U32 window_size_in_bytes,U32 window_shift)
```

AST · строки 1365–1382

```
1367 Объявляет — F32 * f;
1369 Записывает в f значение (F32*) alloca( ( sizeof(F32)*transform_size ) + 64 )
1370 Записывает в f значение (F32*) ( ( ( (UINTa)f ) + 63 ) & ~63 )
1374 Вызывает radfft_idct_to_S16( buf, transform_size_root, f, decoded_coeffs, transform_size )
1378 Если ( window_shift )
1378   Вызывает CallCrossFade( buf, overlap, window_size_in_bytes, window_shift )
1381 Если ( window_size_in_bytes )
1381   Вызывает ourmemcpy( overlap, (U8*)(buf + transform_size) - window_size_in_bytes, window_size_in_bytes )
```

<a id="sym-1185171"></a>

## inverse_transform_to_s16

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1385 · function

```
void inverse_transform_to_s16(U32 flags,BINKAC_OUT_RINGBUF * out,F32 * decoded_coeffs,U32 transform_size,F32 transform_size_root,S16 * overlap,U32 window_size_in_bytes,U32 window_shift)
```

AST · строки 1385–1401

```
1387 Объявляет — S16 * buf;
1388 Объявляет — U32 need;
1390 Записывает в need значение transform_size * sizeof(S16)
1392 Если ( !have_room( (void**)&buf, out, need ) )
1394   Записывает в buf значение (S16*)alloca( need + 16 )
1395   Записывает в buf значение (S16*) ( ( ( (UINTa)buf ) + 15 ) & ~15 )
1398 Вызывает linear_inverse_transform_to_s16( flags, buf, decoded_coeffs, transform_size, transform_size_root, overlap, window_size_in_bytes, window_shift )
1400 Вызывает update_ring( out, buf, ( sizeof(S16) * transform_size ) - window_size_in_bytes )
```

<a id="sym-1185172"></a>

## inverse_transform_to_s16_stereo

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1404 · function

```
void inverse_transform_to_s16_stereo(U32 flags,BINKAC_OUT_RINGBUF * out,S16 * buf,F32 * decoded_coeffs,U32 transform_size,F32 transform_size_root,S16 * overlap,U32 window_size_in_bytes,U32 window_shift)
```

AST · строки 1404–1426

```
1406 Объявляет — F32 * f;
1407 Объявляет — S16 * left;
1409 Записывает в left значение buf + transform_size
1411 Записывает в f значение (F32*) alloca( ( sizeof(F32)*transform_size ) + 64 )
1412 Записывает в f значение (F32*) ( ( ( (UINTa)f ) + 63 ) & ~63 )
1415 Вызывает radfft_idct_to_S16_stereo_interleave( buf, left, transform_size_root, f, decoded_coeffs, transform_size )
1417 Вызывает rrassert( window_size_in_bytes != 0 )
1420 Если ( window_shift )
1420   Вызывает CallCrossFade( buf, overlap, window_size_in_bytes, window_shift )
1423 Если ( window_size_in_bytes )
1423   Вызывает ourmemcpy( overlap, ((U8*)(buf + (transform_size*2))) - window_size_in_bytes, window_size_in_bytes )
1425 Вызывает update_ring( out, buf, ( sizeof(S16) * transform_size * 2 ) - window_size_in_bytes )
```

<a id="sym-1185173"></a>

## decode_frame

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1429 · function

```
void decode_frame(U32 transform_size,F32 transform_size_root,U32 chans,U32 flags,BINKAC_OUT_RINGBUF * output,BINKAC_IN * input,U32 num_bands,U32 * bands,U32 window_size_in_bytes,U32 window_shift,S16 * overlap)
```

AST · строки 1429–1520

```
1441 Объявляет — BINKVARBITS vb;
1442 Объявляет — F32 * decoded_coeffs;
1443 Объявляет — void * padded_in_data_end;
1445 Записывает в decoded_coeffs значение (F32*) alloca( ( sizeof(F32) * transform_size ) + 64 + 32 )
1446 Записывает в decoded_coeffs значение (F32*) ( ( ( (UINTa)decoded_coeffs ) + 63 ) & ~63 )
1448 Записывает в padded_in_data_end значение ( (U8*)input->inend ) + BINKACD_EXTRA_INPUT_SPACE
1449 Вызывает BinkVarBitsOpen( vb, input->inptr )
1452 Вызывает BinkVarBitsUse( vb, 2 )
1455 Если ( chans == 1 )
1457   Если (flags & BINKAC20)
1458     Вызывает read_channel_data_2(decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end)
1459   Иначе
1460     Вызывает read_channel_data( decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end )
1461   Вызывает inverse_transform_to_s16( flags, output, decoded_coeffs, transform_size, transform_size_root, overlap, window_size_in_bytes, window_shift )
1463 Иначе
1465   Если ( flags & BINKACNODEINTERLACE )
1467     Объявляет — U32 eatfirst;
1469     Если ( window_shift )
1469       Операция — --window_shift
1470     Обновляет window_size_in_bytes операцией >>= с 1
1472     Записывает в eatfirst значение output->eatfirst
1473     Обновляет output->eatfirst операцией >>= с 1
1475     Если (flags & BINKAC20)
1476       Вызывает read_channel_data_2(decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end)
1477     Иначе
1478       Вызывает read_channel_data( decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end )
1479     Вызывает inverse_transform_to_s16( flags, output, decoded_coeffs, transform_size, transform_size_root, overlap, window_size_in_bytes, window_shift )
1481     Записывает в output->eatfirst значение eatfirst - ( (eatfirst>>1)-output->eatfirst )
1483     Если (flags & BINKAC20)
1484       Вызывает read_channel_data_2(decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end)
1485     Иначе
1486       Вызывает read_channel_data( decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end )
1487     Вызывает inverse_transform_to_s16( flags, output, decoded_coeffs, transform_size, transform_size_root, (S16*)(((U8*)overlap)+window_size_in_bytes), window_size_in_bytes, window_shift )
1489   Иначе
1491     Объявляет — U32 need;
1492     Объявляет — S16 * buf;
1494     Записывает в need значение transform_size * 2 * sizeof(S16)
1497     Если ( !have_room( (void**)&buf, output, need ) )
1500       Записывает в buf значение (S16*)alloca( need + 16 )
1501       Записывает в buf значение (S16*) ( ( ( (UINTa)buf ) + 15 ) & ~15 )
1504     Если (flags & BINKAC20)
1505       Вызывает read_channel_data_2(decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end)
1506     Иначе
1507       Вызывает read_channel_data( decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end )
1508     Вызывает linear_inverse_transform_to_s16( flags, buf + transform_size, decoded_coeffs, transform_size, transform_size_root, 0, 0, 0 )
1510     Если (flags & BINKAC20)
1511       Вызывает read_channel_data_2(decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end)
1512     Иначе
1513       Вызывает read_channel_data( decoded_coeffs, transform_size, num_bands, &vb, bands, padded_in_data_end )
1514     Вызывает inverse_transform_to_s16_stereo( flags, output, buf, decoded_coeffs, transform_size, transform_size_root, overlap, window_size_in_bytes, window_shift )
1519 Записывает в input->inptr значение ( (U8*) input->inptr ) + BinkVarBitsSizeBytesRoundedToU32( vb, input->inptr )
```

<a id="sym-1185174"></a>

## BinkAudioDecompressMemory

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1524 · function

```
RADDEFFUNC U32 RADLINK BinkAudioDecompressMemory(U32 rate,U32 chans,U32 flags)
```

AST · строки 1524–1547

```
1528 Объявляет — U32 ptr_end;
1529 Объявляет — U32 work_end;
1530 Объявляет — U32 overlap_end;
1531 Объявляет — U32 transform_size, buffer_size;
1533 Если ( rate >= 44100 )
1534   Записывает в transform_size значение 2048
1535 Иначе
1535   Если ( rate >= 22050 )
1536     Записывает в transform_size значение 1024
1537   Иначе
1538     Записывает в transform_size значение 512
1541 Записывает в buffer_size значение transform_size * chans * 2
1542 Записывает в ptr_end значение roundup( sizeof( BINKAUDIODECOMP ) )
1543 Записывает в overlap_end значение roundup( ptr_end + ( buffer_size / WINDOWRATIO ) )
1544 Записывает в work_end значение overlap_end
1546 Возвращает work_end
```

<a id="sym-1185175"></a>

## BinkAudioDecompressResetStartFrame

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1549 · function

```
RADDEFFUNC void RADLINK BinkAudioDecompressResetStartFrame(void * mem)
```

AST · строки 1549–1556

```
1551 Объявляет — HBINKAUDIODECOMP ba = (HBINKAUDIODECOMP)mem;
1554 Если (ba)
1555   Записывает в ba->start_frame значение 1
```

<a id="sym-1185176"></a>

## BinkAudioDecompressOpen

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1564 · function

```
RADDEFFUNC U32 RADLINK BinkAudioDecompressOpen(void * mem,U32 rate,U32 chans,U32 flags)
```

AST · строки 1564–1677

```
1569 Объявляет — U32 i;
1570 Объявляет — U32 transform_size, transform_size_half, buffer_size;
1571 Объявляет — F32 transform_size_root, transform_size_root_big;
1572 Объявляет — U32 num_bands;
1573 Объявляет — S32 nyq;
1574 Объявляет — HBINKAUDIODECOMP ba;
1576 Вызывает CPU_check( 0, 0 )
1578 Если ( rate >= 44100 )
1580   Записывает в transform_size значение 2048
1581   Записывает в transform_size_root значение tsr2048
1582   Записывает в transform_size_root_big значение tsr4096
1584 Иначе
1584   Если ( rate >= 22050 )
1586     Записывает в transform_size значение 1024
1587     Записывает в transform_size_root значение tsr1024
1588     Записывает в transform_size_root_big значение tsr2048
1590   Иначе
1592     Записывает в transform_size значение 512
1593     Записывает в transform_size_root значение tsr512
1594     Записывает в transform_size_root_big значение tsr1024
1598 Записывает в buffer_size значение transform_size * chans * 2
1600 Если ( transform_size > MAX_TRANSFORM )
1601   Возвращает 0
1603 Записывает в transform_size_half значение transform_size / 2
1604 Записывает в nyq значение ( rate + 1 ) / 2
1607 Цикл — for( i = 0 ; i < TOTBANDS ; i++ )
1609   Если ( bink_bandtopfreq[ i ] >= (U32) nyq )
1610     Выходит из ближайшего цикла или switch — break;
1612 Записывает в num_bands значение i
1616 Объявляет — U32 ptr_end;
1617 Объявляет — U32 work_end;
1618 Объявляет — U32 overlap_end;
1620 Записывает в ptr_end значение roundup( sizeof( BINKAUDIODECOMP ) )
1621 Записывает в overlap_end значение roundup( ptr_end + ( buffer_size / WINDOWRATIO ) )
1623 Записывает в work_end значение overlap_end
1625 Записывает в ba значение (HBINKAUDIODECOMP) mem
1627 Вызывает ourmemsetzero( ba, sizeof( BINKAUDIODECOMP ) )
1629 Записывает в ba->overlap значение (S16*) ( ( (U8*) ba ) + ptr_end )
1630 Записывает в ba->size значение work_end
1632 Вызывает radfft_init()
1635 Записывает в ba->flags значение flags
1637 Если ( chans == 1 )
1638   Обновляет ba->flags операцией &= с ~BINKACNODEINTERLACE
1640 Записывает в ba->chans значение chans
1641 Записывает в ba->num_bands значение num_bands
1642 Записывает в ba->transform_size значение transform_size
1644 Записывает в ba->buffer_size значение buffer_size
1645 Записывает в ba->window_size_in_bytes значение buffer_size / WINDOWRATIO
1646 Записывает в ba->window_shift значение 0
1648 Выбор ветви — switch (ba->window_size_in_bytes) // shift amount to divide by number of samples in the window.
1650   Ветка 512
1651     Записывает в ba->window_shift значение 8
1651     Выходит из ближайшего цикла или switch — break;
1652   Ветка 256
1653     Записывает в ba->window_shift значение 7
1653     Выходит из ближайшего цикла или switch — break;
1654   Ветка 128
1655     Записывает в ba->window_shift значение 6
1655     Выходит из ближайшего цикла или switch — break;
1656   Ветка 64
1657     Записывает в ba->window_shift значение 5
1657     Выходит из ближайшего цикла или switch — break;
1659   Ветка default
1660     Вызывает RR_BREAK()
1663 Записывает в ba->transform_size_root значение transform_size_root
1666 Цикл — for( i = 0 ; i < num_bands ; i++ )
1668   Записывает в ba->bands[ i ] значение ( bink_bandtopfreq[ i ] * transform_size_half ) / nyq
1669   Если ( ba->bands[ i ] == 0 )
1670     Записывает в ba->bands[ i ] значение 1
1672 Записывает в ba->bands[ i ] значение transform_size_half
1674 Записывает в ba->start_frame значение 1
1676 Возвращает 1
```

<a id="sym-1185177"></a>

## BinkAudioDecompress

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1679 · function

```
RADDEFFUNC void RADLINK BinkAudioDecompress(void * mem,BINKAC_OUT_RINGBUF * output,BINKAC_IN * input)
```

AST · строки 1679–1703

```
1683 Объявляет — HBINKAUDIODECOMP ba = (HBINKAUDIODECOMP)mem;
1684 Записывает в output->decoded_bytes значение 0
1687 Если ( output->outptr == output->outend )
1687   Записывает в output->outptr значение output->outstart
1689 Вызывает decode_frame( ba->transform_size, ba->transform_size_root, ba->chans, ba->flags, output, input, ba->num_bands, ba->bands, ba->window_size_in_bytes, ( ba->start_frame ) ? 0 : ba->window_shift, ba->overlap )
1702 Записывает в ba->start_frame значение 0
```

<a id="sym-1185178"></a>

## BinkAudioDecompressOutputSize

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1705 · function

```
RADDEFFUNC U32 RADLINK BinkAudioDecompressOutputSize(void * mem)
```

AST · строки 1705–1709

```
1707 Объявляет — HBINKAUDIODECOMP ba = (HBINKAUDIODECOMP)mem;
1708 Возвращает ba->buffer_size
```

<a id="sym-1185179"></a>

## read_bits_ref

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1721 · function

```
uint32_t read_bits_ref(const uint8_t * buffer,size_t buffer_len,size_t bitpos,int width)
```

AST · строки 1721–1739

```
1723 Объявляет — uint32_t bytes = 0;
1725 Объявляет — size_t begin = bitpos >> 3;
1726 Объявляет — size_t end = (bitpos + width + 7) >> 3;
1729 Объявляет — int shift = 0;
1730 Цикл — for (size_t pos = begin; pos < end; ++pos, shift += 8)
1732   Вызывает assert(pos < buffer_len)
1733   Обновляет bytes операцией |= с buffer[pos] << shift
1736 Объявляет — uint32_t aligned = bytes >> (bitpos & 7);
1737 Объявляет — uint32_t mask = (1u << width) - 1;
1738 Возвращает aligned & mask
```

<a id="sym-1185180"></a>

## read_channel_data_ref

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1742 · function

```
bool read_channel_data_ref(float * results,const uint8_t * buffer,size_t buffer_len,int total_entries,size_t initial_bitpos)
```

AST · строки 1742–1793

```
1745 Объявляет — size_t bitpos = initial_bitpos;
1746 Записывает в results[0] значение fxptof(read_bits_ref(buffer, buffer_len, bitpos, FXPBITS))
1747 Обновляет bitpos операцией += с FXPBITS
1748 Записывает в results[1] значение fxptof(read_bits_ref(buffer, buffer_len, bitpos, FXPBITS))
1749 Обновляет bitpos операцией += с FXPBITS
1753 Объявляет — U32 threshold_index = read_bits_ref(buffer, buffer_len, bitpos, 7);
1754 Вызывает assert(threshold_index == 0)
1755 Объявляет — float threshold = bink_Undecibel_table[threshold_index];
1756 Обновляет bitpos операцией += с 7
1758 Цикл — for (int i = 2; i < total_entries;)
1761   Если (read_bits_ref(buffer, buffer_len, bitpos, 1) != 0)
1763     Вызывает assert(0)
1764     Возвращает false
1766   Операция — bitpos++
1768   Объявляет — uint32_t bitlen = read_bits_ref(buffer, buffer_len, bitpos, 4);
1769   Обновляет bitpos операцией += с 4
1771   Объявляет — int runlength = 8;
1773   Объявляет — size_t sign_pos = bitpos + runlength * bitlen;
1774   Цикл — for (int r = 0; r < runlength; r++, i++)
1776     Объявляет — int32_t coeff = read_bits_ref(buffer, buffer_len, bitpos, bitlen);
1777     Обновляет bitpos операцией += с bitlen
1779     Если (coeff)
1781       Если (read_bits_ref(buffer, buffer_len, sign_pos, 1))
1782         Записывает в coeff значение -coeff
1783       Операция — sign_pos++
1786     Записывает в results[i] значение (float)coeff * threshold
1789   Записывает в bitpos значение sign_pos
1792 Возвращает true
```

<a id="sym-1185181"></a>

## encode_bits

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1795 · function

```
void encode_bits(U8 * bitstream,size_t bitstream_len,size_t bitpos,unsigned int value,int bitlen)
```

AST · строки 1795–1808

```
1797 Объявляет — size_t bitend = bitpos + bitlen;
1798 Объявляет — size_t bytepos = bitpos >> 3;
1799 Объявляет — size_t byteend = (bitend + 7) >> 3;
1800 Объявляет — size_t bytecount = byteend - bytepos;
1802 Объявляет — uint64_t code_shifted = value << (bitpos & 7);
1803 Цикл — for (size_t j = 0; j < bytecount; ++j)
1805   Вызывает assert(bytepos + j < bitstream_len)
1806   Обновляет bitstream[bytepos + j] операцией |= с code_shifted >> (j * 8)
```

<a id="sym-1185182"></a>

## encode_value

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1810 · function

```
void encode_value(U8 * bitstream,size_t bitstream_len,size_t bitpos,size_t & sign_bitpos,int value,int bitlen)
```

AST · строки 1810–1836

```
1812 Объявляет — int magnitude = abs(value);
1813 Вызывает assert(magnitude < (1 << bitlen))
1815 Объявляет — size_t bitend = bitpos + bitlen;
1816 Объявляет — size_t bytepos = bitpos >> 3;
1817 Объявляет — size_t byteend = (bitend + 7) >> 3;
1818 Объявляет — size_t bytecount = byteend - bytepos;
1820 Объявляет — uint64_t code_shifted = magnitude << (bitpos & 7);
1821 Цикл — for (size_t j = 0; j < bytecount; ++j)
1823   Вызывает assert(bytepos + j < bitstream_len)
1824   Обновляет bitstream[bytepos + j] операцией |= с code_shifted >> (j * 8)
1827 Если (magnitude != 0)
1829   Если (value < 0)
1831     Вызывает assert((sign_bitpos >> 3) < bitstream_len)
1832     Обновляет bitstream[sign_bitpos >> 3] операцией |= с 1 << (sign_bitpos & 7)
1834   Операция — ++sign_bitpos
```

<a id="sym-1185183"></a>

## test_all_signs

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1838 · function

```
bool test_all_signs(size_t initial_bitpos)
```

AST · строки 1838–1930

```
1841 Объявляет — static const int ngroups = 256;
1842 Объявляет — static const int count = ngroups * 8;
1844 Объявляет — int num_bands = 1;
1845 Объявляет — U32 bands[2] = {0, count + 3};
1847 Объявляет — size_t startup_bitcount = 7 + FXPBITS*2;
1848 Объявляет — size_t val_bitcount = count;
1849 Объявляет — size_t sign_bitcount = count;
1850 Объявляет — size_t rle_bitcount = ngroups * 5;
1852 Объявляет — size_t write_pos = initial_bitpos;
1853 Объявляет — size_t end_pos_conservative = startup_bitcount + val_bitcount + rle_bitcount + sign_bitcount + 128;
1855 Объявляет — size_t bitstream_len = (end_pos_conservative + 7) >> 3;
1856 Объявляет — U8* bitstream = (U8*)malloc(bitstream_len);
1857 Вызывает memset(bitstream, 0, bitstream_len)
1860 Вызывает encode_bits(bitstream, bitstream_len, write_pos, 0, FXPBITS)
1861 Обновляет write_pos операцией += с FXPBITS
1862 Вызывает encode_bits(bitstream, bitstream_len, write_pos, 0, FXPBITS)
1863 Обновляет write_pos операцией += с FXPBITS
1866 Вызывает encode_bits(bitstream, bitstream_len, write_pos, 0, 7)
1867 Обновляет write_pos операцией += с 7
1869 Объявляет — int sign = 1;
1870 Объявляет — size_t sign_bitpos = write_pos;
1871 Цикл — for (int i = 0; i < count; ++i)
1873   Объявляет — int grp = i / 8;
1874   Объявляет — int pos_in_grp = i % 8;
1876   Если (pos_in_grp == 0)
1881     Записывает в write_pos значение sign_bitpos
1884     Вызывает encode_bits(bitstream, bitstream_len, write_pos, 0, 1)
1885     Операция — write_pos++
1887     Вызывает encode_bits(bitstream, bitstream_len, write_pos, 1, 4)
1888     Обновляет write_pos операцией += с 4
1891     Записывает в sign_bitpos значение write_pos + 1 * 8
1894   Объявляет — int value = 0;
1895   Если (grp & (1 << pos_in_grp))
1898     Записывает в value значение sign
1899     Записывает в sign значение -sign
1902   Вызывает encode_value(bitstream, bitstream_len, write_pos, sign_bitpos, value, 1)
1903   Операция — write_pos++
1904   Вызывает assert(write_pos <= sign_bitpos)
1907 Объявляет — float output_floats[count + 2 + 8];
1908 Объявляет — float ref_floats[count + 2 + 8];
1910 Объявляет — BINKVARBITS vb;
1911 Вызывает BinkVarBitsOpen(vb, bitstream)
1912 Вызывает BinkVarBitsUse(vb, (U32)initial_bitpos)
1913 Вызывает read_channel_data_2(output_floats, count + 2, num_bands, &vb, bands, bitstream + bitstream_len)
1915 Вызывает read_channel_data_ref(ref_floats, bitstream, bitstream_len, count + 2, initial_bitpos)
1917 Объявляет — bool failed = false;
1918 Цикл — for (int i=0; i < count + 2; i++)
1920   Если (output_floats[i] != ref_floats[i])
1922     Вызывает printf("test_all_signs failed initial_pos: %d index %d\n", (int)initial_bitpos, i)
1923     Записывает в failed значение true
1924     Выходит из ближайшего цикла или switch — break;
1927 Вызывает free(bitstream)
1929 Возвращает failed
```

<a id="sym-1185184"></a>

## test_all_codes

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 1932 · function

```
bool test_all_codes(size_t initial_bitpos,int bitlen)
```

AST · строки 1932–2029

```
1934 Вызывает assert(bitlen >= 1 && bitlen <= 15)
1935 Объявляет — int numcodes = 1 << bitlen;
1936 Если (numcodes < 8)
1937   Записывает в numcodes значение 8
1939 Объявляет — int num_bands = 1;
1940 Объявляет — U32 bands[2] = { 0, (U32)numcodes + 3 };
1942 Объявляет — size_t startup_bitcount = 7 + FXPBITS * 2;
1943 Объявляет — size_t val_bitcount = numcodes * bitlen;
1944 Объявляет — size_t sign_bitcount = numcodes;
1945 Объявляет — size_t rle_bitcount = (numcodes >> 3) * 5;
1947 Объявляет — size_t write_pos = initial_bitpos;
1948 Объявляет — size_t end_pos_conservative = initial_bitpos + startup_bitcount + val_bitcount + rle_bitcount + sign_bitcount + 128;
1950 Объявляет — size_t bitstream_len = (end_pos_conservative + 7) >> 3;
1951 Объявляет — U8* bitstream = (U8*)malloc(bitstream_len);
1952 Вызывает memset(bitstream, 0, bitstream_len)
1955 Вызывает encode_bits(bitstream, bitstream_len, write_pos, 0, FXPBITS)
1956 Обновляет write_pos операцией += с FXPBITS
1957 Вызывает encode_bits(bitstream, bitstream_len, write_pos, 0, FXPBITS)
1958 Обновляет write_pos операцией += с FXPBITS
1961 Вызывает encode_bits(bitstream, bitstream_len, write_pos, 0, 7)
1962 Обновляет write_pos операцией += с 7
1964 Объявляет — size_t sign_bitpos = write_pos;
1965 Цикл — for (int i = 0; i < numcodes; ++i)
1967   Объявляет — int pos_in_grp = i % 8;
1969   Если (pos_in_grp == 0)
1974     Записывает в write_pos значение sign_bitpos
1977     Вызывает encode_bits(bitstream, bitstream_len, write_pos, 0, 1)
1978     Операция — write_pos++
1980     Вызывает encode_bits(bitstream, bitstream_len, write_pos, bitlen, 4)
1981     Обновляет write_pos операцией += с 4
1984     Записывает в sign_bitpos значение write_pos + bitlen * 8
1987   Объявляет — int code = i & ((1 << bitlen) - 1);
1989   Вызывает encode_value(bitstream, bitstream_len, write_pos, sign_bitpos, code, bitlen)
1990   Обновляет write_pos операцией += с bitlen
1991   Вызывает assert(write_pos <= sign_bitpos)
1994 Объявляет — float* output_floats = (float*)malloc(sizeof(float) * (numcodes + 2) + 32);
1995 Объявляет — float* ref_floats = (float*)malloc(sizeof(float) * (numcodes + 2) + 32);
1997 Объявляет — U64 start_ticks = baue_ticks();
1999 Цикл — for (int i = 0; i < 200; i++)
2001   Объявляет — BINKVARBITS vb;
2002   Вызывает BinkVarBitsOpen(vb, bitstream)
2003   Вызывает BinkVarBitsUse(vb, (U32)initial_bitpos)
2004   Вызывает read_channel_data_2(output_floats, numcodes + 2, num_bands, &vb, bands, bitstream + bitstream_len)
2007 Объявляет — U64 end_ticks = baue_ticks();
2008 Вызывает printf("run time x200 (%d / %d) : %llu\n", (int)initial_bitpos, bitlen, end_ticks - start_ticks)
2011 Вызывает read_channel_data_ref(ref_floats, bitstream, bitstream_len, numcodes + 2, initial_bitpos)
2013 Объявляет — bool failed = false;
2014 Цикл — for (int i = 0; i < numcodes + 2; i++)
2016   Если (output_floats[i] != ref_floats[i])
2018     Вызывает printf("test_all_codes failed initial_pos: %d index %d\n", (int)initial_bitpos, i)
2019     Записывает в failed значение true
2020     Выходит из ближайшего цикла или switch — break;
2024 Вызывает free(bitstream)
2025 Вызывает free(output_floats)
2026 Вызывает free(ref_floats)
2028 Возвращает failed
```

<a id="sym-1185185"></a>

## BinkAudioDecompressTestReadChanData

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.cpp, строка 2033 · function

```
RADEXPFUNC bool RADEXPLINK BinkAudioDecompressTestReadChanData()
```

AST · строки 2033–2054

```
2038 Объявляет — bool failed = false;
2039 Вызывает CPU_check(0, 0)
2040 Цикл — for (int bitpos = 0; bitpos < 8; ++bitpos)
2042   Обновляет failed операцией |= с test_all_signs(bitpos)
2045 Цикл — for (int bitlen = 1; bitlen <= 15; ++bitlen)
2047   Цикл — for (int bitpos = 0; bitpos < 8; ++bitpos)
2049     Обновляет failed операцией |= с test_all_codes(bitpos, bitlen)
2053 Возвращает failed
```

<a id="sym-1185186"></a>

## BinkAudioDecompressMemory

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.h, строка 36 · prototype

```
RADDEFFUNC U32 RADLINK BinkAudioDecompressMemory(U32 rate,U32 chans,U32 flags)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185174)

Комментарий исходника

```
how much memory should be allocated for the BinkAudioDecompressOpen mem ptr?
```

<a id="sym-1185187"></a>

## BinkAudioDecompressOpen

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.h, строка 39 · prototype

```
RADDEFFUNC U32 RADLINK BinkAudioDecompressOpen(void * mem,U32 rate,U32 chans,U32 flags)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185176)

Комментарий исходника

```
open and initialize a decompression stream
```

<a id="sym-1185188"></a>

## BinkAudioDecompress

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.h, строка 63 · prototype

```
RADDEFFUNC void RADLINK BinkAudioDecompress(void * mem,BINKAC_OUT_RINGBUF * output,BINKAC_IN * compress_input)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185177)

Комментарий исходника

```
do the decompression - supports linear or ringbuffers (outptr==outstart on non-ring), will clamp, if no room
```

<a id="sym-1185189"></a>

## BinkAudioDecompressResetStartFrame

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.h, строка 66 · prototype

```
RADDEFFUNC void RADLINK BinkAudioDecompressResetStartFrame(void * mem)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185175)

Комментарий исходника

```
resets the start flag to prevent blending in the last decoded frame.
```

<a id="sym-1185190"></a>

## BinkAudioDecompressOutputSize

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkacd.h, строка 69 · prototype

```
RADDEFFUNC U32 RADLINK BinkAudioDecompressOutputSize(void * mem)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185178)

Комментарий исходника

```
how much memory will decompress touch of the output (not how much was output - that's decoded_bytes)
```

<a id="sym-1185191"></a>

## Undecibel

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 54 · function

```
AUDIOFLOAT RADINLINE Undecibel(AUDIOFLOAT d)
```

AST · строки 54–57

```
56 Возвращает ( ( AUDIOFLOAT ) radpow( 10, d * 0.10f ) )
```

<a id="sym-1185192"></a>

## Decibel

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 109 · function

```
AUDIOFLOAT RADINLINE Decibel(AUDIOFLOAT d)
```

AST · строки 109–112

```
111 Возвращает ( (AUDIOFLOAT) ( 10.0 * radlog10( d ) ) )
```

<a id="sym-1185193"></a>

## calcbitlevels

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 118 · function

```
U32 calcbitlevels(U16 * levels,S16 * coeffs,U32 buffersize)
```

AST · строки 118–142

```
120 Объявляет — U32 i;
121 Объявляет — U16* l = levels;
123 Цикл — for( i = 2 ; i < buffersize ; )
125   Объявляет — U32 j,lev;
127   Записывает в j значение i + VQLENGTH
128   Если ( j > buffersize)
129     Записывает в j значение buffersize
131   Записывает в lev значение 0
132   Цикл — for( ; i < j ; i++ )
134     Объявляет — U32 cur = getbitlevelvar( radabs( coeffs[ i ] ) );
135     Если ( cur > lev )
136       Записывает в lev значение cur
138   Записывает в *l++ значение (U16) lev
141 Возвращает (U32)( l - levels )
```

<a id="sym-1185194"></a>

## rlebitlevels

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 145 · function

```
void rlebitlevels(U16 * levels,U32 levlen)
```

AST · строки 145–183

```
147 Объявляет — U32 lev, len, maxlen, test;
148 Объявляет — S32 rle;
149 Объявляет — U16 * levs, * olevs;
151 Записывает в maxlen значение levlen
152 Записывает в levs значение levels
153 Записывает в olevs значение levels
154 Записывает в test значение 0
155 Тело цикла — do
157   Записывает в rle значение -1
158   Записывает в len значение 1
159   Записывает в lev значение levs[ 0 ]
161   Цикл с условием — while ( ( len < maxlen ) && ( rle < ( MAXRLE - 1 ) ) )
163     Объявляет — U32 nextlen, j;
165     Записывает в nextlen значение rlelens[ rle + 1 ]
166     Если ( nextlen > maxlen )
167       Записывает в nextlen значение maxlen
169     Цикл — for( j = len ; j < nextlen ; j++ )
170       Если ( levs[ j ] != lev )
171         Переходит к метке — goto endrle;
173     Записывает в len значение nextlen
174     Операция — ++rle
177   Операция — endrle: *olevs++ = (U16) ( ( rle << 8 ) + lev );
180   Обновляет maxlen операцией -= с len
181   Обновляет levs операцией += с len
155 Условие продолжения — ( maxlen )
```

<a id="sym-1185195"></a>

## encodebitlevels

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 186 · function

```
void encodebitlevels(VARBITS * vb,U16 * levels,S16 * coeffs,U32 buffersize)
```

AST · строки 186–237

```
192 Объявляет — U32 i;
193 Объявляет — U16* l = levels;
195 Записывает в i значение 2
197 Тело цикла — do
199   Объявляет — U32 rle, len, lev;
201   Записывает в lev значение *l++
202   Записывает в rle значение lev >> 8
203   Обновляет lev операцией &= с 255
205   Если ( rle == 255 )
207     Вызывает VarBitsPuta0( *vb )
208     Записывает в len значение VQLENGTH
210   Иначе
212     Вызывает VarBitsPuta1( *vb )
213     Вызывает VarBitsPut( *vb, rle, RLEBITS )
214     Записывает в len значение ( (U32) rlelens[ rle ] ) * VQLENGTH
216   Вызывает VarBitsPut( *vb, lev, 4)
218   Если ( len > ( buffersize - i ) )
219     Записывает в len значение buffersize - i
221   Если ( lev == 0 )
222     Обновляет i операцией += с len
223   Иначе
225     Цикл с условием — while ( len-- )
227       Вызывает VarBitsPut( *vb, radabs( coeffs[ i ] ), lev )
229       Если ( coeffs[ i ] )
230         Вызывает VarBitsPut1( *vb, ( coeffs[ i ] < 0 ) )
232       Операция — ++i
197 Условие продолжения — ( i < buffersize )
```

<a id="sym-1185196"></a>

## encodebitlevels2

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 239 · function

```
void encodebitlevels2(VARBITS * vb,U16 * levels,S16 * coeffs,U32 buffersize)
```

AST · строки 239–299

```
245 Объявляет — U32 i;
246 Объявляет — U16* l = levels;
248 Записывает в i значение 2
250 Тело цикла — do
252   Объявляет — U32 rle, len, lev;
254   Записывает в lev значение *l++
255   Записывает в rle значение lev >> 8
256   Обновляет lev операцией &= с 255
258   Если (rle == 255)
260     Вызывает VarBitsPuta0(*vb)
261     Записывает в len значение VQLENGTH
263   Иначе
265     Вызывает VarBitsPuta1(*vb)
266     Вызывает VarBitsPut(*vb, rle, RLEBITS)
267     Записывает в len значение ((U32)rlelens[rle]) * VQLENGTH
269   Вызывает VarBitsPut(*vb, lev, 4)
271   Если (len > (buffersize - i))
272     Записывает в len значение buffersize - i
274   Если (lev == 0)
276     Обновляет i операцией += с len
278   Иначе
280     Объявляет — U32 start = i;
281     Объявляет — U32 startlen = len;
282     Цикл с условием — while (len--)
284       Вызывает VarBitsPut(*vb, radabs(coeffs[i]), lev)
285       Операция — ++i
288     Записывает в len значение startlen
289     Записывает в i значение start
290     Цикл с условием — while (len--)
292       Если (coeffs[i])
293         Вызывает VarBitsPut1(*vb, (coeffs[i] < 0))
294       Операция — ++i
250 Условие продолжения — (i < buffersize)
```

<a id="sym-1185197"></a>

## ftofxp

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 302 · function

```
U32 ftofxp(F32 val)
```

AST · строки 302–316

```
304 Объявляет — U32 b, v;
305 Объявляет — F32 f;
306 Записывает в f значение (F32) radfabs( val )
307 Записывает в v значение (U32) radfloor(f)
308 Записывает в b значение getbitlevelvar( v )
310 Обновляет b операцией |= с ( (U32) ( (F64) f * (F64) ( 1 << ( 23 - b ) ) ) ) << 5
312 Если ( val < 0 )
313   Обновляет b операцией |= с 0x10000000
315 Возвращает ( b )
```

<a id="sym-1185198"></a>

## calctonality

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 319 · function

```
AUDIOFLOAT calctonality(U32 transform_size,U32 startband,U32 endband,AUDIOFLOAT * power,AUDIOFLOAT * phase,AUDIOFLOAT * last1pow)
```

AST · строки 319–381

```
327 Объявляет — AUDIOFLOAT t, n;
328 Объявляет — U32 i;
330 Объявляет — AUDIOFLOAT * last1pha = last1pow + ( transform_size / 2 );
331 Объявляет — AUDIOFLOAT * last2pow = last1pha + ( transform_size / 2 );
332 Объявляет — AUDIOFLOAT * last2pha = last2pow + ( transform_size / 2 );
334 Записывает в t значение 0
335 Записывает в n значение 0
337 Цикл — for( i = startband ; i < endband ; i++ )
339   Объявляет — AUDIOFLOAT m, mp, pp, c, pow, a, b;
341   Записывает в m значение (AUDIOFLOAT) radfsqrt( power[ i ] )
343   Записывает в mp значение last1pow[ i ] + last1pow[ i ] - last2pow[ i ]
344   Записывает в pp значение last1pha[ i ] + last1pha[ i ] - last2pha[ i ]
346   Записывает в last2pow[ i ] значение last1pow[ i ]
347   Записывает в last2pha[ i ] значение last1pha[ i ]
348   Записывает в last1pow[ i ] значение m
349   Записывает в last1pha[ i ] значение phase[ i ]
351   Записывает в a значение mp - m
352   Записывает в b значение pp - phase[ i ]
354   Записывает в pow значение (AUDIOFLOAT) ( m + radfabs( mp ) )
355   Если ( pow < 2.5F )
357     Записывает в c значение 0.5f
359   Иначе
361     Записывает в c значение (AUDIOFLOAT) ( radfsqrt( a*a + b*b ) / pow )
364   Если ( c > 0.5F )
365     Записывает в c значение 0.5F
366   Иначе
366     Если ( c < 0.05F)
367       Записывает в c значение 0.05F
369   Записывает в c значение (AUDIOFLOAT)( -0.43F * ranged_log_0p05_to_0p5( c ) ) - 0.29F
371   Обновляет t операцией += с c * m
372   Обновляет n операцией += с m
375 Если ( n < ( ( (AUDIOFLOAT) ( endband - startband ) ) * 2.5f ) )
376   Записывает в t значение 0.0f
377 Иначе
378   Записывает в t значение t / n
380 Возвращает ( t )
```

<a id="sym-1185199"></a>

## multiply_samples_by_scalar

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 384 · function

```
void multiply_samples_by_scalar(AUDIOFLOAT * samples,U32 number,F32 scalar)
```

AST · строки 384–397

```
388 Объявляет — U32 i;
389 Объявляет — AUDIOFLOAT * f;
391 Записывает в f значение samples
392 Цикл — for( i = number; i; i-- )
394   Обновляет (*f) операцией *= с ( (AUDIOFLOAT) scalar )
395   Операция — ++f
```

<a id="sym-1185200"></a>

## calc_power_phase

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 400 · function

```
void calc_power_phase(AUDIOFLOAT * samples,AUDIOFLOAT * power,AUDIOFLOAT * phase,U32 num)
```

AST · строки 400–424

```
405 Объявляет — U32 i;
406 Объявляет — AUDIOFLOAT * f;
408 Записывает в f значение samples
409 Цикл — for( i = 0; i < num; i++ )
411   Записывает в power[ i ] значение f[ 0 ] * f[ 0 ] + f[ 1 ] * f[ 1 ]
412   Если ( power[ i ] <= 0.0005F )
414     Записывает в phase[i] значение 0.0F
415     Записывает в power[i] значение 0.0005F
417   Иначе
420     Записывает в phase[ i ] значение (AUDIOFLOAT) radatan2( -f[ 1 ], f[ 0 ] )
422   Обновляет f операцией += с 2
```

<a id="sym-1185201"></a>

## calc_band_power

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 427 · function

```
void calc_band_power(AUDIOFLOAT * band_power,AUDIOFLOAT * power,U32 * bands,U32 num_bands)
```

AST · строки 427–445

```
432 Объявляет — U32 i;
434 Цикл — for ( i = 0 ; i < num_bands ; i++ )
436   Объявляет — U32 j;
438   Записывает в band_power[ i ] значение 0.0
440   Цикл — for( j = bands[ i ] ; j < bands[ i + 1 ] ; j++ )
442     Обновляет band_power[ i ] операцией += с power[ j ]
```

<a id="sym-1185202"></a>

## calc_band_tonality

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 448 · function

```
void calc_band_tonality(AUDIOFLOAT * band_tonality,AUDIOFLOAT * power,AUDIOFLOAT * phase,AUDIOFLOAT * last_pow_pha,U32 * bands,U32 num_bands,U32 transform_size)
```

AST · строки 448–472

```
456 Объявляет — U32 i;
458 Цикл — for ( i = 0 ; i < num_bands ; i++ )
460   Объявляет — U32 j;
461   Объявляет — AUDIOFLOAT tone_vs_noise;
463   Записывает в tone_vs_noise значение calctonality( transform_size, bands[i], bands[i+1], power, phase, last_pow_pha )
465   Записывает в band_tonality[ i ] значение 0.0
467   Цикл — for( j = bands[ i ] ; j < bands[ i + 1 ] ; j++ )
469     Обновляет band_tonality[ i ] операцией += с power[ j ] * tone_vs_noise
```

<a id="sym-1185203"></a>

## simulate_spreading

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 475 · function

```
void simulate_spreading(AUDIOFLOAT * out,AUDIOFLOAT * in,U32 num_bands)
```

AST · строки 475–496

```
479 Объявляет — U32 i;
481 Цикл — for ( i = 0 ; i < num_bands ; i++)
483   Записывает в out[ i ] значение 0.0
486 Цикл — for ( i = 0 ; i < num_bands ; i++)
488   Объявляет — U32 j;
491   Цикл — for ( j = 0 ; j < num_bands; j++ )
493     Обновляет out[ j ] операцией += с ( in[ i ] * spreadfactors[ (S32) j - (S32) i + TOTBANDS ] )
```

<a id="sym-1185204"></a>

## calc_thresholds

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 500 · function

```
void calc_thresholds(AUDIOFLOAT * threshold,AUDIOFLOAT lossy,AUDIOFLOAT threshold_curve_adj,AUDIOFLOAT * spread_tonality,AUDIOFLOAT * spread_power,U32 * bands,U32 num_bands)
```

AST · строки 500–544

```
508 Объявляет — U32 i;
510 Цикл — for ( i = 0 ; i < num_bands ; i++ )
512   Объявляет — AUDIOFLOAT range, db_level;
515   Если ( spread_power[ i ] <= 0.0005f )
516     Записывает в range значение 0.0f
517   Иначе
518     Записывает в range значение ( spread_tonality[ i ] / spread_power[ i ] )
521   Если ( range < 0.0F )
522     Записывает в range значение 0.0F
523   Иначе
523     Если ( range > 1.0F)
524       Записывает в range значение 1.0F
527   Записывает в db_level значение ( range * ( 15.0F + (AUDIOFLOAT) i ) ) + ( ( 1.0F - range ) * 6.0F )
531   Обновляет db_level операцией += с threshold_curve_adj
533   Если ( i < CAREFULBANDS )
534     Обновляет db_level операцией += с threshold_curve_adj
537   Обновляет db_level операцией -= с lossy * 2
538   Если ( db_level < 0.0f )
538     Записывает в db_level значение 0.0f
542   Записывает в threshold[i] значение db_level
```

<a id="sym-1185205"></a>

## calc_best_quant

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 547 · function

```
void calc_best_quant(U32 * best_qlevel,AUDIOFLOAT * samples,AUDIOFLOAT * threshold,U32 * bands,U32 num_bands)
```

AST · строки 547–679

```
553 Объявляет — U32 i;
555 Цикл — for( i = 0 ; i < num_bands ; i++ )
557   Объявляет — U32 ll, hl, nl;
558   Объявляет — AUDIOFLOAT best_diff, max_value, band_power, band_thres;
559   Объявляет — U32 j;
560   Объявляет — AUDIOFLOAT * f;
562   Записывает в best_qlevel[ i ] значение 0
564   Записывает в ll значение 0
565   Записывает в hl значение 96
566   Записывает в nl значение 48
567   Записывает в max_value значение 0.0f
568   Записывает в band_power значение 0.0f
569   Записывает в best_diff значение 0.0f
571   Записывает в f значение samples + ( bands[ i ] * 2 )
572   Цикл — for( j = bands[ i ] ; j < bands[ i + 1 ] ; j++ )
574     Объявляет — AUDIOFLOAT fa,fb;
576     Записывает в fa значение f[ 0 ]
577     Записывает в fb значение f[ 1 ]
579     Обновляет band_power операцией += с ( ( fa * fa ) + ( fb * fb ) )
581     Записывает в fa значение (AUDIOFLOAT) radfabs( fa )
582     Записывает в fb значение (AUDIOFLOAT) radfabs( fb )
584     Если ( max_value < fa )
584       Записывает в max_value значение fa
585     Если ( max_value < fb )
585       Записывает в max_value значение fb
587     Обновляет f операцией += с 2
591   Цикл — for( j = 94; j > 0 ; j-- )
592     Если ( max_value >= bink_Undecibel_table[ j ] )
593       Выходит из ближайшего цикла или switch — break;
594   Записывает в hl значение j + 2
596   Записывает в nl значение ( hl + ll ) / 2
599   Записывает в band_thres значение band_power / Undecibel( threshold[ i ] )
601   Записывает в band_thres значение band_thres + ( band_thres * 0.0000001f )
604   Цикл — for(;;)
606     Объявляет — AUDIOFLOAT testthr, testthrdiv, tot_diff;
607     Объявляет — U32 l;
609     Записывает в l значение nl
611     Записывает в testthr значение bink_Undecibel_table[ l ]
612     Записывает в testthrdiv значение (AUDIOFLOAT) ( 1.0 / testthr )
615     Записывает в f значение samples + ( bands[ i ] * 2 )
616     Записывает в tot_diff значение (AUDIOFLOAT) 0
618     Цикл — for( j = bands[ i ] ; j < bands[ i + 1 ] ; j++ )
620       Объявляет — AUDIOFLOAT temp, samp;
624       Записывает в samp значение (AUDIOFLOAT) radfabs( f[ 0 ] )
625       Записывает в temp значение (AUDIOFLOAT) radfloor( samp * testthrdiv + 0.5f )
626       Если ( temp <= -32767.0 )
627         Записывает в temp значение -32767.0F
628       Иначе
628         Если ( temp >= 32767.0 )
629           Записывает в temp значение 32767.0F
630       Обновляет temp операцией *= с testthr
633       Обновляет temp операцией -= с samp
634       Обновляет tot_diff операцией += с (AUDIOFLOAT)( temp * temp )
638       Записывает в samp значение (AUDIOFLOAT) radfabs( f[ 1 ] )
639       Записывает в temp значение (AUDIOFLOAT) radfloor( samp * testthrdiv + 0.5f )
640       Если ( temp <= -32767.0 )
641         Записывает в temp значение -32767.0F
642       Иначе
642         Если ( temp >= 32767.0 )
643           Записывает в temp значение 32767.0F
644       Обновляет temp операцией *= с testthr
647       Обновляет temp операцией -= с samp
648       Обновляет tot_diff операцией += с (AUDIOFLOAT)( temp * temp )
649       Обновляет f операцией += с 2
653     Если ( tot_diff <= band_thres )
656       Если ( tot_diff >= best_diff )
658         Записывает в best_diff значение tot_diff
659         Записывает в best_qlevel[ i ] значение l
662       Записывает в ll значение l
664     Иначе
667       Записывает в hl значение l
670     Записывает в nl значение ( ( hl + ll ) / 2 )
672     Если ( nl == l )
673       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1185206"></a>

## quantize_fft_samples

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 682 · function

```
void quantize_fft_samples(S16 * out,AUDIOFLOAT * samples,AUDIOFLOAT * threshold_div,U32 * bands,U32 num_bands,AUDIOFLOAT * ath,AUDIOFLOAT lossy)
```

AST · строки 682–729

```
690 Объявляет — U32 i;
691 Объявляет — AUDIOFLOAT * f;
692 Объявляет — S16 * op;
694 Записывает в f значение samples
695 Записывает в op значение out
697 Цикл — for ( i = 0; i < num_bands ; i++ )
699   Объявляет — U32 j;
701   Цикл — for ( j = ( bands[ i ] * 2 ) ; j < ( bands[ i + 1 ] * 2 ) ; j++ )
703     Объявляет — AUDIOFLOAT temp;
705     Записывает в temp значение ath[ j ]
707     Если ( i >= CAREFULBANDS )
708       Обновляет temp операцией += с lossy * 10.0f
710     Записывает в temp значение (AUDIOFLOAT) Undecibel( temp )
712     Если ( ( f[ 0 ] * f[ 0 ] ) < temp )
713       Записывает в *op++ значение 0
714     Иначе
716       Объявляет — AUDIOFLOAT samp;
718       Записывает в samp значение f[ 0 ]
719       Записывает в temp значение (AUDIOFLOAT) radfloor( radfabs( samp ) * threshold_div[ i ] + 0.5f )
720       Если ( temp > 32767 )
720         Записывает в temp значение 32767
721       Если ( samp < 0.0f )
721         Записывает в temp значение -temp
723       Записывает в *op++ значение (S16)temp
726     Операция — ++f
```

<a id="sym-1185207"></a>

## do_perceptual

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 732 · function

```
void do_perceptual(AUDIOFLOAT * threshold,AUDIOFLOAT lossy,AUDIOFLOAT threshold_curve_adj,AUDIOFLOAT * samples,U32 transform_size,AUDIOFLOAT * last_pow_pha,U32 * bands,U32 num_bands)
```

AST · строки 732–802

```
741 Ветка препроцессора — #ifdef DEBUGSTACKVARS
743   Ветка препроцессора — #ifdef __RADFINAL__
744     Операция — #error "You have debug stack turned on!"
746   Объявляет — AUDIOFLOAT * power;
747   Объявляет — AUDIOFLOAT * phase;
748   Объявляет — AUDIOFLOAT * band_power;
749   Объявляет — AUDIOFLOAT * band_tonality;
750   Объявляет — AUDIOFLOAT * spread_power;
751   Объявляет — AUDIOFLOAT * spread_tonality;
752   Объявляет — char pmbuf[ PushMallocBytesForXPtrs( 8 ) ];
754   Вызывает pushmallocinit( pmbuf, 8 )
755   Вызывает pushmalloc( pmbuf, &power, 4 * ( transform_size / 2 ) )
756   Вызывает pushmalloc( pmbuf, &phase, 4 * ( transform_size / 2 ) )
757   Вызывает pushmalloc( pmbuf, &band_power, 4 * num_bands )
758   Вызывает pushmalloc( pmbuf, &band_tonality, 4 * num_bands )
759   Вызывает pushmalloc( pmbuf, &spread_power, 4 * num_bands )
760   Записывает в spread_tonality значение popmalloc( pmbuf, 4 * num_bands )
762   Ветка препроцессора — #else
764     Объявляет — AUDIOFLOAT power[ MAXBUFFERSIZE ];
765     Объявляет — AUDIOFLOAT phase[ MAXBUFFERSIZE ];
766     Объявляет — AUDIOFLOAT band_power[ TOTBANDS ];
767     Объявляет — AUDIOFLOAT band_tonality[ TOTBANDS ];
768     Объявляет — AUDIOFLOAT spread_power[ TOTBANDS ];
769     Объявляет — AUDIOFLOAT spread_tonality[ TOTBANDS ];
773 Вызывает rrassert( MAXBUFFERSIZE >= ( transform_size / 2 ) )
774 Вызывает rrassert( TOTBANDS >= num_bands )
778 Записывает в samples[ 0 ] значение 1.0f
779 Записывает в samples[ 1 ] значение 0.0f
780 Записывает в power[ 0 ] значение 1.0F
781 Записывает в phase[ 0 ] значение 0.0F
784 Вызывает calc_power_phase( samples + 2, power + 1, phase + 1, ( transform_size / 2 ) - 1 )
787 Вызывает calc_band_power( band_power, power, bands, num_bands )
790 Вызывает calc_band_tonality( band_tonality, power, phase, last_pow_pha, bands, num_bands, transform_size )
793 Вызывает simulate_spreading( spread_power, band_power, num_bands )
794 Вызывает simulate_spreading( spread_tonality, band_tonality, num_bands )
797 Вызывает calc_thresholds( threshold, lossy, threshold_curve_adj, spread_tonality, spread_power, bands, num_bands )
799 Ветка препроцессора — #ifdef DEBUGSTACKVARS
800   Вызывает popfree( spread_tonality )
```

<a id="sym-1185208"></a>

## clamp_best_quant_to_ath

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 805 · function

```
void clamp_best_quant_to_ath(U32 * best_qlevel,AUDIOFLOAT * band_ath,U32 num_bands,AUDIOFLOAT lossy)
```

AST · строки 805–825

```
807 Объявляет — U32 i;
809 Цикл — for( i = 0 ; i < num_bands ; i++ )
811   Объявляет — AUDIOFLOAT band_db, ath;
813   Записывает в ath значение band_ath[ i ] + lossy
815   Записывает в band_db значение ( (AUDIOFLOAT) (U8) best_qlevel[ i ] ) * 0.664F
817   Если ( ath > band_db )
819     Записывает в best_qlevel[ i ] значение (U32) ( ( ath + 0.3319F ) / 0.664F )
822   Если (best_qlevel[i] > 95)
823     Записывает в best_qlevel[i] значение 95
```

<a id="sym-1185209"></a>

## encode_one_channel

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 828 · function

```
void encode_one_channel(U32 transform_size,VARBITS * vb,AUDIOFLOAT * samples,U32 * best_qlevel,U32 num_bands,U32 * bands,AUDIOFLOAT * ath,F32 lossy,U32 is_ba2)
```

AST · строки 828–885

```
838 Объявляет — U32 i;
839 Ветка препроцессора — #ifdef DEBUGSTACKVARS
840   Объявляет — S16 * coeffs;
841   Объявляет — U16 * levels;
842   Объявляет — AUDIOFLOAT * threshold_mult;
843   Объявляет — char pmbuf[ PushMallocBytesForXPtrs( 8 ) ];
845   Вызывает pushmallocinit( pmbuf, 8 )
846   Вызывает pushmalloc( pmbuf, &threshold_mult, 4 * num_bands )
847   Вызывает pushmalloc( pmbuf, &coeffs, 2 * transform_size )
848   Записывает в levels значение popmalloc( pmbuf, 2 * ( ( transform_size + VQLENGTH ) / VQLENGTH ) )
850   Ветка препроцессора — #else
852     Объявляет — AUDIOFLOAT threshold_mult[ TOTBANDS ];
853     Объявляет — S16 coeffs[ MAXBUFFERSIZE ];
854     Объявляет — U16 levels[ ( ( MAXBUFFERSIZE + VQLENGTH ) / VQLENGTH ) ];
858 Вызывает rrassert( TOTBANDS >= num_bands )
859 Вызывает rrassert( ( MAXBUFFERSIZE ) >= transform_size )
862 Цикл — for ( i = 0 ; i < num_bands ; i++ )
864   Записывает в threshold_mult[ i ] значение ( 1.0F / bink_Undecibel_table[ best_qlevel[ i ] ] )
868 Вызывает quantize_fft_samples( coeffs, samples, threshold_mult, bands, num_bands, ath, lossy )
871 Записывает в i значение calcbitlevels( levels, coeffs, transform_size )
874 Вызывает rlebitlevels( levels, i )
877 Если (is_ba2)
878   Вызывает encodebitlevels2(vb, levels, coeffs, transform_size)
879 Иначе
880   Вызывает encodebitlevels( vb, levels, coeffs, transform_size )
882 Ветка препроцессора — #ifdef DEBUGSTACKVARS
883   Вызывает popfree( levels )
```

<a id="sym-1185210"></a>

## load_samples

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 888 · function

```
void load_samples(AUDIOFLOAT * samples,S16 * in_data,U32 in_bytes,U32 chan,U32 chans,U32 transform_size)
```

AST · строки 888–917

```
895 Объявляет — AUDIOFLOAT * f;
896 Объявляет — U32 num_samps;
897 Объявляет — S16* id;
898 Объявляет — AUDIOFLOAT temp;
899 Объявляет — U32 i;
901 Записывает в num_samps значение ( in_bytes / 2 ) / chans
903 Записывает в f значение samples
904 Записывает в id значение in_data + chan
905 Цикл — for ( i = num_samps; i ; i-- )
907   Записывает в *f++ значение *id
908   Обновляет id операцией += с chans
912 Записывает в temp значение f[ -1 ]
913 Цикл — for ( i = num_samps ; i < transform_size ; i++ )
915   Записывает в *f++ значение temp
```

<a id="sym-1185211"></a>

## simple_ease

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 920 · function

```
F32 simple_ease(F32 in)
```

AST · строки 920–926

```
922 Объявляет — F32 sqr = in * in;
925 Возвращает ( ( 3.0f * sqr ) - ( 2.0f * sqr * in ) )
```

<a id="sym-1185212"></a>

## ramp_samples

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 929 · function

```
void ramp_samples(AUDIOFLOAT * samples,F32 start_weight,F32 end_weight,U32 num)
```

AST · строки 929–943

```
931 Объявляет — U32 i;
933 Цикл — for( i = 0 ; i < num ; i++ )
935   Записывает в samples[ i ] значение samples[ i ] * simple_ease( ( ( start_weight * (AUDIOFLOAT) ( num - i ) ) + ( end_weight * (AUDIOFLOAT) i ) ) / (AUDIOFLOAT) num )
940   Если ( ( samples[ i ] >= -0.001 ) || ( samples[ i ] <= 0.001 ) )
941     Записывает в samples[ i ] значение 0
```

<a id="sym-1185213"></a>

## Percept

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 947 · function

```
U32 Percept(U32 transform_size,F32 transform_size_root,U32 chans,U32 flags,AUDIOFLOAT * last_pow_pha,U32 lossy_level,F32 threshold_curve_adj,void * buf,S16 * in_data,U32 in_bytes,U32 num_bands,U32 * bands,AUDIOFLOAT * band_ath,AUDIOFLOAT * ath,AUDIOFLOAT * renorm)
```

AST · строки 947–1090

```
963 Объявляет — VARBITS vb;
964 Объявляет — U32 i;
965 Объявляет — AUDIOFLOAT lossy;
967 Ветка препроцессора — #ifdef DEBUGSTACKVARS
969   Объявляет — U32 * best_qlevel;
970   Объявляет — AUDIOFLOAT * samples;
971   Объявляет — AUDIOFLOAT * threshold;
972   Объявляет — char pmbuf[ PushMallocBytesForXPtrs( 8 ) ];
974   Вызывает pushmallocinit( pmbuf, 8 )
975   Вызывает pushmalloc( pmbuf, &best_qlevel, 4 * TOTBANDS )
976   Вызывает pushmalloc( pmbuf, &threshold, 4 * TOTBANDS )
977   Записывает в samples значение popmalloc( pmbuf, 4 * transform_size * chans )
979   Ветка препроцессора — #else
981     Объявляет — U32 best_qlevel[ TOTBANDS ];
982     Объявляет — AUDIOFLOAT threshold[ TOTBANDS ];
983     Вызывает RAD_ALIGN( AUDIOFLOAT, samples[ MAXBUFFERSIZE * MAXCHANNELS ], RADFFT_ALIGN )
984     Вызывает RAD_ALIGN( AUDIOFLOAT, loadbuf[ MAXBUFFERSIZE ], RADFFT_ALIGN )
988 Вызывает rrassert( ( transform_size * chans ) <= ( MAXBUFFERSIZE * MAXCHANNELS ) )
990 Записывает в lossy значение (AUDIOFLOAT)lossy_level
992 Вызывает VarBitsOpen( vb, buf )
996 Вызывает VarBitsPut( vb, 0, 2 )
999 Цикл — for ( i = 0 ; i < chans ; i++ )
1001   Объявляет — U32 t;
1004   Вызывает load_samples( loadbuf, in_data, in_bytes, i, chans, transform_size )
1012   Вызывает ramp_samples( loadbuf, 0.0f, 1.0f, ( transform_size / ( WINDOWRATIO * 2 ) ) )
1013   Вызывает ramp_samples( loadbuf + transform_size - ( transform_size / ( WINDOWRATIO * 2 ) ), 1.0f, 0.0f, ( transform_size / ( WINDOWRATIO * 2 ) ) )
1017   Вызывает radfft_rfft( (rfft_complex*)samples, loadbuf, transform_size )
1020   Вызывает multiply_samples_by_scalar( samples, transform_size, transform_size_root )
1023   Вызывает do_perceptual( threshold, lossy, threshold_curve_adj, samples, transform_size, last_pow_pha, bands, num_bands )
1026   Вызывает load_samples( loadbuf, in_data, in_bytes, i, chans, transform_size )
1036   Вызывает radfft_dct( samples, loadbuf, transform_size )
1037   Обновляет samples[ 0 ] операцией *= с 0.5F
1041   Вызывает multiply_samples_by_scalar( samples, transform_size, transform_size_root )
1044   Вызывает calc_best_quant( best_qlevel, samples, threshold, bands, num_bands )
1047   Вызывает clamp_best_quant_to_ath( best_qlevel, band_ath, num_bands, lossy )
1051   Записывает в t значение ftofxp( samples[ 0 ] )
1052   Вызывает VarBitsPut( vb, t, FXPBITS )
1053   Записывает в t значение ftofxp( samples[ 1 ] )
1054   Вызывает VarBitsPut( vb, t, FXPBITS )
1057   Цикл — for ( t = 0 ; t < num_bands ; t++ )
1059     Если (flags & BINKAC20)
1061       Объявляет — U8 qlevel = (U8)best_qlevel[t];
1062       Если (qlevel > 95)
1063         Записывает в qlevel значение 95
1064       Вызывает VarBitsPut(vb, qlevel, 7)
1066     Иначе
1068       Вызывает VarBitsPut(vb, (U8)best_qlevel[t], 8)
1073   Вызывает encode_one_channel( transform_size, &vb, samples, best_qlevel, num_bands, bands, ath, lossy, flags & BINKAC20)
1084 Ветка препроцессора — #ifdef DEBUGSTACKVARS
1085   Вызывает popfree( samples )
1088 Вызывает VarBitsPutAlign( vb )
1089 Возвращает ( ( VarBitsSize( vb ) / 8 ) )
```

<a id="sym-1185214"></a>

## BinkAudioCompressOpen

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 1092 · function

```
RADDEFFUNC HBINKAUDIOCOMP RADLINK BinkAudioCompressOpen(U32 rate,U32 chans,U32 flags,BinkAudioCompressAllocFnType * memalloc,BinkAudioCompressFreeFnType * memfree)
```

AST · строки 1092–1240

```
1094 Объявляет — U32 i, j;
1095 Объявляет — U32 transform_size, transform_size_half, buffer_size;
1096 Объявляет — U32 num_bands;
1097 Объявляет — S32 nyq;
1098 Объявляет — AUDIOFLOAT adj_for_old;
1099 Объявляет — AUDIOFLOAT threshold_curve_adj;
1101 Объявляет — HBINKAUDIOCOMP ba;
1103 Если ( rate >= 44100 )
1104   Записывает в transform_size значение 2048
1105 Иначе
1105   Если ( rate >= 22050 )
1106     Записывает в transform_size значение 1024
1107   Иначе
1108     Записывает в transform_size значение 512
1111 Записывает в buffer_size значение transform_size * chans * 2
1114 Записывает в adj_for_old значение 1.0f
1115 Записывает в threshold_curve_adj значение 12.0f
1117 Записывает в transform_size_half значение transform_size / 2
1118 Записывает в nyq значение ( rate + 1 ) / 2
1121 Цикл — for( i = 0 ; i < TOTBANDS ; i++ )
1123   Если ( bandtopfreq[ i ] >= (U32) nyq )
1124     Выходит из ближайшего цикла или switch — break;
1126 Записывает в num_bands значение i
1130 Объявляет — U32 * bands_ptr;
1131 Объявляет — AUDIOFLOAT * renorm_ptr;
1132 Объявляет — AUDIOFLOAT * ath_ptr;
1133 Объявляет — AUDIOFLOAT * band_ath_ptr;
1134 Объявляет — AUDIOFLOAT * last_pow_pha_ptr;
1135 Объявляет — S16 * in_ptr;
1136 Объявляет — S16* out_ptr;
1137 Объявляет — char pmbuf[ PushMallocBytesForXPtrs( 16 ) ];
1139 Вызывает pushmallocinit( pmbuf, 16 )
1140 Вызывает pushmalloc( pmbuf, &bands_ptr, 4 * ( num_bands + 1 ) )
1141 Вызывает pushmalloc( pmbuf, &renorm_ptr, 4 * num_bands )
1142 Вызывает pushmalloc( pmbuf, &last_pow_pha_ptr, 4 * 2 * 2 * chans * transform_size_half )
1143 Вызывает pushmalloc( pmbuf, &in_ptr, buffer_size )
1144 Вызывает pushmalloc( pmbuf, &ath_ptr, 4 * transform_size )
1145 Вызывает pushmalloc( pmbuf, &band_ath_ptr, 4 * num_bands )
1146 Вызывает pushmalloc( pmbuf, &out_ptr, buffer_size + ( buffer_size / 2 ) )
1148 Записывает в ba значение (HBINKAUDIOCOMP) popmalloc( pmbuf, sizeof( BINKAUDIOCOMP ), memalloc )
1149 Если ( ba == 0)
1150   Возвращает ( 0 )
1152 Вызывает rrmemsetzero( ba, sizeof( BINKAUDIOCOMP ) )
1154 Записывает в ba->bands значение bands_ptr
1155 Записывает в ba->renorm значение renorm_ptr
1156 Записывает в ba->last_pow_pha значение last_pow_pha_ptr
1157 Вызывает memset(ba->last_pow_pha, 0, 4 * 2 * 2 * chans * transform_size_half)
1158 Записывает в ba->inp значение in_ptr
1159 Записывает в ba->outp значение out_ptr
1160 Записывает в ba->ath значение ath_ptr
1161 Записывает в ba->band_ath значение band_ath_ptr
1162 Записывает в ba->memalloc значение memalloc
1163 Записывает в ba->memfree значение memfree
1165 Вызывает radfft_init()
1169 Записывает в ba->flags значение flags
1170 Записывает в ba->chans значение chans
1171 Записывает в ba->transform_size значение transform_size
1173 Записывает в ba->buffer_size значение buffer_size
1174 Записывает в ba->window_size значение buffer_size / WINDOWRATIO
1176 Записывает в ba->num_bands значение num_bands
1178 Записывает в ba->transform_size_root значение ( 1.0F / ( (AUDIOFLOAT) radfsqrt( ba->transform_size ) ) )
1181 Цикл — for( i = 0 ; i < num_bands ; i++ )
1183   Записывает в ba->bands[ i ] значение ( bandtopfreq[ i ] * transform_size_half ) / nyq
1185 Записывает в ba->bands[ i ] значение transform_size_half
1187 Вызывает rrmemsetzero( ba->renorm, ba->num_bands * sizeof( ba->renorm[ 0 ] ) )
1188 Цикл — for( i = 0 ; i < ba->num_bands ; i++ )
1190   Цикл — for( j = 0 ; j < ba->num_bands ; j++ )
1191     Обновляет ba->renorm[ j ] операцией += с (AUDIOFLOAT) spreadfactors[ (S32) j - (S32) i + TOTBANDS ]
1194 Цикл — for( i = 0 ; i < ba->num_bands ; i++ )
1196   Записывает в ba->renorm[ i ] значение (AUDIOFLOAT) ( 1.0 / (F64) ba->renorm[ i ] )
1200 Цикл — for( i = 0 ; i < transform_size ; i++ )
1202   Объявляет — AUDIOFLOAT ath, f;
1204   Записывает в f значение ( (AUDIOFLOAT) mult64anddiv( i, nyq, transform_size ) ) / 1000.0f
1206   Записывает в f значение f * adj_for_old
1208   Записывает в ath значение 3.64f * (AUDIOFLOAT) radpow( f, -0.8 )
1209   Обновляет ath операцией += с ( -6.5f * (AUDIOFLOAT) radexp( -0.6f * ( f - 3.3f ) * ( f - 3.3f ) ) )
1210   Обновляет ath операцией += с ( 0.001f * f * f * f * f )
1212   Записывает в ba->ath[ i ] значение ath
1216 Цикл — for( i = 0 ; i < ba->num_bands ; i++ )
1218   Объявляет — AUDIOFLOAT low = 1000.0f;
1220   Цикл — for( j = ( ba->bands[ i ] * 2 ) ; j < ( ba->bands[ i + 1 ] * 2 ) ; j++ )
1222     Объявляет — AUDIOFLOAT ath, f;
1224     Записывает в f значение ( (AUDIOFLOAT) mult64anddiv( j, nyq, transform_size ) ) / 1000.0f
1226     Записывает в ath значение ba->ath[ j ]
1228     Если ( ath < low )
1229       Записывает в low значение ath
1232   Записывает в ba->band_ath[ i ] значение low
1235 Записывает в ba->threshold_curve_adj значение threshold_curve_adj
1237 Записывает в ba->start_frame значение 1
1239 Возвращает ( ba )
```

<a id="sym-1185215"></a>

## BinkAudioCompressLock

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 1243 · function

```
RADDEFFUNC void RADLINK BinkAudioCompressLock(HBINKAUDIOCOMP ba,void ** ptr,U32 * len)
```

AST · строки 1243–1261

```
1247 Если ( ba->start_frame )
1249   Если ( ptr )
1250     Записывает в *ptr значение ba->inp
1251   Если ( len )
1252     Записывает в *len значение ba->buffer_size
1254 Иначе
1256   Если ( ptr )
1257     Записывает в *ptr значение ( (U8*) ba->inp ) + ba->window_size
1258   Если ( len )
1259     Записывает в *len значение ( ba->buffer_size - ba->window_size )
```

<a id="sym-1185216"></a>

## BinkAudioCompressUnlock

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 1264 · function

```
RADDEFFUNC void RADLINK BinkAudioCompressUnlock(HBINKAUDIOCOMP ba,U32 lossylevel,U32 filled,void ** output,U32 * outbytes,U32 * uncompressedbytesused)
```

AST · строки 1264–1319

```
1271 Объявляет — U32 in_bytes, out_bytes, used_bytes;
1273 Обновляет ba->got операцией += с filled
1275 Записывает в in_bytes значение filled
1277 Если ( ba->start_frame )
1278   Записывает в ba->start_frame значение 0
1279 Иначе
1280   Обновляет in_bytes операцией += с ba->window_size
1282 Записывает в out_bytes значение Percept( ba->transform_size, ba->transform_size_root, ba->chans, ba->flags, ba->last_pow_pha, lossylevel, ba->threshold_curve_adj, ba->outp, ba->inp, in_bytes, ba->num_bands, ba->bands, ba->band_ath, ba->ath, ba->renorm )
1299 Вызывает rrmemmovebig( ba->inp, ( (U8*) ba->inp ) + ( ba->buffer_size - ba->window_size ), ba->window_size )
1304 Если ( output )
1305   Записывает в *output значение ba->outp
1306 Если ( outbytes )
1307   Записывает в *outbytes значение out_bytes
1309 Вызывает rrassert( out_bytes <= (ba->buffer_size +(ba->buffer_size/2)) )
1312 Записывает в used_bytes значение ba->buffer_size - ba->window_size
1313 Если ( ( used_bytes + ba->given ) > ba->got )
1314   Записывает в used_bytes значение ba->got - ba->given
1315 Обновляет ba->given операцией += с used_bytes
1317 Если ( uncompressedbytesused )
1318   Записывает в *uncompressedbytesused значение used_bytes
```

<a id="sym-1185217"></a>

## BinkAudioCompressClose

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.c, строка 1322 · function

```
RADDEFFUNC void RADLINK BinkAudioCompressClose(HBINKAUDIOCOMP ba)
```

Передаёт управление popfree с аргументами  ba, ba->memfree . Сам вызов записан как отдельная инструкция.

AST · строки 1322–1325

```
1324 Вызывает popfree( ba, ba->memfree )
```

<a id="sym-1185218"></a>

## BinkAudioCompressOpen

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.h, строка 35 · prototype

```
RADDEFFUNC HBINKAUDIOCOMP RADLINK BinkAudioCompressOpen(U32 rate,U32 chans,U32 flags,BinkAudioCompressAllocFnType * memalloc,BinkAudioCompressFreeFnType * memfree)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185214)

<a id="sym-1185219"></a>

## BinkAudioCompressLock

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.h, строка 36 · prototype

```
RADDEFFUNC void RADLINK BinkAudioCompressLock(HBINKAUDIOCOMP ba,void ** ptr,U32 * len)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185215)

<a id="sym-1185220"></a>

## BinkAudioCompressUnlock

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.h, строка 37 · prototype

```
RADDEFFUNC void RADLINK BinkAudioCompressUnlock(HBINKAUDIOCOMP ba,U32 lossylevel,U32 filled,void ** output,U32 * outbytes,U32 * uncompressedbytesused)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185216)

<a id="sym-1185221"></a>

## BinkAudioCompressClose

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/binkace.h, строка 38 · prototype

```
RADDEFFUNC void RADLINK BinkAudioCompressClose(HBINKAUDIOCOMP ba)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185217)

<a id="sym-1185222"></a>

## console_printf

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 32 · function

```
void console_printf(const char * fmt,...)
```

AST · строки 32–38

```
34 Объявляет — va_list arg;
35 Вызывает va_start(arg, fmt)
36 Вызывает __android_log_vprint(ANDROID_LOG_INFO, "ba_stdout", fmt, arg)
37 Вызывает va_end(arg)
```

<a id="sym-1185223"></a>

## console_init

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 40 · function

```
void console_init()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1185224"></a>

## console_handleevents

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 41 · function

```
void console_handleevents()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1185225"></a>

## console_init

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 48 · function

```
void console_init()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1185226"></a>

## console_handleevents

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 49 · function

```
void console_handleevents()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1185227"></a>

## console_printf

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 51 · function

```
void console_printf(char const * fmt,...)
```

AST · строки 51–63

```
53 Объявляет — va_list args;
54 Вызывает va_start(args, fmt)
55 Вызывает vprintf(fmt, args)
60 Вызывает fflush(stdout)
62 Вызывает va_end(args)
```

<a id="sym-1185228"></a>

## _kbhit

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 78 · prototype

```
int _kbhit()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185229)

<a id="sym-1185229"></a>

## _kbhit

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 79 · function

```
int _kbhit()
```

AST · строки 79–97

```
81 Объявляет — unsigned char ch;
82 Объявляет — int nread;
83 Если (peek_character != -1)
84   Возвращает 1
86 Записывает в new_settings.c_cc[VMIN] значение 0
87 Вызывает tcsetattr(0, TCSANOW, &new_settings)
88 Записывает в nread значение (int)read(0,&ch,1)
89 Записывает в new_settings.c_cc[VMIN] значение 1
90 Вызывает tcsetattr(0, TCSANOW, &new_settings)
91 Если (nread == 1)
93   Записывает в peek_character значение ch
94   Возвращает 1
96 Возвращает 0
```

<a id="sym-1185230"></a>

## _getch

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 99 · prototype

```
int _getch()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185231)

<a id="sym-1185231"></a>

## _getch

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 100 · function

```
int _getch()
```

AST · строки 100–114

```
102 Объявляет — unsigned char ch;
103 Объявляет — int i;
104 Если (peek_character != -1)
106   Записывает в ch значение (unsigned char)peek_character
107   Записывает в peek_character значение -1
108   Возвращает ch
110 Записывает в i значение (int)read(0,&ch,1)
111 Если (i!=1)
112   Записывает в ch значение 0
113 Возвращает ch
```

<a id="sym-1185232"></a>

## console_cleanup

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 116 · function

```
void console_cleanup()
```

Передаёт управление tcsetattr с аргументами 0, TCSANOW, &initial_settings. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает tcsetattr(0, TCSANOW, &initial_settings)
```

<a id="sym-1185233"></a>

## console_init

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 120 · function

```
void console_init()
```

AST · строки 120–132

```
122 Вызывает setbuf( stdout, 0 )
123 Вызывает tcgetattr(0,&initial_settings)
124 Записывает в new_settings значение initial_settings
125 Обновляет new_settings.c_lflag операцией &= с ~ICANON
126 Обновляет new_settings.c_lflag операцией &= с ~ECHO
127 Обновляет new_settings.c_iflag операцией &= с ~ICRNL
128 Записывает в new_settings.c_cc[VMIN] значение 1
129 Записывает в new_settings.c_cc[VTIME] значение 0
130 Вызывает tcsetattr(0, TCSANOW, &new_settings)
131 Вызывает atexit(console_cleanup)
```

<a id="sym-1185234"></a>

## console_handleevents

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/console.h, строка 133 · function

```
void console_handleevents()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1185235"></a>

## CPU_check

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/cpu.h, строка 75 · prototype

```
RADDEFFUNC void CPU_check(S32 use,S32 dont_use)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185360)

<a id="sym-1185236"></a>

## CPU_clear

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/cpu.h, строка 77 · prototype

```
RADDEFFUNC void CPU_clear(void)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185361)

<a id="sym-1185237"></a>

## CrossFadeMMX

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/crsfade.inl, строка 19 · function

```
void CrossFadeMMX(S16 * outp,S16 * overlap,U32 windowsize,S32 windowshift)
```

AST · строки 19–75

```
21 Объявляет — U32 i;
23 Объявляет — __m64 IVec = _mm_setr_pi16(0, 1, 2, 3);
24 Объявляет — __m64 IncVec = _mm_set1_pi16(4);
25 Объявляет — __m64 ShiftVec = _mm_set_pi32(0, windowshift);
26 Объявляет — __m64 ZeroVec = _mm_setzero_si64();
27 Объявляет — __m64 ShiftFor32Bit = _mm_set_pi32(0, 16);
30 Цикл — for ( i = 0; i < windowsize ; i+=8 )
32   Объявляет — __m64 OutpVec = *(__m64*)((char*)outp + i);
33   Объявляет — __m64 OverlapVec = *(__m64*)((char*)overlap + i);
34   Объявляет — __m64 OutpVecLow, OutpVecHigh;
35   Объявляет — __m64 Temp;
36   Объявляет — __m64 OverlapHigh, OverlapLow;
39   Записывает в OutpVec значение _mm_sub_pi16(OutpVec, OverlapVec)
42   Записывает в OutpVecHigh значение _mm_mulhi_pi16(OutpVec, IVec)
43   Записывает в OutpVecLow значение _mm_mullo_pi16(OutpVec, IVec)
46   Записывает в Temp значение _mm_unpackhi_pi16(OutpVecLow, OutpVecHigh)
47   Записывает в OutpVecLow значение _mm_unpacklo_pi16(OutpVecLow, OutpVecHigh)
50   Записывает в OutpVecHigh значение _mm_sra_pi32(Temp, ShiftVec)
51   Записывает в OutpVecLow значение _mm_sra_pi32(OutpVecLow, ShiftVec)
54   Записывает в OverlapHigh значение _mm_unpackhi_pi16(ZeroVec, OverlapVec)
55   Записывает в OverlapLow значение _mm_unpacklo_pi16(ZeroVec, OverlapVec)
57   Записывает в OverlapHigh значение _mm_sra_pi32(OverlapHigh, ShiftFor32Bit)
58   Записывает в OverlapLow значение _mm_sra_pi32(OverlapLow, ShiftFor32Bit)
61   Записывает в OutpVecLow значение _mm_add_pi32(OutpVecLow, OverlapLow)
62   Записывает в OutpVecHigh значение _mm_add_pi32(OutpVecHigh, OverlapHigh)
65   Записывает в OutpVec значение _mm_packs_pi32(OutpVecLow, OutpVecHigh)
68   Записывает в IVec значение _mm_add_pi16(IVec, IncVec)
71   Записывает в *(__m64*)((char*)outp + i) значение OutpVec
73 Вызывает _mm_empty()
```

<a id="sym-1185238"></a>

## CrossFadeSSE2

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/crsfade.inl, строка 77 · prototype

```
void CrossFadeSSE2(S16 * outp,S16 * overlap,U32 windowsize,S32 windowshift)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185240)

<a id="sym-1185239"></a>

## CrossFadeDispatch

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/crsfade.inl, строка 78 · function

```
void CrossFadeDispatch(S16 * outp,S16 * overlap,U32 windowsize,S32 windowshift)
```

AST · строки 78–88

```
80 Если (CPU_can_use(CPU_SSE2))
82   Вызывает CrossFadeSSE2(outp,overlap,windowsize,windowshift)
83   Завершает вызов без значения
86 Вызывает CrossFadeMMX(outp,overlap,windowsize,windowshift)
87 Завершает вызов без значения
```

<a id="sym-1185240"></a>

## CrossFadeSSE2

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/crsfade.inl, строка 92 · function

```
void CrossFadeSSE2(S16 * outp,S16 * overlap,U32 windowsize,S32 windowshift)
```

AST · строки 92–142

```
94 Объявляет — U32 i;
96 Объявляет — __m128i IVec = _mm_setr_epi16(0, 1, 2, 3, 4, 5, 6, 7);
97 Объявляет — __m128i IncVec = _mm_set1_epi16(8);
98 Объявляет — __m128i ShiftVec = _mm_set_epi32(0, 0, 0, windowshift);
99 Объявляет — __m128i SizeVec = _mm_set1_epi16((U16)windowsize >> 1);
102 Цикл — for ( i = 0; i < windowsize ; i+=16 )
104   Объявляет — __m128i OutpVec = _mm_load_si128((__m128i*)((char*)outp + i));
105   Объявляет — __m128i OverlapVec = _mm_load_si128((__m128i*)((char*)overlap + i));
107   Объявляет — __m128i OverlapScale = _mm_sub_epi16(SizeVec, IVec);
110   Объявляет — __m128i OutpLow = _mm_mullo_epi16(OutpVec, IVec);
111   Объявляет — __m128i OutpHigh = _mm_mulhi_epi16(OutpVec, IVec);
114   Объявляет — __m128i OverlapLow = _mm_mullo_epi16(OverlapVec, OverlapScale);
115   Объявляет — __m128i OverlapHigh = _mm_mulhi_epi16(OverlapVec, OverlapScale);
118   Объявляет — __m128i Temp = _mm_unpackhi_epi16(OutpLow, OutpHigh);
119   Записывает в OutpLow значение _mm_unpacklo_epi16(OutpLow, OutpHigh)
120   Записывает в OutpHigh значение Temp
122   Записывает в Temp значение _mm_unpackhi_epi16(OverlapLow, OverlapHigh)
123   Записывает в OverlapLow значение _mm_unpacklo_epi16(OverlapLow, OverlapHigh)
124   Записывает в OverlapHigh значение Temp
127   Записывает в OverlapLow значение _mm_add_epi32(OverlapLow, OutpLow)
128   Записывает в OverlapHigh значение _mm_add_epi32(OverlapHigh, OutpHigh)
131   Записывает в OverlapLow значение _mm_sra_epi32(OverlapLow, ShiftVec)
132   Записывает в OverlapHigh значение _mm_sra_epi32(OverlapHigh, ShiftVec)
135   Записывает в OutpVec значение _mm_packs_epi32(OverlapLow, OverlapHigh)
137   Записывает в IVec значение _mm_add_epi16(IVec, IncVec)
139   Вызывает _mm_store_si128((__m128i*)((char*)outp + i), OutpVec)
```

<a id="sym-1185241"></a>

## CrossFadeNeon

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/crsfade.inl, строка 152 · function

```
void CrossFadeNeon(S16 * outp,S16 * overlap,U32 windowsize,S32 windowshift)
```

AST · строки 152–190

```
154 Объявляет — int16x8_t IVec = *(int16x8_t*)starting_blend;
155 Объявляет — int16x8_t IncVec = vmovq_n_s16(8);
156 Объявляет — int32x4_t ShiftVec = vmovq_n_s32(-windowshift);
157 Объявляет — int16x8_t SizeVec = vmovq_n_s16((S16)(windowsize >> 1));
160 Цикл — for ( U32 i = 0; i < windowsize ; i += 16 )
162   Объявляет — int16x8_t OutpVec = vld1q_s16((S16*)((char*)outp + i));
163   Объявляет — int16x8_t OverlapVec = vld1q_s16((S16*)((char*)overlap + i));
165   Объявляет — int16x8_t OverlapScale = vsubq_s16(SizeVec, IVec);
168   Объявляет — int32x4_t OutpLow = vmull_s16(vget_low_s16(OutpVec), vget_low_s16(IVec));
169   Объявляет — int32x4_t OutpHigh = vmull_s16(vget_high_s16(OutpVec), vget_high_s16(IVec));
172   Объявляет — int32x4_t OverlapLow = vmull_s16(vget_low_s16(OverlapVec), vget_low_s16(OverlapScale));
173   Объявляет — int32x4_t OverlapHigh = vmull_s16(vget_high_s16(OverlapVec), vget_high_s16(OverlapScale));
176   Записывает в OverlapLow значение vaddq_s32(OverlapLow, OutpLow)
177   Записывает в OverlapHigh значение vaddq_s32(OverlapHigh, OutpHigh)
180   Записывает в OverlapLow значение vshlq_s32(OverlapLow, ShiftVec)
181   Записывает в OverlapHigh значение vshlq_s32(OverlapHigh, ShiftVec)
184   Записывает в OutpVec значение vcombine_s16(vmovn_s32(OverlapLow), vmovn_s32(OverlapHigh))
186   Записывает в IVec значение vaddq_s16(IVec, IncVec)
188   Вызывает vst1q_s16((S16*)((char*)outp + i), OutpVec)
```

<a id="sym-1185242"></a>

## CrossFade

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/crsfade.inl, строка 200 · function

```
void CrossFade(S16 * outp,S16 * overlap,U32 windowsize,S32 windowshift)
```

AST · строки 200–209

```
202 Объявляет — U32 i;
203 Объявляет — U32 ws = windowsize / 2;
205 Цикл — for ( i = 0; i < ws ; i++ )
207   Записывает в outp[i] значение (S16) (((((S32)outp[i] - (S32)overlap[i]) * i) >> windowshift ) + (S32) overlap[i] )
```

<a id="sym-1185243"></a>

## baue_ticks

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/iphone_ticks.cpp, строка 7 · function

```
U64 baue_ticks(void)
```

Возвращает результат mach_absolute_time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает mach_absolute_time()
```

<a id="sym-1185244"></a>

## rdtsc

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/mac_ticks.cpp, строка 7 · function

```
unsigned long long rdtsc()
```

AST · строки 7–12

```
9 Объявляет — unsigned long long tsc;
10 Операция — asm volatile("mrs %0, cntvct_el0" : "=r" (tsc))
11 Возвращает tsc
```

<a id="sym-1185245"></a>

## baue_ticks

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/mac_ticks.cpp, строка 26 · function

```
U64 baue_ticks(void)
```

AST · строки 26–31

```
28 Объявляет — U64 ticks;
29 Вызывает get_rdtsc( ticks )
30 Возвращает ticks
```

<a id="sym-1185246"></a>

## pushmallocinit

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.c, строка 25 · function

```
RADDEFFUNC void RADLINK pushmallocinit(void * base,U32 num_ptrs)
```

AST · строки 25–37

```
27 Объявляет — PM * p = (PM *)base;
28 Операция — typedef char blah[ ( PushMallocBytesForXPtrs( 0 ) >= sizeof(PM) ) ? 1 : -1 ];
30 Записывает в p->ptrs значение (void * * *) ( ( (char*) base ) + PushMallocBytesForXPtrs( 0 ) )
31 Записывает в p->amt значение (U64 *) ( ( (char*) p->ptrs ) + ( num_ptrs * sizeof(void*) ) )
32 Записывает в p->pushtot значение 0
33 Записывает в p->pushcur значение 0
34 Записывает в p->pushptr значение p->ptrs
35 Записывает в p->pushamt значение p->amt
36 Записывает в p->cursize значение num_ptrs
```

<a id="sym-1185247"></a>

## pushmalloc

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.c, строка 39 · function

```
RADDEFFUNC void RADLINK pushmalloc(void * base,void * ptr,U64 amt)
```

AST · строки 39–61

```
41 Объявляет — PM * p = (PM *)base;
42 Если ( p->cursize == p->pushcur )
44   Вызывает RR_BREAK()
48 Объявляет — U64 last,next;
50 Записывает в amt значение Round32(amt)
51 Записывает в last значение ((p->pushtot/32)&31)+1
52 Записывает в next значение (amt/32)&31
55 Обновляет amt операцией += с (((32+last-next)&31)*32)
58 Обновляет p->pushtot операцией += с amt
59 Записывает в p->pushamt[p->pushcur] значение amt
60 Записывает в p->pushptr[p->pushcur++] значение (void * *)ptr
```

<a id="sym-1185248"></a>

## pushmalloco

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.c, строка 63 · function

```
RADDEFFUNC void RADLINK pushmalloco(void * base,void * ptr,U64 amt)
```

AST · строки 63–68

```
65 Объявляет — PM * p = (PM *)base;
66 Вызывает pushmalloc(base, ptr, amt)
67 Обновляет p->pushamt[p->pushcur-1] операцией |= с 1
```

<a id="sym-1185249"></a>

## popmalloctotal

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.c, строка 70 · function

```
RADDEFFUNC U64 RADLINK popmalloctotal(void * base)
```

AST · строки 70–75

```
72 Объявляет — PM * p = (PM *)base;
73 Если ( p == 0 )
73   Возвращает 0
74 Возвращает ( p->pushtot )
```

<a id="sym-1185250"></a>

## popmalloc

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.c, строка 77 · function

```
RADDEFFUNC void * RADLINK popmalloc(void * base,U64 amt,void * (* allocator)(UINTa bytes))
```

AST · строки 77–110

```
79 Объявляет — PM * p = (PM *)base;
80 Объявляет — void * ptr;
82 Записывает в amt значение Round32(amt)
84 Если ( p == 0 )
86   Возвращает allocator( (UINTa)amt )
89 Записывает в ptr значение allocator((UINTa)(p->pushtot+amt))
91 Записывает в p->pushtot значение 0
92 Если (ptr)
93   Объявляет — U32 i;
94   Объявляет — U8 * np;
96   Записывает в np значение ((U8 *)ptr)+amt
97   Цикл — for(i=0;i<p->pushcur;i++)
99     Если ( p->pushamt[i]&1 )
100       Записывает в (*(void**)(((U8*)ptr)+((UINTa)p->pushptr[i]))) значение np
101     Иначе
102       Записывает в (*(p->pushptr[i])) значение np
103     Записывает в np значение np+(p->pushamt[i]&~1)
108 Записывает в p->pushcur значение 0
109 Возвращает (ptr)
```

<a id="sym-1185251"></a>

## pushmallocinit

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.h, строка 26 · prototype

```
RADDEFFUNC void RADLINK pushmallocinit(void * base,U32 num_ptrs)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185246)

<a id="sym-1185252"></a>

## pushmalloc

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.h, строка 27 · prototype

```
RADDEFFUNC void RADLINK pushmalloc(void * base,void * ptr,U64 amt)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185247)

<a id="sym-1185253"></a>

## pushmalloco

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.h, строка 30 · prototype

```
RADDEFFUNC void RADLINK pushmalloco(void * base,void * ptr,U64 amt)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185248)

Комментарий исходника

```
ptr is an offset within the final allocation that will be popped (for allocating ptrs within a structure that you allocate with popmalloc)
```

<a id="sym-1185254"></a>

## popmalloctotal

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.h, строка 32 · prototype

```
RADDEFFUNC U64 RADLINK popmalloctotal(void * base)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185249)

<a id="sym-1185255"></a>

## popmalloc

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/popmal.h, строка 34 · prototype

```
RADDEFFUNC void * RADLINK popmalloc(void * base,U64 amt,void * (* allocator)(UINTa bytes))
```

[Разбор связанной реализации](symbols-1186.md#sym-1185250)

<a id="sym-1185256"></a>

## baue_ticks

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/posix_ticks.cpp, строка 6 · function

```
U64 baue_ticks(void)
```

AST · строки 6–11

```
8 Объявляет — struct timeval tv;
9 Вызывает gettimeofday(&tv, NULL)
10 Возвращает ( (U64)(U32)tv.tv_sec * 1000000L ) + (U64)(U32)tv.tv_usec
```

<a id="sym-1185257"></a>

## FFTALIGNED

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 132 · prototype

```
FFTALIGNED(rfft_complex,s_twiddles[(kMaxN/4)* 2])
```

[Одноимённые определения макроса](macros.md#macro-551)

<a id="sym-1185258"></a>

## FFTALIGNED

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 133 · prototype

```
FFTALIGNED(rfft_complex,s_dct_twiddles[kMaxN/4+kMaxN/2])
```

[Одноимённые определения макроса](macros.md#macro-551)

<a id="sym-1185259"></a>

## scalar_cfft_tiny

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 177 · function

```
void scalar_cfft_tiny(rfft_complex out[],rfft_complex const in[],UINTa N)
```

AST · строки 177–190

```
179 Если (N == 2)
181   Объявляет — rfft_complex a = in[0];
182   Объявляет — rfft_complex b = in[1];
183   Записывает в out[0].re значение a.re + b.re
184   Записывает в out[0].im значение a.im + b.im
185   Записывает в out[1].re значение a.re - b.re
186   Записывает в out[1].im значение a.im - b.im
188 Иначе
188   Если (N == 1)
189     Записывает в out[0] значение in[0]
```

<a id="sym-1185260"></a>

## scalar_rfpost

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 193 · function

```
void scalar_rfpost(rfft_complex out[],UINTa kEnd,UINTa N4)
```

AST · строки 193–215

```
195 Объявляет — rfft_complex const *twiddle = s_twiddles + N4;
196 Объявляет — rfft_complex *out0 = out + 1;
197 Объявляет — rfft_complex *out1 = out + (N4 * 2) - 1;
200 Цикл — for (UINTa k = 1; k < kEnd; ++k, ++out0, --out1)
202   Объявляет — rfft_complex const &w = twiddle[k];
203   Объявляет — F32 dr = 0.5f * (out1->re - out0->re);
204   Объявляет — F32 di = 0.5f * (out0->im + out1->im);
205   Объявляет — F32 evr = out0->re + dr;
206   Объявляет — F32 evi = out0->im - di;
207   Объявляет — F32 odr = w.re*di + w.im*dr;
208   Объявляет — F32 odi = w.re*dr - w.im*di;
210   Записывает в out0->re значение evr + odr
211   Записывает в out0->im значение evi + odi
212   Записывает в out1->re значение evr - odr
213   Записывает в out1->im значение odi - evi
```

<a id="sym-1185261"></a>

## scalar_ripre

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 218 · function

```
void scalar_ripre(rfft_complex out[],UINTa kEnd,UINTa N4)
```

AST · строки 218–239

```
220 Объявляет — rfft_complex const *twiddle = s_twiddles + N4;
221 Объявляет — rfft_complex *out0 = out + 1;
222 Объявляет — rfft_complex *out1 = out + (N4 * 2) - 1;
224 Цикл — for (UINTa k = 1; k < kEnd; ++k, ++out0, --out1)
226   Объявляет — rfft_complex const &w = twiddle[k];
227   Объявляет — F32 dr = 0.5f * (out0->re - out1->re);
228   Объявляет — F32 di = 0.5f * (out0->im + out1->im);
229   Объявляет — F32 evr = out0->re - dr;
230   Объявляет — F32 evi = out0->im - di;
231   Объявляет — F32 odr = w.re*di + w.im*dr;
232   Объявляет — F32 odi = w.re*dr - w.im*di;
234   Записывает в out0->re значение evr - odr
235   Записывает в out0->im значение evi + odi
236   Записывает в out1->re значение evr + odr
237   Записывает в out1->im значение odi - evi
```

<a id="sym-1185262"></a>

## scalar_cfpass

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 242 · function

```
void scalar_cfpass(rfft_complex data[],PlanElement const * plan,UINTa Nover4)
```

AST · строки 242–333

```
244 Операция — --plan
246 Тело цикла — do
248   Операция — ++plan
249   Объявляет — UINTa N1 = plan->Nloop;
250   Объявляет — rfft_complex *out = data + plan->offs;
251   Объявляет — rfft_complex const *twiddle = s_twiddles + N1;
258   Объявляет — rfft_complex &x0 = out[0*N1];
259   Объявляет — rfft_complex &x1 = out[1*N1];
260   Объявляет — rfft_complex &x2 = out[2*N1];
261   Объявляет — rfft_complex &x3 = out[3*N1];
263   Объявляет — F32 Zsumr = x2.re + x3.re;
264   Объявляет — F32 Zsumi = x2.im + x3.im;
265   Объявляет — F32 Zdifr = x2.im - x3.im;
266   Объявляет — F32 Zdifi = x3.re - x2.re;
268   Объявляет — F32 U0r = x0.re;
269   Объявляет — F32 U0i = x0.im;
270   Записывает в x2.re значение U0r - Zsumr
271   Записывает в x2.im значение U0i - Zsumi
272   Записывает в x0.re значение U0r + Zsumr
273   Записывает в x0.im значение U0i + Zsumi
275   Объявляет — F32 U1r = x1.re;
276   Объявляет — F32 U1i = x1.im;
277   Записывает в x3.re значение U1r - Zdifr
278   Записывает в x3.im значение U1i - Zdifi
279   Записывает в x1.re значение U1r + Zdifr
280   Записывает в x1.im значение U1i + Zdifi
281   Операция — ++out
284   Цикл — for (UINTa k = 1; k < N1; ++k)
286     Объявляет — rfft_complex const &w = twiddle[k];
287     Объявляет — rfft_complex &x0 = out[0*N1];
288     Объявляет — rfft_complex &x1 = out[1*N1];
289     Объявляет — rfft_complex &x2 = out[2*N1];
290     Объявляет — rfft_complex &x3 = out[3*N1];
308     Объявляет — F32 Zkr = w.re*x2.re - w.im*x2.im;
309     Объявляет — F32 Zki = w.re*x2.im + w.im*x2.re;
310     Объявляет — F32 Zpkr = w.re*x3.re + w.im*x3.im;
311     Объявляет — F32 Zpki = w.re*x3.im - w.im*x3.re;
313     Объявляет — F32 Zsumr = Zkr + Zpkr;
314     Объявляет — F32 Zsumi = Zki + Zpki;
315     Объявляет — F32 Zdifr = Zki - Zpki;
316     Объявляет — F32 Zdifi = Zpkr - Zkr;
318     Объявляет — F32 U0r = x0.re;
319     Объявляет — F32 U0i = x0.im;
320     Записывает в x2.re значение U0r - Zsumr
321     Записывает в x2.im значение U0i - Zsumi
322     Записывает в x0.re значение U0r + Zsumr
323     Записывает в x0.im значение U0i + Zsumi
324     Объявляет — F32 U1r = x1.re;
325     Объявляет — F32 U1i = x1.im;
326     Записывает в x3.re значение U1r - Zdifr
327     Записывает в x3.im значение U1i - Zdifi
328     Записывает в x1.re значение U1r + Zdifr
329     Записывает в x1.im значение U1i + Zdifi
330     Операция — ++out
246 Условие продолжения — (plan->Nloop < Nover4)
```

<a id="sym-1185263"></a>

## scalar_cipass

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 336 · function

```
void scalar_cipass(rfft_complex data[],PlanElement const * plan,UINTa Nover4)
```

AST · строки 336–429

```
338 Операция — --plan
340 Тело цикла — do
342   Операция — ++plan
343   Объявляет — UINTa N1 = plan->Nloop;
344   Объявляет — rfft_complex *out = data + plan->offs;
345   Объявляет — rfft_complex const *twiddle = s_twiddles + N1;
352   Объявляет — rfft_complex &x0 = out[0*N1];
353   Объявляет — rfft_complex &x1 = out[1*N1];
354   Объявляет — rfft_complex &x2 = out[2*N1];
355   Объявляет — rfft_complex &x3 = out[3*N1];
357   Объявляет — F32 Zsumr = x2.re + x3.re;
358   Объявляет — F32 Zsumi = x2.im + x3.im;
359   Объявляет — F32 Zdifr = x3.im - x2.im;
360   Объявляет — F32 Zdifi = x2.re - x3.re;
362   Объявляет — F32 U0r = x0.re;
363   Объявляет — F32 U0i = x0.im;
364   Записывает в x2.re значение U0r - Zsumr
365   Записывает в x2.im значение U0i - Zsumi
366   Записывает в x0.re значение U0r + Zsumr
367   Записывает в x0.im значение U0i + Zsumi
368   Объявляет — F32 U1r = x1.re;
369   Объявляет — F32 U1i = x1.im;
370   Записывает в x3.re значение U1r - Zdifr
371   Записывает в x3.im значение U1i - Zdifi
372   Записывает в x1.re значение U1r + Zdifr
373   Записывает в x1.im значение U1i + Zdifi
374   Операция — ++out
377   Цикл — for (UINTa k = 1; k < N1; ++k)
379     Объявляет — rfft_complex const &w = twiddle[k];
380     Объявляет — rfft_complex &x0 = out[0*N1];
381     Объявляет — rfft_complex &x1 = out[1*N1];
382     Объявляет — rfft_complex &x2 = out[2*N1];
383     Объявляет — rfft_complex &x3 = out[3*N1];
404     Объявляет — F32 Zkr = w.re*x2.re + w.im*x2.im;
405     Объявляет — F32 Zki = w.re*x2.im - w.im*x2.re;
406     Объявляет — F32 Zpkr = w.re*x3.re - w.im*x3.im;
407     Объявляет — F32 Zpki = w.re*x3.im + w.im*x3.re;
409     Объявляет — F32 Zsumr = Zkr + Zpkr;
410     Объявляет — F32 Zsumi = Zki + Zpki;
411     Объявляет — F32 Zdifr = Zpki - Zki;
412     Объявляет — F32 Zdifi = Zkr - Zpkr;
414     Объявляет — F32 U0r = x0.re;
415     Объявляет — F32 U0i = x0.im;
416     Записывает в x2.re значение U0r - Zsumr
417     Записывает в x2.im значение U0i - Zsumi
418     Записывает в x0.re значение U0r + Zsumr
419     Записывает в x0.im значение U0i + Zsumi
420     Объявляет — F32 U1r = x1.re;
421     Объявляет — F32 U1i = x1.im;
422     Записывает в x3.re значение U1r - Zdifr
423     Записывает в x3.im значение U1i - Zdifi
424     Записывает в x1.re значение U1r + Zdifr
425     Записывает в x1.im значение U1i + Zdifi
426     Операция — ++out
340 Условие продолжения — (plan->Nloop < Nover4)
```

<a id="sym-1185264"></a>

## scalar_radix4

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 432 · function

```
void scalar_radix4(rfft_complex out[],rfft_complex const in0[],rfft_complex const in1[],rfft_complex const in2[],rfft_complex const in3[],UINTa j0,UINTa j1,Index const * perm)
```

AST · строки 432–460

```
434 Цикл — for (UINTa j = j0; j < j1; ++j)
436   Объявляет — rfft_complex const &a = in0[j];
437   Объявляет — rfft_complex const &b = in2[j];
438   Объявляет — rfft_complex const &c = in1[j];
439   Объявляет — rfft_complex const &d = in3[j];
440   Объявляет — rfft_complex *o = out + perm[j];
442   Объявляет — F32 Ar = a.re + b.re;
443   Объявляет — F32 Ai = a.im + b.im;
444   Объявляет — F32 Br = a.re - b.re;
445   Объявляет — F32 Bi = a.im - b.im;
446   Объявляет — F32 Cr = c.re + d.re;
447   Объявляет — F32 Ci = c.im + d.im;
448   Объявляет — F32 Dr = c.im - d.im;
449   Объявляет — F32 Di = d.re - c.re;
451   Записывает в o[0].re значение Ar + Cr
452   Записывает в o[0].im значение Ai + Ci
453   Записывает в o[2].re значение Ar - Cr
454   Записывает в o[2].im значение Ai - Ci
455   Записывает в o[1].re значение Br + Dr
456   Записывает в o[1].im значение Bi + Di
457   Записывает в o[3].re значение Br - Dr
458   Записывает в o[3].im значение Bi - Di
```

<a id="sym-1185265"></a>

## scalar_2radix2

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 463 · function

```
void scalar_2radix2(rfft_complex out[],rfft_complex const in0[],rfft_complex const in1[],rfft_complex const in2[],rfft_complex const in3[],UINTa j0,UINTa j1,Index const * perm)
```

AST · строки 463–482

```
465 Цикл — for (UINTa j = j0; j < j1; ++j)
467   Объявляет — rfft_complex const &a = in0[j];
468   Объявляет — rfft_complex const &b = in2[j];
469   Объявляет — rfft_complex const &c = in3[j];
470   Объявляет — rfft_complex const &d = in1[j];
471   Объявляет — rfft_complex *o = out + perm[j];
473   Записывает в o[0].re значение a.re + b.re
474   Записывает в o[0].im значение a.im + b.im
475   Записывает в o[1].re значение a.re - b.re
476   Записывает в o[1].im значение a.im - b.im
477   Записывает в o[2].re значение c.re + d.re
478   Записывает в o[2].im значение c.im + d.im
479   Записывает в o[3].re значение c.re - d.re
480   Записывает в o[3].im значение c.im - d.im
```

<a id="sym-1185266"></a>

## scalar_dct_split

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 485 · function

```
void scalar_dct_split(F32 out[],F32 const in[],UINTa N)
```

AST · строки 485–501

```
487 Объявляет — UINTa N2 = N / 2;
488 Объявляет — F32 *out0 = out;
489 Объявляет — F32 *out1 = out + N;
490 Объявляет — F32 const *inp = in;
494 Цикл — for (UINTa k = 0; k < N2; ++k)
496   Объявляет — F32 a = *inp++;
497   Объявляет — F32 b = *inp++;
498   Записывает в *out0++ значение a
499   Записывает в *--out1 значение b
```

<a id="sym-1185267"></a>

## scalar_dct_merge

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 504 · function

```
void scalar_dct_merge(F32 out[],F32 const in[],UINTa N)
```

AST · строки 504–518

```
506 Объявляет — UINTa N2 = N / 2;
507 Объявляет — F32 *outp = out;
508 Объявляет — F32 const *in0 = in;
509 Объявляет — F32 const *in1 = in + N;
511 Цикл — for (UINTa k = 0; k < N2; ++k)
513   Объявляет — F32 a = *in0++;
514   Объявляет — F32 b = *--in1;
515   Записывает в *outp++ значение a
516   Записывает в *outp++ значение b
```

<a id="sym-1185268"></a>

## scalar_dct_merge_s16

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 521 · function

```
void scalar_dct_merge_s16(S16 out[],F32 scale,F32 const in[],UINTa N)
```

AST · строки 521–539

```
523 Объявляет — UINTa N2 = N / 2;
524 Объявляет — S16 *outp = out;
525 Объявляет — F32 const *in0 = in;
526 Объявляет — F32 const *in1 = in + N;
528 Цикл — for (UINTa k = 0; k < N2; ++k)
530   Объявляет — F32 a = *in0++;
531   Объявляет — F32 b = *--in1;
532   Объявляет — S32 va = (S32)(a*scale);
533   Объявляет — S32 vb = (S32)(b*scale);
534   Если ( va > 32767 )
534     Записывает в va значение 32767
534   Если ( va <= -32768 )
534     Записывает в va значение -32768
535   Если ( vb > 32767 )
535     Записывает в vb значение 32767
535   Если ( vb <= -32768 )
535     Записывает в vb значение -32768
536   Записывает в *outp++ значение (S16)va
537   Записывает в *outp++ значение (S16)vb
```

<a id="sym-1185269"></a>

## scalar_dct_merge_s16s

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 542 · function

```
void scalar_dct_merge_s16s(S16 out[],S16 left[],F32 scale,F32 const in[],UINTa N)
```

AST · строки 542–562

```
544 Объявляет — UINTa N2 = N / 2;
545 Объявляет — S16 *outp = out;
546 Объявляет — F32 const *in0 = in;
547 Объявляет — F32 const *in1 = in + N;
549 Цикл — for (UINTa k = 0; k < N2; ++k)
551   Объявляет — F32 a = *in0++;
552   Объявляет — F32 b = *--in1;
553   Объявляет — S32 va = (S32)(a*scale);
554   Объявляет — S32 vb = (S32)(b*scale);
555   Если ( va > 32767 )
555     Записывает в va значение 32767
555   Если ( va <= -32768 )
555     Записывает в va значение -32768
556   Если ( vb > 32767 )
556     Записывает в vb значение 32767
556   Если ( vb <= -32768 )
556     Записывает в vb значение -32768
557   Записывает в *outp++ значение *left++
558   Записывает в *outp++ значение (S16)va
559   Записывает в *outp++ значение *left++
560   Записывает в *outp++ значение (S16)vb
```

<a id="sym-1185270"></a>

## scalar_dct2_modulate

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 565 · function

```
void scalar_dct2_modulate(F32 out[],F32 const in[],UINTa N,UINTa Nlast,rfft_complex const * twiddle)
```

AST · строки 565–584

```
567 Объявляет — F32 const kSqrtOneHalf = 0.7071067811865475244f;
570 Записывает в out[0] значение in[0]
571 Записывает в out[N/2] значение kSqrtOneHalf * in[1]
574 Цикл — for (UINTa k = 1; k < Nlast; ++k)
576   Объявляет — F32 Zr = in[k*2 + 0];
577   Объявляет — F32 Zi = in[k*2 + 1];
578   Объявляет — F32 wr = twiddle[k].re;
579   Объявляет — F32 wi = twiddle[k].im;
581   Записывает в out[k] значение wr*Zr + wi*Zi
582   Записывает в out[N-k] значение wr*Zi - wi*Zr
```

<a id="sym-1185271"></a>

## scalar_dct3_modulate

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 587 · function

```
void scalar_dct3_modulate(F32 out[],F32 const in[],UINTa N,UINTa Nlast,rfft_complex const * twiddle)
```

AST · строки 587–606

```
589 Объявляет — F32 const kSqrtTwo = 1.4142135623730950488f;
592 Записывает в out[0] значение in[0] + in[0]
593 Записывает в out[1] значение kSqrtTwo * in[N/2]
596 Цикл — for (UINTa k = 1; k < Nlast; ++k)
598   Объявляет — F32 Zr = in[k];
599   Объявляет — F32 Zi = in[N-k];
600   Объявляет — F32 wr = twiddle[k].re;
601   Объявляет — F32 wi = twiddle[k].im;
603   Записывает в out[k*2 + 0] значение wr*Zr - wi*Zi
604   Записывает в out[k*2 + 1] значение wr*Zi + wi*Zr
```

<a id="sym-1185272"></a>

## sse_2radix2

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 683 · function

```
void sse_2radix2(rfft_complex out[],rfft_complex const in0[],rfft_complex const in1[],rfft_complex const in2[],rfft_complex const in3[],UINTa j0,UINTa j1,Index const * perm)
```

AST · строки 683–720

```
685 Если (j0 == j1)
686   Завершает вызов без значения
691 Объявляет — UINTa j1a = j1 & ~1;
692 Если (j0 & 1)
694   Вызывает scalar_2radix2(out, in0, in1, in2, in3, j0, j0 + 1, perm)
695   Операция — ++j0
698 Цикл — for (UINTa j = j0; j < j1; j += 2)
700   Объявляет — __m128 a = _mm_load_ps((const F32 *) &in0[j]);
701   Объявляет — __m128 b = _mm_load_ps((const F32 *) &in2[j]);
702   Объявляет — __m128 c = _mm_load_ps((const F32 *) &in3[j]);
703   Объявляет — __m128 d = _mm_load_ps((const F32 *) &in1[j]);
704   Объявляет — F32 *o0 = (F32 *) (out + perm[j+0]);
705   Объявляет — F32 *o1 = (F32 *) (out + perm[j+1]);
707   Объявляет — __m128 E = _mm_add_ps(a, b);
708   Объявляет — __m128 F = _mm_sub_ps(a, b);
709   Объявляет — __m128 G = _mm_add_ps(c, d);
710   Объявляет — __m128 H = _mm_sub_ps(c, d);
712   Вызывает _mm_store_ps(o0 + 0, _mm_movelh_ps(E, F))
713   Вызывает _mm_store_ps(o1 + 0, _mm_movehl_ps(F, E))
714   Вызывает _mm_store_ps(o0 + 4, _mm_movelh_ps(G, H))
715   Вызывает _mm_store_ps(o1 + 4, _mm_movehl_ps(H, G))
718 Если (j1a != j1)
719   Вызывает scalar_2radix2(out, in0, in1, in2, in3, j1a, j1, perm)
```

<a id="sym-1185273"></a>

## sse_radix4

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 723 · function

```
void sse_radix4(rfft_complex out[],rfft_complex const in0[],rfft_complex const in1[],rfft_complex const in2[],rfft_complex const in3[],UINTa j0,UINTa j1,Index const * perm)
```

AST · строки 723–770

```
725 Если (j0 == j1)
726   Завершает вызов без значения
731 Объявляет — UINTa j1a = j1 & ~1;
732 Если (j0 & 1)
734   Вызывает scalar_radix4(out, in0, in1, in2, in3, j0, j0 + 1, perm)
735   Операция — ++j0
738 Объявляет — __m128 conjflip = _mm_setr_ps(0.0f, -0.0f, 0.0f, -0.0f);
740 Цикл — for (UINTa j = j0; j < j1a; j += 2)
742   Объявляет — __m128 a = _mm_load_ps((const F32 *) &in0[j]);
743   Объявляет — __m128 b = _mm_load_ps((const F32 *) &in2[j]);
744   Объявляет — __m128 c = _mm_load_ps((const F32 *) &in1[j]);
745   Объявляет — __m128 d = _mm_load_ps((const F32 *) &in3[j]);
746   Объявляет — F32 *o0 = &out[perm[j+0]].re;
747   Объявляет — F32 *o1 = &out[perm[j+1]].re;
749   Объявляет — __m128 A = _mm_add_ps(a, b);
750   Объявляет — __m128 B = _mm_sub_ps(a, b);
751   Объявляет — __m128 C = _mm_add_ps(c, d);
752   Объявляет — __m128 D = _mm_sub_ps(c, d);
755   Записывает в D значение _mm_xor_ps(_mm_shuffle_ps(D, D, 0xb1), conjflip)
757   Объявляет — __m128 E = _mm_add_ps(A, C);
758   Объявляет — __m128 F = _mm_add_ps(B, D);
759   Объявляет — __m128 G = _mm_sub_ps(A, C);
760   Объявляет — __m128 H = _mm_sub_ps(B, D);
762   Вызывает _mm_store_ps(o0 + 0, _mm_movelh_ps(E, F))
763   Вызывает _mm_store_ps(o1 + 0, _mm_movehl_ps(F, E))
764   Вызывает _mm_store_ps(o0 + 4, _mm_movelh_ps(G, H))
765   Вызывает _mm_store_ps(o1 + 4, _mm_movehl_ps(H, G))
768 Если (j1a != j1)
769   Вызывает scalar_radix4(out, in0, in1, in2, in3, j1a, j1, perm)
```

<a id="sym-1185274"></a>

## sse_dct_split

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 772 · function

```
void sse_dct_split(F32 out[],F32 const in[],UINTa N)
```

AST · строки 772–802

```
774 Ветка препроцессора — #ifdef WANT_TINY
775   Если (N < 8)
777     Вызывает scalar_dct_split(out, in, N)
778     Завершает вызов без значения
783 Объявляет — F32 *out0 = out;
784 Объявляет — F32 *out1 = out + N;
785 Объявляет — F32 const *inp = in;
786 Объявляет — F32 const *inp_end = in + N;
788 Тело цикла — do
790   Объявляет — __m128 v0 = _mm_load_ps(inp);
791   Объявляет — __m128 v1 = _mm_load_ps(inp + 4);
792   Объявляет — __m128 s0 = _mm_shuffle_ps(v0, v1, 0x88);
793   Объявляет — __m128 s1 = _mm_shuffle_ps(v1, v0, 0x77);
795   Вызывает _mm_store_ps(out0, s0)
796   Вызывает _mm_store_ps(out1 - 4, s1)
798   Обновляет inp операцией += с 8
799   Обновляет out0 операцией += с 4
800   Обновляет out1 операцией -= с 4
788 Условие продолжения — (inp != inp_end)
```

<a id="sym-1185275"></a>

## sse_dct_merge

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 804 · function

```
void sse_dct_merge(F32 out[],F32 const in[],UINTa N)
```

AST · строки 804–836

```
806 Ветка препроцессора — #ifdef WANT_TINY
807   Если (N < 8)
809     Вызывает scalar_dct_merge(out, in, N)
810     Завершает вызов без значения
815 Объявляет — F32 const *in0 = in;
816 Объявляет — F32 const *in1 = in + N;
817 Объявляет — F32 *outp = out;
818 Объявляет — F32 *outp_end = out + N;
820 Тело цикла — do
822   Объявляет — __m128 i0 = _mm_load_ps(in0);
823   Объявляет — __m128 i1 = _mm_load_ps(in1 - 4);
824   Объявляет — __m128 s1 = _mm_shuffle_ps(i1, i1, 0x1b);
826   Объявляет — __m128 o0 = _mm_unpacklo_ps(i0, s1);
827   Объявляет — __m128 o1 = _mm_unpackhi_ps(i0, s1);
829   Вызывает _mm_store_ps(outp, o0)
830   Вызывает _mm_store_ps(outp + 4, o1)
831   Обновляет outp операцией += с 8
832   Обновляет in0 операцией += с 4
833   Обновляет in1 операцией -= с 4
820 Условие продолжения — (outp != outp_end)
```

<a id="sym-1185276"></a>

## sse_dct_merge_s16

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 838 · function

```
void sse_dct_merge_s16(S16 out[],F32 scale,F32 const in[],UINTa N)
```

AST · строки 838–881

```
840 Ветка препроцессора — #ifdef WANT_TINY
841   Если (N < 8)
843     Вызывает scalar_dct_merge_s16(out, scale, in, N)
844     Завершает вызов без значения
849 Объявляет — F32 const *in0 = in;
850 Объявляет — F32 const *in1 = in + N;
851 Объявляет — S16 *outp = out;
852 Объявляет — S16 *outp_end = out + N;
854 Объявляет — __m128 scale128 = _mm_load1_ps( (float*)(&scale) );
856 Тело цикла — do
858   Объявляет — __m128 i0 = _mm_load_ps(in0);
859   Объявляет — __m128 i1 = _mm_load_ps(in1 - 4);
860   Объявляет — __m128 s1 = _mm_shuffle_ps(i1, i1, 0x1b);
862   Объявляет — __m128 o0 = _mm_unpacklo_ps(i0, s1);
863   Объявляет — __m128 o1 = _mm_unpackhi_ps(i0, s1);
865   Записывает в o0 значение _mm_mul_ps( o0, scale128 )
866   Записывает в o1 значение _mm_mul_ps( o1, scale128 )
869   Объявляет — __m128i io0 = _mm_cvtps_epi32( o0 );
870   Объявляет — __m128i io1 = _mm_cvtps_epi32( o1 );
872   Объявляет — __m128i p0 = _mm_packs_epi32( io0, io1 );
874   Вызывает _mm_store_si128((__m128i*)outp, p0)
876   Обновляет outp операцией += с 8
877   Обновляет in0 операцией += с 4
878   Обновляет in1 операцией -= с 4
856 Условие продолжения — (outp != outp_end)
```

<a id="sym-1185277"></a>

## sse_dct_merge_s16s

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 883 · function

```
void sse_dct_merge_s16s(S16 out[],S16 left[],F32 scale,F32 const in[],UINTa N)
```

AST · строки 883–933

```
885 Ветка препроцессора — #ifdef WANT_TINY
886   Если (N < 8)
888     Вызывает scalar_dct_merge_s16(out, scale, in, N)
889     Завершает вызов без значения
894 Объявляет — F32 const *in0 = in;
895 Объявляет — F32 const *in1 = in + N;
896 Объявляет — S16 *outp = out;
897 Объявляет — S16 *outp_end = out + (N*2);
899 Объявляет — __m128 scale128 = _mm_load1_ps( (float*)(&scale) );
901 Тело цикла — do
903   Объявляет — __m128 i0 = _mm_load_ps(in0);
904   Объявляет — __m128 i1 = _mm_load_ps(in1 - 4);
905   Объявляет — __m128 s1 = _mm_shuffle_ps(i1, i1, 0x1b);
907   Объявляет — __m128 o0 = _mm_unpacklo_ps(i0, s1);
908   Объявляет — __m128 o1 = _mm_unpackhi_ps(i0, s1);
910   Записывает в o0 значение _mm_mul_ps( o0, scale128 )
911   Записывает в o1 значение _mm_mul_ps( o1, scale128 )
914   Объявляет — __m128i io0 = _mm_cvtps_epi32( o0 );
915   Объявляет — __m128i io1 = _mm_cvtps_epi32( o1 );
917   Объявляет — __m128i p0 = _mm_packs_epi32( io0, io1 );
919   Записывает в io1 значение _mm_load_si128((__m128i*)left)
921   Записывает в io0 значение _mm_unpacklo_epi16( io1, p0 )
922   Записывает в io1 значение _mm_unpackhi_epi16( io1, p0 )
924   Вызывает _mm_store_si128((__m128i*)outp, io0)
925   Вызывает _mm_store_si128((__m128i*)(outp+8), io1)
927   Обновляет outp операцией += с 16
928   Обновляет left операцией += с 8
929   Обновляет in0 операцией += с 4
930   Обновляет in1 операцией -= с 4
901 Условие продолжения — (outp != outp_end)
```

<a id="sym-1185278"></a>

## sse_dct3_modulate

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 935 · function

```
void sse_dct3_modulate(F32 out[],F32 const in[],UINTa N,UINTa Nlast,rfft_complex const * twiddle)
```

AST · строки 935–967

```
937 Ветка препроцессора — #ifdef WANT_TINY
938   Если (N < 8)
940     Вызывает scalar_dct3_modulate(out, in, N, Nlast, twiddle)
941     Завершает вызов без значения
946 Вызывает FFTASSERT((Nlast % 4) == 0 && Nlast >= 4)
947 Вызывает scalar_dct3_modulate(out, in, N, 4, twiddle)
949 Цикл — for (UINTa k = 4; k < Nlast; k += 4)
951   Объявляет — __m128 Zr = _mm_load_ps(in + k);
952   Объявляет — __m128 rZi = _mm_loadu_ps(in + N - 3 - k);
953   Объявляет — __m128 Zi = _mm_shuffle_ps(rZi, rZi, 0x1b);
955   Объявляет — __m128 w0 = _mm_load_ps(&twiddle[k + 0].re);
956   Объявляет — __m128 w1 = _mm_load_ps(&twiddle[k + 2].re);
958   Объявляет — __m128 wr = _mm_shuffle_ps(w0, w1, 0x88);
959   Объявляет — __m128 wi = _mm_shuffle_ps(w0, w1, 0xdd);
961   Объявляет — __m128 re = _mm_sub_ps(_mm_mul_ps(wr, Zr), _mm_mul_ps(wi, Zi));
962   Объявляет — __m128 im = _mm_add_ps(_mm_mul_ps(wr, Zi), _mm_mul_ps(wi, Zr));
964   Вызывает _mm_store_ps(out + k*2 + 0, _mm_unpacklo_ps(re, im))
965   Вызывает _mm_store_ps(out + k*2 + 4, _mm_unpackhi_ps(re, im))
```

<a id="sym-1185279"></a>

## avx_cfpass

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1018 · function

```
void avx_cfpass(rfft_complex data[],PlanElement const * plan,UINTa Nover4)
```

AST · строки 1018–1090

```
1020 Объявляет — __m256 conjflip = _mm256_setr_ps(0.0f, -0.0f, 0.0f, -0.0f, 0.0f, -0.0f, 0.0f, -0.0f);
1021 Операция — --plan
1023 Тело цикла — do
1025   Операция — ++plan
1026   Объявляет — UINTa N1 = plan->Nloop;
1027   Объявляет — UINTa step = N1 * 2;
1028   Объявляет — F32 *out = (F32 *) (data + plan->offs);
1029   Объявляет — F32 *out_end = out + step;
1031   Объявляет — F32 const *twiddle = (F32 const *) (s_twiddles + N1);
1032   Если (N1 > 2)
1034     Тело цикла — do
1036       Объявляет — __m256 Zk = _mm256_load_ps(out + 2*step);
1037       Объявляет — __m256 Zpk = _mm256_load_ps(out + 3*step);
1038       Объявляет — __m256 w = _mm256_load_ps(twiddle);
1039       Объявляет — __m256 w_re = _mm256_moveldup_ps(w);
1040       Объявляет — __m256 w_im = _mm256_movehdup_ps(w);
1043       Записывает в Zk значение _mm256_addsub_ps(_mm256_mul_ps(Zk, w_re), _mm256_mul_ps(_mm256_shuffle_ps(Zk, Zk, 0xb1 /* yxwz */), w_im))
1044       Записывает в Zpk значение _mm256_addsub_ps(_mm256_mul_ps(_mm256_shuffle_ps(Zpk, Zpk, 0xb1), w_re), _mm256_mul_ps(Zpk, w_im))
1046       Объявляет — __m256 Zsum = _mm256_add_ps(_mm256_shuffle_ps(Zpk, Zpk, 0xb1), Zk);
1047       Объявляет — __m256 Zdif = _mm256_sub_ps(_mm256_shuffle_ps(Zk, Zk, 0xb1), Zpk);
1050       Объявляет — __m256 Uk0 = _mm256_load_ps(out + 0*step);
1051       Объявляет — __m256 Uk1 = _mm256_load_ps(out + 1*step);
1054       Вызывает _mm256_store_ps(out + 0*step, _mm256_add_ps(Uk0, Zsum))
1055       Вызывает _mm256_store_ps(out + 1*step, _mm256_add_ps(Uk1, _mm256_xor_ps(Zdif, conjflip)))
1056       Вызывает _mm256_store_ps(out + 2*step, _mm256_sub_ps(Uk0, Zsum))
1057       Вызывает _mm256_store_ps(out + 3*step, _mm256_addsub_ps(Uk1, Zdif))
1059       Обновляет out операцией += с 8
1060       Обновляет twiddle операцией += с 8
1034     Условие продолжения — (out < out_end)
1063   Иначе
1066     Объявляет — __m128 Zk = _mm_load_ps(out + 2*step);
1067     Объявляет — __m128 Zpk = _mm_load_ps(out + 3*step);
1068     Объявляет — __m128 w = _mm_load_ps(twiddle);
1069     Объявляет — __m128 w_re = _mm_moveldup_ps(w);
1070     Объявляет — __m128 w_im = _mm_movehdup_ps(w);
1073     Записывает в Zk значение _mm_addsub_ps(_mm_mul_ps(Zk, w_re), _mm_mul_ps(_mm_shuffle_ps(Zk, Zk, 0xb1 /* yxwz */), w_im))
1074     Записывает в Zpk значение _mm_addsub_ps(_mm_mul_ps(_mm_shuffle_ps(Zpk, Zpk, 0xb1), w_re), _mm_mul_ps(Zpk, w_im))
1076     Объявляет — __m128 Zsum = _mm_add_ps(_mm_shuffle_ps(Zpk, Zpk, 0xb1), Zk);
1077     Объявляет — __m128 Zdif = _mm_sub_ps(_mm_shuffle_ps(Zk, Zk, 0xb1), Zpk);
1080     Объявляет — __m128 Uk0 = _mm_load_ps(out + 0*step);
1081     Объявляет — __m128 Uk1 = _mm_load_ps(out + 1*step);
1084     Вызывает _mm_store_ps(out + 0*step, _mm_add_ps(Uk0, Zsum))
1085     Вызывает _mm_store_ps(out + 1*step, _mm_add_ps(Uk1, _mm_xor_ps(Zdif, _mm256_extractf128_ps(conjflip, 0))))
1086     Вызывает _mm_store_ps(out + 2*step, _mm_sub_ps(Uk0, Zsum))
1087     Вызывает _mm_store_ps(out + 3*step, _mm_addsub_ps(Uk1, Zdif))
1023 Условие продолжения — (plan->Nloop < Nover4)
```

<a id="sym-1185280"></a>

## avx_cipass

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1098 · function

```
void avx_cipass(rfft_complex data[],PlanElement const * plan,UINTa Nover4)
```

AST · строки 1098–1169

```
1100 Объявляет — __m256 conjflip = _mm256_setr_ps(0.0f, -0.0f, 0.0f, -0.0f, 0.0f, -0.0f, 0.0f, -0.0f);
1101 Операция — --plan
1103 Тело цикла — do
1105   Операция — ++plan
1106   Объявляет — UINTa N1 = plan->Nloop;
1107   Объявляет — UINTa step = N1 * 2;
1108   Объявляет — F32 *out = (F32 *) (data + plan->offs);
1109   Объявляет — F32 *out_end = out + step;
1111   Объявляет — F32 const *twiddle = (F32 const *) (s_twiddles + N1);
1112   Если (N1 > 2)
1114     Тело цикла — do
1116       Объявляет — __m256 Zk = _mm256_load_ps(out + 2*step);
1117       Объявляет — __m256 Zpk = _mm256_load_ps(out + 3*step);
1118       Объявляет — __m256 w = _mm256_load_ps(twiddle);
1119       Объявляет — __m256 w_re = _mm256_moveldup_ps(w);
1120       Объявляет — __m256 w_im = _mm256_movehdup_ps(w);
1123       Записывает в Zpk значение _mm256_addsub_ps(_mm256_mul_ps(Zpk, w_re), _mm256_mul_ps(_mm256_shuffle_ps(Zpk, Zpk, 0xb1), w_im))
1124       Записывает в Zk значение _mm256_addsub_ps(_mm256_mul_ps(_mm256_shuffle_ps(Zk, Zk, 0xb1), w_re), _mm256_mul_ps(Zk, w_im))
1126       Объявляет — __m256 Zsum = _mm256_add_ps(_mm256_shuffle_ps(Zk, Zk, 0xb1), Zpk);
1127       Объявляет — __m256 Zdif = _mm256_sub_ps(_mm256_shuffle_ps(Zpk, Zpk, 0xb1), Zk);
1130       Объявляет — __m256 Uk0 = _mm256_load_ps(out + 0*step);
1131       Объявляет — __m256 Uk1 = _mm256_load_ps(out + 1*step);
1134       Вызывает _mm256_store_ps(out + 0*step, _mm256_add_ps(Uk0, Zsum))
1135       Вызывает _mm256_store_ps(out + 1*step, _mm256_add_ps(Uk1, _mm256_xor_ps(Zdif, conjflip)))
1136       Вызывает _mm256_store_ps(out + 2*step, _mm256_sub_ps(Uk0, Zsum))
1137       Вызывает _mm256_store_ps(out + 3*step, _mm256_addsub_ps(Uk1, Zdif))
1139       Обновляет out операцией += с 8
1140       Обновляет twiddle операцией += с 8
1114     Условие продолжения — (out < out_end)
1143   Иначе
1145     Объявляет — __m128 Zk = _mm_load_ps(out + 2*step);
1146     Объявляет — __m128 Zpk = _mm_load_ps(out + 3*step);
1147     Объявляет — __m128 w = _mm_load_ps(twiddle);
1148     Объявляет — __m128 w_re = _mm_moveldup_ps(w);
1149     Объявляет — __m128 w_im = _mm_movehdup_ps(w);
1152     Записывает в Zpk значение _mm_addsub_ps(_mm_mul_ps(Zpk, w_re), _mm_mul_ps(_mm_shuffle_ps(Zpk, Zpk, 0xb1), w_im))
1153     Записывает в Zk значение _mm_addsub_ps(_mm_mul_ps(_mm_shuffle_ps(Zk, Zk, 0xb1), w_re), _mm_mul_ps(Zk, w_im))
1155     Объявляет — __m128 Zsum = _mm_add_ps(_mm_shuffle_ps(Zk, Zk, 0xb1), Zpk);
1156     Объявляет — __m128 Zdif = _mm_sub_ps(_mm_shuffle_ps(Zpk, Zpk, 0xb1), Zk);
1159     Объявляет — __m128 Uk0 = _mm_load_ps(out + 0*step);
1160     Объявляет — __m128 Uk1 = _mm_load_ps(out + 1*step);
1163     Вызывает _mm_store_ps(out + 0*step, _mm_add_ps(Uk0, Zsum))
1164     Вызывает _mm_store_ps(out + 1*step, _mm_add_ps(Uk1, _mm_xor_ps(Zdif, _mm256_extractf128_ps(conjflip, 0))))
1165     Вызывает _mm_store_ps(out + 2*step, _mm_sub_ps(Uk0, Zsum))
1166     Вызывает _mm_store_ps(out + 3*step, _mm_addsub_ps(Uk1, Zdif))
1103 Условие продолжения — (plan->Nloop < Nover4)
```

<a id="sym-1185281"></a>

## __cpuid

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1196 · function

```
void __cpuid(int * info,int which)
```

AST · строки 1196–1229

```
1198 Объявляет — void *saved=0;
1202 Ветка препроцессора — #ifdef __RAD64__
1203   Операция — __asm__ __volatile__ ( "movq %%rbx, %5\n" "cpuid\n" "movl %%ebx, %1\n" "movq %5, %%rbx" : "=a" (info[0]), "=r" (info[1]), "=c" (info[2]), "=d" (info[3]) : "a" (which), "m" (saved) : "cc")
1215   Ветка препроцессора — #else
1216     Операция — __asm__ __volatile__ ( "movl %%ebx, %5\n" "cpuid\n" "movl %%ebx, %1\n" "movl %5, %%ebx" : "=a" (info[0]), "=r" (info[1]), "=c" (info[2]), "=d" (info[3]) : "a"(which), "m" (saved) : "cc")
```

<a id="sym-1185282"></a>

## x86_select_kernels

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1233 · function

```
KernelSet const * x86_select_kernels()
```

AST · строки 1233–1266

```
1235 Ветка препроцессора — #if defined(__RADCONSOLE__)
1236   Возвращает &s_kernel_avx
1237   Ветка препроцессора — #else
1239     Объявляет — int info[4];
1240     Вызывает __cpuid(info, 1)
1242     Ветка препроцессора — #ifdef RADFFT_AVX
1243       Если (info[2] & (1u << 28))
1244         Возвращает &s_kernel_avx
1247     Ветка препроцессора — #if defined(RAD_GUARANTEED_SSE3)
1248       Возвращает &s_kernel_sse3
1249       Ветка препроцессора — #else
1251         Ветка препроцессора — #ifdef RAD_USES_SSE3
1252           Если (info[2] & (1u << 0))
1253             Возвращает &s_kernel_sse3
1256         Ветка препроцессора — #ifdef INC_BINK2
1257           Возвращает &s_kernel_sse
1258           Ветка препроцессора — #else
1259             Если (info[3] & (1u << 25))
1260               Возвращает &s_kernel_sse
1262             Возвращает &s_kernel_scalar
```

<a id="sym-1185283"></a>

## neon_reverse

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1280 · function

```
float32x4_t neon_reverse(float32x4_t v)
```

AST · строки 1280–1286

```
1284 Записывает в v значение vcombine_f32(vget_high_f32(v), vget_low_f32(v))
1285 Возвращает vrev64q_f32(v)
```

<a id="sym-1185284"></a>

## neon_rfpost

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1289 · function

```
void neon_rfpost(rfft_complex out[],UINTa kEnd,UINTa N4)
```

AST · строки 1289–1337

```
1291 Если (N4 < 4)
1293   Вызывает scalar_rfpost(out, N4, N4)
1294   Завершает вызов без значения
1298 Вызывает scalar_rfpost(out, 4, N4)
1300 Объявляет — F32 const *twiddle = (F32 const *) (s_twiddles + (N4 + 4));
1301 Объявляет — F32 *out0 = (F32 *) (out + 4);
1302 Объявляет — F32 *out1 = (F32 *) (out + (N4 * 2) - 7);
1303 Объявляет — F32 *out0_end = (F32 *) (out + kEnd);
1305 Цикл с условием — while (out0 < out0_end)
1307   Объявляет — float32x4x2_t w = vld2q_f32(twiddle);
1308   Объявляет — float32x4x2_t i0 = vld2q_f32(out0);
1309   Объявляет — float32x4x2_t i1 = vld2q_f32(out1);
1312   Записывает в i1.val[0] значение neon_reverse(i1.val[0])
1313   Записывает в i1.val[1] значение neon_reverse(i1.val[1])
1315   Объявляет — float32x4_t dr = vmulq_n_f32(vsubq_f32(i1.val[0], i0.val[0]), 0.5f);
1316   Объявляет — float32x4_t di = vmulq_n_f32(vaddq_f32(i1.val[1], i0.val[1]), 0.5f);
1317   Объявляет — float32x4_t evr = vaddq_f32(i0.val[0], dr);
1318   Объявляет — float32x4_t evi = vsubq_f32(i0.val[1], di);
1319   Объявляет — float32x4_t odr = vaddq_f32(vmulq_f32(w.val[0], di), vmulq_f32(w.val[1], dr));
1320   Объявляет — float32x4_t odi = vsubq_f32(vmulq_f32(w.val[0], dr), vmulq_f32(w.val[1], di));
1322   Объявляет — float32x4x2_t o0, o1;
1323   Записывает в o0.val[0] значение vaddq_f32(evr, odr)
1324   Записывает в o0.val[1] значение vaddq_f32(evi, odi)
1325   Записывает в o1.val[0] значение vsubq_f32(evr, odr)
1326   Записывает в o1.val[1] значение vsubq_f32(odi, evi)
1328   Записывает в o1.val[0] значение neon_reverse(o1.val[0])
1329   Записывает в o1.val[1] значение neon_reverse(o1.val[1])
1330   Вызывает vst2q_f32(out0, o0)
1331   Вызывает vst2q_f32(out1, o1)
1333   Обновляет out0 операцией += с 8
1334   Обновляет out1 операцией -= с 8
1335   Обновляет twiddle операцией += с 8
```

<a id="sym-1185285"></a>

## neon_ripre

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1340 · function

```
void neon_ripre(rfft_complex out[],UINTa kEnd,UINTa N4)
```

AST · строки 1340–1388

```
1342 Если (N4 < 4)
1344   Вызывает scalar_ripre(out, N4, N4)
1345   Завершает вызов без значения
1349 Вызывает scalar_ripre(out, 4, N4)
1351 Объявляет — F32 const *twiddle = (F32 const *) (s_twiddles + (N4 + 4));
1352 Объявляет — F32 *out0 = (F32 *) (out + 4);
1353 Объявляет — F32 *out1 = (F32 *) (out + (N4 * 2) - 7);
1354 Объявляет — F32 *out0_end = (F32 *) (out + kEnd);
1356 Цикл с условием — while (out0 < out0_end)
1358   Объявляет — float32x4x2_t w = vld2q_f32(twiddle);
1359   Объявляет — float32x4x2_t i0 = vld2q_f32(out0);
1360   Объявляет — float32x4x2_t i1 = vld2q_f32(out1);
1363   Записывает в i1.val[0] значение neon_reverse(i1.val[0])
1364   Записывает в i1.val[1] значение neon_reverse(i1.val[1])
1366   Объявляет — float32x4_t dr = vmulq_n_f32(vsubq_f32(i0.val[0], i1.val[0]), 0.5f);
1367   Объявляет — float32x4_t di = vmulq_n_f32(vaddq_f32(i0.val[1], i1.val[1]), 0.5f);
1368   Объявляет — float32x4_t evr = vsubq_f32(i0.val[0], dr);
1369   Объявляет — float32x4_t evi = vsubq_f32(i0.val[1], di);
1370   Объявляет — float32x4_t odr = vaddq_f32(vmulq_f32(w.val[0], di), vmulq_f32(w.val[1], dr));
1371   Объявляет — float32x4_t odi = vsubq_f32(vmulq_f32(w.val[0], dr), vmulq_f32(w.val[1], di));
1373   Объявляет — float32x4x2_t o0, o1;
1374   Записывает в o0.val[0] значение vsubq_f32(evr, odr)
1375   Записывает в o0.val[1] значение vaddq_f32(evi, odi)
1376   Записывает в o1.val[0] значение vaddq_f32(evr, odr)
1377   Записывает в o1.val[1] значение vsubq_f32(odi, evi)
1379   Записывает в o1.val[0] значение neon_reverse(o1.val[0])
1380   Записывает в o1.val[1] значение neon_reverse(o1.val[1])
1381   Вызывает vst2q_f32(out0, o0)
1382   Вызывает vst2q_f32(out1, o1)
1384   Обновляет out0 операцией += с 8
1385   Обновляет out1 операцией -= с 8
1386   Обновляет twiddle операцией += с 8
```

<a id="sym-1185286"></a>

## neon_cfpass

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1391 · function

```
void neon_cfpass(rfft_complex data[],PlanElement const * plan,UINTa Nover4)
```

AST · строки 1391–1488

```
1393 Объявляет — UINTa N1;
1395 Тело цикла — do
1397   Записывает в N1 значение plan->Nloop
1398   Объявляет — UINTa counter = N1/2;
1399   Объявляет — float *out0 = (float *) (data + plan->offs);
1400   Объявляет — float *out1 = out0 + 2*N1;
1401   Объявляет — float *out2 = out0 + 4*N1;
1402   Объявляет — float *out3 = out0 + 6*N1;
1403   Объявляет — float const *twiddle = (float const *) (s_twiddles + N1);
1404   Операция — ++plan
1406   Если (counter > 1)
1408     Тело цикла — do
1411       Объявляет — float32x4x2_t w = vld2q_f32(twiddle);
1412       Объявляет — float32x4x2_t x2 = vld2q_f32(out2);
1413       Объявляет — float32x4x2_t x3 = vld2q_f32(out3);
1416       Объявляет — float32x4_t Zkr = vsubq_f32(vmulq_f32(w.val[0], x2.val[0]), vmulq_f32(w.val[1], x2.val[1]));
1417       Объявляет — float32x4_t Zki = vaddq_f32(vmulq_f32(w.val[0], x2.val[1]), vmulq_f32(w.val[1], x2.val[0]));
1418       Объявляет — float32x4_t Zpkr = vaddq_f32(vmulq_f32(w.val[0], x3.val[0]), vmulq_f32(w.val[1], x3.val[1]));
1419       Объявляет — float32x4_t Zpki = vsubq_f32(vmulq_f32(w.val[0], x3.val[1]), vmulq_f32(w.val[1], x3.val[0]));
1421       Объявляет — float32x4_t Zsumr = vaddq_f32(Zkr, Zpkr);
1422       Объявляет — float32x4_t Zsumi = vaddq_f32(Zki, Zpki);
1423       Объявляет — float32x4_t Zdifr = vsubq_f32(Zki, Zpki);
1424       Объявляет — float32x4_t Zdifi = vsubq_f32(Zpkr, Zkr);
1426       Объявляет — float32x4x2_t x0 = vld2q_f32(out0);
1427       Объявляет — float32x4x2_t x1 = vld2q_f32(out1);
1429       Записывает в x2.val[0] значение vsubq_f32(x0.val[0], Zsumr)
1430       Записывает в x2.val[1] значение vsubq_f32(x0.val[1], Zsumi)
1431       Записывает в x0.val[0] значение vaddq_f32(x0.val[0], Zsumr)
1432       Записывает в x0.val[1] значение vaddq_f32(x0.val[1], Zsumi)
1433       Записывает в x3.val[0] значение vsubq_f32(x1.val[0], Zdifr)
1434       Записывает в x3.val[1] значение vsubq_f32(x1.val[1], Zdifi)
1435       Записывает в x1.val[0] значение vaddq_f32(x1.val[0], Zdifr)
1436       Записывает в x1.val[1] значение vaddq_f32(x1.val[1], Zdifi)
1439       Вызывает vst2q_f32(out0, x0)
1440       Вызывает vst2q_f32(out1, x1)
1441       Вызывает vst2q_f32(out2, x2)
1442       Вызывает vst2q_f32(out3, x3)
1444       Обновляет out0 операцией += с 8
1445       Обновляет out1 операцией += с 8
1446       Обновляет out2 операцией += с 8
1447       Обновляет out3 операцией += с 8
1448       Обновляет twiddle операцией += с 8
1408     Условие продолжения — (counter -= 2)
1451   Иначе
1454     Объявляет — float32x2x2_t w = vld2_f32(twiddle);
1455     Объявляет — float32x2x2_t x2 = vld2_f32(out2);
1456     Объявляет — float32x2x2_t x3 = vld2_f32(out3);
1459     Объявляет — float32x2_t Zkr = vsub_f32(vmul_f32(w.val[0], x2.val[0]), vmul_f32(w.val[1], x2.val[1]));
1460     Объявляет — float32x2_t Zki = vadd_f32(vmul_f32(w.val[0], x2.val[1]), vmul_f32(w.val[1], x2.val[0]));
1461     Объявляет — float32x2_t Zpkr = vadd_f32(vmul_f32(w.val[0], x3.val[0]), vmul_f32(w.val[1], x3.val[1]));
1462     Объявляет — float32x2_t Zpki = vsub_f32(vmul_f32(w.val[0], x3.val[1]), vmul_f32(w.val[1], x3.val[0]));
1464     Объявляет — float32x2_t Zsumr = vadd_f32(Zkr, Zpkr);
1465     Объявляет — float32x2_t Zsumi = vadd_f32(Zki, Zpki);
1466     Объявляет — float32x2_t Zdifr = vsub_f32(Zki, Zpki);
1467     Объявляет — float32x2_t Zdifi = vsub_f32(Zpkr, Zkr);
1469     Объявляет — float32x2x2_t x0 = vld2_f32(out0);
1470     Объявляет — float32x2x2_t x1 = vld2_f32(out1);
1472     Записывает в x2.val[0] значение vsub_f32(x0.val[0], Zsumr)
1473     Записывает в x2.val[1] значение vsub_f32(x0.val[1], Zsumi)
1474     Записывает в x0.val[0] значение vadd_f32(x0.val[0], Zsumr)
1475     Записывает в x0.val[1] значение vadd_f32(x0.val[1], Zsumi)
1476     Записывает в x3.val[0] значение vsub_f32(x1.val[0], Zdifr)
1477     Записывает в x3.val[1] значение vsub_f32(x1.val[1], Zdifi)
1478     Записывает в x1.val[0] значение vadd_f32(x1.val[0], Zdifr)
1479     Записывает в x1.val[1] значение vadd_f32(x1.val[1], Zdifi)
1482     Вызывает vst2_f32(out0, x0)
1483     Вызывает vst2_f32(out1, x1)
1484     Вызывает vst2_f32(out2, x2)
1485     Вызывает vst2_f32(out3, x3)
1395 Условие продолжения — (N1 < Nover4)
```

<a id="sym-1185287"></a>

## neon_cipass

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1491 · function

```
void neon_cipass(rfft_complex data[],PlanElement const * plan,UINTa Nover4)
```

AST · строки 1491–1588

```
1493 Объявляет — UINTa N1;
1495 Тело цикла — do
1497   Записывает в N1 значение plan->Nloop
1498   Объявляет — UINTa counter = N1 / 2;
1499   Объявляет — float *out0 = (float *) (data + plan->offs);
1500   Объявляет — float *out1 = out0 + 2*N1;
1501   Объявляет — float *out2 = out0 + 4*N1;
1502   Объявляет — float *out3 = out0 + 6*N1;
1503   Объявляет — float const *twiddle = (float const *) (s_twiddles + N1);
1504   Операция — ++plan
1506   Если (counter > 1)
1508     Тело цикла — do
1511       Объявляет — float32x4x2_t w = vld2q_f32(twiddle);
1512       Объявляет — float32x4x2_t x2 = vld2q_f32(out2);
1513       Объявляет — float32x4x2_t x3 = vld2q_f32(out3);
1516       Объявляет — float32x4_t Zkr = vaddq_f32(vmulq_f32(w.val[0], x2.val[0]), vmulq_f32(w.val[1], x2.val[1]));
1517       Объявляет — float32x4_t Zpkr = vsubq_f32(vmulq_f32(w.val[0], x3.val[0]), vmulq_f32(w.val[1], x3.val[1]));
1518       Объявляет — float32x4_t Zki = vsubq_f32(vmulq_f32(w.val[0], x2.val[1]), vmulq_f32(w.val[1], x2.val[0]));
1519       Объявляет — float32x4_t Zpki = vaddq_f32(vmulq_f32(w.val[0], x3.val[1]), vmulq_f32(w.val[1], x3.val[0]));
1521       Объявляет — float32x4_t Zsumr = vaddq_f32(Zkr, Zpkr);
1522       Объявляет — float32x4_t Zdifi = vsubq_f32(Zkr, Zpkr);
1523       Объявляет — float32x4_t Zsumi = vaddq_f32(Zki, Zpki);
1524       Объявляет — float32x4_t Zdifr = vsubq_f32(Zpki, Zki);
1526       Объявляет — float32x4x2_t x0 = vld2q_f32(out0);
1527       Объявляет — float32x4x2_t x1 = vld2q_f32(out1);
1529       Записывает в x2.val[0] значение vsubq_f32(x0.val[0], Zsumr)
1530       Записывает в x0.val[0] значение vaddq_f32(x0.val[0], Zsumr)
1531       Записывает в x3.val[1] значение vsubq_f32(x1.val[1], Zdifi)
1532       Записывает в x1.val[1] значение vaddq_f32(x1.val[1], Zdifi)
1533       Записывает в x2.val[1] значение vsubq_f32(x0.val[1], Zsumi)
1534       Записывает в x0.val[1] значение vaddq_f32(x0.val[1], Zsumi)
1535       Записывает в x3.val[0] значение vsubq_f32(x1.val[0], Zdifr)
1536       Записывает в x1.val[0] значение vaddq_f32(x1.val[0], Zdifr)
1539       Вызывает vst2q_f32(out2, x2)
1540       Вызывает vst2q_f32(out0, x0)
1541       Вызывает vst2q_f32(out3, x3)
1542       Вызывает vst2q_f32(out1, x1)
1544       Обновляет out0 операцией += с 8
1545       Обновляет out1 операцией += с 8
1546       Обновляет out2 операцией += с 8
1547       Обновляет out3 операцией += с 8
1548       Обновляет twiddle операцией += с 8
1508     Условие продолжения — (counter -= 2)
1551   Иначе
1554     Объявляет — float32x2x2_t w = vld2_f32(twiddle);
1555     Объявляет — float32x2x2_t x2 = vld2_f32(out2);
1556     Объявляет — float32x2x2_t x3 = vld2_f32(out3);
1559     Объявляет — float32x2_t Zkr = vadd_f32(vmul_f32(w.val[0], x2.val[0]), vmul_f32(w.val[1], x2.val[1]));
1560     Объявляет — float32x2_t Zpkr = vsub_f32(vmul_f32(w.val[0], x3.val[0]), vmul_f32(w.val[1], x3.val[1]));
1561     Объявляет — float32x2_t Zki = vsub_f32(vmul_f32(w.val[0], x2.val[1]), vmul_f32(w.val[1], x2.val[0]));
1562     Объявляет — float32x2_t Zpki = vadd_f32(vmul_f32(w.val[0], x3.val[1]), vmul_f32(w.val[1], x3.val[0]));
1564     Объявляет — float32x2_t Zsumr = vadd_f32(Zkr, Zpkr);
1565     Объявляет — float32x2_t Zdifi = vsub_f32(Zkr, Zpkr);
1566     Объявляет — float32x2_t Zsumi = vadd_f32(Zki, Zpki);
1567     Объявляет — float32x2_t Zdifr = vsub_f32(Zpki, Zki);
1569     Объявляет — float32x2x2_t x0 = vld2_f32(out0);
1570     Объявляет — float32x2x2_t x1 = vld2_f32(out1);
1572     Записывает в x2.val[0] значение vsub_f32(x0.val[0], Zsumr)
1573     Записывает в x0.val[0] значение vadd_f32(x0.val[0], Zsumr)
1574     Записывает в x3.val[1] значение vsub_f32(x1.val[1], Zdifi)
1575     Записывает в x1.val[1] значение vadd_f32(x1.val[1], Zdifi)
1576     Записывает в x2.val[1] значение vsub_f32(x0.val[1], Zsumi)
1577     Записывает в x0.val[1] значение vadd_f32(x0.val[1], Zsumi)
1578     Записывает в x3.val[0] значение vsub_f32(x1.val[0], Zdifr)
1579     Записывает в x1.val[0] значение vadd_f32(x1.val[0], Zdifr)
1582     Вызывает vst2_f32(out2, x2)
1583     Вызывает vst2_f32(out0, x0)
1584     Вызывает vst2_f32(out3, x3)
1585     Вызывает vst2_f32(out1, x1)
1495 Условие продолжения — (N1 < Nover4)
```

<a id="sym-1185288"></a>

## neon_2radix2

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1591 · function

```
void neon_2radix2(rfft_complex out[],rfft_complex const in0[],rfft_complex const in1[],rfft_complex const in2[],rfft_complex const in3[],UINTa j0,UINTa j1,Index const * perm)
```

AST · строки 1591–1633

```
1593 Если (j0 == j1)
1594   Завершает вызов без значения
1599 Объявляет — UINTa j1a = j1 & ~1;
1600 Если (j0 & 1)
1602   Вызывает scalar_2radix2(out, in0, in1, in2, in3, j0, j0 + 1, perm)
1603   Операция — ++j0
1606 Цикл — for (UINTa j = j0; j < j1a; j += 2)
1608   Объявляет — float32x4_t a = vld1q_f32(&in0[j].re);
1609   Объявляет — float32x4_t b = vld1q_f32(&in2[j].re);
1610   Объявляет — float32x4_t c = vld1q_f32(&in3[j].re);
1611   Объявляет — float32x4_t d = vld1q_f32(&in1[j].re);
1612   Объявляет — F32 *o0 = &out[perm[j+0]].re;
1613   Объявляет — F32 *o1 = &out[perm[j+1]].re;
1615   Объявляет — float32x4_t E = vaddq_f32(a, b);
1616   Объявляет — float32x4_t F = vsubq_f32(a, b);
1617   Объявляет — float32x4_t G = vaddq_f32(c, d);
1618   Объявляет — float32x4_t H = vsubq_f32(c, d);
1621   Вызывает vst1_f32(o0 + 0, vget_low_f32(E))
1622   Вызывает vst1_f32(o0 + 2, vget_low_f32(F))
1623   Вызывает vst1_f32(o0 + 4, vget_low_f32(G))
1624   Вызывает vst1_f32(o0 + 6, vget_low_f32(H))
1625   Вызывает vst1_f32(o1 + 0, vget_high_f32(E))
1626   Вызывает vst1_f32(o1 + 2, vget_high_f32(F))
1627   Вызывает vst1_f32(o1 + 4, vget_high_f32(G))
1628   Вызывает vst1_f32(o1 + 6, vget_high_f32(H))
1631 Если (j1a != j1)
1632   Вызывает scalar_2radix2(out, in0, in1, in2, in3, j1a, j1, perm)
```

<a id="sym-1185289"></a>

## neon_radix4

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1636 · function

```
void neon_radix4(rfft_complex out[],rfft_complex const in0[],rfft_complex const in1[],rfft_complex const in2[],rfft_complex const in3[],UINTa j0,UINTa j1,Index const * perm)
```

AST · строки 1636–1691

```
1638 Если (j0 == j1)
1639   Завершает вызов без значения
1644 Объявляет — UINTa j1a = j1 & ~1;
1645 Если (j0 & 1)
1647   Вызывает scalar_radix4(out, in0, in1, in2, in3, j0, j0 + 1, perm)
1648   Операция — ++j0
1653 Объявляет — U32 conjflip_c[4] = { 0, 0x80000000u, 0, 0x80000000u };
1654 Объявляет — uint32x4_t conjflip = vld1q_u32(conjflip_c);
1656 Цикл — for (UINTa j = j0; j < j1a; j += 2)
1658   Объявляет — float32x4_t a = vld1q_f32(&in0[j].re);
1659   Объявляет — float32x4_t b = vld1q_f32(&in2[j].re);
1660   Объявляет — float32x4_t c = vld1q_f32(&in1[j].re);
1661   Объявляет — float32x4_t d = vld1q_f32(&in3[j].re);
1662   Объявляет — F32 *o0 = &out[perm[j+0]].re;
1663   Объявляет — F32 *o1 = &out[perm[j+1]].re;
1665   Объявляет — float32x4_t A = vaddq_f32(a, b);
1666   Объявляет — float32x4_t B = vsubq_f32(a, b);
1667   Объявляет — float32x4_t C = vaddq_f32(c, d);
1668   Объявляет — float32x4_t D = vsubq_f32(c, d);
1671   Записывает в D значение vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(vrev64q_f32(D)), conjflip))
1673   Объявляет — float32x4_t E = vaddq_f32(A, C);
1674   Объявляет — float32x4_t F = vaddq_f32(B, D);
1675   Объявляет — float32x4_t G = vsubq_f32(A, C);
1676   Объявляет — float32x4_t H = vsubq_f32(B, D);
1679   Вызывает vst1_f32(o0 + 0, vget_low_f32(E))
1680   Вызывает vst1_f32(o0 + 2, vget_low_f32(F))
1681   Вызывает vst1_f32(o0 + 4, vget_low_f32(G))
1682   Вызывает vst1_f32(o0 + 6, vget_low_f32(H))
1683   Вызывает vst1_f32(o1 + 0, vget_high_f32(E))
1684   Вызывает vst1_f32(o1 + 2, vget_high_f32(F))
1685   Вызывает vst1_f32(o1 + 4, vget_high_f32(G))
1686   Вызывает vst1_f32(o1 + 6, vget_high_f32(H))
1689 Если (j1a != j1)
1690   Вызывает scalar_radix4(out, in0, in1, in2, in3, j1a, j1, perm)
```

<a id="sym-1185290"></a>

## neon_dct_split

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1693 · function

```
void neon_dct_split(F32 out[],F32 const in[],UINTa N)
```

AST · строки 1693–1722

```
1695 Ветка препроцессора — #ifdef WANT_TINY
1696   Если (N < 16)
1698     Вызывает scalar_dct_split(out, in, N)
1699     Завершает вызов без значения
1704 Объявляет — F32 *out0 = out;
1705 Объявляет — F32 *out1 = out + N;
1706 Объявляет — F32 const *inp = in;
1708 Тело цикла — do
1710   Объявляет — float32x4x2_t v0 = vld2q_f32(inp);
1711   Объявляет — float32x4x2_t v1 = vld2q_f32(inp + 8);
1713   Вызывает vst1q_f32(out0, v0.val[0])
1714   Вызывает vst1q_f32(out0 + 4, v1.val[0])
1715   Вызывает vst1q_f32(out1 - 4, neon_reverse(v0.val[1]))
1716   Вызывает vst1q_f32(out1 - 8, neon_reverse(v1.val[1]))
1718   Обновляет inp операцией += с 16
1719   Обновляет out0 операцией += с 8
1720   Обновляет out1 операцией -= с 8
1708 Условие продолжения — (N -= 16)
```

<a id="sym-1185291"></a>

## neon_dct_merge

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1724 · function

```
void neon_dct_merge(F32 out[],F32 const in[],UINTa N)
```

AST · строки 1724–1755

```
1726 Ветка препроцессора — #ifdef WANT_TINY
1727   Если (N < 16)
1729     Вызывает scalar_dct_merge(out, in, N)
1730     Завершает вызов без значения
1735 Объявляет — F32 const *in0 = in;
1736 Объявляет — F32 const *in1 = in + N;
1737 Объявляет — F32 *outp = out;
1739 Тело цикла — do
1741   Объявляет — float32x4x2_t v0, v1;
1742   Записывает в v0.val[0] значение vld1q_f32(in0)
1743   Записывает в v0.val[1] значение neon_reverse(vld1q_f32(in1 - 4))
1744   Записывает в v1.val[0] значение vld1q_f32(in0 + 4)
1745   Записывает в v1.val[1] значение neon_reverse(vld1q_f32(in1 - 8))
1747   Вызывает vst2q_f32(outp, v0)
1748   Вызывает vst2q_f32(outp + 8, v1)
1750   Обновляет outp операцией += с 16
1751   Обновляет in0 операцией += с 8
1752   Обновляет in1 операцией -= с 8
1739 Условие продолжения — (N -= 16)
```

<a id="sym-1185292"></a>

## neon_dct_merge_s16

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1758 · function

```
void neon_dct_merge_s16(S16 out[],F32 scale,F32 const in[],UINTa N)
```

AST · строки 1758–1810

```
1760 Ветка препроцессора — #ifdef WANT_TINY
1761   Если (N < 16)
1763     Вызывает scalar_dct_merge_s16(out, scale, in, N)
1764     Завершает вызов без значения
1769 Объявляет — F32 const *in0 = in;
1770 Объявляет — F32 const *in1 = in + N;
1771 Объявляет — S16 *outp = out;
1773 Объявляет — float32x4_t scale128 = vmovq_n_f32( scale );
1775 Тело цикла — do
1777   Объявляет — float32x4x2_t v0, v1;
1778   Объявляет — int32x4x2_t i0, i1;
1779   Объявляет — int16x8x2_t is16;
1781   Записывает в v0.val[0] значение vld1q_f32(in0)
1782   Записывает в v0.val[1] значение vld1q_f32(in0 + 4)
1783   Записывает в v1.val[0] значение neon_reverse(vld1q_f32(in1 - 4))
1784   Записывает в v1.val[1] значение neon_reverse(vld1q_f32(in1 - 8))
1787   Записывает в v0.val[0] значение vmulq_f32( v0.val[0], scale128 )
1788   Записывает в v0.val[1] значение vmulq_f32( v0.val[1], scale128 )
1789   Записывает в v1.val[0] значение vmulq_f32( v1.val[0], scale128 )
1790   Записывает в v1.val[1] значение vmulq_f32( v1.val[1], scale128 )
1793   Записывает в i0.val[0] значение vcvtq_s32_f32( v0.val[0] )
1794   Записывает в i0.val[1] значение vcvtq_s32_f32( v0.val[1] )
1795   Записывает в i1.val[0] значение vcvtq_s32_f32( v1.val[0] )
1796   Записывает в i1.val[1] значение vcvtq_s32_f32( v1.val[1] )
1799   Записывает в is16.val[0] значение vcombine_s16(vqmovn_s32(i0.val[0]), vqmovn_s32(i0.val[1]))
1800   Записывает в is16.val[1] значение vcombine_s16(vqmovn_s32(i1.val[0]), vqmovn_s32(i1.val[1]))
1803   Вызывает vst2q_s16(outp, is16)
1805   Обновляет outp операцией += с 16
1806   Обновляет in0 операцией += с 8
1807   Обновляет in1 операцией -= с 8
1775 Условие продолжения — (N -= 16)
```

<a id="sym-1185293"></a>

## neon_dct_merge_s16s

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1812 · function

```
void neon_dct_merge_s16s(S16 out[],S16 left[],F32 scale,F32 const in[],UINTa N)
```

AST · строки 1812–1873

```
1814 Ветка препроцессора — #ifdef WANT_TINY
1815   Если (N < 16)
1817     Вызывает scalar_dct_merge_s16s(out, left, scale, in, N)
1818     Завершает вызов без значения
1823 Объявляет — F32 const *in0 = in;
1824 Объявляет — F32 const *in1 = in + N;
1825 Объявляет — S16 *outp = out;
1827 Объявляет — float32x4_t scale128 = vmovq_n_f32( scale );
1829 Тело цикла — do
1831   Объявляет — float32x4x2_t v0, v1;
1832   Объявляет — int32x4x2_t i0, i1;
1833   Объявляет — int16x8x2_t rs16;
1834   Объявляет — int16x8x2_t ls16;
1835   Объявляет — int16x8x4_t zs16;
1837   Записывает в v0.val[0] значение vld1q_f32(in0)
1838   Записывает в v0.val[1] значение vld1q_f32(in0 + 4)
1839   Записывает в v1.val[0] значение neon_reverse(vld1q_f32(in1 - 4))
1840   Записывает в v1.val[1] значение neon_reverse(vld1q_f32(in1 - 8))
1843   Записывает в v0.val[0] значение vmulq_f32( v0.val[0], scale128 )
1844   Записывает в v0.val[1] значение vmulq_f32( v0.val[1], scale128 )
1845   Записывает в v1.val[0] значение vmulq_f32( v1.val[0], scale128 )
1846   Записывает в v1.val[1] значение vmulq_f32( v1.val[1], scale128 )
1849   Записывает в i0.val[0] значение vcvtq_s32_f32( v0.val[0] )
1850   Записывает в i0.val[1] значение vcvtq_s32_f32( v0.val[1] )
1851   Записывает в i1.val[0] значение vcvtq_s32_f32( v1.val[0] )
1852   Записывает в i1.val[1] значение vcvtq_s32_f32( v1.val[1] )
1855   Записывает в rs16.val[0] значение vcombine_s16(vqmovn_s32(i0.val[0]), vqmovn_s32(i0.val[1]))
1856   Записывает в rs16.val[1] значение vcombine_s16(vqmovn_s32(i1.val[0]), vqmovn_s32(i1.val[1]))
1858   Записывает в ls16 значение vld2q_s16( left )
1860   Записывает в zs16.val[0] значение ls16.val[0]
1861   Записывает в zs16.val[1] значение rs16.val[0]
1862   Записывает в zs16.val[2] значение ls16.val[1]
1863   Записывает в zs16.val[3] значение rs16.val[1]
1865   Вызывает vst4q_s16(outp, zs16)
1867   Обновляет left операцией += с 16
1868   Обновляет outp операцией += с 32
1869   Обновляет in0 операцией += с 8
1870   Обновляет in1 операцией -= с 8
1829 Условие продолжения — (N -= 16)
```

<a id="sym-1185294"></a>

## neon_dct2_modulate

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1876 · function

```
void neon_dct2_modulate(F32 out[],F32 const in[],UINTa N,UINTa Nlast,rfft_complex const * twiddle)
```

AST · строки 1876–1908

```
1878 Если (N < 16)
1880   Вызывает scalar_dct2_modulate(out, in, N, Nlast, twiddle)
1881   Завершает вызов без значения
1885 Вызывает FFTASSERT((Nlast % 8) == 0 && Nlast >= 8)
1886 Вызывает scalar_dct2_modulate(out, in, N, 8, twiddle)
1888 Цикл — for (UINTa k = 8; k < Nlast; k += 8)
1890   Объявляет — float32x4x2_t Z0 = vld2q_f32(in + k*2);
1891   Объявляет — float32x4x2_t Z1 = vld2q_f32(in + k*2 + 8);
1892   Объявляет — float32x4x2_t w0 = vld2q_f32(&twiddle[k].re);
1893   Объявляет — float32x4x2_t w1 = vld2q_f32(&twiddle[k + 4].re);
1895   Объявляет — float32x4_t x0r = vaddq_f32(vmulq_f32(w0.val[0], Z0.val[0]), vmulq_f32(w0.val[1], Z0.val[1]));
1896   Объявляет — float32x4_t x0i = vsubq_f32(vmulq_f32(w0.val[0], Z0.val[1]), vmulq_f32(w0.val[1], Z0.val[0]));
1897   Объявляет — float32x4_t x1r = vaddq_f32(vmulq_f32(w1.val[0], Z1.val[0]), vmulq_f32(w1.val[1], Z1.val[1]));
1898   Объявляет — float32x4_t x1i = vsubq_f32(vmulq_f32(w1.val[0], Z1.val[1]), vmulq_f32(w1.val[1], Z1.val[0]));
1900   Записывает в x0i значение neon_reverse(x0i)
1901   Записывает в x1i значение neon_reverse(x1i)
1903   Вызывает vst1q_f32(out + k, x0r)
1904   Вызывает vst1q_f32(out + k + 4, x1r)
1905   Вызывает vst1q_f32(out + N - 3 - k, x0i)
1906   Вызывает vst1q_f32(out + N - 7 - k, x1i)
```

<a id="sym-1185295"></a>

## neon_dct3_modulate

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1910 · function

```
void neon_dct3_modulate(F32 out[],F32 const in[],UINTa N,UINTa Nlast,rfft_complex const * twiddle)
```

AST · строки 1910–1945

```
1912 Если (N < 16)
1914   Вызывает scalar_dct3_modulate(out, in, N, Nlast, twiddle)
1915   Завершает вызов без значения
1919 Вызывает FFTASSERT((Nlast % 8) == 0 && Nlast >= 8)
1920 Вызывает scalar_dct3_modulate(out, in, N, 8, twiddle)
1922 Цикл — for (UINTa k = 8; k < Nlast; k += 8)
1924   Объявляет — float32x4_t x0r = vld1q_f32(in + k);
1925   Объявляет — float32x4_t x0i = vld1q_f32(in + N - 3 - k);
1926   Объявляет — float32x4_t x1r = vld1q_f32(in + k + 4);
1927   Объявляет — float32x4_t x1i = vld1q_f32(in + N - 7 - k);
1928   Объявляет — float32x4x2_t w0 = vld2q_f32(&twiddle[k].re);
1929   Объявляет — float32x4x2_t w1 = vld2q_f32(&twiddle[k + 4].re);
1932   Записывает в x0i значение neon_reverse(x0i)
1933   Записывает в x1i значение neon_reverse(x1i)
1936   Объявляет — float32x4x2_t Z0, Z1;
1937   Записывает в Z0.val[0] значение vsubq_f32(vmulq_f32(w0.val[0], x0r), vmulq_f32(w0.val[1], x0i))
1938   Записывает в Z0.val[1] значение vaddq_f32(vmulq_f32(w0.val[1], x0r), vmulq_f32(w0.val[0], x0i))
1939   Записывает в Z1.val[0] значение vsubq_f32(vmulq_f32(w1.val[0], x1r), vmulq_f32(w1.val[1], x1i))
1940   Записывает в Z1.val[1] значение vaddq_f32(vmulq_f32(w1.val[1], x1r), vmulq_f32(w1.val[0], x1i))
1942   Вызывает vst2q_f32(out + k*2, Z0)
1943   Вызывает vst2q_f32(out + k*2 + 8, Z1)
```

<a id="sym-1185296"></a>

## fft_driver

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1972 · function

```
void fft_driver(rfft_complex outc[],UINTa N,CFFTKernel * kernel)
```

AST · строки 1972–1993

```
1974 Объявляет — UINTa N1 = N/4;
1975 Объявляет — PlanElement local;
1976 Объявляет — PlanElement const *plan = s_recursion_plan;
1978 Если (N > kMaxPlan)
1982   Записывает в local.offs значение 0
1983   Записывает в local.Nloop значение (Index)N1
1984   Записывает в plan значение &local
1987   Вызывает fft_driver(outc, N1*2, kernel)
1988   Вызывает fft_driver(outc + N1*2, N1, kernel)
1989   Вызывает fft_driver(outc + N1*3, N1, kernel)
1992 Вызывает kernel(outc, plan, N1)
```

<a id="sym-1185297"></a>

## fft_base_driver

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 1995 · function

```
void fft_base_driver(rfft_complex out[],rfft_complex const in[],UINTa N,bool inverse,BaseKernel * kern_radix4,BaseKernel * kern_2radix2)
```

AST · строки 1995–2020

```
1998 Объявляет — UINTa N1 = N / 4;
1999 Объявляет — U16 const *delta = s_permute + (N / kLeafN);
2000 Объявляет — rfft_complex const *in0 = in + 0*N1;
2001 Объявляет — rfft_complex const *in1 = in + 1*N1;
2002 Объявляет — rfft_complex const *in2 = in + 2*N1;
2003 Объявляет — rfft_complex const *in3 = in + 3*N1;
2005 Объявляет — UINTa j1 = N1 / 3 + 1;
2006 Объявляет — UINTa j2 = N1 - j1 + 1;
2008 Если (!inverse)
2010   Вызывает kern_radix4 (out, in0, in1, in2, in3, 0, j1, delta)
2011   Вызывает kern_2radix2(out, in0, in1, in2, in3, j1, j2, delta)
2012   Вызывает kern_radix4 (out, in3, in0, in1, in2, j2, N1, delta)
2014 Иначе
2016   Вызывает kern_radix4 (out, in0, in3, in2, in1, 0, j1, delta)
2017   Вызывает kern_2radix2(out, in0, in1, in2, in3, j1, j2, delta)
2018   Вызывает kern_radix4 (out, in3, in2, in1, in0, j2, N1, delta)
```

<a id="sym-1185298"></a>

## is_pow2

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2038 · function

```
bool is_pow2(UINTa N)
```

AST · строки 2038–2041

```
2040 Возвращает N != 0 && (N & (N - 1)) == 0
```

<a id="sym-1185299"></a>

## get_dct_twiddle

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2043 · function

```
rfft_complex const * get_dct_twiddle(UINTa N)
```

AST · строки 2043–2053

```
2045 Ветка препроцессора — #ifdef NO_DCT_TABLES
2046   Возвращает NULL
2047   Ветка препроцессора — #else
2048     Если (N*4 <= kMaxN)
2049       Возвращает s_twiddles + N
2050     Иначе
2051       Возвращает s_dct_twiddles + ((N/2) - (kMaxN/4))
```

<a id="sym-1185300"></a>

## calc_twiddle

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2057 · function

```
void calc_twiddle(rfft_complex * twiddle,UINTa count,UINTa freq)
```

AST · строки 2057–2067

```
2059 Объявляет — F64 const kPi = 3.1415926535897932384626433832795;
2060 Объявляет — F64 step = -2.0 * kPi / (F64)freq;
2061 Цикл — for (UINTa k = 0; k < count; k++)
2063   Объявляет — F64 phase = step * (F64)k;
2064   Записывает в twiddle[k].re значение (F32)cos(phase)
2065   Записывает в twiddle[k].im значение (F32)sin(phase)
```

<a id="sym-1185301"></a>

## init_permute_rec

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2069 · function

```
void init_permute_rec(U16 perm[],UINTa mask,UINTa N,UINTa offs_in,UINTa offs_out,UINTa stride)
```

AST · строки 2069–2080

```
2071 Если (N <= kLeafN)
2072   Записывает в perm[offs_in & mask] значение (U16) offs_out
2073 Иначе
2075   Вызывает init_permute_rec(perm, mask, N/2, offs_in, offs_out, stride * 2)
2076   Вызывает init_permute_rec(perm, mask, N/4, offs_in + stride, offs_out + N/2, stride * 4)
2077   Если (N/4 >= kLeafN)
2078     Вызывает init_permute_rec(perm, mask, N/4, offs_in - stride, offs_out + 3*N/4, stride * 4)
```

<a id="sym-1185302"></a>

## init_tables

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2082 · function

```
void init_tables()
```

AST · строки 2082–2103

```
2085 Цикл — for (UINTa N = 1; N <= kMaxN / 4; N *= 2)
2086   Вызывает calc_twiddle(s_twiddles + N, N, N * 4)
2089 Вызывает calc_twiddle(s_dct_twiddles, kMaxN / 4, kMaxN * 2)
2090 Вызывает calc_twiddle(s_dct_twiddles + kMaxN / 4, kMaxN / 2, kMaxN * 4)
2093 Вызывает init_permute_rec(s_permute + (kMaxN / kLeafN), (kMaxN / kLeafN) - 1, kMaxN, 0, 0, 1)
2096 Цикл — for (UINTa N = (kMaxN / kLeafN) / 2; N >= 1; N /= 2)
2098   Объявляет — U16 const *in = s_permute + N*2;
2099   Объявляет — U16 *out = s_permute + N;
2100   Цикл — for (UINTa i = 0; i < N; i++)
2101     Записывает в out[i] значение in[i*2]
```

<a id="sym-1185303"></a>

## radfft_init_helper

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2107 · function

```
int radfft_init_helper()
```

AST · строки 2107–2117

```
2109 Ветка препроцессора — #ifdef CHOOSE_KERNELS
2110   Записывает в s_kernel значение CHOOSE_KERNELS
2113 Ветка препроцессора — #ifndef USETABLES
2114   Вызывает init_tables()
2116 Возвращает 1
```

<a id="sym-1185304"></a>

## radfft_init

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2119 · function

```
void RADLINK radfft_init()
```

AST · строки 2119–2124

```
2123 Объявляет — static int done_init = radfft_init_helper();
```

<a id="sym-1185305"></a>

## radfft_cfft

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2127 · function

```
void RADLINK radfft_cfft(rfft_complex out[],rfft_complex const in[],UINTa N)
```

AST · строки 2127–2142

```
2129 Вызывает FFTASSERT(is_pow2(N) && N <= kMaxN)
2131 Ветка препроцессора — #ifdef WANT_TINY
2132   Если (N <= 2)
2134     Вызывает scalar_cfft_tiny(out, in, N)
2135     Завершает вызов без значения
2139 Вызывает fft_base_driver(out, in, N, false, s_kernel->radix4, s_kernel->radix2_2)
2140 Если (N >= 8)
2141   Вызывает fft_driver(out, N, s_kernel->cfpass)
```

<a id="sym-1185306"></a>

## radfft_cifft

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2145 · function

```
void RADLINK radfft_cifft(rfft_complex out[],rfft_complex const in[],UINTa N)
```

AST · строки 2145–2160

```
2147 Вызывает FFTASSERT(is_pow2(N) && N <= kMaxN)
2149 Ветка препроцессора — #ifdef WANT_TINY
2150   Если (N <= 2)
2152     Вызывает scalar_cfft_tiny(out, in, N)
2153     Завершает вызов без значения
2157 Вызывает fft_base_driver(out, in, N, true, s_kernel->radix4, s_kernel->radix2_2)
2158 Если (N >= 8)
2159   Вызывает fft_driver(out, N, s_kernel->cipass)
```

<a id="sym-1185307"></a>

## radfft_rfft

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2163 · function

```
void RADLINK radfft_rfft(rfft_complex out[],F32 const in[],UINTa N)
```

AST · строки 2163–2200

```
2165 Вызывает FFTASSERT(is_pow2(N) && 2 <= N && N <= kMaxN)
2166 Объявляет — UINTa N4 = N/4;
2170 Вызывает radfft_cifft(out, (rfft_complex const *)in, N / 2)
2193 Объявляет — rfft_complex v = out[0];
2194 Записывает в out[0].re значение v.re + v.im
2195 Записывает в out[0].im значение v.re - v.im
2198 Если (N4 > 0)
2199   Вызывает s_kernel->rfpost(out, N4, N4)
```

<a id="sym-1185308"></a>

## radfft_dct

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2203 · function

```
void RADLINK radfft_dct(F32 out[],F32 in[],UINTa N)
```

AST · строки 2203–2225

```
2205 Вызывает FFTASSERT(is_pow2(N) && 2 <= N && N <= kMaxN)
2222 Вызывает s_kernel->dct_split(out, in, N)
2223 Вызывает radfft_rfft((rfft_complex *)in, out, N)
2224 Вызывает s_kernel->dct2_mod(out, in, N, N/2, get_dct_twiddle(N))
```

<a id="sym-1185309"></a>

## radfft_rifft

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2229 · function

```
void RADLINK radfft_rifft(F32 out[],rfft_complex in[],UINTa N)
```

AST · строки 2229–2253

```
2231 Вызывает FFTASSERT(is_pow2(N) && 2 <= N && N <= kMaxN)
2232 Объявляет — UINTa N4 = N/4;
2244 Объявляет — rfft_complex v = in[0];
2245 Записывает в in[0].re значение 0.5f * (v.re + v.im)
2246 Записывает в in[0].im значение 0.5f * (v.re - v.im)
2248 Если (N4 > 0)
2249   Вызывает s_kernel->ripre(in, N4, N4)
2252 Вызывает radfft_cfft((rfft_complex *)out, in, N/2)
```

<a id="sym-1185310"></a>

## radfft_idct

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2256 · function

```
void RADLINK radfft_idct(F32 out[],F32 in[],UINTa N)
```

AST · строки 2256–2266

```
2258 Вызывает FFTASSERT(is_pow2(N) && 2 <= N && N <= kMaxN)
2263 Вызывает s_kernel->dct3_mod(out, in, N, N/2, get_dct_twiddle(N))
2264 Вызывает radfft_rifft(in, (rfft_complex *)out, N)
2265 Вызывает s_kernel->dct_merge(out, in, N)
```

<a id="sym-1185311"></a>

## radfft_idct_to_S16

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2269 · function

```
void RADLINK radfft_idct_to_S16(S16 outs16[],F32 scale,F32 tmp[],F32 in[],UINTa N)
```

AST · строки 2269–2279

```
2271 Вызывает FFTASSERT(is_pow2(N) && 2 <= N && N <= kMaxN)
2276 Вызывает s_kernel->dct3_mod(tmp, in, N, N/2, get_dct_twiddle(N))
2277 Вызывает radfft_rifft(in, (rfft_complex *)tmp, N)
2278 Вызывает s_kernel->dct_merge_s16(outs16, scale, in, N)
```

<a id="sym-1185312"></a>

## radfft_idct_to_S16_stereo_interleave

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2282 · function

```
void RADLINK radfft_idct_to_S16_stereo_interleave(S16 outs16[],S16 left[],F32 scale,F32 tmp[],F32 in[],UINTa N)
```

AST · строки 2282–2292

```
2284 Вызывает FFTASSERT(is_pow2(N) && 2 <= N && N <= kMaxN)
2289 Вызывает s_kernel->dct3_mod(tmp, in, N, N/2, get_dct_twiddle(N))
2290 Вызывает radfft_rifft(in, (rfft_complex *)tmp, N)
2291 Вызывает s_kernel->dct_merge_s16s(outs16, left, scale, in, N)
```

<a id="sym-1185313"></a>

## print_twiddles

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2300 · function

```
void print_twiddles(FILE * f,char const * name,rfft_complex * vals,UINTa count)
```

AST · строки 2300–2320

```
2302 Объявляет — static UINTa const kValsPerLine = 16;
2303 Объявляет — U32 const *data = (U32 const *)vals;
2305 Обновляет count операцией *= с 2
2307 Вызывает fprintf(f, "#define %s ((rfft_complex const *)radfft_%s_data)\n", name, name)
2308 Вызывает fprintf(f, "FFTTABLE(U32, radfft_%s_data[%d]) = {\n", name, (int)count)
2309 Цикл — for (UINTa i = 0; i < count; ++i)
2311   Если ((i % kValsPerLine) == 0)
2312     Вызывает fprintf(f, "  ")
2314   Вызывает fprintf(f, "0x%08x,", data[i])
2316   Если (i == count - 1 || ((i % kValsPerLine) == kValsPerLine - 1))
2317     Вызывает fprintf(f, "\n")
2319 Вызывает fprintf(f, "};\n\n")
```

<a id="sym-1185314"></a>

## print_permute

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2322 · function

```
void print_permute(FILE * f,char const * name,Index const * vals,UINTa count)
```

AST · строки 2322–2340

```
2324 Объявляет — static UINTa const kValsPerLine = 16;
2326 Вызывает fprintf(f, "#define %s ((Index const *)radfft_%s)\n", name, name)
2327 Вызывает fprintf(f, "FFTTABLE(Index, radfft_%s[%d]) = {\n", name, (int)count)
2328 Цикл — for (UINTa i = 0; i < count; ++i)
2330   Если ((i % kValsPerLine) == 0)
2331     Вызывает fprintf(f, "  ")
2333   Вызывает fprintf(f, "%4d,", (int)vals[i])
2334   Если (i == count - 1 || ((i % kValsPerLine) == kValsPerLine - 1))
2335     Вызывает fprintf(f, "\n")
2336   Иначе
2337     Вызывает fprintf(f, " ")
2339 Вызывает fprintf(f, "};\n\n")
```

<a id="sym-1185315"></a>

## main

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.cpp, строка 2342 · function

```
int main()
```

AST · строки 2342–2366

```
2344 Вызывает radfft_init()
2346 Объявляет — static char const filename[] = "radfft_tables.inl";
2347 Объявляет — FILE *f = fopen(filename, "w");
2348 Если (!f)
2350   Вызывает printf("error opening '%s' for writing!\n", filename)
2351   Возвращает 0
2355 Вызывает fprintf(f, "typedef int fft_assert_MaxN[(kMaxN == %d) ? 1 : -1];\n", (int)kMaxN)
2356 Вызывает fprintf(f, "typedef int fft_assert_LeafN[(kLeafN == %d) ? 1 : -1];\n", (int)kLeafN)
2357 Вызывает fprintf(f, "\n")
2359 Вызывает print_twiddles(f, "s_twiddles", s_twiddles, COUNTOF(s_twiddles))
2360 Вызывает print_twiddles(f, "s_dct_twiddles", s_dct_twiddles, COUNTOF(s_dct_twiddles))
2361 Вызывает print_permute(f, "s_permute", s_permute, COUNTOF(s_permute))
2363 Вызывает fclose(f)
2364 Вызывает printf("%s written.\n", filename)
2365 Возвращает 0
```

<a id="sym-1185316"></a>

## radfft_init

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.h, строка 38 · prototype

```
RADDEFFUNC void RADLINK radfft_init()
```

Комментарий исходника

```
Initialize. Call this first!
```

<a id="sym-1185317"></a>

## radfft_cfft

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.h, строка 47 · prototype

```
RADDEFFUNC void RADLINK radfft_cfft(rfft_complex out[],rfft_complex const in[],UINTa N)
```

Комментарий исходника

```
Complex FFT. Computes
out[k] = sum_{j=0}^{N-1} in[k] * exp(-i*2*pi/N * (j*k))

This is the typical FFT definition (negative sign in the exponential).

N must be a power of 2, "in" and "out" must be aligned to
RADFFT_ALIGN.
```

<a id="sym-1185318"></a>

## radfft_cifft

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.h, строка 58 · prototype

```
RADDEFFUNC void RADLINK radfft_cifft(rfft_complex out[],rfft_complex const in[],UINTa N)
```

Комментарий исходника

```
Complex IFFT. Computes
out[k] = sum_{j=0}^{N-1} in[k] * exp(i*2*pi/N * (j*k))

This is the typical IFFT definition (positive sign in the exponential).

cifft(fft(x)) = x * N

N must be a power of 2, "in" and "out" must be aligned to
RADFFT_ALIGN.
```

<a id="sym-1185319"></a>

## radfft_rfft

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.h, строка 75 · prototype

```
RADDEFFUNC void RADLINK radfft_rfft(rfft_complex out[],F32 const in[],UINTa N)
```

Комментарий исходника

```
Real FFT of N elements in[0..N-1].
This computes (except for out[0] and out[N/2], see below!)
out[k] = sum_{j=0}^{N-1} in[j] * exp(i*2*pi/N * (j*k))

Engineers often use the opposite sign convention (-i instead of i in the
"exp"), and so does the "cfft" in here (sorry). We use this convention
here because the code this replaced used it.

Returns the first half of the N complex FFT coeffs in out[0..N/2-1].
The DC bin out[0] is always real for a real FFT.
We use the imaginary part of out[0] to hold the (also always real) Nyquist bin
that would otherwise be in out[N/2].

N must be a power of 2, "in" and "out" must be aligned to
RADFFT_ALIGN.
```

<a id="sym-1185320"></a>

## radfft_rifft

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.h, строка 96 · prototype

```
RADDEFFUNC void RADLINK radfft_rifft(F32 out[],rfft_complex in[],UINTa N)
```

Комментарий исходника

```
Real IFFT matching "radfft_rfft".
This computes
out[k] = (1/2) * sum_{j=0}^{N-1} in'[j] * exp(-i*2*pi/N * (j*k))
where
in'[0]   = real(in[0])
in'[N/2] = imag(in[0])
in'[k]   = in[k],         1 <= k < N/2
in'[N-k] = conj(in[k]),   1 <= k < N/2

i.e. "in'" is "in" expanded from N/2 to N values with conjugate (Hermitian)
symmetry (whew). Same comment as for "rfft" applies: this is the opposite
exponent sign convention from what's typical in engineering, but it matches
the code we're replacing.

With these rules, we have
rifft(rfft(x)) == (N/2) * x

N must be a power of 2, "in" and "out" must be aligned to
RADFFT_ALIGN.
```

<a id="sym-1185321"></a>

## radfft_dct

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.h, строка 108 · prototype

```
RADDEFFUNC void RADLINK radfft_dct(F32 out[],F32 in[],UINTa N)
```

Комментарий исходника

```
DCT-II

Computes the type-II discrete cosine transform ("the" DCT) of "in":
out[k] = sum_{j=0}^{N-1} in[j] * cos(pi/N * (j+0.5)*k)

Input data is in in[0..N-1]; output is written to out[0..N-1].
The input data is destroyed.

N must be a power of 2, "in" and "out" must be aligned to
RADFFT_ALIGN.
```

<a id="sym-1185322"></a>

## radfft_idct

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.h, строка 131 · prototype

```
RADDEFFUNC void RADLINK radfft_idct(F32 out[],F32 in[],UINTa N)
```

Комментарий исходника

```
DCT-III

Computes the type-III discrete cosine transform ("the" inverse DCT) of "in":
out[k] = sum_{j=0}^{N-1} in[j] * cos(pi/N * j*(k+0.5))

Input data is in in[0..N-1]; output is written to out[0..N-1].
The input data is destroyed.

Note that this is using the standard normalization which means it's only
*almost* an inverse of "dct"; to be precise, the inverse of

dct(data, work, N)

is

data[0] *= 0.5f;
idct(data, work, N);
// scale data by 2/N

N must be a power of 2, "in" and "out" must be aligned to
RADFFT_ALIGN.
```

<a id="sym-1185323"></a>

## radfft_idct_to_S16

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.h, строка 132 · prototype

```
RADDEFFUNC void RADLINK radfft_idct_to_S16(S16 outs16[],F32 scale,F32 tmp[],F32 in[],UINTa N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185324"></a>

## radfft_idct_to_S16_stereo_interleave

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft.h, строка 133 · prototype

```
RADDEFFUNC void RADLINK radfft_idct_to_S16_stereo_interleave(S16 outs16[],S16 left[],F32 scale,F32 tmp[],F32 in[],UINTa N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185325"></a>

## RADFFT_SSE3_PREFIX

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft_sse3.inl, строка 9 · function

```
void RADFFT_SSE3_PREFIX(rfpost)
```

AST · строки 9–62

```
11 Если (N4 < 2)
13   Вызывает scalar_rfpost(out, N4, N4)
14   Завершает вызов без значения
17 Объявляет — F32 const *twiddle = (F32 const *) (s_twiddles + (N4 + 2));
18 Объявляет — F32 *out0 = (F32 *) (out + 2);
19 Объявляет — F32 *out1 = (F32 *) (out + (N4 * 2) - 3);
20 Объявляет — F32 *out0_end = (F32 *) (out + kEnd);
22 Объявляет — __m128 conjflip = _mm_setr_ps(0.0f, -0.0f, 0.0f, -0.0f);
23 Объявляет — __m128 half = _mm_setr_ps(0.5f, -0.5f, 0.5f, -0.5f);
26 Вызывает scalar_rfpost(out, 2, N4)
28 Цикл с условием — while (out0 < out0_end)
30   Объявляет — __m128 a = _mm_load_ps(out0);
31   Ветка препроцессора — #if !defined(_MSC_VER) || _MSC_VER != 1600 || defined(__RAD64__) // VC2010 32bit fails to compile this correctly.
32     Объявляет — __m128 b = _mm_loadl_pi(_mm_load_ps(out1 - 2), (__m64 const *) (out1 + 2));
33     Ветка препроцессора — #else
36       Объявляет — __m128 b = _mm_loadu_ps(out1);
37       Записывает в b значение _mm_shuffle_ps(b, b, 0x4e)
39   Объявляет — __m128 w = _mm_load_ps(twiddle);
40   Объявляет — __m128 w_re = _mm_moveldup_ps(w);
41   Объявляет — __m128 w_im = _mm_movehdup_ps(w);
44   Объявляет — __m128 d = _mm_mul_ps(_mm_addsub_ps(b, a), half);
45   Объявляет — __m128 e = _mm_add_ps(a, d);
48   Объявляет — __m128 noconj = _mm_addsub_ps(_mm_mul_ps(_mm_shuffle_ps(d, d, 0xb1), w_re), _mm_mul_ps(d, w_im));
51   Объявляет — __m128 o0 = _mm_addsub_ps(e, noconj);
52   Объявляет — __m128 o1 = _mm_add_ps(_mm_xor_ps(e, conjflip), noconj);
55   Вызывает _mm_store_ps(out0, o0)
56   Вызывает _mm_storeu_ps(out1, _mm_shuffle_ps(o1, o1, 0x4e))
58   Обновляет out0 операцией += с 4
59   Обновляет out1 операцией -= с 4
60   Обновляет twiddle операцией += с 4
```

<a id="sym-1185326"></a>

## RADFFT_SSE3_PREFIX

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft_sse3.inl, строка 65 · function

```
void RADFFT_SSE3_PREFIX(ripre)
```

AST · строки 65–120

```
67 Если (N4 < 2)
69   Вызывает scalar_rfpost(out, N4, N4)
70   Завершает вызов без значения
73 Объявляет — F32 const *twiddle = (F32 const *) (s_twiddles + (N4 + 2));
74 Объявляет — F32 *out0 = (F32 *) (out + 2);
75 Объявляет — F32 *out1 = (F32 *) (out + (N4 * 2) - 3);
76 Объявляет — F32 *out0_end = (F32 *) (out + kEnd);
78 Объявляет — __m128 conjflip = _mm_setr_ps(0.0f, -0.0f, 0.0f, -0.0f);
79 Объявляет — __m128 half = _mm_setr_ps(-0.5f, 0.5f, -0.5f, 0.5f);
82 Вызывает scalar_ripre(out, 2, N4)
84 Цикл с условием — while (out0 < out0_end)
86   Объявляет — __m128 a = _mm_load_ps(out0);
87   Ветка препроцессора — #if !defined(_MSC_VER) || _MSC_VER != 1600 || defined(__RAD64__) // VC2010 32bit fails to compile this correctly.
88     Объявляет — __m128 b = _mm_loadl_pi(_mm_load_ps(out1 - 2), (__m64 const *) (out1 + 2));
89     Ветка препроцессора — #else
92       Объявляет — __m128 b = _mm_loadu_ps(out1);
93       Записывает в b значение _mm_shuffle_ps(b, b, 0x4e)
95   Объявляет — __m128 w = _mm_load_ps(twiddle);
96   Объявляет — __m128 w_re = _mm_moveldup_ps(w);
97   Объявляет — __m128 w_im = _mm_movehdup_ps(w);
99   Записывает в w_im значение _mm_xor_ps(w_im, conjflip)
102   Объявляет — __m128 d = _mm_mul_ps(_mm_addsub_ps(b, a), half);
103   Объявляет — __m128 e = _mm_sub_ps(a, d);
106   Объявляет — __m128 noconj = _mm_add_ps(_mm_mul_ps(_mm_shuffle_ps(d, d, 0xb1), w_re), _mm_mul_ps(d, w_im));
109   Объявляет — __m128 o0 = _mm_addsub_ps(e, noconj);
110   Объявляет — __m128 o1 = _mm_add_ps(_mm_xor_ps(e, conjflip), noconj);
113   Вызывает _mm_store_ps(out0, o0)
114   Вызывает _mm_storeu_ps(out1, _mm_shuffle_ps(o1, o1, 0x4e))
116   Обновляет out0 операцией += с 4
117   Обновляет out1 операцией -= с 4
118   Обновляет twiddle операцией += с 4
```

<a id="sym-1185327"></a>

## RADFFT_SSE3_PREFIX

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft_sse3.inl, строка 123 · function

```
void RADFFT_SSE3_PREFIX(cfpass)
```

AST · строки 123–166

```
125 Объявляет — __m128 conjflip = _mm_setr_ps(0.0f, -0.0f, 0.0f, -0.0f);
126 Операция — --plan
128 Тело цикла — do
130   Операция — ++plan
131   Объявляет — UINTa N1 = plan->Nloop;
132   Объявляет — UINTa step = N1 * 2;
133   Объявляет — F32 *out = (F32 *) (data + plan->offs);
134   Объявляет — F32 *out_end = out + step;
136   Объявляет — F32 const *twiddle = (F32 const *) (s_twiddles + N1);
137   Тело цикла — do
139     Объявляет — __m128 Zk = _mm_load_ps(out + 2*step);
140     Объявляет — __m128 Zpk = _mm_load_ps(out + 3*step);
141     Объявляет — __m128 w = _mm_load_ps(twiddle);
142     Объявляет — __m128 w_re = _mm_moveldup_ps(w);
143     Объявляет — __m128 w_im = _mm_movehdup_ps(w);
146     Записывает в Zk значение _mm_addsub_ps(_mm_mul_ps(Zk, w_re), _mm_mul_ps(_mm_shuffle_ps(Zk, Zk, 0xb1 /* yxwz */), w_im))
147     Записывает в Zpk значение _mm_addsub_ps(_mm_mul_ps(_mm_shuffle_ps(Zpk, Zpk, 0xb1), w_re), _mm_mul_ps(Zpk, w_im))
149     Объявляет — __m128 Zsum = _mm_add_ps(_mm_shuffle_ps(Zpk, Zpk, 0xb1), Zk);
150     Объявляет — __m128 Zdif = _mm_sub_ps(_mm_shuffle_ps(Zk, Zk, 0xb1), Zpk);
153     Объявляет — __m128 Uk0 = _mm_load_ps(out + 0*step);
154     Объявляет — __m128 Uk1 = _mm_load_ps(out + 1*step);
157     Вызывает _mm_store_ps(out + 0*step, _mm_add_ps(Uk0, Zsum))
158     Вызывает _mm_store_ps(out + 1*step, _mm_add_ps(Uk1, _mm_xor_ps(Zdif, conjflip)))
159     Вызывает _mm_store_ps(out + 2*step, _mm_sub_ps(Uk0, Zsum))
160     Вызывает _mm_store_ps(out + 3*step, _mm_addsub_ps(Uk1, Zdif))
162     Обновляет out операцией += с 4
163     Обновляет twiddle операцией += с 4
137   Условие продолжения — (out < out_end)
128 Условие продолжения — (plan->Nloop < Nover4)
```

<a id="sym-1185328"></a>

## RADFFT_SSE3_PREFIX

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft_sse3.inl, строка 169 · function

```
void RADFFT_SSE3_PREFIX(cipass)
```

AST · строки 169–212

```
171 Объявляет — __m128 conjflip = _mm_setr_ps(0.0f, -0.0f, 0.0f, -0.0f);
172 Операция — --plan
174 Тело цикла — do
176   Операция — ++plan
177   Объявляет — UINTa N1 = plan->Nloop;
178   Объявляет — UINTa step = N1 * 2;
179   Объявляет — F32 *out = (F32 *) (data + plan->offs);
180   Объявляет — F32 *out_end = out + step;
182   Объявляет — F32 const *twiddle = (F32 const *) (s_twiddles + N1);
183   Тело цикла — do
185     Объявляет — __m128 Zk = _mm_load_ps(out + 2*step);
186     Объявляет — __m128 Zpk = _mm_load_ps(out + 3*step);
187     Объявляет — __m128 w = _mm_load_ps(twiddle);
188     Объявляет — __m128 w_re = _mm_moveldup_ps(w);
189     Объявляет — __m128 w_im = _mm_movehdup_ps(w);
192     Записывает в Zpk значение _mm_addsub_ps(_mm_mul_ps(Zpk, w_re), _mm_mul_ps(_mm_shuffle_ps(Zpk, Zpk, 0xb1), w_im))
193     Записывает в Zk значение _mm_addsub_ps(_mm_mul_ps(_mm_shuffle_ps(Zk, Zk, 0xb1), w_re), _mm_mul_ps(Zk, w_im))
195     Объявляет — __m128 Zsum = _mm_add_ps(_mm_shuffle_ps(Zk, Zk, 0xb1), Zpk);
196     Объявляет — __m128 Zdif = _mm_sub_ps(_mm_shuffle_ps(Zpk, Zpk, 0xb1), Zk);
199     Объявляет — __m128 Uk0 = _mm_load_ps(out + 0*step);
200     Объявляет — __m128 Uk1 = _mm_load_ps(out + 1*step);
203     Вызывает _mm_store_ps(out + 0*step, _mm_add_ps(Uk0, Zsum))
204     Вызывает _mm_store_ps(out + 1*step, _mm_add_ps(Uk1, _mm_xor_ps(Zdif, conjflip)))
205     Вызывает _mm_store_ps(out + 2*step, _mm_sub_ps(Uk0, Zsum))
206     Вызывает _mm_store_ps(out + 3*step, _mm_addsub_ps(Uk1, Zdif))
208     Обновляет out операцией += с 4
209     Обновляет twiddle операцией += с 4
183   Условие продолжения — (out < out_end)
174 Условие продолжения — (plan->Nloop < Nover4)
```

<a id="sym-1185329"></a>

## RADFFT_SSE3_PREFIX

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft_sse3.inl, строка 214 · function

```
void RADFFT_SSE3_PREFIX(dct2_modulate)
```

AST · строки 214–239

```
216 Если (N < 8)
218   Вызывает scalar_dct2_modulate(out, in, N, Nlast, twiddle)
219   Завершает вызов без значения
223 Вызывает FFTASSERT((Nlast % 4) == 0 && Nlast >= 4)
224 Вызывает scalar_dct2_modulate(out, in, N, 4, twiddle)
226 Цикл — for (UINTa k = 4; k < Nlast; k += 2)
228   Объявляет — __m128 v = _mm_load_ps(in + k*2);
229   Объявляет — __m128 w = _mm_load_ps(&twiddle[k].re);
230   Объявляет — __m128 w_re = _mm_moveldup_ps(w);
231   Объявляет — __m128 w_im = _mm_movehdup_ps(w);
233   Объявляет — __m128 x = _mm_addsub_ps(_mm_mul_ps(_mm_shuffle_ps(v, v, 0xb1), w_re), _mm_mul_ps(v, w_im));
234   Объявляет — __m128 s = _mm_shuffle_ps(x, x, 0x2d);
236   Вызывает _mm_storel_pi((__m64 *) (out + k), s)
237   Вызывает _mm_storeh_pi((__m64 *) (out + N - 1 - k), s)
```

<a id="sym-1185330"></a>

## FFTTABLE

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft_tables.inl, строка 6 · prototype

```
FFTTABLE(U32,radfft_s_twiddles_data[2048])
```

[Одноимённые определения макроса](macros.md#macro-553)

<a id="sym-1185331"></a>

## FFTTABLE

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft_tables.inl, строка 138 · prototype

```
FFTTABLE(U32,radfft_s_dct_twiddles_data[3072])
```

[Одноимённые определения макроса](macros.md#macro-553)

<a id="sym-1185332"></a>

## FFTTABLE

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radfft_tables.inl, строка 334 · prototype

```
FFTTABLE(Index,radfft_s_permute[1024])
```

[Одноимённые определения макроса](macros.md#macro-553)

<a id="sym-1185333"></a>

## ranged_log_0p05_to_0p5

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/radmath.h, строка 27 · prototype

```
RADDEFSTART float ranged_log_0p05_to_0p5(float x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185334"></a>

## ranged_log_0p05_to_0p5

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/ranged_log.cpp, строка 8 · function

```
float ranged_log_0p05_to_0p5(float x)
```

AST · строки 8–17

```
10 Объявляет — static float twotoe[5] = { 4.0f*0.69314718f, 3.0f*0.69314718f, 2.0f*0.69314718f, 1.0f*0.69314718f, 0.0f };
11 Объявляет — static int k5 = 0x3fdef298;
12 Объявляет — union { int i; float f; } f;
13 Записывает в f.f значение x
14 Обновляет f.i операцией &= с 0xff800000
15 Записывает в x значение f.f / x
16 Возвращает *((float*)&k5) + ( -5.64234426f + ( 5.87976061f + ( -3.57742942f + 0.905148439f * x) * x) * x) * x - twotoe[ (f.i>>23) - 122 ]
```

<a id="sym-1185335"></a>

## _byteswap_ushort

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/rrCore.h, строка 442 · prototype

```
RADDEFFUNC unsigned short __cdecl _byteswap_ushort(unsigned short _Short)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185336"></a>

## _byteswap_ulong

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/rrCore.h, строка 443 · prototype

```
RADDEFFUNC unsigned long __cdecl _byteswap_ulong(unsigned long _Long)
```

[Одноимённые определения макроса](macros.md#macro-2256)

<a id="sym-1185337"></a>

## _byteswap_uint64

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/rrCore.h, строка 449 · prototype

```
RADDEFFUNC unsigned __int64 __cdecl _byteswap_uint64(unsigned __int64 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185338"></a>

## RR_BSWAP16

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/rrCore.h, строка 453 · function

```
RADDEFFUNC RADFORCEINLINE unsigned long RR_BSWAP16(unsigned long _Long)
```

Границы Ctags с фрагментами · строки 453–461

```
455 Фрагмент с неоднозначным синтаксисом — __asm
456 Объявляет — mov eax, [_Long]
457 Объявляет — rol ax, 8 mov [_Long], eax;
460 Возвращает _Long
```

<a id="sym-1185339"></a>

## RR_BSWAP32

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/rrCore.h, строка 463 · function

```
RADDEFFUNC RADFORCEINLINE unsigned long RR_BSWAP32(unsigned long _Long)
```

Границы Ctags с фрагментами · строки 463–471

```
465 Фрагмент с неоднозначным синтаксисом — __asm
466 Объявляет — mov eax, [_Long]
467 Объявляет — bswap eax mov [_Long], eax
470 Возвращает _Long
```

<a id="sym-1185340"></a>

## RR_BSWAP64

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/rrCore.h, строка 473 · function

```
RADDEFFUNC RADFORCEINLINE unsigned __int64 RR_BSWAP64(unsigned __int64 _Long)
```

Границы Ctags с фрагментами · строки 473–484

```
475 Фрагмент с неоднозначным синтаксисом — __asm
476 Объявляет — mov eax, DWORD PTR _Long mov edx, DWORD PTR _Long+4 bswap eax bswap edx mov DWORD PTR _Long, edx mov DWORD PTR _Long+4, eax
483 Возвращает _Long
```

<a id="sym-1185341"></a>

## _lrotl

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/rrCore.h, строка 619 · prototype

```
RADDEFFUNC unsigned long __cdecl _lrotl(unsigned long,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185342"></a>

## _rotl64

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/rrCore.h, строка 635 · prototype

```
RADDEFFUNC unsigned __int64 __cdecl _rotl64(unsigned __int64 _Val,int _Shift)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185343"></a>

## baue_ticks

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/ticks.h, строка 8 · prototype

```
U64 baue_ticks(void)
```

Комментарий исходника

```
cross platform rdtsc equiv - just for test usage.
```

<a id="sym-1185344"></a>

## VarBitsCopy

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.c, строка 19 · function

```
RADDEFFUNC void VarBitsCopy(VARBITS * dest,VARBITS * src,U32 size)
```

AST · строки 19–32

```
21 Объявляет — U32 val;
22 Цикл с условием — while (size>=8)
23   Вызывает VarBitsGet(val,U32,*src,8)
24   Вызывает VarBitsPut(*dest,val,8)
25   Обновляет size операцией -= с 8
28 Если (size)
29   Вызывает VarBitsGet(val,U32,*src,size)
30   Вызывает VarBitsPut(*dest,val,size)
```

<a id="sym-1185345"></a>

## VarBitsCopy

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.h, строка 90 · prototype

```
RADDEFFUNC void VarBitsCopy(VARBITS * dest,VARBITS * src,U32 size)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185344)

Комментарий исходника

```
VarBitsCopy size is in bits of course; don't use this for big copies
```

<a id="sym-1185346"></a>

## __CLZ32

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.h, строка 133 · prototype

```
RADDEFFUNC unsigned int __CLZ32(unsigned int a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185347"></a>

## getbitlevelvar

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.h, строка 143 · function

```
RADINLINE U32 getbitlevelvar(register U32 n)
```

AST · строки 143–147

```
145 Вызывает count_leading_zeros( n, n )
146 Возвращает ( 32 - n )
```

<a id="sym-1185348"></a>

## getbitlevelvar

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.h, строка 162 · function

```
RADINLINE U32 getbitlevelvar(register U32 n)
```

AST с фрагментами · строки 162–168

```
164 Объявляет — vector unsigned int v;
165 Записывает в v[0] значение n
166 Записывает в v значение __builtin_spu_cntlz( v )
167 Возвращает ( 32 - v[0] )
```

<a id="sym-1185349"></a>

## _BitScanReverse

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.h, строка 193 · prototype

```
RADDEFSTART unsigned char _BitScanReverse(unsigned long * Index,unsigned long Mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185350"></a>

## getbitlevelvar

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.h, строка 197 · function

```
RADDEFEND RADINLINE U32 getbitlevelvar(register U32 val)
```

AST · строки 197–206

```
199 Если ( val )
201   Объявляет — U32 b = 0;
202   Вызывает _BitScanReverse( (unsigned long*)&b, val )
203   Возвращает b + 1
205 Возвращает 0
```

<a id="sym-1185351"></a>

## getbitlevelvar

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.h, строка 210 · function

```
RADINLINE U32 getbitlevelvar(register U32 val)
```

AST · строки 210–236

```
212 Объявляет — static char vs[16]={0,1,2,2,3,3,3,3,4,4,4,4,4,4,4,4};
213 Объявляет — int bits=0;
215 Если ( val & 0xffff0000 )
217   Записывает в bits значение 16
218   Обновляет val операцией >>= с 16
221 Если ( val & 0xff00 )
223   Обновляет bits операцией += с 8
224   Обновляет val операцией >>= с 8
227 Если ( val & 0xf0 )
229   Обновляет bits операцией += с 4
230   Обновляет val операцией >>= с 4
233 Обновляет bits операцией += с vs[ val ]
235 Возвращает bits
```

<a id="sym-1185352"></a>

## _VarBitsBGet

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.h, строка 807 · function

```
void _VarBitsBGet(U32 & v,VARBITSB & vb,int len)
```

AST · строки 807–828

```
809 Вызывает radassert( ! vb.isPut )
811 Если ( (int)((vb).bitlen) < (len))
813   Объявляет — register BITSTYPE nb=*((BITSTYPE* RADRESTRICT)((vb).cur));
814   Записывает в v значение ((((vb).bits)|(nb>>((vb).bitlen)))>>(BITSTYPELEN-len))
815   Записывает в ((vb).bits) значение nb<<((len)-((vb).bitlen))
816   Записывает в ((vb).bitlen) значение ((vb).bitlen)+BITSTYPELEN-(len)
817   Записывает в ((vb).cur) значение ((char*)((vb).cur))+BITSTYPEBYTES
818   Обновляет v операцией &= с VarBitsLens[len]
820 Иначе
822   Объявляет — int shift = BITSTYPELEN - len;
823   Записывает в v значение (((vb).bits)>>shift)
824   Обновляет ((vb).bits) операцией <<= с (len)
825   Обновляет ((vb).bitlen) операцией -= с (len)
826   Обновляет v операцией &= с VarBitsLens[len]
```

<a id="sym-1185353"></a>

## _VarBitsBPut

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/varbits.h, строка 835 · function

```
void _VarBitsBPut(VARBITSB & vb,U32 val,int size)
```

AST · строки 835–861

```
837 Вызывает radassert( vb.isPut )
839 Объявляет — S32 __s=size;
840 Объявляет — U32 __v=(val);
841 Вызывает radassert( __v < (1UL<<__s) )
843 Если ((vb).bitlen+__s >=BITSTYPELEN)
845   Объявляет — S32 __r = __s + (vb).bitlen - BITSTYPELEN;
846   Вызывает radassert( __r >= 0 && __r < 32 )
847   Вызывает radassert( (vb).bitlen != 0 )
848   Обновляет (vb).bits операцией <<= с (BITSTYPELEN-(vb).bitlen)
849   Обновляет (vb).bits операцией |= с __v >> __r
850   Записывает в *((U32*)(vb).cur) значение (vb).bits
851   Записывает в (vb).cur значение ((char*)((vb).cur)+4)
852   Записывает в (vb).bitlen значение __r
853   Записывает в (vb).bits значение __v&VarBitsLens[__r]
855 Иначе
857   Вызывает radassert( __s < 32 )
858   Записывает в (vb).bits значение ((vb).bits<<__s) | __v
859   Обновляет (vb).bitlen операцией += с __s
```

<a id="sym-1185354"></a>

## our_rdtsc

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/win32_ticks.cpp, строка 14 · function

```
U64 our_rdtsc()
```

AST с фрагментами · строки 14–18

```
16 Фрагмент с неоднозначным синтаксисом — __asm
16 Операция — rdtsc
```

<a id="sym-1185355"></a>

## baue_ticks

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/win32_ticks.cpp, строка 21 · function

```
U64 baue_ticks(void)
```

Возвращает результат our_rdtsc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает our_rdtsc()
```

<a id="sym-1185356"></a>

## our_rdtsc

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/winrt_ticks.cpp, строка 13 · function

```
U64 our_rdtsc()
```

AST · строки 13–18

```
15 Объявляет — U64 qpc;
16 Вызывает QueryPerformanceCounter( (LARGE_INTEGER*) &qpc )
17 Возвращает qpc
```

<a id="sym-1185357"></a>

## baue_ticks

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/winrt_ticks.cpp, строка 23 · function

```
U64 baue_ticks(void)
```

Возвращает результат our_rdtsc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает our_rdtsc()
```

<a id="sym-1185358"></a>

## __cpuid

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/x86_cpu.c, строка 12 · function

```
void __cpuid(int * info,int which)
```

AST · строки 12–45

```
14 Объявляет — void *saved=0;
18 Ветка препроцессора — #ifdef __RAD64__
19   Операция — __asm__ __volatile__ ( "movq %%rbx, %5\n" "cpuid\n" "movl %%ebx, %1\n" "movq %5, %%rbx" : "=a" (info[0]), "=r" (info[1]), "=c" (info[2]), "=d" (info[3]) : "a" (which), "m" (saved) : "cc")
31   Ветка препроцессора — #else
32     Операция — __asm__ __volatile__ ( "movl %%ebx, %5\n" "cpuid\n" "movl %%ebx, %1\n" "movl %5, %%ebx" : "=a" (info[0]), "=r" (info[1]), "=c" (info[2]), "=d" (info[3]) : "a"(which), "m" (saved) : "cc")
```

<a id="sym-1185359"></a>

## CPU_available

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/x86_cpu.c, строка 58 · function

```
S32 CPU_available(void)
```

AST · строки 58–88

```
60 Объявляет — S32 retval = 0;
62 Объявляет — int info[4];
63 Объявляет — int nIds;
65 Вызывает cpuid(info, 0)
66 Записывает в nIds значение info[0]
72 Если (nIds >= 1)
74   Вызывает cpuid(info,0x00000001)
75   Если ( ( info[3] & ((int)1 << 23)) != 0 )
76     Обновляет retval операцией |= с CPU_MMX
77   Если ( ( info[3] & ((int)1 << 25)) != 0 )
78     Обновляет retval операцией |= с CPU_SSE
79   Если ( ( info[3] & ((int)1 << 26)) != 0 )
80     Обновляет retval операцией |= с CPU_SSE2
81   Если ( ( info[2] & ((int)1 << 0)) != 0 )
82     Обновляет retval операцией |= с CPU_SSE3
83   Если ( ( info[2] & ((int)1 << 9)) != 0 )
84     Обновляет retval операцией |= с CPU_SSSE3
87 Возвращает ( retval )
```

<a id="sym-1185360"></a>

## CPU_check

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/x86_cpu.c, строка 90 · function

```
RADDEFFUNC void CPU_check(S32 use,S32 dont_use)
```

AST · строки 90–101

```
92 Если ( cpu_features_avail == 0 )
94   Записывает в cpu_features_avail значение CPU_available() | 0x80000000
95   Записывает в cpu_features_to_use значение cpu_features_avail
98 Обновляет cpu_features_to_use операцией |= с ( cpu_features_avail & use )
100 Обновляет cpu_features_to_use операцией &= с ~( cpu_features_avail & dont_use )
```

<a id="sym-1185361"></a>

## CPU_clear

Source/Runtime/BinkAudioDecoder/SDK/BinkAudio/Src/x86_cpu.c, строка 105 · function

```
RADDEFFUNC void CPU_clear(void)
```

AST · строки 105–110

```
107 Ветка препроцессора — #ifndef __RAD64__ // in 64-bit mode, we don't use MMX.
108   Вызывает _mm_empty()
```

<a id="sym-1185362"></a>

## FBlueprintRuntime::StartupModule

Source/Runtime/BlueprintRuntime/Private/BlueprintRuntime.cpp, строка 13 · prototype

```
void FBlueprintRuntime::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1185363"></a>

## FBlueprintRuntime::ShutdownModule

Source/Runtime/BlueprintRuntime/Private/BlueprintRuntime.cpp, строка 14 · prototype

```
void FBlueprintRuntime::ShutdownModule()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185367)

<a id="sym-1185364"></a>

## FBlueprintRuntime::PropagateWarningSettings

Source/Runtime/BlueprintRuntime/Private/BlueprintRuntime.cpp, строка 15 · prototype

```
void FBlueprintRuntime::PropagateWarningSettings()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185368)

<a id="sym-1185365"></a>

## FBlueprintRuntime::GetMutableBlueprintRuntimeSettings

Source/Runtime/BlueprintRuntime/Private/BlueprintRuntime.cpp, строка 16 · prototype

```
UBlueprintRuntimeSettings * FBlueprintRuntime::GetMutableBlueprintRuntimeSettings()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185369)

<a id="sym-1185366"></a>

## IMPLEMENT_MODULE

Source/Runtime/BlueprintRuntime/Private/BlueprintRuntime.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FBlueprintRuntime,BlueprintRuntime)
```

Границы Ctags · строки 18–22

```
21 Пустое тело функции.
```

<a id="sym-1185367"></a>

## FBlueprintRuntime::ShutdownModule

Source/Runtime/BlueprintRuntime/Private/BlueprintRuntime.cpp, строка 24 · function

```
void FBlueprintRuntime::ShutdownModule()
```

AST · строки 24–28

```
25 Пустое тело функции.
```

<a id="sym-1185368"></a>

## FBlueprintRuntime::PropagateWarningSettings

Source/Runtime/BlueprintRuntime/Private/BlueprintRuntime.cpp, строка 30 · function

```
void FBlueprintRuntime::PropagateWarningSettings()
```

AST · строки 30–50

```
32 Объявляет — const UBlueprintRuntimeSettings* BlueprintRuntimeSettings = GetDefault<UBlueprintRuntimeSettings>();
35 Объявляет — TArray<FName> WarningsToTreatAsErrors;
36 Объявляет — TArray<FName> WarningsToSuppress;
38 Перебор — for (const FBlueprintWarningSettings& Setting : BlueprintRuntimeSettings->WarningSettings)
40   Если (Setting.WarningBehavior == EBlueprintWarningBehavior::Error)
42     Вызывает WarningsToTreatAsErrors.Add(Setting.WarningIdentifier)
44   Иначе
44     Если ( Setting.WarningBehavior == EBlueprintWarningBehavior::Suppress)
46       Вызывает WarningsToSuppress.Add(Setting.WarningIdentifier)
49 Вызывает FBlueprintSupport::UpdateWarningBehavior(WarningsToTreatAsErrors, WarningsToSuppress)
```

<a id="sym-1185369"></a>

## FBlueprintRuntime::GetMutableBlueprintRuntimeSettings

Source/Runtime/BlueprintRuntime/Private/BlueprintRuntime.cpp, строка 52 · function

```
UBlueprintRuntimeSettings * FBlueprintRuntime::GetMutableBlueprintRuntimeSettings()
```

AST · строки 52–55

```
54 Возвращает GetMutableDefault<UBlueprintRuntimeSettings>()
```

<a id="sym-1185370"></a>

## UBlueprintRuntimeSettings::UBlueprintRuntimeSettings

Source/Runtime/BlueprintRuntime/Private/BlueprintRuntimeSettings.cpp, строка 10 · function

```
UBlueprintRuntimeSettings::UBlueprintRuntimeSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1185371"></a>

## IBlueprintRuntime::Get

Source/Runtime/BlueprintRuntime/Public/BlueprintRuntime.h, строка 23 · function

```
IBlueprintRuntime & IBlueprintRuntime::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< IBlueprintRuntime >("BlueprintRuntime")
```

<a id="sym-1185372"></a>

## IBlueprintRuntime::PropagateWarningSettings

Source/Runtime/BlueprintRuntime/Public/BlueprintRuntime.h, строка 28 · prototype

```
void IBlueprintRuntime::PropagateWarningSettings()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1185373"></a>

## IBlueprintRuntime::GetMutableBlueprintRuntimeSettings

Source/Runtime/BlueprintRuntime/Public/BlueprintRuntime.h, строка 29 · prototype

```
UBlueprintRuntimeSettings * IBlueprintRuntime::GetMutableBlueprintRuntimeSettings()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1185374"></a>

## FBlueprintWarningSettings::GENERATED_USTRUCT_BODY

Source/Runtime/BlueprintRuntime/Public/BlueprintRuntimeSettings.h, строка 29 · prototype

```
FBlueprintWarningSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1185375"></a>

## BuildSettings::IsLicenseeVersion

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 9 · function

```
bool BuildSettings::IsLicenseeVersion()
```

AST · строки 9–12

```
11 Возвращает ENGINE_IS_LICENSEE_VERSION
```

<a id="sym-1185376"></a>

## BuildSettings::GetEngineVersionMajor

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 14 · function

```
int BuildSettings::GetEngineVersionMajor()
```

AST · строки 14–17

```
16 Возвращает ENGINE_VERSION_MAJOR
```

<a id="sym-1185377"></a>

## BuildSettings::GetEngineVersionMinor

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 19 · function

```
int BuildSettings::GetEngineVersionMinor()
```

AST · строки 19–22

```
21 Возвращает ENGINE_VERSION_MINOR
```

<a id="sym-1185378"></a>

## BuildSettings::GetEngineVersionHotfix

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 24 · function

```
int BuildSettings::GetEngineVersionHotfix()
```

AST · строки 24–27

```
26 Возвращает ENGINE_VERSION_HOTFIX
```

<a id="sym-1185379"></a>

## BuildSettings::GetEngineVersionString

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 29 · function

```
const TCHAR * BuildSettings::GetEngineVersionString()
```

Возвращает результат TEXT с аргументами ENGINE_VERSION_STRING. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TEXT(ENGINE_VERSION_STRING)
```

<a id="sym-1185380"></a>

## BuildSettings::GetCurrentChangelist

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 34 · function

```
int BuildSettings::GetCurrentChangelist()
```

AST · строки 34–37

```
36 Возвращает CURRENT_CHANGELIST
```

<a id="sym-1185381"></a>

## BuildSettings::GetCompatibleChangelist

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 39 · function

```
int BuildSettings::GetCompatibleChangelist()
```

AST · строки 39–42

```
41 Возвращает COMPATIBLE_CHANGELIST
```

<a id="sym-1185382"></a>

## BuildSettings::GetBranchName

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 44 · function

```
const TCHAR * BuildSettings::GetBranchName()
```

Возвращает результат TEXT с аргументами BRANCH_NAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает TEXT(BRANCH_NAME)
```

<a id="sym-1185383"></a>

## BuildSettings::GetBuildDate

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 49 · function

```
const TCHAR * BuildSettings::GetBuildDate()
```

Возвращает результат TEXT с аргументами __DATE__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает TEXT(__DATE__)
```

<a id="sym-1185384"></a>

## BuildSettings::GetBuildTime

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 54 · function

```
const TCHAR * BuildSettings::GetBuildTime()
```

Возвращает результат TEXT с аргументами __TIME__. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает TEXT(__TIME__)
```

<a id="sym-1185385"></a>

## BuildSettings::GetBuildVersion

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 59 · function

```
const TCHAR * BuildSettings::GetBuildVersion()
```

Возвращает результат TEXT с аргументами BUILD_VERSION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT(BUILD_VERSION)
```

<a id="sym-1185386"></a>

## BuildSettings::IsPromotedBuild

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 64 · function

```
bool BuildSettings::IsPromotedBuild()
```

AST · строки 64–67

```
66 Возвращает ENGINE_IS_PROMOTED_BUILD
```

<a id="sym-1185387"></a>

## BuildSettings::IsWithDebugInfo

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 69 · function

```
bool BuildSettings::IsWithDebugInfo()
```

AST · строки 69–72

```
71 Возвращает UE_WITH_DEBUG_INFO
```

<a id="sym-1185388"></a>

## BuildSettings::GetBuildURL

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 74 · function

```
const TCHAR * BuildSettings::GetBuildURL()
```

Возвращает результат TEXT с аргументами BUILD_SOURCE_URL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает TEXT(BUILD_SOURCE_URL)
```

<a id="sym-1185389"></a>

## BuildSettings::GetBuildUser

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 79 · function

```
const TCHAR * BuildSettings::GetBuildUser()
```

Возвращает результат TEXT с аргументами BUILD_USER. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT(BUILD_USER)
```

<a id="sym-1185390"></a>

## BuildSettings::GetBuildUserDomain

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 84 · function

```
const TCHAR * BuildSettings::GetBuildUserDomain()
```

Возвращает результат TEXT с аргументами BUILD_USERDOMAINNAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает TEXT(BUILD_USERDOMAINNAME)
```

<a id="sym-1185391"></a>

## BuildSettings::GetBuildMachine

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 89 · function

```
const TCHAR * BuildSettings::GetBuildMachine()
```

Возвращает результат TEXT с аргументами BUILD_MACHINENAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает TEXT(BUILD_MACHINENAME)
```

<a id="sym-1185392"></a>

## BuildSettings::GetLiveCodingEngineDir

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 94 · function

```
const TCHAR * BuildSettings::GetLiveCodingEngineDir()
```

AST · строки 94–101

```
96 Ветка препроцессора — #ifdef UE_LIVE_CODING_ENGINE_DIR
97   Возвращает TEXT(UE_LIVE_CODING_ENGINE_DIR)
98   Ветка препроцессора — #else
99     Возвращает nullptr
```

<a id="sym-1185393"></a>

## BuildSettings::GetLiveCodingProject

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 103 · function

```
const TCHAR * BuildSettings::GetLiveCodingProject()
```

AST · строки 103–110

```
105 Ветка препроцессора — #ifdef UE_LIVE_CODING_PROJECT
106   Возвращает TEXT(UE_LIVE_CODING_PROJECT)
107   Ветка препроцессора — #else
108     Возвращает nullptr
```

<a id="sym-1185394"></a>

## BuildSettings::GetPersistentAllocatorReserveSize

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 112 · function

```
uint64 BuildSettings::GetPersistentAllocatorReserveSize()
```

AST · строки 112–115

```
114 Возвращает UE_PERSISTENT_ALLOCATOR_RESERVE_SIZE
```

<a id="sym-1185395"></a>

## BuildSettings::GetVfsPaths

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 117 · function

```
const char * BuildSettings::GetVfsPaths()
```

AST · строки 117–120

```
119 Возвращает UE_VFS_PATHS
```

<a id="sym-1185396"></a>

## BuildSettings::GetVfsPathsWide

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 122 · function

```
const TCHAR * BuildSettings::GetVfsPathsWide()
```

Возвращает результат TEXT с аргументами UE_VFS_PATHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает TEXT(UE_VFS_PATHS)
```

<a id="sym-1185397"></a>

## BuildSettings::GetVariable

Source/Runtime/BuildSettings/Private/BuildSettings.cpp, строка 127 · function

```
bool BuildSettings::GetVariable(const TCHAR * InName,TCHAR * OutValue,int OutValueCapacity)
```

AST · строки 127–163

```
129 Ветка препроцессора — #ifdef UE_BUILDSETTINGS_VARIABLES
130   Объявляет — const TCHAR* Name = TEXT(UE_BUILDSETTINGS_VARIABLES);
131   Цикл с условием — while (true)
133     Объявляет — const TCHAR* NameEnd = FCString::Strchr(Name, ';');
134     Если (!NameEnd)
136       Возвращает false
139     Объявляет — const TCHAR* Value = NameEnd + 1;
140     Объявляет — const TCHAR* ValueEnd = FCString::Strchr(Value, ';');
142     Объявляет — FStringView NameView(Name, int32(NameEnd - Name));
143     Если (NameView.Equals(InName))
145       Если (OutValue)
147         Объявляет — FStringView ValueView(Value, int32(ValueEnd - Value));
149         Вызывает checkf(OutValueCapacity > ValueView.Len(), TEXT("Capacity of string sent in to BuildSettings::GetVariable is too short"))
151         Объявляет — int32 CopyCount = ValueView.CopyString(OutValue, OutValueCapacity, 0);
152         Записывает в OutValue[CopyCount] значение 0
154       Возвращает true
157     Записывает в Name значение ValueEnd + 1
162 Возвращает false
```

<a id="sym-1185398"></a>

## BuildSettings::IsLicenseeVersion

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 17 · prototype

```
bool BuildSettings::IsLicenseeVersion()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185375)

Комментарий исходника

```
Determines if the changelist version numbers are from a licensee Perforce server. For the same major/minor/patch release of the engine, licensee changelists are always 
considered newer than Epic changelists for engine versions. This follows the assumption that content is developed by Epic leading up to a release, and which 
point we lock compatibility, and any subsequent licensee modifications to the engine will have a superset of its functionality even if the changelist 
numbers are lower.

@return Whether the changelist version numbers are from a licensee Perforce server
```

<a id="sym-1185399"></a>

## BuildSettings::GetEngineVersionMajor

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 24 · prototype

```
int BuildSettings::GetEngineVersionMajor()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185376)

Комментарий исходника

```
The major engine version.

@return The major part of the engine version
```

<a id="sym-1185400"></a>

## BuildSettings::GetEngineVersionMinor

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 31 · prototype

```
int BuildSettings::GetEngineVersionMinor()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185377)

Комментарий исходника

```
The minor engine version.

@return The minor part of the engine version
```

<a id="sym-1185401"></a>

## BuildSettings::GetEngineVersionHotfix

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 38 · prototype

```
int BuildSettings::GetEngineVersionHotfix()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185378)

Комментарий исходника

```
The hotfix engine version.

@return The hotfix patch part of the engine version
```

<a id="sym-1185402"></a>

## BuildSettings::GetEngineVersionString

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 45 · prototype

```
const TCHAR * BuildSettings::GetEngineVersionString()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185379)

Комментарий исходника

```
The engine version.

@return The engine version as a string in the format MAJOR.MINOR.HOTFIX-BUILD_VERSION
```

<a id="sym-1185403"></a>

## BuildSettings::GetCurrentChangelist

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 55 · prototype

```
int BuildSettings::GetCurrentChangelist()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185380)

Комментарий исходника

```
The Perforce changelist being compiled. Use this value advisedly; it does not take into account out-of-order commits to engine release branches over 
development branches, licensee versions, or whether the engine version has been locked to maintain compatibility with a previous engine release. Prefer
BUILD_VERSION where a unique, product-specific identifier is required, or FEngineVersion::CompatibleWith() where relational comparisons between two 
versions is required.

@return The changelist number being compiled
```

<a id="sym-1185404"></a>

## BuildSettings::GetCompatibleChangelist

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 64 · prototype

```
int BuildSettings::GetCompatibleChangelist()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185381)

Комментарий исходника

```
The compatible changelist version of the engine. This number identifies a particular API revision, and is used to determine module and package backwards 
compatibility. Hotfixes should retain the compatible version of the original release. This define is parsed by the build tools, and should be a number or 
BUILT_FROM_CHANGELIST, defined in this particular order for each alternative.

@return The changelist number that this engine version is compatible with
```

<a id="sym-1185405"></a>

## BuildSettings::GetBranchName

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 71 · prototype

```
const TCHAR * BuildSettings::GetBranchName()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185382)

Комментарий исходника

```
The branch that this program is being built from.

@return Name of the current branch, with slashes escaped as '+' characters.
```

<a id="sym-1185406"></a>

## BuildSettings::GetBuildDate

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 78 · prototype

```
const TCHAR * BuildSettings::GetBuildDate()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185383)

Комментарий исходника

```
The date timestamp of this build. Derived from the compiler's __DATE__ macro, so only updated when the BuildSettings module is rebuilt (ie. whenever CL changes, etc...)

@return String representing the build timestamp
```

<a id="sym-1185407"></a>

## BuildSettings::GetBuildTime

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 85 · prototype

```
const TCHAR * BuildSettings::GetBuildTime()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185384)

Комментарий исходника

```
The time timestamp of this build. Derived from the compiler's __TIME__ macro, so only updated when the BuildSettings module is rebuilt (ie. whenever CL changes, etc...)

@return String representing the build timestamp
```

<a id="sym-1185408"></a>

## BuildSettings::GetBuildVersion

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 92 · prototype

```
const TCHAR * BuildSettings::GetBuildVersion()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185385)

Комментарий исходника

```
Retrieves the user-defined build version for this application.

@return The current build version
```

<a id="sym-1185409"></a>

## BuildSettings::IsPromotedBuild

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 99 · prototype

```
bool BuildSettings::IsPromotedBuild()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185386)

Комментарий исходника

```
Identifies whether this build is a promoted build; a formal build of the engine from a clean source sync.

@return True if this is a promoted build of the engine.
```

<a id="sym-1185410"></a>

## BuildSettings::IsWithDebugInfo

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 104 · prototype

```
bool BuildSettings::IsWithDebugInfo()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185387)

Комментарий исходника

```
Identifies whether this build was compiled with or without debug info. (e.g. pdb files on Microsoft platforms)
```

<a id="sym-1185411"></a>

## BuildSettings::GetBuildURL

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 109 · prototype

```
const TCHAR * BuildSettings::GetBuildURL()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185388)

Комментарий исходника

```
Returns a URL where the job which created these binaries on an automation system (e.g. Horde) can be found, or an empty string.
```

<a id="sym-1185412"></a>

## BuildSettings::GetBuildUser

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 114 · prototype

```
const TCHAR * BuildSettings::GetBuildUser()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185389)

Комментарий исходника

```
Returns the name of the user which created these binaries
```

<a id="sym-1185413"></a>

## BuildSettings::GetBuildUserDomain

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 119 · prototype

```
const TCHAR * BuildSettings::GetBuildUserDomain()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185390)

Комментарий исходника

```
Returns the domain name of the user which created these binaries
```

<a id="sym-1185414"></a>

## BuildSettings::GetBuildMachine

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 124 · prototype

```
const TCHAR * BuildSettings::GetBuildMachine()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185391)

Комментарий исходника

```
Returns the name of the machine which created these binaries
```

<a id="sym-1185415"></a>

## BuildSettings::GetLiveCodingEngineDir

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 129 · prototype

```
const TCHAR * BuildSettings::GetLiveCodingEngineDir()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185392)

Комментарий исходника

```
Returns the live coding engine dir. Only set in monolithic builds (live coding engine dir is calculated differently in modular builds)
```

<a id="sym-1185416"></a>

## BuildSettings::GetLiveCodingProject

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 134 · prototype

```
const TCHAR * BuildSettings::GetLiveCodingProject()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185393)

Комментарий исходника

```
Returns the live coding project. Only set in monolithic builds
```

<a id="sym-1185417"></a>

## BuildSettings::GetPersistentAllocatorReserveSize

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 139 · prototype

```
uint64 BuildSettings::GetPersistentAllocatorReserveSize()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185394)

Комментарий исходника

```
Persistent linear allocator reserve size. Stored here to prevent rebuilds of Core when switching between projects
```

<a id="sym-1185418"></a>

## BuildSettings::GetVfsPaths

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 144 · prototype

```
const char * BuildSettings::GetVfsPaths()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185395)

Комментарий исходника

```
Semicolon separated string containing virtual;local;virtual;local; paths. Ends with semicolon
```

<a id="sym-1185419"></a>

## BuildSettings::GetVfsPathsWide

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 149 · prototype

```
const TCHAR * BuildSettings::GetVfsPathsWide()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185396)

Комментарий исходника

```
Semicolon separated string containing virtual;local;virtual;local; paths. Ends with semicolon
```

<a id="sym-1185420"></a>

## BuildSettings::GetVariable

Source/Runtime/BuildSettings/Public/BuildSettings.h, строка 154 · prototype

```
bool BuildSettings::GetVariable(const TCHAR * InName,TCHAR * OutValue,int OutValueCapacity)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185397)

Комментарий исходника

```
Returns true if variable exists. Writes value into OutValue if not null
```

<a id="sym-1185421"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CEF3Utils/Private/CEF3Utils.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogCEF3Utils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1185422"></a>

## IMPLEMENT_MODULE

Source/Runtime/CEF3Utils/Private/CEF3Utils.cpp, строка 34 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,CEF3Utils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1185423"></a>

## CEF3Utils::LoadDllCEF

Source/Runtime/CEF3Utils/Private/CEF3Utils.cpp, строка 52 · function

```
void * CEF3Utils::LoadDllCEF(const FString & Path)
```

AST · строки 52–67

```
54 Если (Path.IsEmpty())
56   Возвращает nullptr
58 Объявляет — void* Handle = FPlatformProcess::GetDllHandle(*Path);
59 Если (!Handle)
61   Объявляет — int32 ErrorNum = FPlatformMisc::GetLastError();
62   Объявляет — TCHAR ErrorMsg[1024];
63   Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorMsg, 1024, ErrorNum)
64   Вызывает UE_LOGF(LogCEF3Utils, Error, "Failed to get CEF3 DLL handle for %ls: %ls (%d)", *Path, ErrorMsg, ErrorNum)
66 Возвращает Handle
```

<a id="sym-1185424"></a>

## CEF3Utils::LoadCEF3Modules

Source/Runtime/CEF3Utils/Private/CEF3Utils.cpp, строка 69 · function

```
bool CEF3Utils::LoadCEF3Modules(bool bIsMainApp)
```

AST с фрагментами · строки 69–127

```
71 Ветка препроцессора — #if PLATFORM_WINDOWS
72   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
73     Записывает в DllPath значение FPaths::Combine(*FPaths::EngineDir(), TEXT("Binaries/ThirdParty/CEF3/WinArm64"), CEF_VERSION_DIR)
74     Ветка препроцессора — #else
75       Записывает в DllPath значение FPaths::Combine(*FPaths::EngineDir(), TEXT("Binaries/ThirdParty/CEF3/Win64"), CEF_VERSION_DIR CEF_VERSION_SUFFIX)
78   Вызывает FPlatformProcess::PushDllDirectory(*DllPath)
79   Записывает в CEF3DLLHandle значение LoadDllCEF(FPaths::Combine(*DllPath, TEXT("libcef.dll")))
80   Если (CEF3DLLHandle)
82     Записывает в ElfHandle значение LoadDllCEF(FPaths::Combine(*DllPath, TEXT("chrome_elf.dll")))
83     Записывает в D3DHandle значение LoadDllCEF(FPaths::Combine(*DllPath, TEXT("d3dcompiler_47.dll")))
84     Записывает в GLESHandle значение LoadDllCEF(FPaths::Combine(*DllPath, TEXT("libGLESv2.dll")))
85     Записывает в EGLHandle значение LoadDllCEF(FPaths::Combine(*DllPath, TEXT("libEGL.dll")))
87   Вызывает FPlatformProcess::PopDllDirectory(*DllPath)
88   Записывает в DllPath значение FPaths::ConvertRelativePathToFull(DllPath)
89   Возвращает CEF3DLLHandle != nullptr
90   Ветка препроцессора — #elif PLATFORM_MAC
92     Записывает в CEFLibraryLoader значение new CefScopedLibraryLoader()
95     Записывает в FrameworkPath значение FPaths::Combine(FPaths::GetPath(FPlatformProcess::ExecutablePath()), CEF3_BUNDLE_EXE)
96     Если (!FPaths::FileExists(FrameworkPath))
98       Записывает в FrameworkPath значение (FPaths::Combine(*FPaths::EngineDir(), CEF3_FRAMEWORK_EXE))
100     Записывает в FrameworkPath значение FPaths::ConvertRelativePathToFull(FrameworkPath)
102     Объявляет — bool bLoaderInitialized = false;
103     Если (bIsMainApp)
106       Записывает в bLoaderInitialized значение CEFLibraryLoader->LoadInMain(TCHAR_TO_ANSI(*FrameworkPath))
107       Если (!bLoaderInitialized)
109         Вызывает UE_LOGF(LogCEF3Utils, Error, "Chromium loader initialization failed")
112     Иначе
114       Записывает в bLoaderInitialized значение CEFLibraryLoader->LoadInHelper(TCHAR_TO_ANSI(*FrameworkPath))
115       Если (!bLoaderInitialized)
117         Вызывает UE_LOGF(LogCEF3Utils, Error, "Chromium helper loader initialization failed")
120     Возвращает bLoaderInitialized
121     Ветка препроцессора — #elif PLATFORM_LINUX
122       Возвращает true
123       Ветка препроцессора — #else
125         Возвращает false
```

<a id="sym-1185425"></a>

## CEF3Utils::UnloadCEF3Modules

Source/Runtime/CEF3Utils/Private/CEF3Utils.cpp, строка 129 · function

```
void CEF3Utils::UnloadCEF3Modules()
```

AST · строки 129–146

```
131 Ветка препроцессора — #if PLATFORM_WINDOWS
132   Вызывает FPlatformProcess::FreeDllHandle(CEF3DLLHandle)
133   Записывает в CEF3DLLHandle значение nullptr
134   Вызывает FPlatformProcess::FreeDllHandle(ElfHandle)
135   Записывает в ElfHandle значение nullptr
136   Вызывает FPlatformProcess::FreeDllHandle(D3DHandle)
137   Записывает в D3DHandle значение nullptr
138   Вызывает FPlatformProcess::FreeDllHandle(GLESHandle)
139   Записывает в GLESHandle значение nullptr
140   Вызывает FPlatformProcess::FreeDllHandle(EGLHandle)
141   Записывает в EGLHandle значение nullptr
142   Ветка препроцессора — #elif PLATFORM_MAC
143     Операция — delete CEFLibraryLoader
144     Записывает в CEFLibraryLoader значение nullptr
```

<a id="sym-1185426"></a>

## CEF3Utils::GetCEF3ModuleHandle

Source/Runtime/CEF3Utils/Private/CEF3Utils.cpp, строка 149 · function

```
void * CEF3Utils::GetCEF3ModuleHandle()
```

AST · строки 149–152

```
151 Возвращает CEF3DLLHandle
```

<a id="sym-1185427"></a>

## CEF3Utils::GetCEF3ModulePath

Source/Runtime/CEF3Utils/Private/CEF3Utils.cpp, строка 155 · function

```
FString CEF3Utils::GetCEF3ModulePath()
```

AST · строки 155–165

```
157 Ветка препроцессора — #if PLATFORM_WINDOWS
158   Возвращает DllPath
159   Ветка препроцессора — #elif PLATFORM_MAC
160     Возвращает FrameworkPath
161     Ветка препроцессора — #elif PLATFORM_LINUX
162       Возвращает FString()
163       Ветка препроцессора — #else
```

<a id="sym-1185428"></a>

## CEF3Utils::BackupCEF3Logfile

Source/Runtime/CEF3Utils/Private/CEF3Utils.cpp, строка 167 · function

```
void CEF3Utils::BackupCEF3Logfile(const FString & LogFilePath)
```

AST · строки 167–183

```
169 Объявляет — const FString Cef3LogFile = FPaths::Combine(*LogFilePath,TEXT("cef3.log"));
170 Объявляет — IFileManager& FileManager = IFileManager::Get();
171 Если (FileManager.FileSize(*Cef3LogFile) > 0)
173   Объявляет — FString Name, Extension;
174   Вызывает FString(Cef3LogFile).Split(TEXT("."), &Name, &Extension, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
175   Объявляет — FDateTime OriginalTime = FileManager.GetTimeStamp(*Cef3LogFile);
176   Объявляет — FString BackupFilename = FString::Printf(TEXT("%s%s%s.%s"), *Name, BACKUP_LOG_FILENAME_POSTFIX, *OriginalTime.ToString(), *Extension);
178   Если (!FileManager.Move(*BackupFilename, *Cef3LogFile, false, false, false, true))
180     Вызывает UE_LOGF(LogCEF3Utils, Warning, "Failed to backup cef3.log")
```

<a id="sym-1185429"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CEF3Utils/Private/CEF3UtilsLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCEF3Utils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1185430"></a>

## NSApplication

Source/Runtime/CEF3Utils/Private/Mac/MacCefApplicationCategory.cpp, строка 19 · function

```
THIRD_PARTY_INCLUDES_START PRAGMA_DISABLE_DEPRECATION_WARNINGS PRAGMA_ENABLE_DEPRECATION_WARNINGS THIRD_PARTY_INCLUDES_END@interface NSApplication(CEF3UtilsApplication)
```

Границы Ctags · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1185431"></a>

## CEF3Utils::LoadCEF3Modules

Source/Runtime/CEF3Utils/Public/CEF3Utils.h, строка 15 · prototype

```
bool CEF3Utils::LoadCEF3Modules(bool bIsMainApp)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185424)

Комментарий исходника

```
Load the required modules for CEF3, returns false if we fail to load the cef library
```

<a id="sym-1185432"></a>

## CEF3Utils::UnloadCEF3Modules

Source/Runtime/CEF3Utils/Public/CEF3Utils.h, строка 20 · prototype

```
void CEF3Utils::UnloadCEF3Modules()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185425)

Комментарий исходника

```
Unload the required modules for CEF3
```

<a id="sym-1185433"></a>

## CEF3Utils::GetCEF3ModuleHandle

Source/Runtime/CEF3Utils/Public/CEF3Utils.h, строка 26 · prototype

```
void * CEF3Utils::GetCEF3ModuleHandle()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185426)

Комментарий исходника

```
Get the module (dll) handle to the loaded CEF3 module, will be null if not loaded
```

<a id="sym-1185434"></a>

## CEF3Utils::GetCEF3ModulePath

Source/Runtime/CEF3Utils/Public/CEF3Utils.h, строка 32 · prototype

```
FString CEF3Utils::GetCEF3ModulePath()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185427)

Комментарий исходника

```
Get the module loaded path
```

<a id="sym-1185435"></a>

## CEF3Utils::BackupCEF3Logfile

Source/Runtime/CEF3Utils/Public/CEF3Utils.h, строка 38 · prototype

```
void CEF3Utils::BackupCEF3Logfile(const FString & LogFilePath)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185428)

Комментарий исходника

```
Move the current cef3.log file to a backup file, so CEF makes a new log when it starts up.
This backup file is then cleaned up by the logic in FMaintenance::DeleteOldLogs()
```

<a id="sym-1185436"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogCUDA)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1185437"></a>

## FCUDAModule::StartupModule

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 33 · function

```
void FCUDAModule::StartupModule()
```

AST · строки 33–52

```
38 Если (LoadCuda() == true)
40   Если (!GEngine || !GEngine->IsInitialized())
42     Записывает в PostEngineInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FCUDAModule::InitCuda)
44     Вызывает UE_LOGF(LogCUDA, Display, "CUDA module ready pending PostEngineInit.")
46   Иначе
48     Вызывает FCUDAModule::InitCuda()
49     Вызывает UE_LOGF(LogCUDA, Display, "CUDA module loading directly as PostEngineInit has passed.")
```

<a id="sym-1185438"></a>

## FCUDAModule::ShutdownModule

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 54 · function

```
void FCUDAModule::ShutdownModule()
```

AST · строки 54–63

```
56 Вызывает UnloadCuda()
58 Если (PostEngineInitHandle.IsValid())
60   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
61   Вызывает PostEngineInitHandle.Reset()
```

<a id="sym-1185439"></a>

## FCUDAModule::IsAvailable

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 65 · function

```
bool FCUDAModule::IsAvailable()
```

AST · строки 65–68

```
67 Возвращает (DriverLibrary != nullptr)
```

<a id="sym-1185440"></a>

## FCUDAModule::DriverAPI

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 70 · function

```
const CUDA_DRIVER_API_FUNCTION_LIST * FCUDAModule::DriverAPI()
```

Применяет унарный оператор & к DriverApiPtrs и возвращает результат.

AST · строки 70–73

```
72 Возвращает &DriverApiPtrs
```

<a id="sym-1185441"></a>

## FCUDAModule::LoadCuda

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 75 · function

```
bool FCUDAModule::LoadCuda()
```

AST · строки 75–105

```
78 Вызывает UnloadCuda()
81 Записывает в DriverLibrary значение OpenCudaDriverLibrary()
82 Если (DriverLibrary)
85   Вызывает LoadCudaDriverFunctions(DriverLibrary, &DriverApiPtrs)
88   Объявляет — int driverVersion = -1;
89   Если (DriverApiPtrs.cuDriverGetVersion != nullptr)
91     Если (DriverApiPtrs.cuDriverGetVersion(&driverVersion) == CUDA_SUCCESS)
93       Если (driverVersion >= CUDA_MINIMUM_REQUIRED_VERSION)
95         Возвращает true
101   Вызывает UnloadCuda()
104 Возвращает false
```

<a id="sym-1185442"></a>

## FCUDAModule::UnloadCuda

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 107 · function

```
void FCUDAModule::UnloadCuda()
```

AST · строки 107–118

```
110 Если (DriverLibrary != nullptr)
112   Вызывает CloseCudaLibrary(DriverLibrary)
113   Записывает в DriverLibrary значение nullptr
117 Вызывает FMemory::Memset(&DriverApiPtrs, 0, sizeof(CUDA_DRIVER_API_FUNCTION_LIST))
```

<a id="sym-1185443"></a>

## FCUDAModule::IsDeviceIndexRHISelected

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 120 · function

```
bool FCUDAModule::IsDeviceIndexRHISelected(int DeviceIndex)
```

AST · строки 120–145

```
122 Ветка препроцессора — #ifdef _MSC_VER
123   Операция — # pragma warning(push)
124   Операция — # pragma warning(disable:6398) // The address-of a field cannot be null in well-defined code
126 Если (DriverLibrary == nullptr || &DriverApiPtrs == nullptr)
128   Вызывает UE_LOGF(LogCUDA, Warning, "Failed to check IsRHISelectedDevice at %ls:%u", ANSI_TO_TCHAR(__FILE__), __LINE__)
129   Возвращает false
131 Ветка препроцессора — #ifdef _MSC_VER
132   Операция — # pragma warning(pop)
136 Объявляет — CUdevice cuDevice;
137 Объявляет — CUresult getDeviceErr = DriverApiPtrs.cuDeviceGet(&cuDevice, DeviceIndex);
138 Если (getDeviceErr != CUDA_SUCCESS)
140   Вызывает UE_LOGF(LogCUDA, Warning, "Could not get CUDA device at device %d.", DeviceIndex)
141   Возвращает false
144 Возвращает IsRHISelectedDevice(cuDevice)
```

<a id="sym-1185444"></a>

## FCUDAModule::IsRHISelectedDevice

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 147 · function

```
bool FCUDAModule::IsRHISelectedDevice(CUdevice cuDevice)
```

AST с фрагментами · строки 147–252

```
149 Ветка препроцессора — #if PLATFORM_SUPPORTS_CUDA
150   Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
153   Если (RHIType == ERHIInterfaceType::Vulkan)
155     Объявляет — uint8 deviceUUID[16];
158     Вызывает FMemory::Memcpy(deviceUUID, GetIVulkanDynamicRHI()->RHIGetVulkanDeviceUUID(), 16)
161     Объявляет — CUuuid cudaDeviceUUID;
162     Объявляет — CUresult getUuidErr = DriverApiPtrs.cuDeviceGetUuid(&cudaDeviceUUID, cuDevice);
163     Если (getUuidErr != CUDA_SUCCESS)
165       Вызывает UE_LOGF(LogCUDA, Warning, "Could not get CUDA device UUID at device %d.", cuDevice)
166       Возвращает false
170     Возвращает FMemory::Memcmp(&cudaDeviceUUID, deviceUUID, 16) == 0
172   Фрагмент с неоднозначным синтаксисом — else
173   Ветка препроцессора — #if PLATFORM_WINDOWS
175     Если (RHIType == ERHIInterfaceType::D3D11)
177       Объявляет — char* DeviceLuid = new char[64];
178       Объявляет — unsigned int DeviceNodeMask;
179       Объявляет — CUresult getLuidErr = DriverApiPtrs.cuDeviceGetLuid(DeviceLuid, &DeviceNodeMask, cuDevice);
180       Если (getLuidErr != CUDA_SUCCESS)
182         Вызывает UE_LOGF(LogCUDA, Warning, "Could not get CUDA device LUID at device %d.", cuDevice)
183         Возвращает false
186       Объявляет — ID3D11Device* NativeD3D11Device = GetID3D11DynamicRHI()->RHIGetDevice();
188       Объявляет — TRefCountPtr<IDXGIDevice> DXGIDevice;
190       Объявляет — HRESULT Result = NativeD3D11Device->QueryInterface(__uuidof(IDXGIDevice), (void**)DXGIDevice.GetInitReference());
191       Если (FAILED(Result))
193         Вызывает UE_LOGF(LogCUDA, Error, "Failed to get DXGIDevice when trying to resolve to CUDA device at %ls:%u \n with error %u", ANSI_TO_TCHAR(__FILE__), __LINE__, Result)
194         Возвращает false
199       Объявляет — TRefCountPtr<IDXGIAdapter> DXGIAdapter;
200       Вызывает DXGIDevice->GetAdapter((IDXGIAdapter**)DXGIAdapter.GetInitReference())
202       Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
203       Вызывает DXGIAdapter->GetDesc(&AdapterDesc)
205       Объявляет — LUID AdapterLUID = AdapterDesc.AdapterLuid;
207       Возвращает ((memcmp(&AdapterLUID.LowPart, DeviceLuid, sizeof(AdapterLUID.LowPart)) == 0) && (memcmp(&AdapterLUID.HighPart, DeviceLuid + sizeof(AdapterLUID.LowPart), sizeof(AdapterLUID.HighPart)) == 0))
216     Иначе
216       Если (RHIType == ERHIInterfaceType::D3D12)
218         Объявляет — char* DeviceLuid = new char[64];
219         Объявляет — unsigned int DeviceNodeMask;
220         Объявляет — CUresult getLuidErr = DriverApiPtrs.cuDeviceGetLuid(DeviceLuid, &DeviceNodeMask, cuDevice);
221         Если (getLuidErr != CUDA_SUCCESS)
223           Вызывает UE_LOGF(LogCUDA, Warning, "Could not get CUDA device LUID at device %d.", cuDevice)
224           Возвращает false
227         Объявляет — ID3D12Device* NativeD3D12Device = GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU();
229         Объявляет — LUID AdapterLUID = NativeD3D12Device->GetAdapterLuid();
231         Возвращает ((memcmp(&AdapterLUID.LowPart, DeviceLuid, sizeof(AdapterLUID.LowPart)) == 0) && (memcmp(&AdapterLUID.HighPart, DeviceLuid + sizeof(AdapterLUID.LowPart), sizeof(AdapterLUID.HighPart)) == 0))
239       Иначе
239         Если (RHIType == ERHIInterfaceType::OpenGL)
241           Вызывает UE_LOGF(LogCUDA, Warning, "CUDA is unsupported on OpenGL.")
242           Возвращает false
244     Фрагмент с неоднозначным синтаксисом — else
248 Вызывает UE_LOGF(LogCUDA, Warning, "Unsupported RHI or Platform for CUDA.")
251 Возвращает false
```

<a id="sym-1185445"></a>

## FCUDAModule::InitCuda

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 254 · function

```
void FCUDAModule::InitCuda()
```

AST · строки 254–380

```
257 Если (PostEngineInitHandle.IsValid())
259   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle)
260   Вызывает PostEngineInitHandle.Reset()
267 Если (!IsRHIDeviceNVIDIA())
269   Вызывает UE_LOGF(LogCUDA, Display, "RHI device not NVIDIA unloading CUDA support")
270   Вызывает UnloadCuda()
271   Завершает вызов без значения
275 Записывает в rhiDeviceIndex значение -1
277 Ветка препроцессора — #if PLATFORM_SUPPORTS_CUDA
280   Вызывает UE_LOGF(LogCUDA, Display, "Initialising CUDA API...")
282   Объявляет — CUresult err = DriverApiPtrs.cuInit(0);
283   Если (err == CUDA_SUCCESS)
285     Вызывает UE_LOGF(LogCUDA, Display, "CUDA API initialised successfully.")
287   Иначе
289     Вызывает UE_LOGF(LogCUDA, Error, "CUDA API failed to initialise.")
290     Вызывает UnloadCuda()
291     Завершает вызов без значения
296   Объявляет — int device_count = 0;
297   Объявляет — CUresult deviceCountErr = DriverApiPtrs.cuDeviceGetCount(&device_count);
298   Если (deviceCountErr == CUDA_SUCCESS)
300     Вызывает UE_LOGF(LogCUDA, Display, "Found %d CUDA capable devices.", device_count)
302   Иначе
304     Вызывает UE_LOGF(LogCUDA, Error, "Could not count how many graphics devices there are using CUDA.")
307   Если (device_count == 0)
309     Вызывает UE_LOGF(LogCUDA, Error, "There are no available device(s) that support CUDA. If that is untrue check CUDA is installed.")
310     Завершает вызов без значения
313   Объявляет — CUdevice cuDevice;
314   Объявляет — CUcontext cudaContext;
317   Цикл — for (int current_device = 0; current_device < device_count; ++current_device)
320     Объявляет — CUresult getDeviceErr = DriverApiPtrs.cuDeviceGet(&cuDevice, current_device);
321     Если (getDeviceErr != CUDA_SUCCESS)
323       Вызывает UE_LOGF(LogCUDA, Warning, "Could not get CUDA device at device %d.", current_device)
324       Переходит к следующей итерации — continue;
328     Объявляет — char deviceNameArr[256];
329     Объявляет — CUresult getNameErr = DriverApiPtrs.cuDeviceGetName(deviceNameArr, 256, cuDevice);
330     Объявляет — FString deviceName;
331     Если (getNameErr == CUDA_SUCCESS)
333       Записывает в deviceName значение FString(UTF8_TO_TCHAR(deviceNameArr))
334       Вызывает UE_LOGF(LogCUDA, Display, "Found device %d called \"%ls\".", current_device, *deviceName)
336     Иначе
338       Вызывает UE_LOGF(LogCUDA, Warning, "Could not get name of CUDA device %d.", current_device)
342     Если (this->IsRHISelectedDevice(cuDevice))
344       Вызывает UE_LOGF(LogCUDA, Display, "Attempting to create CUDA context on GPU Device %d...", current_device)
346       Объявляет — CUresult createCtxErr = DriverApiPtrs.cuCtxCreate(&cudaContext, 0, current_device);
347       Если (createCtxErr == CUDA_SUCCESS)
349         Вызывает UE_LOGF(LogCUDA, Display, "Created CUDA context on device \"%ls\".", *deviceName)
350         Вызывает contextMap.Add(current_device, cudaContext)
351         Записывает в rhiDeviceIndex значение current_device
352         Выходит из ближайшего цикла или switch — break;
354       Иначе
356         Вызывает UE_LOGF(LogCUDA, Error, "CUDA module could not create CUDA context on RHI device \"%ls\".", *deviceName)
357         Завершает вызов без значения
360     Иначе
362       Вызывает UE_LOGF(LogCUDA, Verbose, "CUDA device %d \"%ls\" does not match RHI device.", current_device, *deviceName)
366   Если (rhiDeviceIndex == -1)
368     Вызывает UE_LOGF(LogCUDA, Error, "CUDA module failed to create a CUDA context on the RHI selected device.")
369     Завершает вызов без значения
371   Иначе
373     Вызывает OnPostCUDAInit.Broadcast()
375   Ветка препроцессора — #else
377     Вызывает UE_LOGF(LogCUDA, Error, "CUDA attemped to be initialized on unsupported Platform (Currently supported platforms are Win32, Win64, Linux and LinuxAArch64).")
```

<a id="sym-1185446"></a>

## FCUDAModule::GetCudaContext

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 382 · function

```
CUcontext FCUDAModule::GetCudaContext()
```

AST · строки 382–397

```
384 Если (IsAvailable() == false)
386   Вызывает UE_LOGF(LogCUDA, Error, "You have requested a CUDA context when the CUDA Driver API is not loaded.")
387   Возвращает nullptr
390 Если (rhiDeviceIndex == -1)
392   Вызывает UE_LOGF(LogCUDA, Error, "You have requested a CUDA context when the RHI selected device does not have a CUDA context, did initialisation fail?")
393   Возвращает nullptr
396 Возвращает contextMap[rhiDeviceIndex]
```

<a id="sym-1185447"></a>

## FCUDAModule::GetCudaDeviceIndex

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 399 · function

```
uint32 FCUDAModule::GetCudaDeviceIndex() const
```

AST · строки 399–402

```
401 Возвращает rhiDeviceIndex
```

<a id="sym-1185448"></a>

## FCUDAModule::GetCudaContextForDevice

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 404 · function

```
CUcontext FCUDAModule::GetCudaContextForDevice(int DeviceIndex)
```

AST · строки 404–428

```
406 Если (IsAvailable() == false)
408   Вызывает UE_LOGF(LogCUDA, Fatal, "You have requested a CUDA context when the CUDA Driver API is not loaded.")
411 Если (!contextMap.Contains(DeviceIndex))
413   Объявляет — CUcontext cudaContext = nullptr;
414   Объявляет — CUresult createCtxErr = DriverApiPtrs.cuCtxCreate(&cudaContext, 0, DeviceIndex);
415   Если (createCtxErr == CUDA_SUCCESS)
417     Вызывает UE_LOGF(LogCUDA, Display, "Created a new CUDA context on device %d on request.", DeviceIndex)
418     Вызывает contextMap.Add(DeviceIndex, cudaContext)
420   Иначе
422     Вызывает UE_LOGF(LogCUDA, Error, "Failed to create a CUDA context on device %d on request.", DeviceIndex)
423     Возвращает cudaContext
427 Возвращает contextMap[DeviceIndex]
```

<a id="sym-1185449"></a>

## IMPLEMENT_MODULE

Source/Runtime/CUDA/Source/Private/CudaModule.cpp, строка 430 · prototype

```
IMPLEMENT_MODULE(FCUDAModule,CUDA)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1185450"></a>

## OpenCudaDriverLibrary

Source/Runtime/CUDA/Source/Private/CudaWrapper.cpp, строка 8 · function

```
void * OpenCudaDriverLibrary()
```

AST · строки 8–15

```
10 Ветка препроцессора — #ifdef _WIN32
11   Возвращает FPlatformProcess::GetDllHandle(TEXT("nvcuda.dll"))
12   Ветка препроцессора — #else
13     Возвращает FPlatformProcess::GetDllHandle(TEXT("libcuda.so"))
```

<a id="sym-1185451"></a>

## LoadCudaDriverFunctions

Source/Runtime/CUDA/Source/Private/CudaWrapper.cpp, строка 17 · function

```
bool LoadCudaDriverFunctions(void * library,CUDA_DRIVER_API_FUNCTION_LIST * funcList)
```

AST · строки 17–353

```
19 Если (library == nullptr || funcList == nullptr)
20   Возвращает false
23 Записывает в funcList->cuGetErrorString значение (PFNCUGETERRORSTRING)(FPlatformProcess::GetDllExport(library, TEXT("cuGetErrorString")))
24 Записывает в funcList->cuGetErrorName значение (PFNCUGETERRORNAME)(FPlatformProcess::GetDllExport(library, TEXT("cuGetErrorName")))
25 Записывает в funcList->cuInit значение (PFNCUINIT)(FPlatformProcess::GetDllExport(library, TEXT("cuInit")))
26 Записывает в funcList->cuDriverGetVersion значение (PFNCUDRIVERGETVERSION)(FPlatformProcess::GetDllExport(library, TEXT("cuDriverGetVersion")))
27 Записывает в funcList->cuDeviceGet значение (PFNCUDEVICEGET)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGet")))
28 Записывает в funcList->cuDeviceGetCount значение (PFNCUDEVICEGETCOUNT)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetCount")))
29 Записывает в funcList->cuDeviceGetName значение (PFNCUDEVICEGETNAME)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetName")))
30 Записывает в funcList->cuDeviceGetUuid значение (PFNCUDEVICEGETUUID)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetUuid")))
31 Записывает в funcList->cuDeviceGetLuid значение (PFNCUDEVICEGETLUID)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetLuid")))
32 Записывает в funcList->cuDeviceTotalMem значение (PFNCUDEVICETOTALMEM)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceTotalMem_v2")))
33 Записывает в funcList->cuDeviceGetTexture1DLinearMaxWidth значение (PFNCUDEVICEGETTEXTURE1DLINEARMAXWIDTH)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetTexture1DLinearMaxWidth")))
34 Записывает в funcList->cuDeviceGetAttribute значение (PFNCUDEVICEGETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetAttribute")))
35 Записывает в funcList->cuDeviceGetNvSciSyncAttributes значение (PFNCUDEVICEGETNVSCISYNCATTRIBUTES)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetNvSciSyncAttributes")))
36 Записывает в funcList->cuDeviceSetMemPool значение (PFNCUDEVICESETMEMPOOL)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceSetMemPool")))
37 Записывает в funcList->cuDeviceGetMemPool значение (PFNCUDEVICEGETMEMPOOL)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetMemPool")))
38 Записывает в funcList->cuDeviceGetDefaultMemPool значение (PFNCUDEVICEGETDEFAULTMEMPOOL)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetDefaultMemPool")))
39 Записывает в funcList->cuDeviceGetProperties значение (PFNCUDEVICEGETPROPERTIES)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetProperties")))
40 Записывает в funcList->cuDeviceComputeCapability значение (PFNCUDEVICECOMPUTECAPABILITY)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceComputeCapability")))
41 Записывает в funcList->cuDevicePrimaryCtxRetain значение (PFNCUDEVICEPRIMARYCTXRETAIN)(FPlatformProcess::GetDllExport(library, TEXT("cuDevicePrimaryCtxRetain")))
42 Записывает в funcList->cuDevicePrimaryCtxRelease значение (PFNCUDEVICEPRIMARYCTXRELEASE)(FPlatformProcess::GetDllExport(library, TEXT("cuDevicePrimaryCtxRelease_v2")))
43 Записывает в funcList->cuDevicePrimaryCtxSetFlags значение (PFNCUDEVICEPRIMARYCTXSETFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuDevicePrimaryCtxSetFlags_v2")))
44 Записывает в funcList->cuDevicePrimaryCtxGetState значение (PFNCUDEVICEPRIMARYCTXGETSTATE)(FPlatformProcess::GetDllExport(library, TEXT("cuDevicePrimaryCtxGetState")))
45 Записывает в funcList->cuDevicePrimaryCtxReset значение (PFNCUDEVICEPRIMARYCTXRESET)(FPlatformProcess::GetDllExport(library, TEXT("cuDevicePrimaryCtxReset_v2")))
46 Записывает в funcList->cuCtxCreate значение (PFNCUCTXCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxCreate_v2")))
47 Записывает в funcList->cuCtxDestroy значение (PFNCUCTXDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxDestroy_v2")))
48 Записывает в funcList->cuCtxPushCurrent значение (PFNCUCTXPUSHCURRENT)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxPushCurrent_v2")))
49 Записывает в funcList->cuCtxPopCurrent значение (PFNCUCTXPOPCURRENT)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxPopCurrent_v2")))
50 Записывает в funcList->cuCtxSetCurrent значение (PFNCUCTXSETCURRENT)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxSetCurrent")))
51 Записывает в funcList->cuCtxGetCurrent значение (PFNCUCTXGETCURRENT)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxGetCurrent")))
52 Записывает в funcList->cuCtxGetDevice значение (PFNCUCTXGETDEVICE)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxGetDevice")))
53 Записывает в funcList->cuCtxGetFlags значение (PFNCUCTXGETFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxGetFlags")))
54 Записывает в funcList->cuCtxSynchronize значение (PFNCUCTXSYNCHRONIZE)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxSynchronize")))
55 Записывает в funcList->cuCtxSetLimit значение (PFNCUCTXSETLIMIT)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxSetLimit")))
56 Записывает в funcList->cuCtxGetLimit значение (PFNCUCTXGETLIMIT)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxGetLimit")))
57 Записывает в funcList->cuCtxGetCacheConfig значение (PFNCUCTXGETCACHECONFIG)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxGetCacheConfig")))
58 Записывает в funcList->cuCtxSetCacheConfig значение (PFNCUCTXSETCACHECONFIG)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxSetCacheConfig")))
59 Записывает в funcList->cuCtxGetSharedMemConfig значение (PFNCUCTXGETSHAREDMEMCONFIG)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxGetSharedMemConfig")))
60 Записывает в funcList->cuCtxSetSharedMemConfig значение (PFNCUCTXSETSHAREDMEMCONFIG)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxSetSharedMemConfig")))
61 Записывает в funcList->cuCtxGetApiVersion значение (PFNCUCTXGETAPIVERSION)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxGetApiVersion")))
62 Записывает в funcList->cuCtxGetStreamPriorityRange значение (PFNCUCTXGETSTREAMPRIORITYRANGE)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxGetStreamPriorityRange")))
63 Записывает в funcList->cuCtxResetPersistingL2Cache значение (PFNCUCTXRESETPERSISTINGL2CACHE)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxResetPersistingL2Cache")))
64 Записывает в funcList->cuCtxAttach значение (PFNCUCTXATTACH)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxAttach")))
65 Записывает в funcList->cuCtxDetach значение (PFNCUCTXDETACH)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxDetach")))
66 Записывает в funcList->cuModuleLoad значение (PFNCUMODULELOAD)(FPlatformProcess::GetDllExport(library, TEXT("cuModuleLoad")))
67 Записывает в funcList->cuModuleLoadData значение (PFNCUMODULELOADDATA)(FPlatformProcess::GetDllExport(library, TEXT("cuModuleLoadData")))
68 Записывает в funcList->cuModuleLoadDataEx значение (PFNCUMODULELOADDATAEX)(FPlatformProcess::GetDllExport(library, TEXT("cuModuleLoadDataEx")))
69 Записывает в funcList->cuModuleLoadFatBinary значение (PFNCUMODULELOADFATBINARY)(FPlatformProcess::GetDllExport(library, TEXT("cuModuleLoadFatBinary")))
70 Записывает в funcList->cuModuleUnload значение (PFNCUMODULEUNLOAD)(FPlatformProcess::GetDllExport(library, TEXT("cuModuleUnload")))
71 Записывает в funcList->cuModuleGetFunction значение (PFNCUMODULEGETFUNCTION)(FPlatformProcess::GetDllExport(library, TEXT("cuModuleGetFunction")))
72 Записывает в funcList->cuModuleGetGlobal значение (PFNCUMODULEGETGLOBAL)(FPlatformProcess::GetDllExport(library, TEXT("cuModuleGetGlobal_v2")))
73 Записывает в funcList->cuModuleGetTexRef значение (PFNCUMODULEGETTEXREF)(FPlatformProcess::GetDllExport(library, TEXT("cuModuleGetTexRef")))
74 Записывает в funcList->cuModuleGetSurfRef значение (PFNCUMODULEGETSURFREF)(FPlatformProcess::GetDllExport(library, TEXT("cuModuleGetSurfRef")))
75 Записывает в funcList->cuLinkCreate значение (PFNCULINKCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuLinkCreate_v2")))
76 Записывает в funcList->cuLinkAddData значение (PFNCULINKADDDATA)(FPlatformProcess::GetDllExport(library, TEXT("cuLinkAddData_v2")))
77 Записывает в funcList->cuLinkAddFile значение (PFNCULINKADDFILE)(FPlatformProcess::GetDllExport(library, TEXT("cuLinkAddFile_v2")))
78 Записывает в funcList->cuLinkComplete значение (PFNCULINKCOMPLETE)(FPlatformProcess::GetDllExport(library, TEXT("cuLinkComplete")))
79 Записывает в funcList->cuLinkDestroy значение (PFNCULINKDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuLinkDestroy")))
80 Записывает в funcList->cuMemGetInfo значение (PFNCUMEMGETINFO)(FPlatformProcess::GetDllExport(library, TEXT("cuMemGetInfo_v2")))
81 Записывает в funcList->cuMemAlloc значение (PFNCUMEMALLOC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemAlloc_v2")))
82 Записывает в funcList->cuMemAllocPitch значение (PFNCUMEMALLOCPITCH)(FPlatformProcess::GetDllExport(library, TEXT("cuMemAllocPitch_v2")))
83 Записывает в funcList->cuMemFree значение (PFNCUMEMFREE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemFree_v2")))
84 Записывает в funcList->cuMemGetAddressRange значение (PFNCUMEMGETADDRESSRANGE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemGetAddressRange_v2")))
85 Записывает в funcList->cuMemAllocHost значение (PFNCUMEMALLOCHOST)(FPlatformProcess::GetDllExport(library, TEXT("cuMemAllocHost_v2")))
86 Записывает в funcList->cuMemFreeHost значение (PFNCUMEMFREEHOST)(FPlatformProcess::GetDllExport(library, TEXT("cuMemFreeHost")))
87 Записывает в funcList->cuMemHostAlloc значение (PFNCUMEMHOSTALLOC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemHostAlloc")))
88 Записывает в funcList->cuMemHostGetDevicePointer значение (PFNCUMEMHOSTGETDEVICEPOINTER)(FPlatformProcess::GetDllExport(library, TEXT("cuMemHostGetDevicePointer_v2")))
89 Записывает в funcList->cuMemHostGetFlags значение (PFNCUMEMHOSTGETFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuMemHostGetFlags")))
90 Записывает в funcList->cuMemAllocManaged значение (PFNCUMEMALLOCMANAGED)(FPlatformProcess::GetDllExport(library, TEXT("cuMemAllocManaged")))
91 Записывает в funcList->cuDeviceGetByPCIBusId значение (PFNCUDEVICEGETBYPCIBUSID)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetByPCIBusId")))
92 Записывает в funcList->cuDeviceGetPCIBusId значение (PFNCUDEVICEGETPCIBUSID)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetPCIBusId")))
93 Записывает в funcList->cuIpcGetEventHandle значение (PFNCUIPCGETEVENTHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuIpcGetEventHandle")))
94 Записывает в funcList->cuIpcOpenEventHandle значение (PFNCUIPCOPENEVENTHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuIpcOpenEventHandle")))
95 Записывает в funcList->cuIpcGetMemHandle значение (PFNCUIPCGETMEMHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuIpcGetMemHandle")))
96 Записывает в funcList->cuIpcOpenMemHandle значение (PFNCUIPCOPENMEMHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuIpcOpenMemHandle_v2")))
97 Записывает в funcList->cuIpcCloseMemHandle значение (PFNCUIPCCLOSEMEMHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuIpcCloseMemHandle")))
98 Записывает в funcList->cuMemHostRegister значение (PFNCUMEMHOSTREGISTER)(FPlatformProcess::GetDllExport(library, TEXT("cuMemHostRegister_v2")))
99 Записывает в funcList->cuMemHostUnregister значение (PFNCUMEMHOSTUNREGISTER)(FPlatformProcess::GetDllExport(library, TEXT("cuMemHostUnregister")))
100 Записывает в funcList->cuMemcpy значение (PFNCUMEMCPY)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpy")))
101 Записывает в funcList->cuMemcpyPeer значение (PFNCUMEMCPYPEER)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyPeer")))
102 Записывает в funcList->cuMemcpyHtoD значение (PFNCUMEMCPYHTOD)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyHtoD_v2")))
103 Записывает в funcList->cuMemcpyDtoH значение (PFNCUMEMCPYDTOH)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyDtoH_v2")))
104 Записывает в funcList->cuMemcpyDtoD значение (PFNCUMEMCPYDTOD)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyDtoD_v2")))
105 Записывает в funcList->cuMemcpyDtoA значение (PFNCUMEMCPYDTOA)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyDtoA_v2")))
106 Записывает в funcList->cuMemcpyAtoD значение (PFNCUMEMCPYATOD)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyAtoD_v2")))
107 Записывает в funcList->cuMemcpyHtoA значение (PFNCUMEMCPYHTOA)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyHtoA_v2")))
108 Записывает в funcList->cuMemcpyAtoH значение (PFNCUMEMCPYATOH)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyAtoH_v2")))
109 Записывает в funcList->cuMemcpyAtoA значение (PFNCUMEMCPYATOA)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyAtoA_v2")))
110 Записывает в funcList->cuMemcpy2D значение (PFNCUMEMCPY2D)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpy2D_v2")))
111 Записывает в funcList->cuMemcpy2DUnaligned значение (PFNCUMEMCPY2DUNALIGNED)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpy2DUnaligned_v2")))
112 Записывает в funcList->cuMemcpy3D значение (PFNCUMEMCPY3D)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpy3D_v2")))
113 Записывает в funcList->cuMemcpy3DPeer значение (PFNCUMEMCPY3DPEER)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpy3DPeer")))
114 Записывает в funcList->cuMemcpyAsync значение (PFNCUMEMCPYASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyAsync")))
115 Записывает в funcList->cuMemcpyPeerAsync значение (PFNCUMEMCPYPEERASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyPeerAsync")))
116 Записывает в funcList->cuMemcpyHtoDAsync значение (PFNCUMEMCPYHTODASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyHtoDAsync_v2")))
117 Записывает в funcList->cuMemcpyDtoHAsync значение (PFNCUMEMCPYDTOHASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyDtoHAsync_v2")))
118 Записывает в funcList->cuMemcpyDtoDAsync значение (PFNCUMEMCPYDTODASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyDtoDAsync_v2")))
119 Записывает в funcList->cuMemcpyHtoAAsync значение (PFNCUMEMCPYHTOAASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyHtoAAsync_v2")))
120 Записывает в funcList->cuMemcpyAtoHAsync значение (PFNCUMEMCPYATOHASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpyAtoHAsync_v2")))
121 Записывает в funcList->cuMemcpy2DAsync значение (PFNCUMEMCPY2DASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpy2DAsync_v2")))
122 Записывает в funcList->cuMemcpy3DAsync значение (PFNCUMEMCPY3DASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpy3DAsync_v2")))
123 Записывает в funcList->cuMemcpy3DPeerAsync значение (PFNCUMEMCPY3DPEERASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemcpy3DPeerAsync")))
124 Записывает в funcList->cuMemsetD8 значение (PFNCUMEMSETD8)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD8_v2")))
125 Записывает в funcList->cuMemsetD16 значение (PFNCUMEMSETD16)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD16_v2")))
126 Записывает в funcList->cuMemsetD32 значение (PFNCUMEMSETD32)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD32_v2")))
127 Записывает в funcList->cuMemsetD2D8 значение (PFNCUMEMSETD2D8)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD2D8_v2")))
128 Записывает в funcList->cuMemsetD2D16 значение (PFNCUMEMSETD2D16)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD2D16_v2")))
129 Записывает в funcList->cuMemsetD2D32 значение (PFNCUMEMSETD2D32)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD2D32_v2")))
130 Записывает в funcList->cuMemsetD8Async значение (PFNCUMEMSETD8ASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD8Async")))
131 Записывает в funcList->cuMemsetD16Async значение (PFNCUMEMSETD16ASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD16Async")))
132 Записывает в funcList->cuMemsetD32Async значение (PFNCUMEMSETD32ASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD32Async")))
133 Записывает в funcList->cuMemsetD2D8Async значение (PFNCUMEMSETD2D8ASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD2D8Async")))
134 Записывает в funcList->cuMemsetD2D16Async значение (PFNCUMEMSETD2D16ASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD2D16Async")))
135 Записывает в funcList->cuMemsetD2D32Async значение (PFNCUMEMSETD2D32ASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemsetD2D32Async")))
136 Записывает в funcList->cuArrayCreate значение (PFNCUARRAYCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuArrayCreate_v2")))
137 Записывает в funcList->cuArrayGetDescriptor значение (PFNCUARRAYGETDESCRIPTOR)(FPlatformProcess::GetDllExport(library, TEXT("cuArrayGetDescriptor_v2")))
138 Записывает в funcList->cuArrayGetSparseProperties значение (PFNCUARRAYGETSPARSEPROPERTIES)(FPlatformProcess::GetDllExport(library, TEXT("cuArrayGetSparseProperties")))
139 Записывает в funcList->cuMipmappedArrayGetSparseProperties значение (PFNCUMIPMAPPEDARRAYGETSPARSEPROPERTIES)(FPlatformProcess::GetDllExport(library, TEXT("cuMipmappedArrayGetSparseProperties")))
140 Записывает в funcList->cuArrayGetPlane значение (PFNCUARRAYGETPLANE)(FPlatformProcess::GetDllExport(library, TEXT("cuArrayGetPlane")))
141 Записывает в funcList->cuArrayDestroy значение (PFNCUARRAYDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuArrayDestroy")))
142 Записывает в funcList->cuArray3DCreate значение (PFNCUARRAY3DCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuArray3DCreate_v2")))
143 Записывает в funcList->cuArray3DGetDescriptor значение (PFNCUARRAY3DGETDESCRIPTOR)(FPlatformProcess::GetDllExport(library, TEXT("cuArray3DGetDescriptor_v2")))
144 Записывает в funcList->cuMipmappedArrayCreate значение (PFNCUMIPMAPPEDARRAYCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuMipmappedArrayCreate")))
145 Записывает в funcList->cuMipmappedArrayGetLevel значение (PFNCUMIPMAPPEDARRAYGETLEVEL)(FPlatformProcess::GetDllExport(library, TEXT("cuMipmappedArrayGetLevel")))
146 Записывает в funcList->cuMipmappedArrayDestroy значение (PFNCUMIPMAPPEDARRAYDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuMipmappedArrayDestroy")))
147 Записывает в funcList->cuMemAddressReserve значение (PFNCUMEMADDRESSRESERVE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemAddressReserve")))
148 Записывает в funcList->cuMemAddressFree значение (PFNCUMEMADDRESSFREE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemAddressFree")))
149 Записывает в funcList->cuMemCreate значение (PFNCUMEMCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemCreate")))
150 Записывает в funcList->cuMemRelease значение (PFNCUMEMRELEASE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemRelease")))
151 Записывает в funcList->cuMemMap значение (PFNCUMEMMAP)(FPlatformProcess::GetDllExport(library, TEXT("cuMemMap")))
152 Записывает в funcList->cuMemMapArrayAsync значение (PFNCUMEMMAPARRAYASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemMapArrayAsync")))
153 Записывает в funcList->cuMemUnmap значение (PFNCUMEMUNMAP)(FPlatformProcess::GetDllExport(library, TEXT("cuMemUnmap")))
154 Записывает в funcList->cuMemSetAccess значение (PFNCUMEMSETACCESS)(FPlatformProcess::GetDllExport(library, TEXT("cuMemSetAccess")))
155 Записывает в funcList->cuMemGetAccess значение (PFNCUMEMGETACCESS)(FPlatformProcess::GetDllExport(library, TEXT("cuMemGetAccess")))
156 Записывает в funcList->cuMemExportToShareableHandle значение (PFNCUMEMEXPORTTOSHAREABLEHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemExportToShareableHandle")))
157 Записывает в funcList->cuMemImportFromShareableHandle значение (PFNCUMEMIMPORTFROMSHAREABLEHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemImportFromShareableHandle")))
158 Записывает в funcList->cuMemGetAllocationGranularity значение (PFNCUMEMGETALLOCATIONGRANULARITY)(FPlatformProcess::GetDllExport(library, TEXT("cuMemGetAllocationGranularity")))
159 Записывает в funcList->cuMemGetAllocationPropertiesFromHandle значение (PFNCUMEMGETALLOCATIONPROPERTIESFROMHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemGetAllocationPropertiesFromHandle")))
160 Записывает в funcList->cuMemRetainAllocationHandle значение (PFNCUMEMRETAINALLOCATIONHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemRetainAllocationHandle")))
161 Записывает в funcList->cuMemFreeAsync значение (PFNCUMEMFREEASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemFreeAsync")))
162 Записывает в funcList->cuMemAllocAsync значение (PFNCUMEMALLOCASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemAllocAsync")))
163 Записывает в funcList->cuMemPoolTrimTo значение (PFNCUMEMPOOLTRIMTO)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolTrimTo")))
164 Записывает в funcList->cuMemPoolSetAttribute значение (PFNCUMEMPOOLSETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolSetAttribute")))
165 Записывает в funcList->cuMemPoolGetAttribute значение (PFNCUMEMPOOLGETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolGetAttribute")))
166 Записывает в funcList->cuMemPoolSetAccess значение (PFNCUMEMPOOLSETACCESS)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolSetAccess")))
167 Записывает в funcList->cuMemPoolGetAccess значение (PFNCUMEMPOOLGETACCESS)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolGetAccess")))
168 Записывает в funcList->cuMemPoolCreate значение (PFNCUMEMPOOLCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolCreate")))
169 Записывает в funcList->cuMemPoolDestroy значение (PFNCUMEMPOOLDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolDestroy")))
170 Записывает в funcList->cuMemAllocFromPoolAsync значение (PFNCUMEMALLOCFROMPOOLASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemAllocFromPoolAsync")))
171 Записывает в funcList->cuMemPoolExportToShareableHandle значение (PFNCUMEMPOOLEXPORTTOSHAREABLEHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolExportToShareableHandle")))
172 Записывает в funcList->cuMemPoolImportFromShareableHandle значение (PFNCUMEMPOOLIMPORTFROMSHAREABLEHANDLE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolImportFromShareableHandle")))
173 Записывает в funcList->cuMemPoolExportPointer значение (PFNCUMEMPOOLEXPORTPOINTER)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolExportPointer")))
174 Записывает в funcList->cuMemPoolImportPointer значение (PFNCUMEMPOOLIMPORTPOINTER)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPoolImportPointer")))
175 Записывает в funcList->cuPointerGetAttribute значение (PFNCUPOINTERGETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuPointerGetAttribute")))
176 Записывает в funcList->cuMemPrefetchAsync значение (PFNCUMEMPREFETCHASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuMemPrefetchAsync")))
177 Записывает в funcList->cuMemAdvise значение (PFNCUMEMADVISE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemAdvise")))
178 Записывает в funcList->cuMemRangeGetAttribute значение (PFNCUMEMRANGEGETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuMemRangeGetAttribute")))
179 Записывает в funcList->cuMemRangeGetAttributes значение (PFNCUMEMRANGEGETATTRIBUTES)(FPlatformProcess::GetDllExport(library, TEXT("cuMemRangeGetAttributes")))
180 Записывает в funcList->cuPointerSetAttribute значение (PFNCUPOINTERSETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuPointerSetAttribute")))
181 Записывает в funcList->cuPointerGetAttributes значение (PFNCUPOINTERGETATTRIBUTES)(FPlatformProcess::GetDllExport(library, TEXT("cuPointerGetAttributes")))
182 Записывает в funcList->cuStreamCreate значение (PFNCUSTREAMCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamCreate")))
183 Записывает в funcList->cuStreamCreateWithPriority значение (PFNCUSTREAMCREATEWITHPRIORITY)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamCreateWithPriority")))
184 Записывает в funcList->cuStreamGetPriority значение (PFNCUSTREAMGETPRIORITY)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamGetPriority")))
185 Записывает в funcList->cuStreamGetFlags значение (PFNCUSTREAMGETFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamGetFlags")))
186 Записывает в funcList->cuStreamGetCtx значение (PFNCUSTREAMGETCTX)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamGetCtx")))
187 Записывает в funcList->cuStreamWaitEvent значение (PFNCUSTREAMWAITEVENT)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamWaitEvent")))
188 Записывает в funcList->cuStreamAddCallback значение (PFNCUSTREAMADDCALLBACK)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamAddCallback")))
189 Записывает в funcList->cuStreamBeginCapture значение (PFNCUSTREAMBEGINCAPTURE)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamBeginCapture_v2")))
190 Записывает в funcList->cuThreadExchangeStreamCaptureMode значение (PFNCUTHREADEXCHANGESTREAMCAPTUREMODE)(FPlatformProcess::GetDllExport(library, TEXT("cuThreadExchangeStreamCaptureMode")))
191 Записывает в funcList->cuStreamEndCapture значение (PFNCUSTREAMENDCAPTURE)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamEndCapture")))
192 Записывает в funcList->cuStreamIsCapturing значение (PFNCUSTREAMISCAPTURING)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamIsCapturing")))
193 Записывает в funcList->cuStreamGetCaptureInfo значение (PFNCUSTREAMGETCAPTUREINFO)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamGetCaptureInfo")))
194 Записывает в funcList->cuStreamAttachMemAsync значение (PFNCUSTREAMATTACHMEMASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamAttachMemAsync")))
195 Записывает в funcList->cuStreamQuery значение (PFNCUSTREAMQUERY)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamQuery")))
196 Записывает в funcList->cuStreamSynchronize значение (PFNCUSTREAMSYNCHRONIZE)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamSynchronize")))
197 Записывает в funcList->cuStreamDestroy значение (PFNCUSTREAMDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamDestroy_v2")))
198 Записывает в funcList->cuStreamCopyAttributes значение (PFNCUSTREAMCOPYATTRIBUTES)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamCopyAttributes")))
199 Записывает в funcList->cuStreamGetAttribute значение (PFNCUSTREAMGETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamGetAttribute")))
200 Записывает в funcList->cuStreamSetAttribute значение (PFNCUSTREAMSETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamSetAttribute")))
201 Записывает в funcList->cuEventCreate значение (PFNCUEVENTCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuEventCreate")))
202 Записывает в funcList->cuEventRecord значение (PFNCUEVENTRECORD)(FPlatformProcess::GetDllExport(library, TEXT("cuEventRecord")))
203 Записывает в funcList->cuEventRecordWithFlags значение (PFNCUEVENTRECORDWITHFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuEventRecordWithFlags")))
204 Записывает в funcList->cuEventQuery значение (PFNCUEVENTQUERY)(FPlatformProcess::GetDllExport(library, TEXT("cuEventQuery")))
205 Записывает в funcList->cuEventSynchronize значение (PFNCUEVENTSYNCHRONIZE)(FPlatformProcess::GetDllExport(library, TEXT("cuEventSynchronize")))
206 Записывает в funcList->cuEventDestroy значение (PFNCUEVENTDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuEventDestroy_v2")))
207 Записывает в funcList->cuEventElapsedTime значение (PFNCUEVENTELAPSEDTIME)(FPlatformProcess::GetDllExport(library, TEXT("cuEventElapsedTime")))
208 Записывает в funcList->cuImportExternalMemory значение (PFNCUIMPORTEXTERNALMEMORY)(FPlatformProcess::GetDllExport(library, TEXT("cuImportExternalMemory")))
209 Записывает в funcList->cuExternalMemoryGetMappedBuffer значение (PFNCUEXTERNALMEMORYGETMAPPEDBUFFER)(FPlatformProcess::GetDllExport(library, TEXT("cuExternalMemoryGetMappedBuffer")))
210 Записывает в funcList->cuExternalMemoryGetMappedMipmappedArray значение (PFNCUEXTERNALMEMORYGETMAPPEDMIPMAPPEDARRAY)(FPlatformProcess::GetDllExport(library, TEXT("cuExternalMemoryGetMappedMipmappedArray")))
211 Записывает в funcList->cuDestroyExternalMemory значение (PFNCUDESTROYEXTERNALMEMORY)(FPlatformProcess::GetDllExport(library, TEXT("cuDestroyExternalMemory")))
212 Записывает в funcList->cuImportExternalSemaphore значение (PFNCUIMPORTEXTERNALSEMAPHORE)(FPlatformProcess::GetDllExport(library, TEXT("cuImportExternalSemaphore")))
213 Записывает в funcList->cuSignalExternalSemaphoresAsync значение (PFNCUSIGNALEXTERNALSEMAPHORESASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuSignalExternalSemaphoresAsync")))
214 Записывает в funcList->cuWaitExternalSemaphoresAsync значение (PFNCUWAITEXTERNALSEMAPHORESASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuWaitExternalSemaphoresAsync")))
215 Записывает в funcList->cuDestroyExternalSemaphore значение (PFNCUDESTROYEXTERNALSEMAPHORE)(FPlatformProcess::GetDllExport(library, TEXT("cuDestroyExternalSemaphore")))
216 Записывает в funcList->cuStreamWaitValue32 значение (PFNCUSTREAMWAITVALUE32)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamWaitValue32")))
217 Записывает в funcList->cuStreamWaitValue64 значение (PFNCUSTREAMWAITVALUE64)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamWaitValue64")))
218 Записывает в funcList->cuStreamWriteValue32 значение (PFNCUSTREAMWRITEVALUE32)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamWriteValue32")))
219 Записывает в funcList->cuStreamWriteValue64 значение (PFNCUSTREAMWRITEVALUE64)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamWriteValue64")))
220 Записывает в funcList->cuStreamBatchMemOp значение (PFNCUSTREAMBATCHMEMOP)(FPlatformProcess::GetDllExport(library, TEXT("cuStreamBatchMemOp")))
221 Записывает в funcList->cuFuncGetAttribute значение (PFNCUFUNCGETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuFuncGetAttribute")))
222 Записывает в funcList->cuFuncSetAttribute значение (PFNCUFUNCSETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuFuncSetAttribute")))
223 Записывает в funcList->cuFuncSetCacheConfig значение (PFNCUFUNCSETCACHECONFIG)(FPlatformProcess::GetDllExport(library, TEXT("cuFuncSetCacheConfig")))
224 Записывает в funcList->cuFuncSetSharedMemConfig значение (PFNCUFUNCSETSHAREDMEMCONFIG)(FPlatformProcess::GetDllExport(library, TEXT("cuFuncSetSharedMemConfig")))
225 Записывает в funcList->cuLaunchKernel значение (PFNCULAUNCHKERNEL)(FPlatformProcess::GetDllExport(library, TEXT("cuLaunchKernel")))
226 Записывает в funcList->cuLaunchCooperativeKernel значение (PFNCULAUNCHCOOPERATIVEKERNEL)(FPlatformProcess::GetDllExport(library, TEXT("cuLaunchCooperativeKernel")))
227 Записывает в funcList->cuLaunchCooperativeKernelMultiDevice значение (PFNCULAUNCHCOOPERATIVEKERNELMULTIDEVICE)(FPlatformProcess::GetDllExport(library, TEXT("cuLaunchCooperativeKernelMultiDevice")))
228 Записывает в funcList->cuLaunchHostFunc значение (PFNCULAUNCHHOSTFUNC)(FPlatformProcess::GetDllExport(library, TEXT("cuLaunchHostFunc")))
229 Записывает в funcList->cuFuncSetBlockShape значение (PFNCUFUNCSETBLOCKSHAPE)(FPlatformProcess::GetDllExport(library, TEXT("cuFuncSetBlockShape")))
230 Записывает в funcList->cuFuncSetSharedSize значение (PFNCUFUNCSETSHAREDSIZE)(FPlatformProcess::GetDllExport(library, TEXT("cuFuncSetSharedSize")))
231 Записывает в funcList->cuParamSetSize значение (PFNCUPARAMSETSIZE)(FPlatformProcess::GetDllExport(library, TEXT("cuParamSetSize")))
232 Записывает в funcList->cuParamSeti значение (PFNCUPARAMSETI)(FPlatformProcess::GetDllExport(library, TEXT("cuParamSeti")))
233 Записывает в funcList->cuParamSetf значение (PFNCUPARAMSETF)(FPlatformProcess::GetDllExport(library, TEXT("cuParamSetf")))
234 Записывает в funcList->cuParamSetv значение (PFNCUPARAMSETV)(FPlatformProcess::GetDllExport(library, TEXT("cuParamSetv")))
235 Записывает в funcList->cuLaunch значение (PFNCULAUNCH)(FPlatformProcess::GetDllExport(library, TEXT("cuLaunch")))
236 Записывает в funcList->cuLaunchGrid значение (PFNCULAUNCHGRID)(FPlatformProcess::GetDllExport(library, TEXT("cuLaunchGrid")))
237 Записывает в funcList->cuLaunchGridAsync значение (PFNCULAUNCHGRIDASYNC)(FPlatformProcess::GetDllExport(library, TEXT("cuLaunchGridAsync")))
238 Записывает в funcList->cuParamSetTexRef значение (PFNCUPARAMSETTEXREF)(FPlatformProcess::GetDllExport(library, TEXT("cuParamSetTexRef")))
239 Записывает в funcList->cuGraphCreate значение (PFNCUGRAPHCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphCreate")))
240 Записывает в funcList->cuGraphAddKernelNode значение (PFNCUGRAPHADDKERNELNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddKernelNode")))
241 Записывает в funcList->cuGraphKernelNodeGetParams значение (PFNCUGRAPHKERNELNODEGETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphKernelNodeGetParams")))
242 Записывает в funcList->cuGraphKernelNodeSetParams значение (PFNCUGRAPHKERNELNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphKernelNodeSetParams")))
243 Записывает в funcList->cuGraphAddMemcpyNode значение (PFNCUGRAPHADDMEMCPYNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddMemcpyNode")))
244 Записывает в funcList->cuGraphMemcpyNodeGetParams значение (PFNCUGRAPHMEMCPYNODEGETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphMemcpyNodeGetParams")))
245 Записывает в funcList->cuGraphMemcpyNodeSetParams значение (PFNCUGRAPHMEMCPYNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphMemcpyNodeSetParams")))
246 Записывает в funcList->cuGraphAddMemsetNode значение (PFNCUGRAPHADDMEMSETNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddMemsetNode")))
247 Записывает в funcList->cuGraphMemsetNodeGetParams значение (PFNCUGRAPHMEMSETNODEGETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphMemsetNodeGetParams")))
248 Записывает в funcList->cuGraphMemsetNodeSetParams значение (PFNCUGRAPHMEMSETNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphMemsetNodeSetParams")))
249 Записывает в funcList->cuGraphAddHostNode значение (PFNCUGRAPHADDHOSTNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddHostNode")))
250 Записывает в funcList->cuGraphHostNodeGetParams значение (PFNCUGRAPHHOSTNODEGETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphHostNodeGetParams")))
251 Записывает в funcList->cuGraphHostNodeSetParams значение (PFNCUGRAPHHOSTNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphHostNodeSetParams")))
252 Записывает в funcList->cuGraphAddChildGraphNode значение (PFNCUGRAPHADDCHILDGRAPHNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddChildGraphNode")))
253 Записывает в funcList->cuGraphChildGraphNodeGetGraph значение (PFNCUGRAPHCHILDGRAPHNODEGETGRAPH)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphChildGraphNodeGetGraph")))
254 Записывает в funcList->cuGraphAddEmptyNode значение (PFNCUGRAPHADDEMPTYNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddEmptyNode")))
255 Записывает в funcList->cuGraphAddEventRecordNode значение (PFNCUGRAPHADDEVENTRECORDNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddEventRecordNode")))
256 Записывает в funcList->cuGraphEventRecordNodeGetEvent значение (PFNCUGRAPHEVENTRECORDNODEGETEVENT)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphEventRecordNodeGetEvent")))
257 Записывает в funcList->cuGraphEventRecordNodeSetEvent значение (PFNCUGRAPHEVENTRECORDNODESETEVENT)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphEventRecordNodeSetEvent")))
258 Записывает в funcList->cuGraphAddEventWaitNode значение (PFNCUGRAPHADDEVENTWAITNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddEventWaitNode")))
259 Записывает в funcList->cuGraphEventWaitNodeGetEvent значение (PFNCUGRAPHEVENTWAITNODEGETEVENT)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphEventWaitNodeGetEvent")))
260 Записывает в funcList->cuGraphEventWaitNodeSetEvent значение (PFNCUGRAPHEVENTWAITNODESETEVENT)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphEventWaitNodeSetEvent")))
261 Записывает в funcList->cuGraphAddExternalSemaphoresSignalNode значение (PFNCUGRAPHADDEXTERNALSEMAPHORESSIGNALNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddExternalSemaphoresSignalNode")))
262 Записывает в funcList->cuGraphExternalSemaphoresSignalNodeGetParams значение (PFNCUGRAPHEXTERNALSEMAPHORESSIGNALNODEGETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExternalSemaphoresSignalNodeGetParams")))
263 Записывает в funcList->cuGraphExternalSemaphoresSignalNodeSetParams значение (PFNCUGRAPHEXTERNALSEMAPHORESSIGNALNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExternalSemaphoresSignalNodeSetParams")))
264 Записывает в funcList->cuGraphAddExternalSemaphoresWaitNode значение (PFNCUGRAPHADDEXTERNALSEMAPHORESWAITNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddExternalSemaphoresWaitNode")))
265 Записывает в funcList->cuGraphExternalSemaphoresWaitNodeGetParams значение (PFNCUGRAPHEXTERNALSEMAPHORESWAITNODEGETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExternalSemaphoresWaitNodeGetParams")))
266 Записывает в funcList->cuGraphExternalSemaphoresWaitNodeSetParams значение (PFNCUGRAPHEXTERNALSEMAPHORESWAITNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExternalSemaphoresWaitNodeSetParams")))
267 Записывает в funcList->cuGraphClone значение (PFNCUGRAPHCLONE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphClone")))
268 Записывает в funcList->cuGraphNodeFindInClone значение (PFNCUGRAPHNODEFINDINCLONE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphNodeFindInClone")))
269 Записывает в funcList->cuGraphNodeGetType значение (PFNCUGRAPHNODEGETTYPE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphNodeGetType")))
270 Записывает в funcList->cuGraphGetNodes значение (PFNCUGRAPHGETNODES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphGetNodes")))
271 Записывает в funcList->cuGraphGetRootNodes значение (PFNCUGRAPHGETROOTNODES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphGetRootNodes")))
272 Записывает в funcList->cuGraphGetEdges значение (PFNCUGRAPHGETEDGES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphGetEdges")))
273 Записывает в funcList->cuGraphNodeGetDependencies значение (PFNCUGRAPHNODEGETDEPENDENCIES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphNodeGetDependencies")))
274 Записывает в funcList->cuGraphNodeGetDependentNodes значение (PFNCUGRAPHNODEGETDEPENDENTNODES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphNodeGetDependentNodes")))
275 Записывает в funcList->cuGraphAddDependencies значение (PFNCUGRAPHADDDEPENDENCIES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphAddDependencies")))
276 Записывает в funcList->cuGraphRemoveDependencies значение (PFNCUGRAPHREMOVEDEPENDENCIES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphRemoveDependencies")))
277 Записывает в funcList->cuGraphDestroyNode значение (PFNCUGRAPHDESTROYNODE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphDestroyNode")))
278 Записывает в funcList->cuGraphInstantiate значение (PFNCUGRAPHINSTANTIATE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphInstantiate_v2")))
279 Записывает в funcList->cuGraphExecKernelNodeSetParams значение (PFNCUGRAPHEXECKERNELNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecKernelNodeSetParams")))
280 Записывает в funcList->cuGraphExecMemcpyNodeSetParams значение (PFNCUGRAPHEXECMEMCPYNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecMemcpyNodeSetParams")))
281 Записывает в funcList->cuGraphExecMemsetNodeSetParams значение (PFNCUGRAPHEXECMEMSETNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecMemsetNodeSetParams")))
282 Записывает в funcList->cuGraphExecHostNodeSetParams значение (PFNCUGRAPHEXECHOSTNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecHostNodeSetParams")))
283 Записывает в funcList->cuGraphExecChildGraphNodeSetParams значение (PFNCUGRAPHEXECCHILDGRAPHNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecChildGraphNodeSetParams")))
284 Записывает в funcList->cuGraphExecEventRecordNodeSetEvent значение (PFNCUGRAPHEXECEVENTRECORDNODESETEVENT)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecEventRecordNodeSetEvent")))
285 Записывает в funcList->cuGraphExecEventWaitNodeSetEvent значение (PFNCUGRAPHEXECEVENTWAITNODESETEVENT)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecEventWaitNodeSetEvent")))
286 Записывает в funcList->cuGraphExecExternalSemaphoresSignalNodeSetParams значение (PFNCUGRAPHEXECEXTERNALSEMAPHORESSIGNALNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecExternalSemaphoresSignalNodeSetParams")))
287 Записывает в funcList->cuGraphExecExternalSemaphoresWaitNodeSetParams значение (PFNCUGRAPHEXECEXTERNALSEMAPHORESWAITNODESETPARAMS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecExternalSemaphoresWaitNodeSetParams")))
288 Записывает в funcList->cuGraphUpload значение (PFNCUGRAPHUPLOAD)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphUpload")))
289 Записывает в funcList->cuGraphLaunch значение (PFNCUGRAPHLAUNCH)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphLaunch")))
290 Записывает в funcList->cuGraphExecDestroy значение (PFNCUGRAPHEXECDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecDestroy")))
291 Записывает в funcList->cuGraphDestroy значение (PFNCUGRAPHDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphDestroy")))
292 Записывает в funcList->cuGraphExecUpdate значение (PFNCUGRAPHEXECUPDATE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphExecUpdate")))
293 Записывает в funcList->cuGraphKernelNodeCopyAttributes значение (PFNCUGRAPHKERNELNODECOPYATTRIBUTES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphKernelNodeCopyAttributes")))
294 Записывает в funcList->cuGraphKernelNodeGetAttribute значение (PFNCUGRAPHKERNELNODEGETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphKernelNodeGetAttribute")))
295 Записывает в funcList->cuGraphKernelNodeSetAttribute значение (PFNCUGRAPHKERNELNODESETATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphKernelNodeSetAttribute")))
296 Записывает в funcList->cuOccupancyMaxActiveBlocksPerMultiprocessor значение (PFNCUOCCUPANCYMAXACTIVEBLOCKSPERMULTIPROCESSOR)(FPlatformProcess::GetDllExport(library, TEXT("cuOccupancyMaxActiveBlocksPerMultiprocessor")))
297 Записывает в funcList->cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags значение (PFNCUOCCUPANCYMAXACTIVEBLOCKSPERMULTIPROCESSORWITHFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuOccupancyMaxActiveBlocksPerMultiprocessorWithFlags")))
298 Записывает в funcList->cuOccupancyMaxPotentialBlockSize значение (PFNCUOCCUPANCYMAXPOTENTIALBLOCKSIZE)(FPlatformProcess::GetDllExport(library, TEXT("cuOccupancyMaxPotentialBlockSize")))
299 Записывает в funcList->cuOccupancyMaxPotentialBlockSizeWithFlags значение (PFNCUOCCUPANCYMAXPOTENTIALBLOCKSIZEWITHFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuOccupancyMaxPotentialBlockSizeWithFlags")))
300 Записывает в funcList->cuOccupancyAvailableDynamicSMemPerBlock значение (PFNCUOCCUPANCYAVAILABLEDYNAMICSMEMPERBLOCK)(FPlatformProcess::GetDllExport(library, TEXT("cuOccupancyAvailableDynamicSMemPerBlock")))
301 Записывает в funcList->cuTexRefSetArray значение (PFNCUTEXREFSETARRAY)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetArray")))
302 Записывает в funcList->cuTexRefSetMipmappedArray значение (PFNCUTEXREFSETMIPMAPPEDARRAY)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetMipmappedArray")))
303 Записывает в funcList->cuTexRefSetAddress значение (PFNCUTEXREFSETADDRESS)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetAddress_v2")))
304 Записывает в funcList->cuTexRefSetAddress2D значение (PFNCUTEXREFSETADDRESS2D)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetAddress2D_v3")))
305 Записывает в funcList->cuTexRefSetFormat значение (PFNCUTEXREFSETFORMAT)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetFormat")))
306 Записывает в funcList->cuTexRefSetAddressMode значение (PFNCUTEXREFSETADDRESSMODE)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetAddressMode")))
307 Записывает в funcList->cuTexRefSetFilterMode значение (PFNCUTEXREFSETFILTERMODE)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetFilterMode")))
308 Записывает в funcList->cuTexRefSetMipmapFilterMode значение (PFNCUTEXREFSETMIPMAPFILTERMODE)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetMipmapFilterMode")))
309 Записывает в funcList->cuTexRefSetMipmapLevelBias значение (PFNCUTEXREFSETMIPMAPLEVELBIAS)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetMipmapLevelBias")))
310 Записывает в funcList->cuTexRefSetMipmapLevelClamp значение (PFNCUTEXREFSETMIPMAPLEVELCLAMP)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetMipmapLevelClamp")))
311 Записывает в funcList->cuTexRefSetMaxAnisotropy значение (PFNCUTEXREFSETMAXANISOTROPY)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetMaxAnisotropy")))
312 Записывает в funcList->cuTexRefSetBorderColor значение (PFNCUTEXREFSETBORDERCOLOR)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetBorderColor")))
313 Записывает в funcList->cuTexRefSetFlags значение (PFNCUTEXREFSETFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefSetFlags")))
314 Записывает в funcList->cuTexRefGetAddress значение (PFNCUTEXREFGETADDRESS)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetAddress_v2")))
315 Записывает в funcList->cuTexRefGetArray значение (PFNCUTEXREFGETARRAY)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetArray")))
316 Записывает в funcList->cuTexRefGetMipmappedArray значение (PFNCUTEXREFGETMIPMAPPEDARRAY)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetMipmappedArray")))
317 Записывает в funcList->cuTexRefGetAddressMode значение (PFNCUTEXREFGETADDRESSMODE)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetAddressMode")))
318 Записывает в funcList->cuTexRefGetFilterMode значение (PFNCUTEXREFGETFILTERMODE)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetFilterMode")))
319 Записывает в funcList->cuTexRefGetFormat значение (PFNCUTEXREFGETFORMAT)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetFormat")))
320 Записывает в funcList->cuTexRefGetMipmapFilterMode значение (PFNCUTEXREFGETMIPMAPFILTERMODE)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetMipmapFilterMode")))
321 Записывает в funcList->cuTexRefGetMipmapLevelBias значение (PFNCUTEXREFGETMIPMAPLEVELBIAS)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetMipmapLevelBias")))
322 Записывает в funcList->cuTexRefGetMipmapLevelClamp значение (PFNCUTEXREFGETMIPMAPLEVELCLAMP)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetMipmapLevelClamp")))
323 Записывает в funcList->cuTexRefGetMaxAnisotropy значение (PFNCUTEXREFGETMAXANISOTROPY)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetMaxAnisotropy")))
324 Записывает в funcList->cuTexRefGetBorderColor значение (PFNCUTEXREFGETBORDERCOLOR)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetBorderColor")))
325 Записывает в funcList->cuTexRefGetFlags значение (PFNCUTEXREFGETFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefGetFlags")))
326 Записывает в funcList->cuTexRefCreate значение (PFNCUTEXREFCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefCreate")))
327 Записывает в funcList->cuTexRefDestroy значение (PFNCUTEXREFDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuTexRefDestroy")))
328 Записывает в funcList->cuSurfRefSetArray значение (PFNCUSURFREFSETARRAY)(FPlatformProcess::GetDllExport(library, TEXT("cuSurfRefSetArray")))
329 Записывает в funcList->cuSurfRefGetArray значение (PFNCUSURFREFGETARRAY)(FPlatformProcess::GetDllExport(library, TEXT("cuSurfRefGetArray")))
330 Записывает в funcList->cuTexObjectCreate значение (PFNCUTEXOBJECTCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuTexObjectCreate")))
331 Записывает в funcList->cuTexObjectDestroy значение (PFNCUTEXOBJECTDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuTexObjectDestroy")))
332 Записывает в funcList->cuTexObjectGetResourceDesc значение (PFNCUTEXOBJECTGETRESOURCEDESC)(FPlatformProcess::GetDllExport(library, TEXT("cuTexObjectGetResourceDesc")))
333 Записывает в funcList->cuTexObjectGetTextureDesc значение (PFNCUTEXOBJECTGETTEXTUREDESC)(FPlatformProcess::GetDllExport(library, TEXT("cuTexObjectGetTextureDesc")))
334 Записывает в funcList->cuTexObjectGetResourceViewDesc значение (PFNCUTEXOBJECTGETRESOURCEVIEWDESC)(FPlatformProcess::GetDllExport(library, TEXT("cuTexObjectGetResourceViewDesc")))
335 Записывает в funcList->cuSurfObjectCreate значение (PFNCUSURFOBJECTCREATE)(FPlatformProcess::GetDllExport(library, TEXT("cuSurfObjectCreate")))
336 Записывает в funcList->cuSurfObjectDestroy значение (PFNCUSURFOBJECTDESTROY)(FPlatformProcess::GetDllExport(library, TEXT("cuSurfObjectDestroy")))
337 Записывает в funcList->cuSurfObjectGetResourceDesc значение (PFNCUSURFOBJECTGETRESOURCEDESC)(FPlatformProcess::GetDllExport(library, TEXT("cuSurfObjectGetResourceDesc")))
338 Записывает в funcList->cuDeviceCanAccessPeer значение (PFNCUDEVICECANACCESSPEER)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceCanAccessPeer")))
339 Записывает в funcList->cuCtxEnablePeerAccess значение (PFNCUCTXENABLEPEERACCESS)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxEnablePeerAccess")))
340 Записывает в funcList->cuCtxDisablePeerAccess значение (PFNCUCTXDISABLEPEERACCESS)(FPlatformProcess::GetDllExport(library, TEXT("cuCtxDisablePeerAccess")))
341 Записывает в funcList->cuDeviceGetP2PAttribute значение (PFNCUDEVICEGETP2PATTRIBUTE)(FPlatformProcess::GetDllExport(library, TEXT("cuDeviceGetP2PAttribute")))
342 Записывает в funcList->cuGraphicsUnregisterResource значение (PFNCUGRAPHICSUNREGISTERRESOURCE)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphicsUnregisterResource")))
343 Записывает в funcList->cuGraphicsSubResourceGetMappedArray значение (PFNCUGRAPHICSSUBRESOURCEGETMAPPEDARRAY)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphicsSubResourceGetMappedArray")))
344 Записывает в funcList->cuGraphicsResourceGetMappedMipmappedArray значение (PFNCUGRAPHICSRESOURCEGETMAPPEDMIPMAPPEDARRAY)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphicsResourceGetMappedMipmappedArray")))
345 Записывает в funcList->cuGraphicsResourceGetMappedPointer значение (PFNCUGRAPHICSRESOURCEGETMAPPEDPOINTER)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphicsResourceGetMappedPointer_v2")))
346 Записывает в funcList->cuGraphicsResourceSetMapFlags значение (PFNCUGRAPHICSRESOURCESETMAPFLAGS)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphicsResourceSetMapFlags_v2")))
347 Записывает в funcList->cuGraphicsMapResources значение (PFNCUGRAPHICSMAPRESOURCES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphicsMapResources")))
348 Записывает в funcList->cuGraphicsUnmapResources значение (PFNCUGRAPHICSUNMAPRESOURCES)(FPlatformProcess::GetDllExport(library, TEXT("cuGraphicsUnmapResources")))
349 Записывает в funcList->cuGetExportTable значение (PFNCUGETEXPORTTABLE)(FPlatformProcess::GetDllExport(library, TEXT("cuGetExportTable")))
350 Записывает в funcList->cuFuncGetModule значение (PFNCUFUNCGETMODULE)(FPlatformProcess::GetDllExport(library, TEXT("cuFuncGetModule")))
352 Возвращает true
```

<a id="sym-1185452"></a>

## CloseCudaLibrary

Source/Runtime/CUDA/Source/Private/CudaWrapper.cpp, строка 355 · function

```
void CloseCudaLibrary(void * library)
```

Передаёт управление FPlatformProcess::FreeDllHandle с аргументами library. Сам вызов записан как отдельная инструкция.

AST · строки 355–357

```
356 Вызывает FPlatformProcess::FreeDllHandle(library)
```

<a id="sym-1185453"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 15 · prototype

```
FOnPostCUDAInit DECLARE_LOG_CATEGORY_EXTERN(LogCUDA,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1185454"></a>

## FCUDAModule::CUDA

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 19 · function

```
CUDA_DRIVER_API_FUNCTION_LIST FCUDAModule::CUDA()
```

AST · строки 19–22

```
21 Возвращает FModuleManager::GetModuleChecked<FCUDAModule>("CUDA").DriverApiPtrs
```

<a id="sym-1185455"></a>

## FCUDAModule::StartupModule

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 24 · prototype

```
void FCUDAModule::StartupModule()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185437)

<a id="sym-1185456"></a>

## FCUDAModule::ShutdownModule

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 25 · prototype

```
void FCUDAModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185438)

<a id="sym-1185457"></a>

## FCUDAModule::IsAvailable

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 28 · prototype

```
bool FCUDAModule::IsAvailable()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185439)

Комментарий исходника

```
Determines if the CUDA Driver API is available for use
```

<a id="sym-1185458"></a>

## FCUDAModule::DriverAPI

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 31 · prototype

```
const CUDA_DRIVER_API_FUNCTION_LIST * FCUDAModule::DriverAPI()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185440)

Комментарий исходника

```
Retrieves the function pointer list for the CUDA Driver API
```

<a id="sym-1185459"></a>

## FCUDAModule::GetCudaContext

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 34 · prototype

```
CUcontext FCUDAModule::GetCudaContext()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185446)

Комментарий исходника

```
Retrieves the CUDA context for the GPU device currently in use by the Vulkan RHI
```

<a id="sym-1185460"></a>

## FCUDAModule::GetCudaDeviceIndex

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 37 · prototype

```
uint32 FCUDAModule::GetCudaDeviceIndex() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185447)

Комментарий исходника

```
Retrieves the device index for the current context
```

<a id="sym-1185461"></a>

## FCUDAModule::GetCudaContextForDevice

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 40 · prototype

```
CUcontext FCUDAModule::GetCudaContextForDevice(int DeviceIndex)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185448)

Комментарий исходника

```
Retrieves or creates the CUDA context for the specified GPU device
```

<a id="sym-1185462"></a>

## FCUDAModule::IsDeviceIndexRHISelected

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 45 · prototype

```
bool FCUDAModule::IsDeviceIndexRHISelected(int DeviceIndex)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185443)

<a id="sym-1185463"></a>

## FCUDAModule::LoadCuda

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 48 · prototype

```
bool FCUDAModule::LoadCuda()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185441)

<a id="sym-1185464"></a>

## FCUDAModule::UnloadCuda

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 49 · prototype

```
void FCUDAModule::UnloadCuda()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185442)

<a id="sym-1185465"></a>

## FCUDAModule::InitCuda

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 51 · prototype

```
void FCUDAModule::InitCuda()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185445)

<a id="sym-1185466"></a>

## FCUDAModule::IsRHISelectedDevice

Source/Runtime/CUDA/Source/Public/CudaModule.h, строка 52 · prototype

```
bool FCUDAModule::IsRHISelectedDevice(CUdevice cuDevice)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185444)

<a id="sym-1185467"></a>

## OpenCudaDriverLibrary

Source/Runtime/CUDA/Source/Public/CudaWrapper.h, строка 995 · prototype

```
void * OpenCudaDriverLibrary()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185450)

Комментарий исходника

```
Attempts to load the shared library for the CUDA Driver API
```

<a id="sym-1185468"></a>

## LoadCudaDriverFunctions

Source/Runtime/CUDA/Source/Public/CudaWrapper.h, строка 998 · prototype

```
bool LoadCudaDriverFunctions(void * library,CUDA_DRIVER_API_FUNCTION_LIST * funcList)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185451)

Комментарий исходника

```
Attempts to retrieve the list of function pointers for the CUDA Driver API shared library
```

<a id="sym-1185469"></a>

## CloseCudaLibrary

Source/Runtime/CUDA/Source/Public/CudaWrapper.h, строка 1001 · prototype

```
void CloseCudaLibrary(void * library)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185452)

Комментарий исходника

```
Closes a previously-loaded CUDA shared library
```

<a id="sym-1185470"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Cbor/Private/CborModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogCbor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1185471"></a>

## FCborModule::StartupModule

Source/Runtime/Cbor/Private/CborModule.cpp, строка 20 · function

```
void FCborModule::StartupModule()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1185472"></a>

## FCborModule::ShutdownModule

Source/Runtime/Cbor/Private/CborModule.cpp, строка 21 · function

```
void FCborModule::ShutdownModule()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1185473"></a>

## FCborModule::SupportsDynamicReloading

Source/Runtime/Cbor/Private/CborModule.cpp, строка 23 · function

```
bool FCborModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-1185474"></a>

## IMPLEMENT_MODULE

Source/Runtime/Cbor/Private/CborModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FCborModule,Cbor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1185475"></a>

## FCborReader::FCborReader

Source/Runtime/Cbor/Private/CborReader.cpp, строка 7 · function

```
FCborReader::FCborReader(FArchive * InStream,ECborEndianness InReaderEndianness)
```

AST · строки 7–13

```
8 Инициализирует — : Stream(InStream) , Endianness(InReaderEndianness)
11 Вызывает check(InStream != nullptr)
12 Вызывает ContextStack.Emplace()
```

<a id="sym-1185476"></a>

## FCborReader::~FCborReader

Source/Runtime/Cbor/Private/CborReader.cpp, строка 15 · function

```
FCborReader::~FCborReader()
```

AST · строки 15–18

```
17 Вызывает check(ContextStack.Num() > 0 && (ContextStack[0].IsDummy() || ContextStack[0].IsError()))
```

<a id="sym-1185477"></a>

## FCborReader::GetArchive

Source/Runtime/Cbor/Private/CborReader.cpp, строка 20 · function

```
const FArchive * FCborReader::GetArchive() const
```

AST · строки 20–23

```
22 Возвращает Stream
```

<a id="sym-1185478"></a>

## FCborReader::IsError

Source/Runtime/Cbor/Private/CborReader.cpp, строка 25 · function

```
bool FCborReader::IsError() const
```

AST · строки 25–29

```
28 Возвращает ContextStack[0].IsError()
```

<a id="sym-1185479"></a>

## FCborReader::GetError

Source/Runtime/Cbor/Private/CborReader.cpp, строка 31 · function

```
FCborHeader FCborReader::GetError() const
```

AST · строки 31–35

```
34 Возвращает ContextStack[0].Header
```

<a id="sym-1185480"></a>

## FCborReader::GetContext

Source/Runtime/Cbor/Private/CborReader.cpp, строка 37 · function

```
const FCborContext & FCborReader::GetContext() const
```

Возвращает результат ContextStack.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37–40

```
39 Возвращает ContextStack.Top()
```

<a id="sym-1185481"></a>

## FCborReader::ReadNext

Source/Runtime/Cbor/Private/CborReader.cpp, строка 42 · function

```
bool FCborReader::ReadNext(FCborContext & OutContext)
```

AST · строки 42–189

```
44 Вызывает OutContext.Reset()
47 Если (IsError())
49   Записывает в OutContext.Header значение GetError()
50   Возвращает false
54 Если (Stream == nullptr)
56   Записывает в OutContext.Header значение SetError(ECborCode::ErrorStreamFailure)
57   Возвращает false
61 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
64 Объявляет — FCborContext& ParentContext = ContextStack.Top();
67 Если (ParentContext.IsFiniteContainer() && ParentContext.Length == 0)
69   Вызывает OutContext.Header.Set(ECborCode::Break)
71   Записывает в OutContext.Length значение ParentContext.Length
73   Вызывает OutContext.RawTextValue.Add((char)ParentContext.MajorType())
75   Вызывает check(ContextStack.Num() > 1)
76   Вызывает ContextStack.Pop()
77   Возвращает true
81 Если (Stream->AtEnd())
83   Записывает в OutContext.Header значение (ParentContext.RawCode() == ECborCode::Dummy) ? FCborHeader(ECborCode::StreamEnd) : SetError(ECborCode::ErrorContext)
84   Возвращает false
88 Операция — *Stream << OutContext.Header
91 Если (OutContext.IsBreak())
94   Если (!ParentContext.IsIndefiniteContainer())
96     Записывает в OutContext.Header значение SetError(ECborCode::ErrorBreak)
97     Возвращает false
101   Если (ParentContext.MajorType() == ECborCode::Map && (ParentContext.Length & 1))
103     Записывает в OutContext.Header значение SetError(ECborCode::ErrorMapContainer)
104     Возвращает false
107   Записывает в OutContext.Length значение ParentContext.Length
109   Вызывает OutContext.RawTextValue.Add((char)ParentContext.MajorType())
111   Вызывает check(ContextStack.Num() > 1)
112   Вызывает ContextStack.Pop()
113   Возвращает true
117 Если (ParentContext.IsIndefiniteContainer())
119   Операция — ++ParentContext.Length
122   Если (ParentContext.IsString() && ParentContext.MajorType() != OutContext.MajorType())
124     Записывает в OutContext.Header значение SetError(ECborCode::ErrorStringNesting)
125     Возвращает false
129 Иначе
129   Если (ParentContext.IsFiniteContainer())
131     Операция — --ParentContext.Length
135 Выбор ветви — switch (OutContext.MajorType())
137   Ветка ECborCode::Uint
138     Записывает в OutContext.UIntValue значение ReadUIntValue(OutContext, *Stream)
139     Выходит из ближайшего цикла или switch — break;
140   Ветка ECborCode::Int
141     Записывает в OutContext.UIntValue значение ~ReadUIntValue(OutContext, *Stream)
142     Выходит из ближайшего цикла или switch — break;
143   Ветка ECborCode::ByteString
145   Ветка ECborCode::TextString
147     Если (OutContext.IsIndefiniteContainer())
149       Записывает в OutContext.Length значение 0
150       Вызывает ContextStack.Push(OutContext)
153     Иначе
155       Записывает в OutContext.Length значение ReadUIntValue(OutContext, *Stream)
156       Если (OutContext.Length > (uint64)(MAX_int32 - 1))
158         Записывает в OutContext.Header значение SetError(ECborCode::ErrorStringLength)
159         Возвращает false
161       Объявляет — int32 StringLength = (int32)OutContext.Length;
162       Вызывает OutContext.RawTextValue.SetNumUninitialized(StringLength + 1)
163       Вызывает Stream->Serialize(OutContext.RawTextValue.GetData(), OutContext.Length)
164       Записывает в OutContext.RawTextValue[StringLength] значение '\0'
166     Выходит из ближайшего цикла или switch — break;
167   Ветка ECborCode::Array
168     Записывает в OutContext.Length значение OutContext.AdditionalValue() == ECborCode::Indefinite ? 0 : ReadUIntValue(OutContext, *Stream)
169     Вызывает ContextStack.Push(OutContext)
170     Выходит из ближайшего цикла или switch — break;
171   Ветка ECborCode::Map
172     Записывает в OutContext.Length значение OutContext.AdditionalValue() == ECborCode::Indefinite ? 0 : ReadUIntValue(OutContext, *Stream) * 2
173     Вызывает ContextStack.Push(OutContext)
174     Выходит из ближайшего цикла или switch — break;
175   Ветка ECborCode::Tag
176     Записывает в OutContext.UIntValue значение ReadUIntValue(OutContext, *Stream)
177     Выходит из ближайшего цикла или switch — break;
178   Ветка ECborCode::Prim
179     Вызывает ReadPrimValue(OutContext, *Stream)
180     Выходит из ближайшего цикла или switch — break;
183 Если (OutContext.IsError())
185   Вызывает SetError(OutContext.RawCode())
186   Возвращает false
188 Возвращает true
```

<a id="sym-1185482"></a>

## FCborReader::SkipContainer

Source/Runtime/Cbor/Private/CborReader.cpp, строка 191 · function

```
bool FCborReader::SkipContainer(ECborCode ContainerType)
```

AST · строки 191–218

```
194 Если (Stream == nullptr)
196   Возвращает false
199 Если (GetContext().MajorType() != ContainerType)
201   Возвращает false
203 Объявляет — uint32 Depth = 0;
204 Объявляет — FCborContext Context;
205 Цикл с условием — while (ReadNext(Context))
207   Если (Context.IsBreak() && Depth-- == 0)
209     Выходит из ближайшего цикла или switch — break;
212   Если (Context.IsContainer())
214     Операция — ++Depth
217 Возвращает !IsError()
```

<a id="sym-1185483"></a>

## FCborReader::ReadUIntValue

Source/Runtime/Cbor/Private/CborReader.cpp, строка 220 · function

```
uint64 FCborReader::ReadUIntValue(FCborContext & Context,FArchive & Ar)
```

AST · строки 220–268

```
222 Объявляет — uint64 AdditionalValue = (uint8)Context.AdditionalValue();
223 Выбор ветви — switch (Context.AdditionalValue())
225   Ветка ECborCode::Value_1Byte
227     Объявляет — uint8 Temp;
228     Операция — Ar << Temp
229     Записывает в AdditionalValue значение Temp
231     Выходит из ближайшего цикла или switch — break;
232   Ветка ECborCode::Value_2Bytes
234     Объявляет — uint16 Temp;
235     Операция — Ar << Temp
236     Записывает в AdditionalValue значение Temp
238     Выходит из ближайшего цикла или switch — break;
239   Ветка ECborCode::Value_4Bytes
241     Объявляет — uint32 Temp;
242     Операция — Ar << Temp
243     Записывает в AdditionalValue значение Temp
245     Выходит из ближайшего цикла или switch — break;
246   Ветка ECborCode::Value_8Bytes
248     Объявляет — uint64 Temp;
249     Операция — Ar << Temp
250     Записывает в AdditionalValue значение Temp
252     Выходит из ближайшего цикла или switch — break;
253   Ветка ECborCode::Unused_28
255   Ветка ECborCode::Unused_29
257   Ветка ECborCode::Unused_30
259   Ветка ECborCode::Indefinite
261     Вызывает Context.Header.Set(ECborCode::ErrorReservedItem)
262     Выходит из ближайшего цикла или switch — break;
263   Ветка default
265     Выходит из ближайшего цикла или switch — break;
267 Возвращает AdditionalValue
```

<a id="sym-1185484"></a>

## FCborReader::ReadPrimValue

Source/Runtime/Cbor/Private/CborReader.cpp, строка 270 · function

```
void FCborReader::ReadPrimValue(FCborContext & Context,FArchive & Ar)
```

AST · строки 270–318

```
272 Выбор ветви — switch (Context.AdditionalValue())
274   Ветка ECborCode::False
275     Записывает в Context.BoolValue значение false
276     Выходит из ближайшего цикла или switch — break;
277   Ветка ECborCode::True
278     Записывает в Context.BoolValue значение true
279     Выходит из ближайшего цикла или switch — break;
280   Ветка ECborCode::Null
282   Ветка ECborCode::Undefined
284     Выходит из ближайшего цикла или switch — break;
285   Ветка ECborCode::Value_1Byte
287     Объявляет — uint8 Temp;
288     Операция — Ar << Temp
290     Выходит из ближайшего цикла или switch — break;
291   Ветка ECborCode::Value_2Bytes
293     Объявляет — FFloat16 Temp;
294     Операция — Ar << Temp
296     Записывает в Context.FloatValue значение Temp
298     Выходит из ближайшего цикла или switch — break;
299   Ветка ECborCode::Value_4Bytes
301     Объявляет — float Temp;
302     Операция — Ar << Temp
303     Записывает в Context.FloatValue значение Temp
305     Выходит из ближайшего цикла или switch — break;
306   Ветка ECborCode::Value_8Bytes
308     Объявляет — double Temp;
309     Операция — Ar << Temp
310     Записывает в Context.DoubleValue значение Temp
312     Выходит из ближайшего цикла или switch — break;
313   Ветка default
315     Вызывает Context.Header.Set(ECborCode::ErrorReservedItem)
316     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1185485"></a>

## FCborReader::SetError

Source/Runtime/Cbor/Private/CborReader.cpp, строка 320 · function

```
FCborHeader FCborReader::SetError(ECborCode ErrorCode)
```

AST · строки 320–325

```
322 Объявляет — FCborContext& Dummy = ContextStack[0];
323 Вызывает Dummy.Header.Set(ErrorCode)
324 Возвращает Dummy.Header
```

<a id="sym-1185486"></a>

## FCborWriter::FCborWriter

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 7 · function

```
FCborWriter::FCborWriter(FArchive * InStream,ECborEndianness InWriterEndianness)
```

AST · строки 7–13

```
8 Инициализирует — : Stream(InStream) , Endianness(InWriterEndianness)
11 Вызывает check(Stream != nullptr && Stream->IsSaving())
12 Вызывает ContextStack.Emplace()
```

<a id="sym-1185487"></a>

## FCborWriter::~FCborWriter

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 15 · function

```
FCborWriter::~FCborWriter()
```

AST · строки 15–18

```
17 Вызывает check(ContextStack.Num() == 1 && ContextStack.Top().RawCode() == ECborCode::Dummy)
```

<a id="sym-1185488"></a>

## FCborWriter::GetArchive

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 20 · function

```
const FArchive * FCborWriter::GetArchive() const
```

AST · строки 20–23

```
22 Возвращает Stream
```

<a id="sym-1185489"></a>

## FCborWriter::WriteContainerStart

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 25 · function

```
void FCborWriter::WriteContainerStart(ECborCode ContainerType,int64 NbItem)
```

AST · строки 25–51

```
27 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
29 Вызывает check(ContainerType == ECborCode::Array || ContainerType == ECborCode::Map)
30 Вызывает CheckContext(ContainerType)
32 Объявляет — FCborHeader Header;
35 Если (NbItem < 0)
37   Вызывает Header.Set(ContainerType | ECborCode::Indefinite)
38   Операция — *Stream << Header
40 Иначе
42   Записывает в Header значение WriteUIntValue(ContainerType, *Stream, (uint64) NbItem)
44 Объявляет — FCborContext Context;
45 Записывает в Context.Header значение Header
49 Записывает в Context.Length значение NbItem < 0 ? 0 : (ContainerType == ECborCode::Map ? NbItem * 2 : NbItem)
50 Вызывает ContextStack.Add(MoveTemp(Context))
```

<a id="sym-1185490"></a>

## FCborWriter::WriteContainerEnd

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 53 · function

```
void FCborWriter::WriteContainerEnd()
```

AST · строки 53–61

```
55 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
57 Вызывает check(ContextStack.Top().IsIndefiniteContainer())
58 Объявляет — FCborHeader Header(ECborCode::Break);
59 Операция — *Stream << Header
60 Вызывает ContextStack.Pop()
```

<a id="sym-1185491"></a>

## FCborWriter::WriteNull

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 63 · function

```
void FCborWriter::WriteNull()
```

AST · строки 63–70

```
65 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
67 Вызывает CheckContext(ECborCode::Prim)
68 Объявляет — FCborHeader Header(ECborCode::Prim | ECborCode::Null);
69 Операция — *Stream << Header
```

<a id="sym-1185492"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 72 · function

```
void FCborWriter::WriteValue(uint64 Value)
```

AST · строки 72–78

```
74 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
76 Вызывает CheckContext(ECborCode::Uint)
77 Вызывает WriteUIntValue(ECborCode::Uint, *Stream, Value)
```

<a id="sym-1185493"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 80 · function

```
void FCborWriter::WriteValue(int64 Value)
```

AST · строки 80–94

```
82 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
84 Если (Value < 0)
86   Вызывает CheckContext(ECborCode::Int)
87   Вызывает WriteUIntValue(ECborCode::Int, *Stream, ~Value)
89 Иначе
91   Вызывает CheckContext(ECborCode::Uint)
92   Вызывает WriteUIntValue(ECborCode::Uint, *Stream, Value)
```

<a id="sym-1185494"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 96 · function

```
void FCborWriter::WriteValue(bool Value)
```

AST · строки 96–103

```
98 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
100 Вызывает CheckContext(ECborCode::Prim)
101 Объявляет — FCborHeader Header(ECborCode::Prim | (Value ? ECborCode::True : ECborCode::False));
102 Операция — *Stream << Header
```

<a id="sym-1185495"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 105 · function

```
void FCborWriter::WriteValue(float Value)
```

AST · строки 105–113

```
107 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
109 Вызывает CheckContext(ECborCode::Prim)
110 Объявляет — FCborHeader Header(ECborCode::Prim | ECborCode::Value_4Bytes);
111 Операция — *Stream << Header
112 Операция — *Stream << Value
```

<a id="sym-1185496"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 115 · function

```
void FCborWriter::WriteValue(double Value)
```

AST · строки 115–123

```
117 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
119 Вызывает CheckContext(ECborCode::Prim)
120 Объявляет — FCborHeader Header(ECborCode::Prim | ECborCode::Value_8Bytes);
121 Операция — *Stream << Header
122 Операция — *Stream << Value
```

<a id="sym-1185497"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 125 · function

```
void FCborWriter::WriteValue(const FString & Value)
```

AST · строки 125–128

```
127 Вызывает WriteValue(FStringView(Value))
```

<a id="sym-1185498"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 130 · function

```
void FCborWriter::WriteValue(const FAnsiString & Value)
```

AST · строки 130–133

```
132 Вызывает WriteValue(FAnsiStringView(Value))
```

<a id="sym-1185499"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 135 · function

```
void FCborWriter::WriteValue(const FUtf8String & Value)
```

AST · строки 135–138

```
137 Вызывает WriteValue(FUtf8StringView(Value))
```

<a id="sym-1185500"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 140 · function

```
void FCborWriter::WriteValue(const FStringView & Value)
```

AST · строки 140–151

```
142 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
144 Вызывает CheckContext(ECborCode::TextString)
145 Объявляет — const FTCHARToUTF8 UTF8String(Value);
147 Вызывает WriteUIntValue(ECborCode::TextString, *Stream, (uint64)UTF8String.Length())
149 Вызывает check(sizeof(decltype(*UTF8String.Get())) == 1)
150 Вызывает Stream->Serialize(const_cast<char*>(reinterpret_cast<const char*>(UTF8String.Get())), UTF8String.Length())
```

<a id="sym-1185501"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 153 · function

```
void FCborWriter::WriteValue(const FUtf8StringView & Value)
```

AST · строки 153–163

```
155 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
157 Вызывает CheckContext(ECborCode::TextString)
159 Вызывает WriteUIntValue(ECborCode::TextString, *Stream, (uint64)Value.Len())
161 Вызывает check(sizeof(decltype(*Value.GetData())) == 1)
162 Вызывает Stream->Serialize(const_cast<char*>(reinterpret_cast<const char*>(Value.GetData())), Value.Len())
```

<a id="sym-1185502"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 165 · function

```
void FCborWriter::WriteValue(const char * CString,uint64 Length)
```

AST · строки 165–173

```
167 Объявляет — ScopedCborArchiveEndianness ScopedArchiveEndianness(*Stream, Endianness);
169 Вызывает CheckContext(ECborCode::ByteString)
171 Вызывает WriteUIntValue(ECborCode::ByteString, *Stream, Length)
172 Вызывает Stream->Serialize(const_cast<char*>(CString), Length)
```

<a id="sym-1185503"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 175 · function

```
void FCborWriter::WriteValue(const uint8 * Bytes,uint64 Length)
```

AST · строки 175–179

```
177 Операция — static_assert(sizeof(uint8) == sizeof(char), "Expected char type to be 1 byte");
178 Вызывает WriteValue(reinterpret_cast<const char*>(Bytes), Length)
```

<a id="sym-1185504"></a>

## FCborWriter::WriteUIntValue

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 181 · function

```
FCborHeader FCborWriter::WriteUIntValue(FCborHeader Header,FArchive & Ar,uint64 Value)
```

AST · строки 181–217

```
183 Если (Value < 24)
185   Вызывает Header.Set(Header.MajorType() | (ECborCode)Value)
186   Операция — Ar << Header
188 Иначе
188   Если (Value < 256)
190     Вызывает Header.Set(Header.MajorType() | ECborCode::Value_1Byte)
191     Операция — Ar << Header
192     Объявляет — uint8 Temp = (uint8)(Value);
193     Операция — Ar << Temp
195   Иначе
195     Если (Value < 65536)
197       Вызывает Header.Set((uint8)(Header.MajorType() | ECborCode::Value_2Bytes))
198       Операция — Ar << Header
199       Объявляет — uint16 Temp = (uint16)Value;
200       Операция — Ar << Temp
202     Иначе
202       Если (Value < 0x100000000L)
204         Вызывает Header.Set((uint8)(Header.MajorType() | ECborCode::Value_4Bytes))
205         Операция — Ar << Header
206         Объявляет — uint32 Temp = (uint32)Value;
207         Операция — Ar << Temp
209       Иначе
211         Вызывает Header.Set((uint8)(Header.MajorType() | ECborCode::Value_8Bytes))
212         Операция — Ar << Header
213         Объявляет — uint64 Temp = Value;
214         Операция — Ar << Temp
216 Возвращает Header
```

<a id="sym-1185505"></a>

## FCborWriter::CheckContext

Source/Runtime/Cbor/Private/CborWriter.cpp, строка 219 · function

```
void FCborWriter::CheckContext(ECborCode MajorType)
```

AST · строки 219–234

```
221 Объявляет — FCborContext& Context = ContextStack.Top();
222 Если (Context.IsIndefiniteContainer())
224   Операция — ++Context.Length
225   Вызывает check(!Context.IsString() || MajorType != Context.MajorType())
227 Иначе
227   Если (Context.IsFiniteContainer())
229     Если (--Context.Length == 0)
231       Вызывает ContextStack.Pop()
```

<a id="sym-1185506"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Cbor/Public/CborGlobals.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCbor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1185507"></a>

## FCborReader::FCborReader

Source/Runtime/Cbor/Public/CborReader.h, строка 25 · prototype

```
FCborReader::FCborReader(FArchive * InStream,ECborEndianness InReaderEndianness=ECborEndianness::Platform)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185475)

Комментарий исходника

```
Construct a CBOR reader.
@param InStream The stream containing the CBOR data.
@param InReaderEndianness Specify which endianness should be use to read the archive.
@note CBOR standard endianness is big endian. For interoperability with external tools, the standard endianness should be used. For internal usage, the platform endianness is faster.
```

<a id="sym-1185508"></a>

## FCborReader::~FCborReader

Source/Runtime/Cbor/Public/CborReader.h, строка 26 · prototype

```
FCborReader::~FCborReader()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185476)

<a id="sym-1185509"></a>

## FCborReader::GetArchive

Source/Runtime/Cbor/Public/CborReader.h, строка 29 · prototype

```
const FArchive * FCborReader::GetArchive() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185477)

Комментарий исходника

```
@return the archive we are reading from.
```

<a id="sym-1185510"></a>

## FCborReader::IsError

Source/Runtime/Cbor/Public/CborReader.h, строка 32 · prototype

```
bool FCborReader::IsError() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185478)

Комментарий исходника

```
@return true if the reader is in error.
```

<a id="sym-1185511"></a>

## FCborReader::GetError

Source/Runtime/Cbor/Public/CborReader.h, строка 35 · prototype

```
FCborHeader FCborReader::GetError() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185479)

Комментарий исходника

```
@return A cbor Header containing an error code as its raw code.
```

<a id="sym-1185512"></a>

## FCborReader::GetContext

Source/Runtime/Cbor/Public/CborReader.h, строка 42 · prototype

```
const FCborContext & FCborReader::GetContext() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185480)

Комментарий исходника

```
The cbor context of the reader can either be
a container context or a dummy.
A reference to the context shouldn't be held while calling ReadNext.
@return The current cbor context.
```

<a id="sym-1185513"></a>

## FCborReader::ReadNext

Source/Runtime/Cbor/Public/CborReader.h, строка 49 · prototype

```
bool FCborReader::ReadNext(FCborContext & OutContext)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185481)

Комментарий исходника

```
Read the next value from the cbor stream.
@param OutContext the context to read the value into.
@return true if successful, false if an error was returned or the end of the stream was reached.
```

<a id="sym-1185514"></a>

## FCborReader::SkipContainer

Source/Runtime/Cbor/Public/CborReader.h, строка 56 · prototype

```
bool FCborReader::SkipContainer(ECborCode ContainerType)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185482)

Комментарий исходника

```
Skip a container of ContainerType type
@param ContainerType the container we expect to skip.
@return true if successful, false if the current container wasn't a ContainerType or an error occurred.
```

<a id="sym-1185515"></a>

## FCborReader::ReadUIntValue

Source/Runtime/Cbor/Public/CborReader.h, строка 60 · prototype

```
uint64 FCborReader::ReadUIntValue(FCborContext & OutContext,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185483)

Комментарий исходника

```
Read a uint value from Ar into OutContext and also return it.
```

<a id="sym-1185516"></a>

## FCborReader::ReadPrimValue

Source/Runtime/Cbor/Public/CborReader.h, строка 62 · prototype

```
void FCborReader::ReadPrimValue(FCborContext & OutContext,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185484)

Комментарий исходника

```
Read a Prim value from Ar into OutContext.
```

<a id="sym-1185517"></a>

## FCborReader::SetError

Source/Runtime/Cbor/Public/CborReader.h, строка 65 · prototype

```
FCborHeader FCborReader::SetError(ECborCode ErrorCode)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185485)

Комментарий исходника

```
Set an error in the reader and return it.
```

<a id="sym-1185518"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Cbor/Public/CborTypes.h, строка 59 · prototype

```
ENUM_CLASS_FLAGS(ECborCode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1185519"></a>

## FCborHeader::FCborHeader

Source/Runtime/Cbor/Public/CborTypes.h, строка 70 · function

```
FCborHeader::FCborHeader(uint8 InHeader=0)
```

AST · строки 70–72

```
71 Инициализирует — : Header(InHeader)
72 Пустое тело функции.
```

<a id="sym-1185520"></a>

## FCborHeader::FCborHeader

Source/Runtime/Cbor/Public/CborTypes.h, строка 73 · function

```
FCborHeader::FCborHeader(ECborCode InHeader)
```

AST · строки 73–75

```
74 Инициализирует — : Header((uint8)InHeader)
75 Пустое тело функции.
```

<a id="sym-1185521"></a>

## FCborHeader::Set

Source/Runtime/Cbor/Public/CborTypes.h, строка 78 · function

```
void FCborHeader::Set(ECborCode Code)
```

AST · строки 78–81

```
80 Записывает в Header значение (uint8)Code
```

<a id="sym-1185522"></a>

## FCborHeader::Set

Source/Runtime/Cbor/Public/CborTypes.h, строка 84 · function

```
void FCborHeader::Set(uint8 Code)
```

Выполняет присваивание Header из Code. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в Header значение Code
```

<a id="sym-1185523"></a>

## FCborHeader::Raw

Source/Runtime/Cbor/Public/CborTypes.h, строка 90 · function

```
uint8 FCborHeader::Raw() const
```

AST · строки 90–93

```
92 Возвращает Header
```

<a id="sym-1185524"></a>

## FCborHeader::RawCode

Source/Runtime/Cbor/Public/CborTypes.h, строка 96 · function

```
ECborCode FCborHeader::RawCode() const
```

AST · строки 96–99

```
98 Возвращает (ECborCode)Header
```

<a id="sym-1185525"></a>

## FCborHeader::MajorType

Source/Runtime/Cbor/Public/CborTypes.h, строка 102 · function

```
ECborCode FCborHeader::MajorType() const
```

AST · строки 102–105

```
104 Возвращает (ECborCode)(Header & (7 << 5))
```

<a id="sym-1185526"></a>

## FCborHeader::AdditionalValue

Source/Runtime/Cbor/Public/CborTypes.h, строка 108 · function

```
ECborCode FCborHeader::AdditionalValue() const
```

AST · строки 108–111

```
110 Возвращает (ECborCode)(Header & 0x1F)
```

<a id="sym-1185527"></a>

## operator <<

Source/Runtime/Cbor/Public/CborTypes.h, строка 114 · function

```
FArchive & operator <<(FArchive & Ar,FCborHeader & InHeader)
```

Границы Ctags · строки 114–117

```
116 Возвращает Ar << InHeader.Header
```

<a id="sym-1185528"></a>

## FCborContext::FCborContext

Source/Runtime/Cbor/Public/CborTypes.h, строка 130 · function

```
FCborContext::FCborContext()
```

AST · строки 130–133

```
131 Инициализирует — : Header(ECborCode::Dummy) , IntValue(0)
133 Пустое тело функции.
```

<a id="sym-1185529"></a>

## FCborContext::Reset

Source/Runtime/Cbor/Public/CborTypes.h, строка 136 · function

```
void FCborContext::Reset()
```

AST · строки 136–139

```
138 Записывает в *this значение FCborContext()
```

<a id="sym-1185530"></a>

## FCborContext::RawCode

Source/Runtime/Cbor/Public/CborTypes.h, строка 142 · function

```
ECborCode FCborContext::RawCode() const
```

Возвращает результат Header.RawCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Header.RawCode()
```

<a id="sym-1185531"></a>

## FCborContext::MajorType

Source/Runtime/Cbor/Public/CborTypes.h, строка 148 · function

```
ECborCode FCborContext::MajorType() const
```

Возвращает результат Header.MajorType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает Header.MajorType()
```

<a id="sym-1185532"></a>

## FCborContext::AdditionalValue

Source/Runtime/Cbor/Public/CborTypes.h, строка 154 · function

```
ECborCode FCborContext::AdditionalValue() const
```

Возвращает результат Header.AdditionalValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Header.AdditionalValue()
```

<a id="sym-1185533"></a>

## FCborContext::IsDummy

Source/Runtime/Cbor/Public/CborTypes.h, строка 160 · function

```
bool FCborContext::IsDummy()
```

AST · строки 160–163

```
162 Возвращает Header.RawCode() == ECborCode::Dummy
```

<a id="sym-1185534"></a>

## FCborContext::IsError

Source/Runtime/Cbor/Public/CborTypes.h, строка 166 · function

```
bool FCborContext::IsError() const
```

AST · строки 166–170

```
169 Возвращает AdditionalValue() == ECborCode::Unused_29 || AdditionalValue() == ECborCode::Unused_30
```

<a id="sym-1185535"></a>

## FCborContext::IsBreak

Source/Runtime/Cbor/Public/CborTypes.h, строка 173 · function

```
bool FCborContext::IsBreak() const
```

AST · строки 173–176

```
175 Возвращает Header.RawCode() == ECborCode::Break
```

<a id="sym-1185536"></a>

## FCborContext::IsString

Source/Runtime/Cbor/Public/CborTypes.h, строка 179 · function

```
bool FCborContext::IsString() const
```

AST · строки 179–182

```
181 Возвращает MajorType() == ECborCode::TextString || MajorType() == ECborCode::ByteString
```

<a id="sym-1185537"></a>

## FCborContext::IsContainer

Source/Runtime/Cbor/Public/CborTypes.h, строка 185 · function

```
bool FCborContext::IsContainer() const
```

AST · строки 185–188

```
187 Возвращает IsIndefiniteContainer() || IsFiniteContainer()
```

<a id="sym-1185538"></a>

## FCborContext::IsIndefiniteContainer

Source/Runtime/Cbor/Public/CborTypes.h, строка 191 · function

```
bool FCborContext::IsIndefiniteContainer() const
```

AST · строки 191–195

```
193 Возвращает (MajorType() == ECborCode::Array || MajorType() == ECborCode::Map || MajorType() == ECborCode::ByteString || MajorType() == ECborCode::TextString) && AdditionalValue() == ECborCode::Indefinite
```

<a id="sym-1185539"></a>

## FCborContext::IsFiniteContainer

Source/Runtime/Cbor/Public/CborTypes.h, строка 198 · function

```
bool FCborContext::IsFiniteContainer() const
```

AST · строки 198–202

```
200 Возвращает (MajorType() == ECborCode::Array || MajorType() == ECborCode::Map) && AdditionalValue() != ECborCode::Indefinite
```

<a id="sym-1185540"></a>

## FCborContext::AsBreak

Source/Runtime/Cbor/Public/CborTypes.h, строка 205 · function

```
ECborCode FCborContext::AsBreak() const
```

AST · строки 205–209

```
207 Вызывает check(Header.RawCode() == ECborCode::Break && RawTextValue.Num() == 1)
208 Возвращает (ECborCode)RawTextValue[0]
```

<a id="sym-1185541"></a>

## FCborContext::AsLength

Source/Runtime/Cbor/Public/CborTypes.h, строка 212 · function

```
uint64 FCborContext::AsLength() const
```

AST · строки 212–216

```
214 Вызывает check(RawCode() == ECborCode::Break || MajorType() == ECborCode::Array || MajorType() == ECborCode::Map || MajorType() == ECborCode::ByteString || MajorType() == ECborCode::TextString)
215 Возвращает Length
```

<a id="sym-1185542"></a>

## FCborContext::AsUInt

Source/Runtime/Cbor/Public/CborTypes.h, строка 219 · function

```
uint64 FCborContext::AsUInt() const
```

AST · строки 219–223

```
221 Вызывает check(MajorType() == ECborCode::Uint)
222 Возвращает UIntValue
```

<a id="sym-1185543"></a>

## FCborContext::AsInt

Source/Runtime/Cbor/Public/CborTypes.h, строка 226 · function

```
int64 FCborContext::AsInt() const
```

AST · строки 226–230

```
228 Вызывает check(MajorType() == ECborCode::Int || MajorType() == ECborCode::Uint)
229 Возвращает IntValue
```

<a id="sym-1185544"></a>

## FCborContext::AsBool

Source/Runtime/Cbor/Public/CborTypes.h, строка 233 · function

```
bool FCborContext::AsBool() const
```

AST · строки 233–237

```
235 Вызывает check(MajorType() == ECborCode::Prim && (AdditionalValue() == ECborCode::False || AdditionalValue() == ECborCode::True))
236 Возвращает BoolValue
```

<a id="sym-1185545"></a>

## FCborContext::AsFloat

Source/Runtime/Cbor/Public/CborTypes.h, строка 240 · function

```
float FCborContext::AsFloat() const
```

AST · строки 240–244

```
242 Вызывает check(Header.RawCode() == (ECborCode::Prim | ECborCode::Value_4Bytes))
243 Возвращает FloatValue
```

<a id="sym-1185546"></a>

## FCborContext::AsDouble

Source/Runtime/Cbor/Public/CborTypes.h, строка 247 · function

```
double FCborContext::AsDouble() const
```

AST · строки 247–251

```
249 Вызывает check(Header.RawCode() == (ECborCode::Prim | ECborCode::Value_8Bytes))
250 Возвращает DoubleValue
```

<a id="sym-1185547"></a>

## FCborContext::AsString

Source/Runtime/Cbor/Public/CborTypes.h, строка 254 · function

```
FString FCborContext::AsString() const
```

AST · строки 254–258

```
256 Вызывает check(MajorType() == ECborCode::TextString)
257 Возвращает FString(FUTF8ToTCHAR(RawTextValue.GetData()).Get())
```

<a id="sym-1185548"></a>

## FCborContext::AsAnsiString

Source/Runtime/Cbor/Public/CborTypes.h, строка 261 · function

```
FAnsiString FCborContext::AsAnsiString() const
```

AST · строки 261–266

```
264 Вызывает check(MajorType() == ECborCode::TextString)
265 Возвращает FAnsiString(RawTextValue.GetData())
```

<a id="sym-1185549"></a>

## FCborContext::AsUtf8String

Source/Runtime/Cbor/Public/CborTypes.h, строка 269 · function

```
FUtf8String FCborContext::AsUtf8String() const
```

AST · строки 269–273

```
271 Вызывает check(MajorType() == ECborCode::TextString)
272 Возвращает FUtf8String(RawTextValue.GetData())
```

<a id="sym-1185550"></a>

## FCborContext::AsCString

Source/Runtime/Cbor/Public/CborTypes.h, строка 276 · function

```
const char * FCborContext::AsCString() const
```

AST · строки 276–280

```
278 Вызывает check(MajorType() == ECborCode::ByteString)
279 Возвращает RawTextValue.GetData()
```

<a id="sym-1185551"></a>

## FCborContext::AsByteArray

Source/Runtime/Cbor/Public/CborTypes.h, строка 283 · function

```
TArrayView<const uint8> FCborContext::AsByteArray() const
```

AST · строки 283–287

```
285 Вызывает check(MajorType() == ECborCode::ByteString)
286 Возвращает MakeArrayView(reinterpret_cast<const uint8*>(RawTextValue.GetData()), RawTextValue.Num() - 1)
```

<a id="sym-1185552"></a>

## FCborContext::FCborContext

Source/Runtime/Cbor/Public/CborTypes.h, строка 293 · function

```
FCborContext::FCborContext(ECborCode Code)
```

AST · строки 293–296

```
294 Инициализирует — : Header(Code) , IntValue(0)
296 Пустое тело функции.
```

<a id="sym-1185553"></a>

## ScopedCborArchiveEndianness::ScopedCborArchiveEndianness

Source/Runtime/Cbor/Public/CborTypes.h, строка 339 · function

```
ScopedCborArchiveEndianness::ScopedCborArchiveEndianness(FArchive & InArchive,ECborEndianness Endianness)
```

AST · строки 339–343

```
339 Инициализирует — : Archive(InArchive), bOldByteSwappingState(InArchive.IsByteSwapping())
341 Объявляет — constexpr bool bLittleEndianPlatform = PLATFORM_LITTLE_ENDIAN != 0;
342 Вызывает Archive.SetByteSwapping(Endianness != ECborEndianness::Platform && ((Endianness == ECborEndianness::BigEndian && bLittleEndianPlatform) || (Endianness == ECborEndianness::LittleEndian && !bLittleEndianPlatform)))
```

<a id="sym-1185554"></a>

## ScopedCborArchiveEndianness::~ScopedCborArchiveEndianness

Source/Runtime/Cbor/Public/CborTypes.h, строка 345 · function

```
ScopedCborArchiveEndianness::~ScopedCborArchiveEndianness()
```

Передаёт управление Archive.SetByteSwapping с аргументами bOldByteSwappingState. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает Archive.SetByteSwapping(bOldByteSwappingState)
```

<a id="sym-1185555"></a>

## FCborWriter::FCborWriter

Source/Runtime/Cbor/Public/CborWriter.h, строка 28 · prototype

```
FCborWriter::FCborWriter(FArchive * InStream,ECborEndianness InWriterEndianness=ECborEndianness::Platform)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185486)

Комментарий исходника

```
Construct a CBOR writer.
@param InStream The stream used to write the CBOR data.
@param InWriterEndianness Specify which endianness should be use to write the archive.
@note CBOR standard endianness is big endian. For interoperability with external tools, the standard endianness should be used. For internal usage, the platform endianness is faster.
```

<a id="sym-1185556"></a>

## FCborWriter::~FCborWriter

Source/Runtime/Cbor/Public/CborWriter.h, строка 29 · prototype

```
FCborWriter::~FCborWriter()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185487)

<a id="sym-1185557"></a>

## FCborWriter::GetArchive

Source/Runtime/Cbor/Public/CborWriter.h, строка 33 · prototype

```
const FArchive * FCborWriter::GetArchive() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185488)

Комментарий исходника

```
@return the archive we are writing to.
```

<a id="sym-1185558"></a>

## FCborWriter::WriteContainerStart

Source/Runtime/Cbor/Public/CborWriter.h, строка 40 · prototype

```
void FCborWriter::WriteContainerStart(ECborCode ContainerType,int64 NbItem)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185489)

Комментарий исходника

```
Write a container start code.
@param ContainerType container major type, either array or map.
@param NbItem the number of item in the container or negative to indicate indefinite containers.
```

<a id="sym-1185559"></a>

## FCborWriter::WriteContainerEnd

Source/Runtime/Cbor/Public/CborWriter.h, строка 43 · prototype

```
void FCborWriter::WriteContainerEnd()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185490)

Комментарий исходника

```
Write a container break code, need a indefinite container context.
```

<a id="sym-1185560"></a>

## FCborWriter::WriteNull

Source/Runtime/Cbor/Public/CborWriter.h, строка 47 · prototype

```
void FCborWriter::WriteNull()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185491)

<a id="sym-1185561"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 48 · prototype

```
void FCborWriter::WriteValue(uint64 Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185492)

<a id="sym-1185562"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 49 · prototype

```
void FCborWriter::WriteValue(int64 Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185493)

<a id="sym-1185563"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 50 · prototype

```
void FCborWriter::WriteValue(bool Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185494)

<a id="sym-1185564"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 51 · prototype

```
void FCborWriter::WriteValue(float Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185495)

<a id="sym-1185565"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 52 · prototype

```
void FCborWriter::WriteValue(double Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185496)

<a id="sym-1185566"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 53 · prototype

```
void FCborWriter::WriteValue(const FString & Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185497)

<a id="sym-1185567"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 54 · prototype

```
void FCborWriter::WriteValue(const FAnsiString & Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185498)

<a id="sym-1185568"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 55 · prototype

```
void FCborWriter::WriteValue(const FUtf8String & Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185499)

<a id="sym-1185569"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 56 · prototype

```
void FCborWriter::WriteValue(const FStringView & Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185500)

<a id="sym-1185570"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 57 · prototype

```
void FCborWriter::WriteValue(const FUtf8StringView & Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185501)

<a id="sym-1185571"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 58 · prototype

```
void FCborWriter::WriteValue(const char * CString,uint64 Length)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185502)

<a id="sym-1185572"></a>

## FCborWriter::WriteValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 59 · prototype

```
void FCborWriter::WriteValue(const uint8 * Bytes,uint64 Length)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185503)

<a id="sym-1185573"></a>

## FCborWriter::WriteUIntValue

Source/Runtime/Cbor/Public/CborWriter.h, строка 63 · prototype

```
FCborHeader FCborWriter::WriteUIntValue(FCborHeader Header,FArchive & Ar,uint64 Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185504)

Комментарий исходника

```
Write a uint Value for Header in Ar and return the final generated cbor Header.
```

<a id="sym-1185574"></a>

## FCborWriter::CheckContext

Source/Runtime/Cbor/Public/CborWriter.h, строка 66 · prototype

```
void FCborWriter::CheckContext(ECborCode MajorType)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185505)

Комментарий исходника

```
Validate the current writer context for MajorType.
```

<a id="sym-1185575"></a>

## __anon1544d6990102

Source/Runtime/Cbor/Tests/CborTests.cpp, строка 19 · function

```
__anon1544d6990102(ECborEndianness Endianness)
```

Лямбда AST · строки 19–285

```
18 Захват лямбды — []
21 Объявляет — TArray<uint8> Bytes;
22 Объявляет — TUniquePtr<FArchive> OutputStream = MakeUnique<FMemoryWriter>(Bytes);
23 Объявляет — FCborWriter Writer(OutputStream.Get(), Endianness);
26 Объявляет — TUniquePtr<FArchive> InputStream = MakeUnique<FMemoryReader>(Bytes);
27 Объявляет — FCborReader Reader(InputStream.Get(), Endianness);
29 Объявляет — int64 TestInt = 0;
30 Объявляет — FCborContext Context;
33 Вызывает Writer.WriteValue(TestInt)
34 Вызывает CHECK(Reader.ReadNext(Context) == true)
35 Вызывает CHECK(Context.MajorType() == ECborCode::Uint)
36 Вызывает CHECK(Context.AsUInt() == TestInt)
37 Вызывает CHECK(Context.AsInt() == TestInt)
39 Записывает в TestInt значение 1
40 Вызывает Writer.WriteValue(TestInt)
41 Вызывает CHECK(Reader.ReadNext(Context) == true)
42 Вызывает CHECK(Context.MajorType() == ECborCode::Uint)
43 Вызывает CHECK(Context.AsUInt() == TestInt)
44 Вызывает CHECK(Context.AsInt() == TestInt)
46 Записывает в TestInt значение 10
47 Вызывает Writer.WriteValue(TestInt)
48 Вызывает CHECK(Reader.ReadNext(Context) == true)
49 Вызывает CHECK(Context.MajorType() == ECborCode::Uint)
50 Вызывает CHECK(Context.AsUInt() == TestInt)
51 Вызывает CHECK(Context.AsInt() == TestInt)
53 Записывает в TestInt значение 23
54 Вызывает Writer.WriteValue(TestInt)
55 Вызывает CHECK(Reader.ReadNext(Context) == true)
56 Вызывает CHECK(Context.MajorType() == ECborCode::Uint)
57 Вызывает CHECK(Context.AsUInt() == TestInt)
58 Вызывает CHECK(Context.AsInt() == TestInt)
60 Записывает в TestInt значение 24
61 Вызывает Writer.WriteValue(TestInt)
62 Вызывает CHECK(Reader.ReadNext(Context) == true)
63 Вызывает CHECK(Context.MajorType() == ECborCode::Uint)
64 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_1Byte)
65 Вызывает CHECK(Context.AsUInt() == TestInt)
66 Вызывает CHECK(Context.AsInt() == TestInt)
68 Записывает в TestInt значение 1000
69 Вызывает Writer.WriteValue(TestInt)
70 Вызывает CHECK(Reader.ReadNext(Context) == true)
71 Вызывает CHECK(Context.MajorType() == ECborCode::Uint)
72 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_2Bytes)
74 Вызывает CHECK(Context.AsUInt() == TestInt)
75 Вызывает CHECK(Context.AsInt() == TestInt)
77 Записывает в TestInt значение 3000000000
78 Вызывает Writer.WriteValue(TestInt)
79 Вызывает CHECK(Reader.ReadNext(Context) == true)
80 Вызывает CHECK(Context.MajorType() == ECborCode::Uint)
81 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_4Bytes)
83 Вызывает CHECK(Context.AsUInt() == TestInt)
84 Вызывает CHECK(Context.AsInt() == TestInt)
86 Записывает в TestInt значение 9223372036854775807
87 Вызывает Writer.WriteValue(TestInt)
88 Вызывает CHECK(Reader.ReadNext(Context) == true)
89 Вызывает CHECK(Context.MajorType() == ECborCode::Uint)
90 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_8Bytes)
91 Вызывает CHECK(Context.AsUInt() == TestInt)
92 Вызывает CHECK(Context.AsInt() == TestInt)
96 Записывает в TestInt значение -1
97 Вызывает Writer.WriteValue(TestInt)
98 Вызывает CHECK(Reader.ReadNext(Context) == true)
99 Вызывает CHECK(Context.MajorType() == ECborCode::Int)
100 Вызывает CHECK(Context.AsInt() == TestInt)
102 Записывает в TestInt значение -23
103 Вызывает Writer.WriteValue(TestInt)
104 Вызывает CHECK(Reader.ReadNext(Context) == true)
105 Вызывает CHECK(Context.MajorType() == ECborCode::Int)
106 Вызывает CHECK(Context.AsInt() == TestInt)
108 Записывает в TestInt значение -25
109 Вызывает Writer.WriteValue(TestInt)
110 Вызывает CHECK(Reader.ReadNext(Context) == true)
111 Вызывает CHECK(Context.MajorType() == ECborCode::Int)
112 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_1Byte)
113 Вызывает CHECK(Context.AsInt() == TestInt)
115 Записывает в TestInt значение -1000
116 Вызывает Writer.WriteValue(TestInt)
117 Вызывает CHECK(Reader.ReadNext(Context) == true)
118 Вызывает CHECK(Context.MajorType() == ECborCode::Int)
119 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_2Bytes)
120 Вызывает CHECK(Context.AsInt() == TestInt)
122 Записывает в TestInt значение -3000000000LL
123 Вызывает Writer.WriteValue(TestInt)
124 Вызывает CHECK(Reader.ReadNext(Context) == true)
125 Вызывает CHECK(Context.MajorType() == ECborCode::Int)
126 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_4Bytes)
127 Вызывает CHECK(Context.AsInt() == TestInt)
129 Записывает в TestInt значение -92233720368547758LL
130 Вызывает Writer.WriteValue(TestInt)
131 Вызывает CHECK(Reader.ReadNext(Context) == true)
132 Вызывает CHECK(Context.MajorType() == ECborCode::Int)
133 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_8Bytes)
134 Вызывает CHECK(Context.AsInt() == TestInt)
138 Объявляет — bool TestBool = false;
139 Вызывает Writer.WriteValue(TestBool)
140 Вызывает CHECK(Reader.ReadNext(Context) == true)
141 Вызывает CHECK(Context.MajorType() == ECborCode::Prim)
142 Вызывает CHECK(Context.AdditionalValue() == ECborCode::False)
143 Вызывает CHECK(Context.AsBool() == TestBool)
145 Записывает в TestBool значение true
146 Вызывает Writer.WriteValue(TestBool)
147 Вызывает CHECK(Reader.ReadNext(Context) == true)
148 Вызывает CHECK(Context.MajorType() == ECborCode::Prim)
149 Вызывает CHECK(Context.AdditionalValue() == ECborCode::True)
150 Вызывает CHECK(Context.AsBool() == TestBool)
154 Объявляет — float TestFloat = 3.14159265f;
155 Вызывает Writer.WriteValue(TestFloat)
156 Вызывает CHECK(Reader.ReadNext(Context) == true)
157 Вызывает CHECK(Context.MajorType() == ECborCode::Prim)
158 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_4Bytes)
159 Вызывает CHECK(Context.AsFloat() == TestFloat)
163 Объявляет — double TestDouble = 3.14159265;
164 Вызывает Writer.WriteValue(TestDouble)
165 Вызывает CHECK(Reader.ReadNext(Context) == true)
166 Вызывает CHECK(Context.MajorType() == ECborCode::Prim)
167 Вызывает CHECK(Context.AdditionalValue() == ECborCode::Value_8Bytes)
168 Вызывает CHECK(Context.AsDouble() == TestDouble)
172 Объявляет — FString TestString("ANSIString");
174 Вызывает Writer.WriteValue(TestString)
175 Вызывает CHECK(Reader.ReadNext(Context) == true)
176 Вызывает CHECK(Context.MajorType() == ECborCode::TextString)
177 Вызывает CHECK(Context.AsString() == TestString)
179 Записывает в TestString значение TEXT("\u3042\u308A\u304C\u3068\u3046")
180 Вызывает Writer.WriteValue(TestString)
181 Вызывает CHECK(Reader.ReadNext(Context) == true)
182 Вызывает CHECK(Context.MajorType() == ECborCode::TextString)
183 Вызывает CHECK(Context.AsString() == TestString)
186 Объявляет — char TestCString[] = "Potato";
188 Вызывает Writer.WriteValue(TestCString, (sizeof(TestCString) / sizeof(char)) - 1)
189 Вызывает CHECK(Reader.ReadNext(Context) == true)
190 Вызывает CHECK(Context.MajorType() == ECborCode::ByteString)
191 Вызывает CHECK(TCString<char>::Strcmp(Context.AsCString(), TestCString) == 0)
194 Объявляет — uint8 ByteString[] = {static_cast<uint8>(-1), static_cast<uint8>(-55), static_cast<uint8>(-128), 0, 1, 15, 127};
195 Вызывает Writer.WriteValue(ByteString, sizeof(ByteString)/sizeof(uint8))
196 Вызывает CHECK(Reader.ReadNext(Context) == true)
197 Вызывает CHECK(Context.MajorType() == ECborCode::ByteString)
198 Вызывает CHECK(FMemory::Memcmp(ByteString, Context.AsByteArray().GetData(), sizeof(ByteString)/sizeof(uint8)) == 0)
199 Вызывает CHECK(Context.AsByteArray().Num() == sizeof(ByteString)/sizeof(uint8))
202 Объявляет — TArray<int64> IntArray { 0, 1, -1, 10, -1000, -3000000000LL, 240, -24 };
203 Вызывает Writer.WriteContainerStart(ECborCode::Array, IntArray.Num())
204 Перебор — for (int64 Val : IntArray)
206   Вызывает Writer.WriteValue(Val)
209 Вызывает CHECK(Reader.ReadNext(Context) == true)
210 Вызывает CHECK(Context.MajorType() == ECborCode::Array)
211 Вызывает CHECK(Context.AsLength() == IntArray.Num())
213 Перебор — for (int64 Val : IntArray)
215   Вызывает CHECK(Reader.ReadNext(Context) == true)
216   Вызывает CHECK(Context.AsInt() == Val)
222 Вызывает CHECK(Reader.ReadNext(Context) == true)
223 Вызывает CHECK(Context.IsBreak())
224 Вызывает CHECK(Context.AsLength() == 0)
227 Вызывает Writer.WriteContainerStart(ECborCode::Array, -1)
228 Перебор — for (int64 Val : IntArray)
230   Вызывает Writer.WriteValue(Val)
232 Вызывает Writer.WriteContainerEnd()
235 Вызывает CHECK(Reader.ReadNext(Context) == true)
236 Вызывает CHECK(Context.MajorType() == ECborCode::Array)
237 Вызывает CHECK(Context.IsIndefiniteContainer())
238 Вызывает CHECK(Context.AsLength() == 0)
240 Перебор — for (int64 Val : IntArray)
242   Вызывает CHECK(Reader.ReadNext(Context) == true)
243   Вызывает CHECK(Context.AsInt() == Val)
249 Вызывает CHECK(Reader.ReadNext(Context) == true)
250 Вызывает CHECK(Context.IsBreak())
251 Вызывает CHECK(Context.AsLength() == IntArray.Num())
254 Объявляет — TMap<FString, FString> StringMap = { {TEXT("Apple"), TEXT("Orange")}, {TEXT("Potato"), TEXT("Tomato")}, {TEXT("Meat"), TEXT("Treat")} };
255 Вызывает Writer.WriteContainerStart(ECborCode::Map, StringMap.Num())
257 Перебор — for (const auto& Pair : StringMap)
259   Вызывает Writer.WriteValue(Pair.Key)
260   Вызывает Writer.WriteValue(Pair.Value)
264 Вызывает CHECK(Reader.ReadNext(Context) == true)
265 Вызывает CHECK(Context.MajorType() == ECborCode::Map)
266 Вызывает CHECK(Context.AsLength() == StringMap.Num() * 2)
268 Перебор — for (const auto& Pair : StringMap)
270   Вызывает CHECK(Reader.ReadNext(Context) == true)
271   Вызывает CHECK(Context.AsString() == Pair.Key)
272   Вызывает CHECK(Reader.ReadNext(Context) == true)
273   Вызывает CHECK(Context.AsString() == Pair.Value)
279 Вызывает CHECK(Reader.ReadNext(Context) == true)
280 Вызывает CHECK(Context.IsBreak())
282 Вызывает CHECK(Reader.ReadNext(Context) == false)
283 Вызывает CHECK(Context.RawCode() == ECborCode::StreamEnd)
284 Возвращает true
```

<a id="sym-1185576"></a>

## RunWithEndiannessFn

Source/Runtime/Cbor/Tests/CborTests.cpp, строка 287 · prototype

```
RunWithEndiannessFn(ECborEndianness::LittleEndian)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185577"></a>

## RunWithEndiannessFn

Source/Runtime/Cbor/Tests/CborTests.cpp, строка 288 · prototype

```
RunWithEndiannessFn(ECborEndianness::BigEndian)
```

Реализация для этой записи пока не установлена.

<a id="sym-1185578"></a>

## __anon1544d6990202

Source/Runtime/Cbor/Tests/CborTests.cpp, строка 336 · function

```
__anon1544d6990202(ECborEndianness Endianness)
```

Лямбда AST · строки 336–364

```
335 Захват лямбды — [ReservedByteCount, WriteCount]
337 Объявляет — TArray<uint8> Bytes;
338 Вызывает Bytes.Reserve(ReservedByteCount)
339 Объявляет — TUniquePtr<FArchive> OutputStream = MakeUnique<FMemoryWriter>(Bytes);
340 Объявляет — FCborWriter Writer(OutputStream.Get(), Endianness);
342 Объявляет — double Value = 1.0;
344 Объявляет — FDateTime WriteStartTime = FDateTime::UtcNow();
345 Цикл — for (int32 I = 0; I < WriteCount; ++I)
347   Вызывает Writer.WriteValue(Value)
348   Обновляет Value операцией += с I + I * 0.5
350 Объявляет — FTimespan WriteSpan = FDateTime::UtcNow() - WriteStartTime;
351 Вызывает CHECK(Bytes.Num() <= ReservedByteCount)
353 Объявляет — TUniquePtr<FArchive> InputStream = MakeUnique<FMemoryReader>(Bytes);
354 Объявляет — FCborReader Reader(InputStream.Get(), Endianness);
355 Объявляет — FCborContext Ctx;
356 Объявляет — FDateTime ReadStartTime = FDateTime::UtcNow();
357 Цикл с условием — while (Reader.ReadNext(Ctx))
359   Операция — ;
361 Объявляет — FTimespan ReadSpan = FDateTime::UtcNow() - ReadStartTime;
363 Возвращает MakeTuple(WriteSpan, ReadSpan)
```

<a id="sym-1185579"></a>

## ACameraRig_Crane::ACameraRig_Crane

Source/Runtime/CinematicCamera/Private/CameraRig_Crane.cpp, строка 13 · function

```
ACameraRig_Crane::ACameraRig_Crane(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–114

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в PrimaryActorTick.bCanEverTick значение true
19 Записывает в CraneYaw значение 0.f
20 Записывает в CranePitch значение 0.f
21 Записывает в CraneArmLength значение 500.f
22 Записывает в bLockMountPitch значение false
23 Записывает в bLockMountYaw значение false
26 Записывает в TransformComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("TransformComponent"))
27 Записывает в RootComponent значение TransformComponent
30 Записывает в CraneYawControl значение CreateDefaultSubobject<USceneComponent>(TEXT("CraneYawControl"))
31 Вызывает CraneYawControl->SetupAttachment(TransformComponent)
32 Вызывает CraneYawControl->SetRelativeLocation(FVector(0.f, 0.f, 70.f))
33 Вызывает CraneYawControl->SetRelativeRotation(FRotator(0.f, CraneYaw, 0.f))
35 Записывает в CranePitchControl значение CreateDefaultSubobject<USceneComponent>(TEXT("CranePitchControl"))
36 Вызывает CranePitchControl->SetupAttachment(CraneYawControl)
37 Вызывает CranePitchControl->SetRelativeRotation(FRotator(CranePitch, 0.f, 0.f))
39 Записывает в CraneCameraMount значение CreateDefaultSubobject<USceneComponent>(TEXT("CraneCameraMount"))
40 Вызывает CraneCameraMount->SetupAttachment(CranePitchControl)
41 Вызывает CraneCameraMount->SetRelativeLocation(FVector(CraneArmLength, 0.f, -15.f))
43 Ветка препроцессора — #if WITH_EDITORONLY_DATA
45   Если (!IsRunningDedicatedServer())
47     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> CraneBaseMesh(TEXT("/Engine/EditorMeshes/Camera/SM_CraneRig_Base.SM_CraneRig_Base"));
48     Записывает в PreviewMesh_CraneBase значение CreateOptionalDefaultSubobject<UStaticMeshComponent>(TEXT("PreviewMesh_CraneBase"))
49     Если (PreviewMesh_CraneBase)
51       Вызывает PreviewMesh_CraneBase->SetCanEverAffectNavigation(false)
52       Вызывает PreviewMesh_CraneBase->SetStaticMesh(CraneBaseMesh.Object)
53       Вызывает PreviewMesh_CraneBase->SetIsVisualizationComponent(true)
54       Вызывает PreviewMesh_CraneBase->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
55       Записывает в PreviewMesh_CraneBase->bHiddenInGame значение true
56       Записывает в PreviewMesh_CraneBase->CastShadow значение false
58       Вызывает PreviewMesh_CraneBase->SetupAttachment(TransformComponent)
61     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> CraneArmMesh(TEXT("/Engine/EditorMeshes/Camera/SM_CraneRig_Arm.SM_CraneRig_Arm"));
62     Записывает в PreviewMesh_CraneArm значение CreateOptionalDefaultSubobject<UStaticMeshComponent>(TEXT("PreviewMesh_CraneArm"))
63     Если (PreviewMesh_CraneArm)
65       Вызывает PreviewMesh_CraneArm->SetCanEverAffectNavigation(false)
66       Вызывает PreviewMesh_CraneArm->SetStaticMesh(CraneArmMesh.Object)
67       Вызывает PreviewMesh_CraneArm->SetIsVisualizationComponent(true)
68       Вызывает PreviewMesh_CraneArm->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
69       Записывает в PreviewMesh_CraneArm->bHiddenInGame значение true
70       Записывает в PreviewMesh_CraneArm->CastShadow значение false
72       Вызывает PreviewMesh_CraneArm->SetupAttachment(CranePitchControl)
73       Вызывает PreviewMesh_CraneArm->SetRelativeRotation(FRotator(0.f, 90.f, 0.f))
74       Вызывает PreviewMesh_CraneArm->SetRelativeLocation(FVector(0.f, 0.f, 52.f))
75       Вызывает PreviewMesh_CraneArm->SetRelativeScale3D(FVector(0.7f, 0.7f, 0.7f))
78     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> CraneArmMount(TEXT("/Engine/EditorMeshes/Camera/SM_CraneRig_Mount.SM_CraneRig_Mount"));
79     Записывает в PreviewMesh_CraneMount значение CreateOptionalDefaultSubobject<UStaticMeshComponent>(TEXT("PreviewMesh_CraneMount"))
80     Если (PreviewMesh_CraneMount)
82       Вызывает PreviewMesh_CraneMount->SetCanEverAffectNavigation(false)
83       Вызывает PreviewMesh_CraneMount->SetStaticMesh(CraneArmMount.Object)
84       Вызывает PreviewMesh_CraneMount->SetIsVisualizationComponent(true)
85       Вызывает PreviewMesh_CraneMount->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
86       Записывает в PreviewMesh_CraneMount->bHiddenInGame значение true
87       Записывает в PreviewMesh_CraneMount->CastShadow значение false
89       Вызывает PreviewMesh_CraneMount->SetupAttachment(CranePitchControl)
90       Вызывает PreviewMesh_CraneMount->SetRelativeRotation(FRotator(0.f, 90.f, 0.f))
91       Вызывает PreviewMesh_CraneMount->SetRelativeLocation(FVector(CraneArmLength, 0.f, 0.f))
92       Вызывает PreviewMesh_CraneMount->SetRelativeScale3D(FVector(0.7f, 0.7f, 0.7f))
95     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> CraneArmCW(TEXT("/Engine/EditorMeshes/Camera/SM_CraneRig_Body.SM_CraneRig_Body"));
96     Записывает в PreviewMesh_CraneCounterWeight значение CreateOptionalDefaultSubobject<UStaticMeshComponent>(TEXT("PreviewMesh_CraneCounterWeight"))
97     Если (PreviewMesh_CraneCounterWeight)
99       Вызывает PreviewMesh_CraneCounterWeight->SetCanEverAffectNavigation(false)
100       Вызывает PreviewMesh_CraneCounterWeight->SetStaticMesh(CraneArmCW.Object)
101       Вызывает PreviewMesh_CraneCounterWeight->SetIsVisualizationComponent(true)
102       Вызывает PreviewMesh_CraneCounterWeight->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
103       Записывает в PreviewMesh_CraneCounterWeight->bHiddenInGame значение true
104       Записывает в PreviewMesh_CraneCounterWeight->CastShadow значение false
106       Вызывает PreviewMesh_CraneCounterWeight->SetupAttachment(CranePitchControl)
107       Вызывает PreviewMesh_CraneCounterWeight->SetRelativeRotation(FRotator(0.f, 90.f, 0.f))
108       Вызывает PreviewMesh_CraneCounterWeight->SetRelativeScale3D(FVector(0.7f, 0.7f, 0.7f))
111     Вызывает UpdatePreviewMeshes()
```

<a id="sym-1185580"></a>

## ACameraRig_Crane::UpdatePreviewMeshes

Source/Runtime/CinematicCamera/Private/CameraRig_Crane.cpp, строка 119 · function

```
void ACameraRig_Crane::UpdatePreviewMeshes()
```

AST · строки 119–139

```
121 Если (PreviewMesh_CraneArm)
125   Объявляет — float const CraneArmYScale = CraneArmLength / CraneArmMesh_DefaultMeshSize;
127   Объявляет — FVector NewRelScale3D = PreviewMesh_CraneArm->GetRelativeScale3D();
128   Записывает в NewRelScale3D.Y значение CraneArmYScale * 0.7f
130   Вызывает PreviewMesh_CraneArm->SetRelativeScale3D(NewRelScale3D)
133 Если (PreviewMesh_CraneMount)
135   Объявляет — const float ZOffset = 40.f;
136   Объявляет — FVector const NewLoc(CraneArmLength, 0.f, ZOffset);
137   Вызывает PreviewMesh_CraneMount->SetRelativeLocation(NewLoc)
```

<a id="sym-1185581"></a>

## ACameraRig_Crane::UpdateCraneComponents

Source/Runtime/CinematicCamera/Private/CameraRig_Crane.cpp, строка 142 · function

```
void ACameraRig_Crane::UpdateCraneComponents()
```

AST · строки 142–174

```
144 Объявляет — FRotator NewYawControlRot = CraneYawControl->GetRelativeRotation();
145 Записывает в NewYawControlRot.Yaw значение CraneYaw
146 Вызывает CraneYawControl->SetRelativeRotation(FRotator(0.f, CraneYaw, 0.f))
148 Объявляет — FRotator NewPitchControlRot = CranePitchControl->GetRelativeRotation();
149 Записывает в NewPitchControlRot.Pitch значение CranePitch
150 Вызывает CranePitchControl->SetRelativeRotation(FRotator(CranePitch, 0.f, 0.f))
152 Объявляет — FVector NewCameraMountLoc = CraneCameraMount->GetRelativeLocation();
153 Записывает в NewCameraMountLoc.X значение CraneArmLength
157 Объявляет — FRotator NewCameraMountWorldRot = CraneCameraMount->GetAttachParent() ? CraneCameraMount->GetAttachParent()->GetComponentRotation() : FRotator(0.f, 0.f, 0.f);
158 Если (!bLockMountPitch)
160   Записывает в NewCameraMountWorldRot.Pitch значение 0.f
162 Если (!bLockMountYaw)
164   Записывает в NewCameraMountWorldRot.Yaw значение RootComponent->GetRelativeRotation().Yaw
166 Записывает в NewCameraMountWorldRot.Roll значение 0.f
168 Объявляет — FQuat RelativeRot = CraneCameraMount->GetRelativeRotationFromWorld(FQuat(NewCameraMountWorldRot));
169 Вызывает CraneCameraMount->SetRelativeTransform(FTransform(RelativeRot, NewCameraMountLoc))
171 Ветка препроцессора — #if WITH_EDITORONLY_DATA
172   Вызывает UpdatePreviewMeshes()
```

<a id="sym-1185582"></a>

## ACameraRig_Crane::Tick

Source/Runtime/CinematicCamera/Private/CameraRig_Crane.cpp, строка 177 · function

```
void ACameraRig_Crane::Tick(float DeltaTime)
```

AST · строки 177–183

```
179 Вызывает Super::Tick(DeltaTime)
182 Вызывает UpdateCraneComponents()
```

<a id="sym-1185583"></a>

## ACameraRig_Crane::PostEditChangeProperty

Source/Runtime/CinematicCamera/Private/CameraRig_Crane.cpp, строка 186 · function

```
void ACameraRig_Crane::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 186–191

```
188 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
190 Вызывает UpdateCraneComponents()
```

<a id="sym-1185584"></a>

## ACameraRig_Crane::PostEditUndo

Source/Runtime/CinematicCamera/Private/CameraRig_Crane.cpp, строка 193 · function

```
void ACameraRig_Crane::PostEditUndo()
```

AST · строки 193–198

```
195 Вызывает Super::PostEditUndo()
197 Вызывает UpdateCraneComponents()
```

<a id="sym-1185585"></a>

## ACameraRig_Crane::GetDefaultAttachComponent

Source/Runtime/CinematicCamera/Private/CameraRig_Crane.cpp, строка 201 · function

```
USceneComponent * ACameraRig_Crane::GetDefaultAttachComponent() const
```

AST · строки 201–204

```
203 Возвращает CraneCameraMount
```

<a id="sym-1185586"></a>

## ACameraRig_Crane::ShouldTickIfViewportsOnly

Source/Runtime/CinematicCamera/Private/CameraRig_Crane.cpp, строка 206 · function

```
bool ACameraRig_Crane::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 206–209

```
208 Возвращает true
```

<a id="sym-1185587"></a>

## ACameraRig_Rail::ACameraRig_Rail

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 16 · function

```
ACameraRig_Rail::ACameraRig_Rail(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–63

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в PrimaryActorTick.bCanEverTick значение true
20 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
22 Записывает в CurrentPositionOnRail значение 0.f
23 Записывает в bLockOrientationToRail значение false
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Записывает в bShowRailVisualization значение true
27   Записывает в PreviewMeshScale значение 1.f
31 Записывает в TransformComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("TransformComponent"))
34 Записывает в RootComponent значение TransformComponent
36 Записывает в RailSplineComponent значение CreateDefaultSubobject<USplineComponent>(TEXT("RailSplineComponent"))
37 Вызывает RailSplineComponent->SetupAttachment(TransformComponent)
39 Записывает в RailCameraMount значение CreateDefaultSubobject<USceneComponent>(TEXT("RailCameraMount"))
40 Вызывает RailCameraMount->SetupAttachment(RailSplineComponent)
42 Ветка препроцессора — #if WITH_EDITORONLY_DATA
43   Если (!IsRunningDedicatedServer())
45     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> RailMesh(TEXT("/Engine/EditorMeshes/Camera/SM_RailRig_Track.SM_RailRig_Track"));
46     Записывает в PreviewRailStaticMesh значение RailMesh.Object
48     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> MountMesh(TEXT("/Engine/EditorMeshes/Camera/SM_RailRig_Mount.SM_RailRig_Mount"));
49     Записывает в PreviewMesh_Mount значение CreateOptionalDefaultSubobject<UStaticMeshComponent>(TEXT("PreviewMesh_Mount"))
50     Если (PreviewMesh_Mount)
52       Вызывает PreviewMesh_Mount->SetCanEverAffectNavigation(false)
53       Вызывает PreviewMesh_Mount->SetStaticMesh(MountMesh.Object)
54       Вызывает PreviewMesh_Mount->SetIsVisualizationComponent(true)
55       Вызывает PreviewMesh_Mount->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
56       Записывает в PreviewMesh_Mount->bHiddenInGame значение true
57       Записывает в PreviewMesh_Mount->CastShadow значение false
59       Вызывает PreviewMesh_Mount->SetupAttachment(RailCameraMount)
```

<a id="sym-1185588"></a>

## ACameraRig_Rail::CreateSplinePreviewSegment

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 66 · function

```
USplineMeshComponent * ACameraRig_Rail::CreateSplinePreviewSegment()
```

AST · строки 66–83

```
68 Объявляет — USplineMeshComponent* const Segment = NewObject<USplineMeshComponent>(this);
69 Если (Segment)
71   Вызывает Segment->SetStaticMesh(PreviewRailStaticMesh)
72   Вызывает Segment->SetMobility(EComponentMobility::Movable)
73   Вызывает Segment->SetIsVisualizationComponent(true)
74   Вызывает Segment->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
75   Записывает в Segment->bHiddenInGame значение true
76   Записывает в Segment->CastShadow значение false
78   Вызывает Segment->SetupAttachment(TransformComponent)
79   Вызывает Segment->RegisterComponent()
82 Возвращает Segment
```

<a id="sym-1185589"></a>

## ACameraRig_Rail::UpdatePreviewMeshes

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 85 · function

```
void ACameraRig_Rail::UpdatePreviewMeshes()
```

AST · строки 85–159

```
87 Если (RailSplineComponent)
89   Если (PreviewRailStaticMesh)
91     Объявляет — int32 const NumNeededPreviewMeshes = FMath::Max(0, RailSplineComponent->GetNumberOfSplineSegments());
95     Вызывает PreviewRailMeshSegments.RemoveAll([](USplineMeshComponent* Segment) { return Segment == nullptr; })
97     Объявляет — int32 const NumExistingPreviewMeshes = PreviewRailMeshSegments.Num();
98     Если (NumExistingPreviewMeshes > NumNeededPreviewMeshes)
101       Объявляет — int32 const NumToRemove = NumExistingPreviewMeshes - NumNeededPreviewMeshes;
102       Цикл — for (int Idx = 0; Idx < NumToRemove; ++Idx)
104         Объявляет — USplineMeshComponent* const ElementToRemove = PreviewRailMeshSegments.Pop();
105         Вызывает ElementToRemove->UnregisterComponent()
108     Иначе
108       Если (NumExistingPreviewMeshes < NumNeededPreviewMeshes)
110         Объявляет — int32 const NumToAdd = NumNeededPreviewMeshes - NumExistingPreviewMeshes;
112         Цикл — for (int32 Idx = 0; Idx < NumToAdd; ++Idx)
114           Объявляет — USplineMeshComponent* PreviewMesh = CreateSplinePreviewSegment();
115           Вызывает PreviewRailMeshSegments.Add(PreviewMesh)
118     Вызывает check(PreviewRailMeshSegments.Num() == NumNeededPreviewMeshes)
121     Цикл — for (int PtIdx = 0; PtIdx < NumNeededPreviewMeshes; ++PtIdx)
123       Объявляет — FVector StartLoc = RailSplineComponent->GetLocationAtSplinePoint(PtIdx, ESplineCoordinateSpace::Local);
124       Объявляет — FVector StartTangent = RailSplineComponent->GetLeaveTangentAtSplinePoint(PtIdx, ESplineCoordinateSpace::Local);
125       Объявляет — FVector EndTangent = RailSplineComponent->GetArriveTangentAtSplinePoint(PtIdx + 1,ESplineCoordinateSpace::Local);
126       Объявляет — FVector EndLoc = RailSplineComponent->GetLocationAtSplinePoint(PtIdx + 1, ESplineCoordinateSpace::Local);
128       Объявляет — USplineMeshComponent* const SplineMeshComp = PreviewRailMeshSegments[PtIdx];
129       Если (SplineMeshComp)
131         Вызывает SplineMeshComp->SetVisibility(bShowRailVisualization,false)
132         Вызывает SplineMeshComp->SetStartScale(FVector2D(PreviewMeshScale, PreviewMeshScale),false)
133         Вызывает SplineMeshComp->SetEndScale(FVector2D(PreviewMeshScale, PreviewMeshScale),false)
134         Вызывает SplineMeshComp->SetForwardAxis(ESplineMeshAxis::Z,false)
135         Вызывает SplineMeshComp->SetStartAndEnd(StartLoc, StartTangent, EndLoc, EndTangent, false)
136         Вызывает SplineMeshComp->UpdateMesh()
141     Объявляет — TArray<USplineMeshComponent*> OwnedSplineMeshComponents;
142     Вызывает GetComponents(OwnedSplineMeshComponents)
143     Перебор — for (USplineMeshComponent* OwnedComponent : OwnedSplineMeshComponents)
145       Если (!PreviewRailMeshSegments.Contains(OwnedComponent) && OwnedComponent->IsRegistered())
147         Вызывает OwnedComponent->UnregisterComponent()
153   Если (PreviewMesh_Mount)
155     Вызывает PreviewMesh_Mount->SetVisibility(bShowRailVisualization)
156     Вызывает PreviewMesh_Mount->SetWorldScale3D(FVector(PreviewMeshScale, PreviewMeshScale, PreviewMeshScale))
```

<a id="sym-1185590"></a>

## ACameraRig_Rail::UpdatePreviewMeshes::__anon0b1e468a0102

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 95 · function

```
ACameraRig_Rail::UpdatePreviewMeshes::__anon0b1e468a0102(USplineMeshComponent* Segment)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Возвращает Segment == nullptr
```

<a id="sym-1185591"></a>

## ACameraRig_Rail::UpdateRailComponents

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 162 · function

```
void ACameraRig_Rail::UpdateRailComponents()
```

AST · строки 162–196

```
164 Если (!GetWorld())
166   Завершает вызов без значения
169 Если (RailSplineComponent && RailCameraMount)
171   Объявляет — float const SplineLen = RailSplineComponent->GetSplineLength();
172   Объявляет — FVector const MountPos = RailSplineComponent->GetLocationAtDistanceAlongSpline(CurrentPositionOnRail*SplineLen, ESplineCoordinateSpace::World);
174   Если (bLockOrientationToRail)
176     Объявляет — FQuat const RailRot = RailSplineComponent->GetQuaternionAtDistanceAlongSpline(CurrentPositionOnRail*SplineLen, ESplineCoordinateSpace::World);
177     Вызывает RailCameraMount->SetWorldTransform(FTransform(RailRot, MountPos))
179   Иначе
181     Вызывает RailCameraMount->SetWorldLocation(MountPos)
185 Ветка препроцессора — #if WITH_EDITOR
186   Если (GIsEditor)
188     Объявляет — const UWorld* const MyWorld = GetWorld();
189     Если (MyWorld && !MyWorld->IsGameWorld())
192       Вызывает UpdatePreviewMeshes()
```

<a id="sym-1185592"></a>

## ACameraRig_Rail::GetDefaultAttachComponent

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 198 · function

```
USceneComponent * ACameraRig_Rail::GetDefaultAttachComponent() const
```

AST · строки 198–201

```
200 Возвращает RailCameraMount
```

<a id="sym-1185593"></a>

## ACameraRig_Rail::PostEditChangeProperty

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 204 · function

```
void ACameraRig_Rail::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 204–208

```
206 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
207 Вызывает UpdateRailComponents()
```

<a id="sym-1185594"></a>

## ACameraRig_Rail::PostEditUndo

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 210 · function

```
void ACameraRig_Rail::PostEditUndo()
```

AST · строки 210–214

```
212 Вызывает Super::PostEditUndo()
213 Вызывает UpdateRailComponents()
```

<a id="sym-1185595"></a>

## ACameraRig_Rail::PostEditMove

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 216 · function

```
void ACameraRig_Rail::PostEditMove(bool bFinished)
```

AST · строки 216–220

```
218 Вызывает Super::PostEditMove(bFinished)
219 Вызывает UpdateRailComponents()
```

<a id="sym-1185596"></a>

## ACameraRig_Rail::Tick

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 223 · function

```
void ACameraRig_Rail::Tick(float DeltaTime)
```

AST · строки 223–229

```
225 Вызывает Super::Tick(DeltaTime)
228 Вызывает UpdateRailComponents()
```

<a id="sym-1185597"></a>

## ACameraRig_Rail::ShouldTickIfViewportsOnly

Source/Runtime/CinematicCamera/Private/CameraRig_Rail.cpp, строка 231 · function

```
bool ACameraRig_Rail::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 231–234

```
233 Возвращает true
```

<a id="sym-1185598"></a>

## ACineCameraActor::ACineCameraActor

Source/Runtime/CinematicCamera/Private/CineCameraActor.cpp, строка 14 · function

```
ACineCameraActor::ACineCameraActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–27

```
15 Инициализирует — : Super(ObjectInitializer .SetDefaultSubobjectClass<UCineCameraComponent>(TEXT("CameraComponent")) )
19 Записывает в CineCameraComponent значение Cast<UCineCameraComponent>(GetCameraComponent())
21 Записывает в PrimaryActorTick.bCanEverTick значение true
22 Вызывает SetActorTickEnabled(true)
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Записывает в bIsSpatiallyLoaded значение false
```

<a id="sym-1185599"></a>

## ACineCameraActor::PostInitializeComponents

Source/Runtime/CinematicCamera/Private/CineCameraActor.cpp, строка 29 · function

```
void ACineCameraActor::PostInitializeComponents()
```

AST · строки 29–33

```
31 Вызывает Super::PostInitializeComponents()
32 Записывает в LookatTrackingSettings.LastLookatTrackingRotation значение GetActorRotation()
```

<a id="sym-1185600"></a>

## ACineCameraActor::ShouldTickIfViewportsOnly

Source/Runtime/CinematicCamera/Private/CineCameraActor.cpp, строка 35 · function

```
bool ACineCameraActor::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-1185601"></a>

## ACineCameraActor::GetLookatLocation

Source/Runtime/CinematicCamera/Private/CineCameraActor.cpp, строка 40 · function

```
FVector ACineCameraActor::GetLookatLocation() const
```

AST · строки 40–54

```
42 Объявляет — FVector FinalLookat;
43 Если (AActor* ActorToTrack = LookatTrackingSettings.ActorToTrack.Get())
45   Объявляет — FTransform const BaseTransform = ActorToTrack->GetActorTransform();
46   Записывает в FinalLookat значение BaseTransform.TransformPosition(LookatTrackingSettings.RelativeOffset)
48 Иначе
50   Записывает в FinalLookat значение LookatTrackingSettings.RelativeOffset
53 Возвращает FinalLookat
```

<a id="sym-1185602"></a>

## ACineCameraActor::Tick

Source/Runtime/CinematicCamera/Private/CineCameraActor.cpp, строка 59 · function

```
void ACineCameraActor::Tick(float DeltaTime)
```

AST · строки 59–102

```
61 Вызывает Super::Tick(DeltaTime)
63 Если (GetCameraComponent() && ShouldTickForTracking())
65   Если (LookatTrackingSettings.bEnableLookAtTracking)
70     Объявляет — FVector const LookatLoc = GetLookatLocation();
71     Объявляет — FVector const ToLookat = LookatLoc - GetActorLocation();
72     Объявляет — FRotator FinalRot = bResetInterplation ? ToLookat.Rotation() : FMath::RInterpTo(LookatTrackingSettings.LastLookatTrackingRotation, ToLookat.Rotation(), DeltaTime, LookatTrackingSettings.LookAtTrackingInterpSpeed);
77     Если (LookatTrackingSettings.bAllowRoll)
79       Записывает в FinalRot.Roll значение GetActorRotation().Roll
82     Вызывает SetActorRotation(FinalRot)
85     Записывает в LookatTrackingSettings.LastLookatTrackingRotation значение FinalRot
89     Записывает в LookatTrackingSettings.LastLookatTrackingRotationFrame значение GFrameNumber
91     Ветка препроцессора — #if ENABLE_DRAW_DEBUG
92       Если (LookatTrackingSettings.bDrawDebugLookAtTrackingPosition)
94         Вызывает ::DrawDebugSolidBox(GetWorld(), LookatLoc, FVector(12.f), DebugLookatTrackingPointSolidColor)
95         Вызывает ::DrawDebugBox(GetWorld(), LookatLoc, FVector(12.f), DebugLookatTrackingPointOutlineColor)
101 Записывает в bResetInterplation значение false
```

<a id="sym-1185603"></a>

## ACineCameraActor::NotifyCameraCut

Source/Runtime/CinematicCamera/Private/CineCameraActor.cpp, строка 105 · function

```
void ACineCameraActor::NotifyCameraCut()
```

AST · строки 105–110

```
107 Вызывает Super::NotifyCameraCut()
109 Записывает в bResetInterplation значение true
```

<a id="sym-1185604"></a>

## ACineCameraActor::ShouldTickForTracking

Source/Runtime/CinematicCamera/Private/CineCameraActor.cpp, строка 112 · function

```
bool ACineCameraActor::ShouldTickForTracking() const
```

AST · строки 112–126

```
114 Объявляет — bool bShouldTickForTracking = LookatTrackingSettings.bEnableLookAtTracking || CineCameraComponent->FocusSettings.TrackingFocusSettings.bDrawDebugTrackingFocusPoint;
118 Ветка препроцессора — #if WITH_EDITORONLY_DATA
119   Если (CineCameraComponent->FocusSettings.bDrawDebugFocusPlane)
121     Записывает в bShouldTickForTracking значение true
125 Возвращает bShouldTickForTracking
```

<a id="sym-1185605"></a>

## UCineCameraComponent::UCineCameraComponent

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 27 · function

```
UCineCameraComponent::UCineCameraComponent()
```

AST · строки 27–80

```
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
34   Записывает в bTickInEditor значение true
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA || ENABLE_DRAW_DEBUG
40   Записывает в PrimaryComponentTick.bCanEverTick значение true
43 Записывает в bAutoActivate значение true
45 Записывает в bConstrainAspectRatio значение true
48 Объявляет — const UCineCameraSettings* CineCameraSettings = GetDefault<UCineCameraSettings>();
49 Вызывает check(CineCameraSettings)
51 Вызывает SetFilmbackPresetByNameInternal(CineCameraSettings->DefaultFilmbackPreset, Filmback)
52 Вызывает SetFilmbackPresetByNameInternal(CineCameraSettings->DefaultFilmbackPreset, FilmbackSettings_DEPRECATED)
53 Вызывает SetLensPresetByNameInternal(CineCameraSettings->DefaultLensPresetName)
54 Вызывает SetCropPresetByNameInternal(CineCameraSettings->DefaultCropPresetName)
56 Записывает в CurrentAperture значение CineCameraSettings->DefaultLensFStop
57 Записывает в CurrentFocalLength значение CineCameraSettings->DefaultLensFocalLength
59 Записывает в ExposureMethod значение ECameraExposureMethod::Enabled
61 Вызывает RecalcDerivedData()
63 Ветка препроцессора — #if WITH_EDITORONLY_DATA
64   Если (!IsRunningCommandlet())
67     Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> EditorCameraMesh(TEXT("/Engine/EditorMeshes/Camera/SM_CineCam.SM_CineCam"));
68     Записывает в CameraMesh значение EditorCameraMesh.Object
71   Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> PlaneMesh(TEXT("/Engine/ArtTools/RenderToTexture/Meshes/S_1_Unit_Plane.S_1_Unit_Plane"));
72   Записывает в FocusPlaneVisualizationMesh значение PlaneMesh.Object
74   Объявляет — static ConstructorHelpers::FObjectFinder<UMaterial> PlaneMat(TEXT("/Engine/EngineDebugMaterials/M_SimpleUnlitTranslucent.M_SimpleUnlitTranslucent"));
75   Записывает в FocusPlaneVisualizationMaterial значение PlaneMat.Object
78 Записывает в CustomNearClippingPlane значение GNearClippingPlane
79 Записывает в bOverride_CustomNearClippingPlane значение false
```

<a id="sym-1185606"></a>

## UCineCameraComponent::Serialize

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 82 · function

```
void UCineCameraComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 82–128

```
84 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Ar.UsingCustomVersion(FCineCameraObjectVersion::GUID);
87 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
89 Вызывает Super::Serialize(Ar)
91 Если (Ar.IsLoading() && Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::DeprecateFilmbackSettings)
93   Объявляет — bool bUpgradeFilmback = true;
94   Если (Ar.CustomVer(FCineCameraObjectVersion::GUID) == FCineCameraObjectVersion::ChangeDefaultFilmbackToDigitalFilm)
96     Объявляет — UCineCameraComponent* Template = Cast<UCineCameraComponent>(GetArchetype());
97     Если (Template)
99       Объявляет — TArray<FNamedFilmbackPreset> const& Presets = UCineCameraSettings::GetFilmbackPresets();
100       Объявляет — int32 const NumPresets = Presets.Num();
101       Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
103         Объявляет — FNamedFilmbackPreset const& P = Presets[PresetIdx];
109         Если (P.FilmbackSettings == FilmbackSettings_DEPRECATED && FilmbackSettings_DEPRECATED.SensorAspectRatio == 1.33f)
111           Если (P.Name == Template->DefaultFilmbackPresetName_DEPRECATED)
113             Записывает в bUpgradeFilmback значение false
114             Выходит из ближайшего цикла или switch — break;
121   Если (bUpgradeFilmback)
123     Записывает в Filmback значение FilmbackSettings_DEPRECATED
127 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1185607"></a>

## UCineCameraComponent::PostInitProperties

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 130 · function

```
void UCineCameraComponent::PostInitProperties()
```

AST · строки 130–135

```
132 Вызывает Super::PostInitProperties()
134 Вызывает RecalcDerivedData()
```

<a id="sym-1185608"></a>

## UCineCameraComponent::PostLoad

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 137 · function

```
void UCineCameraComponent::PostLoad()
```

AST · строки 137–148

```
139 Вызывает Super::PostLoad()
141 Если (FocusSettings.FocusMethod >= ECameraFocusMethod::MAX )
143   Записывает в FocusSettings.FocusMethod значение ECameraFocusMethod::DoNotOverride
146 Вызывает RecalcDerivedData()
147 Записывает в bResetInterpolation значение true
```

<a id="sym-1185609"></a>

## UCineCameraComponent::TickComponent

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 153 · function

```
void UCineCameraComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 153–197

```
155 Ветка препроцессора — #if WITH_EDITORONLY_DATA
157   Если (FocusSettings.bDrawDebugFocusPlane)
159     Если (DebugFocusPlaneComponent == nullptr)
161       Вызывает CreateDebugFocusPlane()
164     Вызывает UpdateDebugFocusPlane()
166   Иначе
168     Если (DebugFocusPlaneComponent != nullptr)
170       Вызывает DestroyDebugFocusPlane()
175 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
176   Если (FocusSettings.TrackingFocusSettings.bDrawDebugTrackingFocusPoint)
178     Объявляет — AActor const* const TrackedActor = FocusSettings.TrackingFocusSettings.ActorToTrack.Get();
180     Объявляет — FVector FocusPoint;
181     Если (TrackedActor)
183       Объявляет — FTransform const BaseTransform = TrackedActor->GetActorTransform();
184       Записывает в FocusPoint значение BaseTransform.TransformPosition(FocusSettings.TrackingFocusSettings.RelativeOffset)
186     Иначе
188       Записывает в FocusPoint значение FocusSettings.TrackingFocusSettings.RelativeOffset
191     Вызывает ::DrawDebugSolidBox(GetWorld(), FocusPoint, FVector(12.f), DebugFocusPointSolidColor)
192     Вызывает ::DrawDebugBox(GetWorld(), FocusPoint, FVector(12.f), DebugFocusPointOutlineColor)
196 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-1185610"></a>

## UCineCameraComponent::PostEditChangeProperty

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 201 · function

```
void UCineCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 201–244

```
203 Объявляет — static const FName NAME_MinFocalLength = GET_MEMBER_NAME_CHECKED(FCameraLensSettings, MinFocalLength);
204 Объявляет — static const FName NAME_MaxFocalLength = GET_MEMBER_NAME_CHECKED(FCameraLensSettings, MaxFocalLength);
206 Объявляет — const FName PropertyChangedName = PropertyChangedEvent.GetPropertyName();
210 Если (PropertyChangedName == NAME_MinFocalLength)
212   Записывает в LensSettings.MaxFocalLength значение FMath::Max(LensSettings.MinFocalLength, LensSettings.MaxFocalLength)
214 Иначе
214   Если (PropertyChangedName == NAME_MaxFocalLength)
216     Записывает в LensSettings.MinFocalLength значение FMath::Min(LensSettings.MinFocalLength, LensSettings.MaxFocalLength)
220 Вызывает RecalcDerivedData()
223 Если (FocusSettings.bDrawDebugFocusPlane && (DebugFocusPlaneComponent == nullptr))
225   Вызывает CreateDebugFocusPlane()
227 Иначе
227   Если ((FocusSettings.bDrawDebugFocusPlane == false) && (DebugFocusPlaneComponent != nullptr))
229     Вызывает DestroyDebugFocusPlane()
233 Если (DebugFocusPlaneMID)
235   Вызывает DebugFocusPlaneMID->SetVectorParameterValue(FName("Color"), FocusSettings.DebugFocusPlaneColor.ReinterpretAsLinear())
239 Записывает в bResetInterpolation значение true
241 Вызывает UpdateDebugFocusPlane()
243 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1185611"></a>

## UCineCameraComponent::ResetProxyMeshTransform

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 246 · function

```
void UCineCameraComponent::ResetProxyMeshTransform()
```

AST · строки 246–254

```
248 Если (ProxyMeshComponent)
251   Вызывает ProxyMeshComponent->SetRelativeRotation(FRotator(0.f, 90.f, 0.f))
252   Вызывает ProxyMeshComponent->SetRelativeLocation(FVector(-46.f, 0, -24.f))
```

<a id="sym-1185612"></a>

## UCineCameraComponent::SetFieldOfView

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 258 · function

```
void UCineCameraComponent::SetFieldOfView(float InFieldOfView)
```

AST · строки 258–273

```
260 Вызывает Super::SetFieldOfView(InFieldOfView)
262 Объявляет — float CropedSensorWidth = Filmback.SensorWidth * LensSettings.SqueezeFactor;
263 Если (CropSettings.AspectRatio > 0.0f)
265   Объявляет — float DesqueezeAspectRatio = Filmback.SensorWidth * LensSettings.SqueezeFactor / Filmback.SensorHeight;
266   Если (CropSettings.AspectRatio < DesqueezeAspectRatio)
268     Обновляет CropedSensorWidth операцией *= с CropSettings.AspectRatio / DesqueezeAspectRatio
272 Записывает в CurrentFocalLength значение (CropedSensorWidth / 2.f) / FMath::Tan(FMath::DegreesToRadians(InFieldOfView / 2.f))
```

<a id="sym-1185613"></a>

## UCineCameraComponent::SetCurrentFocalLength

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 275 · function

```
void UCineCameraComponent::SetCurrentFocalLength(float InFocalLength)
```

AST · строки 275–279

```
277 Записывает в CurrentFocalLength значение InFocalLength
278 Вызывает RecalcDerivedData()
```

<a id="sym-1185614"></a>

## UCineCameraComponent::GetHorizontalFieldOfView

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 281 · function

```
float UCineCameraComponent::GetHorizontalFieldOfView() const
```

Возвращает результат GetHorizontalFieldOfViewInternal с аргументами /* bIncludeOverscan =*/ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает GetHorizontalFieldOfViewInternal(/* bIncludeOverscan =*/ true)
```

<a id="sym-1185615"></a>

## UCineCameraComponent::GetHorizontalFieldOfViewInternal

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 286 · function

```
float UCineCameraComponent::GetHorizontalFieldOfViewInternal(bool bIncludeOverscan) const
```

AST · строки 286–305

```
288 Если (CurrentFocalLength > 0.f)
290   Объявляет — float CropedSensorWidth = Filmback.SensorWidth * LensSettings.SqueezeFactor;
291   Если (CropSettings.AspectRatio > 0.0f)
293     Объявляет — float DesqueezeAspectRatio = Filmback.SensorWidth * LensSettings.SqueezeFactor / Filmback.SensorHeight;
294     Если (CropSettings.AspectRatio < DesqueezeAspectRatio)
296       Обновляет CropedSensorWidth операцией *= с CropSettings.AspectRatio / DesqueezeAspectRatio
300   Объявляет — const float OverscanScalar = bIncludeOverscan ? (1.0f + Overscan) * 0.5f * (AsymmetricOverscan.X + AsymmetricOverscan.Y + 2.0f) : 1.0f;
301   Возвращает FMath::RadiansToDegrees(2.f * FMath::Atan(CropedSensorWidth * OverscanScalar / (2.f * CurrentFocalLength)))
304 Возвращает 0.f
```

<a id="sym-1185616"></a>

## UCineCameraComponent::GetVerticalFieldOfView

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 307 · function

```
float UCineCameraComponent::GetVerticalFieldOfView() const
```

Возвращает результат GetVerticalFieldOfViewInternal с аргументами /* bIncludeOverscan =*/ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает GetVerticalFieldOfViewInternal(/* bIncludeOverscan =*/ true)
```

<a id="sym-1185617"></a>

## UCineCameraComponent::GetVerticalFieldOfViewInternal

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 312 · function

```
float UCineCameraComponent::GetVerticalFieldOfViewInternal(bool bIncludeOverscan) const
```

AST · строки 312–331

```
314 Если (CurrentFocalLength > 0.f)
316   Объявляет — float CropedSensorHeight = Filmback.SensorHeight;
317   Если (CropSettings.AspectRatio > 0.0f)
319     Объявляет — float DesqueezeAspectRatio = Filmback.SensorWidth * LensSettings.SqueezeFactor / Filmback.SensorHeight;
320     Если (DesqueezeAspectRatio < CropSettings.AspectRatio)
322       Обновляет CropedSensorHeight операцией *= с DesqueezeAspectRatio / CropSettings.AspectRatio
326   Объявляет — const float OverscanScalar = bIncludeOverscan ? (1.0f + Overscan) * 0.5f * (AsymmetricOverscan.Z + AsymmetricOverscan.W + 2.0f) : 1.0f;
327   Возвращает FMath::RadiansToDegrees(2.f * FMath::Atan(CropedSensorHeight * OverscanScalar / (2.f * CurrentFocalLength)))
330 Возвращает 0.f
```

<a id="sym-1185618"></a>

## UCineCameraComponent::GetHorizontalProjectionOffset

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 333 · function

```
float UCineCameraComponent::GetHorizontalProjectionOffset() const
```

AST · строки 333–348

```
335 Объявляет — float CroppedSensorWidth = Filmback.SensorWidth * LensSettings.SqueezeFactor;
336 Если (CropSettings.AspectRatio > 0.0f)
338   Объявляет — float DesqueezeAspectRatio = Filmback.SensorWidth * LensSettings.SqueezeFactor / Filmback.SensorHeight;
339   Если (CropSettings.AspectRatio < DesqueezeAspectRatio)
341     Обновляет CroppedSensorWidth операцией *= с CropSettings.AspectRatio / DesqueezeAspectRatio
345 Объявляет — const float OverscanScalar = (1.0f + Overscan) * 0.5f * (AsymmetricOverscan.X + AsymmetricOverscan.Y + 2.0f);
346 Объявляет — const float AsymmetricOverscanOffset = (AsymmetricOverscan.Y - AsymmetricOverscan.X) / (AsymmetricOverscan.X + AsymmetricOverscan.Y + 2.0f);
347 Возвращает 2.0f * Filmback.SensorHorizontalOffset / (CroppedSensorWidth * OverscanScalar) + AsymmetricOverscanOffset
```

<a id="sym-1185619"></a>

## UCineCameraComponent::GetVerticalProjectionOffset

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 350 · function

```
float UCineCameraComponent::GetVerticalProjectionOffset() const
```

AST · строки 350–365

```
352 Объявляет — float CroppedSensorHeight = Filmback.SensorHeight;
353 Если (CropSettings.AspectRatio > 0.0f)
355   Объявляет — float DesqueezeAspectRatio = Filmback.SensorWidth * LensSettings.SqueezeFactor / Filmback.SensorHeight;
356   Если (DesqueezeAspectRatio < CropSettings.AspectRatio)
358     Обновляет CroppedSensorHeight операцией *= с DesqueezeAspectRatio / CropSettings.AspectRatio
362 Объявляет — const float OverscanScalar = (1.0f + Overscan) * 0.5f * (AsymmetricOverscan.Z + AsymmetricOverscan.W + 2.0f);
363 Объявляет — const float AsymmetricOverscanOffset = (AsymmetricOverscan.Z - AsymmetricOverscan.W) / (AsymmetricOverscan.Z + AsymmetricOverscan.W + 2.0f);
364 Возвращает 2.0f * Filmback.SensorVerticalOffset / (CroppedSensorHeight * OverscanScalar) + AsymmetricOverscanOffset
```

<a id="sym-1185620"></a>

## UCineCameraComponent::GetFilmbackPresetName

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 367 · function

```
FString UCineCameraComponent::GetFilmbackPresetName() const
```

AST · строки 367–381

```
369 Объявляет — TArray<FNamedFilmbackPreset> const& Presets = UCineCameraSettings::GetFilmbackPresets();
370 Объявляет — int32 const NumPresets = Presets.Num();
371 Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
373   Объявляет — FNamedFilmbackPreset const& P = Presets[PresetIdx];
374   Если (P.FilmbackSettings == Filmback)
376     Возвращает P.Name
380 Возвращает FString()
```

<a id="sym-1185621"></a>

## UCineCameraComponent::GetDefaultFilmbackPresetName

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 383 · function

```
FString UCineCameraComponent::GetDefaultFilmbackPresetName() const
```

AST · строки 383–391

```
386 Если (const UCineCameraSettings* CineCameraSettings = GetDefault<UCineCameraSettings>())
388   Возвращает CineCameraSettings->DefaultFilmbackPreset
390 Возвращает FString()
```

<a id="sym-1185622"></a>

## UCineCameraComponent::SetFilmbackPresetByName

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 393 · function

```
void UCineCameraComponent::SetFilmbackPresetByName(const FString & InPresetName)
```

AST · строки 393–398

```
395 Вызывает SetFilmbackPresetByNameInternal(InPresetName, Filmback)
397 Вызывает RecalcDerivedData()
```

<a id="sym-1185623"></a>

## UCineCameraComponent::SetFilmbackPresetByNameInternal

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 400 · function

```
void UCineCameraComponent::SetFilmbackPresetByNameInternal(const FString & InPresetName,FCameraFilmbackSettings & InOutFilmbackSettings)
```

AST · строки 400–413

```
402 Объявляет — TArray<FNamedFilmbackPreset> const& Presets = UCineCameraSettings::GetFilmbackPresets();
403 Объявляет — int32 const NumPresets = Presets.Num();
404 Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
406   Объявляет — FNamedFilmbackPreset const& P = Presets[PresetIdx];
407   Если (P.Name == InPresetName)
409     Записывает в InOutFilmbackSettings значение P.FilmbackSettings
410     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1185624"></a>

## UCineCameraComponent::GetLensPresetName

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 415 · function

```
FString UCineCameraComponent::GetLensPresetName() const
```

AST · строки 415–429

```
417 Объявляет — TArray<FNamedLensPreset> const& Presets = UCineCameraSettings::GetLensPresets();
418 Объявляет — int32 const NumPresets = Presets.Num();
419 Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
421   Объявляет — FNamedLensPreset const& P = Presets[PresetIdx];
422   Если (P.LensSettings == LensSettings)
424     Возвращает P.Name
428 Возвращает FString()
```

<a id="sym-1185625"></a>

## UCineCameraComponent::SetLensPresetByName

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 431 · function

```
void UCineCameraComponent::SetLensPresetByName(const FString & InPresetName)
```

AST · строки 431–436

```
433 Вызывает SetLensPresetByNameInternal(InPresetName)
435 Вызывает RecalcDerivedData()
```

<a id="sym-1185626"></a>

## UCineCameraComponent::SetLensPresetByNameInternal

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 438 · function

```
void UCineCameraComponent::SetLensPresetByNameInternal(const FString & InPresetName)
```

AST · строки 438–451

```
440 Объявляет — TArray<FNamedLensPreset> const& Presets = UCineCameraSettings::GetLensPresets();
441 Объявляет — int32 const NumPresets = Presets.Num();
442 Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
444   Объявляет — FNamedLensPreset const& P = Presets[PresetIdx];
445   Если (P.Name == InPresetName)
447     Записывает в LensSettings значение P.LensSettings
448     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1185627"></a>

## UCineCameraComponent::GetCropPresetName

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 453 · function

```
FString UCineCameraComponent::GetCropPresetName() const
```

AST · строки 453–467

```
455 Объявляет — TArray<FNamedPlateCropPreset> const& Presets = UCineCameraSettings::GetCropPresets();
456 Объявляет — int32 const NumPresets = Presets.Num();
457 Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
459   Объявляет — FNamedPlateCropPreset const& P = Presets[PresetIdx];
460   Если (P.CropSettings == CropSettings)
462     Возвращает P.Name
466 Возвращает FString()
```

<a id="sym-1185628"></a>

## UCineCameraComponent::SetCropPresetByName

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 469 · function

```
void UCineCameraComponent::SetCropPresetByName(const FString & InPresetName)
```

AST · строки 469–474

```
471 Вызывает SetCropPresetByNameInternal(InPresetName)
473 Вызывает RecalcDerivedData()
```

<a id="sym-1185629"></a>

## UCineCameraComponent::SetCropPresetByNameInternal

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 476 · function

```
void UCineCameraComponent::SetCropPresetByNameInternal(const FString & InPresetName)
```

AST · строки 476–489

```
478 Объявляет — TArray<FNamedPlateCropPreset> const& Presets = UCineCameraSettings::GetCropPresets();
479 Объявляет — int32 const NumPresets = Presets.Num();
480 Цикл — for (int32 PresetIdx = 0; PresetIdx < NumPresets; ++PresetIdx)
482   Объявляет — FNamedPlateCropPreset const& P = Presets[PresetIdx];
483   Если (P.Name == InPresetName)
485     Записывает в CropSettings значение P.CropSettings
486     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1185630"></a>

## UCineCameraComponent::GetWorldToMetersScale

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 491 · function

```
float UCineCameraComponent::GetWorldToMetersScale() const
```

AST · строки 491–496

```
493 Объявляет — UWorld const* const World = GetWorld();
494 Объявляет — AWorldSettings const* const WorldSettings = World ? World->GetWorldSettings() : nullptr;
495 Возвращает WorldSettings ? WorldSettings->WorldToMeters : 100.f
```

<a id="sym-1185631"></a>

## UCineCameraComponent::GetFilmbackPresetsCopy

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 499 · function

```
TArray<FNamedFilmbackPreset> UCineCameraComponent::GetFilmbackPresetsCopy()
```

Возвращает результат UCineCameraSettings::GetFilmbackPresets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает UCineCameraSettings::GetFilmbackPresets()
```

<a id="sym-1185632"></a>

## UCineCameraComponent::GetLensPresetsCopy

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 505 · function

```
TArray<FNamedLensPreset> UCineCameraComponent::GetLensPresetsCopy()
```

Возвращает результат UCineCameraSettings::GetLensPresets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает UCineCameraSettings::GetLensPresets()
```

<a id="sym-1185633"></a>

## UCineCameraComponent::GetFilmbackPresets

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 511 · function

```
TArray<FNamedFilmbackPreset> const & UCineCameraComponent::GetFilmbackPresets()
```

Возвращает результат UCineCameraSettings::GetFilmbackPresets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 511–514

```
513 Возвращает UCineCameraSettings::GetFilmbackPresets()
```

<a id="sym-1185634"></a>

## UCineCameraComponent::GetLensPresets

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 517 · function

```
TArray<FNamedLensPreset> const & UCineCameraComponent::GetLensPresets()
```

Возвращает результат UCineCameraSettings::GetLensPresets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 517–520

```
519 Возвращает UCineCameraSettings::GetLensPresets()
```

<a id="sym-1185635"></a>

## UCineCameraComponent::RecalcDerivedData

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 522 · function

```
void UCineCameraComponent::RecalcDerivedData()
```

AST · строки 522–541

```
525 Записывает в LensSettings.MaxFocalLength значение FMath::Max(LensSettings.MinFocalLength, LensSettings.MaxFocalLength)
528 Записывает в CurrentFocalLength значение FMath::Clamp(CurrentFocalLength, LensSettings.MinFocalLength, LensSettings.MaxFocalLength)
529 Записывает в CurrentAperture значение FMath::Clamp(CurrentAperture, LensSettings.MinFStop, LensSettings.MaxFStop)
531 Объявляет — float const MinFocusDistInWorldUnits = LensSettings.MinimumFocusDistance * (GetWorldToMetersScale() / 1000.f);
532 Записывает в FocusSettings.ManualFocusDistance значение FMath::Max(FocusSettings.ManualFocusDistance, MinFocusDistInWorldUnits)
534 Записывает в FieldOfView значение GetHorizontalFieldOfViewInternal(/*bIncludeOverscan =*/ false)
535 Вызывает Filmback.RecalcSensorAspectRatio()
536 Записывает в AspectRatio значение (CropSettings.AspectRatio > 0.0f ? CropSettings.AspectRatio : Filmback.SensorAspectRatio * LensSettings.SqueezeFactor)
538 Ветка препроцессора — #if WITH_EDITORONLY_DATA
539   Записывает в CurrentHorizontalFOV значение FieldOfView
```

<a id="sym-1185636"></a>

## UCineCameraComponent::GetDesiredFocusDistance

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 545 · function

```
float UCineCameraComponent::GetDesiredFocusDistance(const FVector & InLocation) const
```

AST · строки 545–591

```
547 Объявляет — float DesiredFocusDistance = 0.f;
550 Выбор ветви — switch (FocusSettings.FocusMethod)
552   Ветка ECameraFocusMethod::Manual
553     Записывает в DesiredFocusDistance значение FocusSettings.ManualFocusDistance
554     Выходит из ближайшего цикла или switch — break;
556   Ветка ECameraFocusMethod::Tracking
558     Объявляет — AActor const* const TrackedActor = FocusSettings.TrackingFocusSettings.ActorToTrack.Get();
560     Объявляет — FVector FocusPoint;
561     Если (TrackedActor)
563       Объявляет — FTransform const BaseTransform = TrackedActor->GetActorTransform();
564       Записывает в FocusPoint значение BaseTransform.TransformPosition(FocusSettings.TrackingFocusSettings.RelativeOffset)
566     Иначе
568       Записывает в FocusPoint значение FocusSettings.TrackingFocusSettings.RelativeOffset
571     Объявляет — const bool bBehindCamera = FVector::DotProduct(GetForwardVector(), FocusPoint - InLocation) < 0;
573     Если (bBehindCamera)
575       Записывает в DesiredFocusDistance значение 0
577     Иначе
579       Объявляет — FVector OutClosestPoint;
580       Вызывает FMath::PointDistToLine(FocusPoint, GetForwardVector(), InLocation, OutClosestPoint)
581       Записывает в DesiredFocusDistance значение (OutClosestPoint - InLocation).Size()
584     Выходит из ближайшего цикла или switch — break;
588 Обновляет DesiredFocusDistance операцией += с FocusSettings.FocusOffset
590 Возвращает DesiredFocusDistance
```

<a id="sym-1185637"></a>

## UCineCameraComponent::GetCameraView

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 593 · function

```
void UCineCameraComponent::GetCameraView(float DeltaTime,FMinimalViewInfo & DesiredView)
```

AST · строки 593–607

```
595 Вызывает RecalcDerivedData()
597 Вызывает Super::GetCameraView(DeltaTime, DesiredView)
599 Вызывает UpdateCameraLens(DeltaTime, DesiredView)
601 Записывает в DesiredView.PerspectiveNearClipPlane значение bOverride_CustomNearClippingPlane ? CustomNearClippingPlane : -1.0f
603 Записывает в DesiredView.OffCenterProjectionOffset.X значение GetHorizontalProjectionOffset()
604 Записывает в DesiredView.OffCenterProjectionOffset.Y значение GetVerticalProjectionOffset()
606 Записывает в bResetInterpolation значение false
```

<a id="sym-1185638"></a>

## UCineCameraComponent::GetFilmbackText

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 610 · function

```
FText UCineCameraComponent::GetFilmbackText() const
```

AST · строки 610–642

```
612 Объявляет — const float SensorWidth = Filmback.SensorWidth;
613 Объявляет — const float SensorHeight = Filmback.SensorHeight;
616 Объявляет — const FNamedFilmbackPreset* Preset = UCineCameraSettings::GetFilmbackPresets().FindByPredicate([&](const FNamedFilmbackPreset& InPreset) { return InPreset.FilmbackSettings.SensorWidth == SensorWidth && InPreset.FilmbackSettings.SensorHeight == SensorHeight; });
620 Если (Preset)
622   Возвращает FText::Format( LOCTEXT("PresetFormat","FilmbackPreset: {0} | Zoom: {1}mm | Av: {2} | Squeeze: {3}"), Preset->DisplayName.IsEmpty() ? FText::FromString(Preset->Name) : Preset->DisplayName, FText::AsNumber(CurrentFocalLength), FText::AsNumber(CurrentAperture), FText::AsNumber(LensSettings.SqueezeFactor) )
630 Иначе
632   Объявляет — FNumberFormattingOptions Opts = FNumberFormattingOptions().SetMaximumFractionalDigits(1);
633   Возвращает FText::Format( LOCTEXT("CustomFilmbackFormat", "Custom ({0}mm x {1}mm) | Zoom: {2}mm | Av: {3} | Squeeze: {4}"), FText::AsNumber(SensorWidth, &Opts), FText::AsNumber(SensorHeight, &Opts), FText::AsNumber(CurrentFocalLength), FText::AsNumber(CurrentAperture), FText::AsNumber(LensSettings.SqueezeFactor) )
```

<a id="sym-1185639"></a>

## UCineCameraComponent::GetFilmbackText::__anon099b77130102

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 616 · function

```
UCineCameraComponent::GetFilmbackText::__anon099b77130102(const FNamedFilmbackPreset& InPreset)
```

Лямбда AST · строки 616–618

```
616 Захват лямбды — [&]
617 Возвращает InPreset.FilmbackSettings.SensorWidth == SensorWidth && InPreset.FilmbackSettings.SensorHeight == SensorHeight
```

<a id="sym-1185640"></a>

## UCineCameraComponent::SetFilmback

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 645 · function

```
void UCineCameraComponent::SetFilmback(const FCameraFilmbackSettings & NewFilmback)
```

AST · строки 645–649

```
647 Записывает в Filmback значение NewFilmback
648 Вызывает RecalcDerivedData()
```

<a id="sym-1185641"></a>

## UCineCameraComponent::SetLensSettings

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 651 · function

```
void UCineCameraComponent::SetLensSettings(const FCameraLensSettings & NewLensSettings)
```

AST · строки 651–655

```
653 Записывает в LensSettings значение NewLensSettings
654 Вызывает RecalcDerivedData()
```

<a id="sym-1185642"></a>

## UCineCameraComponent::SetFocusSettings

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 657 · function

```
void UCineCameraComponent::SetFocusSettings(const FCameraFocusSettings & NewFocusSettings)
```

AST · строки 657–661

```
659 Записывает в FocusSettings значение NewFocusSettings
660 Вызывает RecalcDerivedData()
```

<a id="sym-1185643"></a>

## UCineCameraComponent::SetCropSettings

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 663 · function

```
void UCineCameraComponent::SetCropSettings(const FPlateCropSettings & NewCropSettings)
```

AST · строки 663–667

```
665 Записывает в CropSettings значение NewCropSettings
666 Вызывает RecalcDerivedData()
```

<a id="sym-1185644"></a>

## UCineCameraComponent::SetCurrentAperture

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 669 · function

```
void UCineCameraComponent::SetCurrentAperture(const float NewCurrentAperture)
```

AST · строки 669–673

```
671 Записывает в CurrentAperture значение NewCurrentAperture
672 Вызывает RecalcDerivedData()
```

<a id="sym-1185645"></a>

## UCineCameraComponent::SetCustomNearClippingPlane

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 675 · function

```
void UCineCameraComponent::SetCustomNearClippingPlane(const float NewCustomNearClippingPlane)
```

Выполняет присваивание CustomNearClippingPlane из NewCustomNearClippingPlane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 675–678

```
677 Записывает в CustomNearClippingPlane значение NewCustomNearClippingPlane
```

<a id="sym-1185646"></a>

## UCineCameraComponent::UpdateDebugFocusPlane

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 681 · function

```
void UCineCameraComponent::UpdateDebugFocusPlane()
```

AST · строки 681–694

```
683 Если (FocusPlaneVisualizationMesh && DebugFocusPlaneComponent)
685   Объявляет — FVector const CamLocation = GetComponentTransform().GetLocation();
686   Объявляет — FVector const CamDir = GetComponentTransform().GetRotation().Vector();
688   Объявляет — UWorld const* const World = GetWorld();
689   Объявляет — float const FocusDistance = (World && World->IsGameWorld()) ? CurrentFocusDistance : GetDesiredFocusDistance(CamLocation);
690   Объявляет — FVector const FocusPoint = GetComponentTransform().GetLocation() + CamDir * FocusDistance;
692   Вызывает DebugFocusPlaneComponent->SetWorldLocation(FocusPoint)
```

<a id="sym-1185647"></a>

## UCineCameraComponent::UpdateCameraLens

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 697 · function

```
void UCineCameraComponent::UpdateCameraLens(float DeltaTime,FMinimalViewInfo & DesiredView)
```

AST · строки 697–766

```
699 Если (ExposureMethod == ECameraExposureMethod::DoNotOverride && FocusSettings.FocusMethod == ECameraFocusMethod::DoNotOverride)
703   Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldFstop значение false
705 Иначе
708   Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldFstop значение true
709   Записывает в DesiredView.PostProcessSettings.DepthOfFieldFstop значение CurrentAperture
712 Если (FocusSettings.FocusMethod == ECameraFocusMethod::DoNotOverride)
714   Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldMinFstop значение false
715   Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldBladeCount значение false
716   Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldFocalDistance значение false
717   Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldSensorWidth значение false
718   Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldSqueezeFactor значение false
720 Иначе
720   Если (FocusSettings.FocusMethod == ECameraFocusMethod::Disable)
723     Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldFocalDistance значение true
724     Записывает в DesiredView.PostProcessSettings.DepthOfFieldFocalDistance значение 0.f
726   Иначе
729     Записывает в DesiredView.PostProcessBlendWeight значение PostProcessBlendWeight
731     Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldMinFstop значение true
732     Записывает в DesiredView.PostProcessSettings.DepthOfFieldMinFstop значение LensSettings.MinFStop
734     Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldBladeCount значение true
735     Записывает в DesiredView.PostProcessSettings.DepthOfFieldBladeCount значение LensSettings.DiaphragmBladeCount
737     Записывает в CurrentFocusDistance значение GetDesiredFocusDistance(DesiredView.Location)
740     Объявляет — float const MinFocusDistInWorldUnits = LensSettings.MinimumFocusDistance * (GetWorldToMetersScale() / 1000.f);
741     Записывает в CurrentFocusDistance значение FMath::Max(CurrentFocusDistance, MinFocusDistInWorldUnits)
744     Если (FocusSettings.bSmoothFocusChanges)
746       Если (bResetInterpolation == false)
748         Записывает в CurrentFocusDistance значение FMath::FInterpTo(LastFocusDistance, CurrentFocusDistance, DeltaTime, FocusSettings.FocusSmoothingInterpSpeed)
751     Записывает в LastFocusDistance значение CurrentFocusDistance
753     Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldFocalDistance значение true
754     Записывает в DesiredView.PostProcessSettings.DepthOfFieldFocalDistance значение CurrentFocusDistance
756     Объявляет — const float OverscanScalar = (1.0f + Overscan) * 0.5f * (AsymmetricOverscan.X + AsymmetricOverscan.Y + 2.0f);
757     Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldSensorWidth значение true
758     Записывает в DesiredView.PostProcessSettings.DepthOfFieldSensorWidth значение Filmback.SensorWidth * OverscanScalar
760     Объявляет — const float AsymmetricSqueezeFactor = bCropOverscan ? (AsymmetricOverscan.X + AsymmetricOverscan.Y + 2.0f) / (AsymmetricOverscan.Z + AsymmetricOverscan.W + 2.0f) : 1.0f;
761     Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldSqueezeFactor значение true
762     Записывает в DesiredView.PostProcessSettings.DepthOfFieldSqueezeFactor значение LensSettings.SqueezeFactor * AsymmetricSqueezeFactor
763     Записывает в DesiredView.PostProcessSettings.bOverride_DepthOfFieldAspectRatioScalar значение true
764     Записывает в DesiredView.PostProcessSettings.DepthOfFieldAspectRatioScalar значение AsymmetricSqueezeFactor
```

<a id="sym-1185648"></a>

## UCineCameraComponent::NotifyCameraCut

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 768 · function

```
void UCineCameraComponent::NotifyCameraCut()
```

AST · строки 768–774

```
770 Вызывает Super::NotifyCameraCut()
773 Записывает в bResetInterpolation значение true
```

<a id="sym-1185649"></a>

## UCineCameraComponent::CreateDebugFocusPlane

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 777 · function

```
void UCineCameraComponent::CreateDebugFocusPlane()
```

AST · строки 777–806

```
779 Если (AActor* const MyOwner = GetOwner())
781   Если (DebugFocusPlaneComponent == nullptr)
783     Записывает в DebugFocusPlaneComponent значение NewObject<UStaticMeshComponent>(MyOwner, NAME_None, RF_Transient | RF_Transactional | RF_TextExportTransient)
784     Вызывает DebugFocusPlaneComponent->SetupAttachment(this)
785     Вызывает DebugFocusPlaneComponent->SetIsVisualizationComponent(true)
786     Вызывает DebugFocusPlaneComponent->SetStaticMesh(FocusPlaneVisualizationMesh)
787     Вызывает DebugFocusPlaneComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
788     Записывает в DebugFocusPlaneComponent->bHiddenInGame значение false
789     Записывает в DebugFocusPlaneComponent->CastShadow значение false
790     Записывает в DebugFocusPlaneComponent->CreationMethod значение CreationMethod
791     Записывает в DebugFocusPlaneComponent->bSelectable значение false
792     Вызывает DebugFocusPlaneComponent->SetIgnoreBoundsForEditorFocus(true)
794     Вызывает DebugFocusPlaneComponent->SetRelativeScale3D_Direct(FVector(10000.f, 10000.f, 1.f))
795     Вызывает DebugFocusPlaneComponent->SetRelativeRotation_Direct(FRotator(90.f, 0.f, 0.f))
797     Вызывает DebugFocusPlaneComponent->RegisterComponentWithWorld(GetWorld())
799     Записывает в DebugFocusPlaneMID значение DebugFocusPlaneComponent->CreateAndSetMaterialInstanceDynamicFromMaterial(0, FocusPlaneVisualizationMaterial)
800     Если (DebugFocusPlaneMID)
802       Вызывает DebugFocusPlaneMID->SetVectorParameterValue(FName("Color"), FocusSettings.DebugFocusPlaneColor.ReinterpretAsLinear())
```

<a id="sym-1185650"></a>

## UCineCameraComponent::DestroyDebugFocusPlane

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 808 · function

```
void UCineCameraComponent::DestroyDebugFocusPlane()
```

AST · строки 808–817

```
810 Если (DebugFocusPlaneComponent)
812   Вызывает DebugFocusPlaneComponent->SetVisibility(false)
813   Записывает в DebugFocusPlaneComponent значение nullptr
815   Записывает в DebugFocusPlaneMID значение nullptr
```

<a id="sym-1185651"></a>

## UCineCameraComponent::OnRegister

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 820 · function

```
void UCineCameraComponent::OnRegister()
```

AST · строки 820–827

```
822 Вызывает Super::OnRegister()
824 Ветка препроцессора — #if WITH_EDITORONLY_DATA
825   Вызывает ResetProxyMeshTransform()
```

<a id="sym-1185652"></a>

## UCineCameraComponent::OnComponentDestroyed

Source/Runtime/CinematicCamera/Private/CineCameraComponent.cpp, строка 830 · function

```
void UCineCameraComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 830–838

```
832 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
834 Если (DebugFocusPlaneComponent)
836   Вызывает DebugFocusPlaneComponent->DestroyComponent()
```

<a id="sym-1185653"></a>

## UCineCameraSettings::PostInitProperties

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 17 · function

```
void UCineCameraSettings::PostInitProperties()
```

AST · строки 17–40

```
19 Вызывает Super::PostInitProperties()
22 Ветка препроцессора — #if WITH_EDITOR
23   Если (GConfig && GConfig->DoesSectionExist(*CineCameraConfigSection, GEngineIni))
25     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("UpdateSettingsNotification", "CineCamera Settings were found in an old config location. Do you want to attempt to automatically merge them to the new location?"));
26     Записывает в NotificationInfo.FadeOutDuration значение 0.5f
27     Записывает в NotificationInfo.bFireAndForget значение false
28     Записывает в NotificationInfo.bUseSuccessFailIcons значение true
30     Объявляет — const FNotificationButtonInfo OkButton(LOCTEXT("MergeButtonText", "Merge"), FText::GetEmpty(), FSimpleDelegate::CreateUObject(this, &UCineCameraSettings::CopyOldConfigSettings), SNotificationItem::ECompletionState::CS_None);
31     Объявляет — const FNotificationButtonInfo CancelButton(LOCTEXT("CancelButtonText", "Cancel"), FText::GetEmpty(), FSimpleDelegate::CreateUObject(this, &UCineCameraSettings::CloseNotification), SNotificationItem::ECompletionState::CS_None);
33     Вызывает NotificationInfo.ButtonDetails.Add(OkButton)
34     Вызывает NotificationInfo.ButtonDetails.Add(CancelButton)
36     Записывает в Notification значение FSlateNotificationManager::Get().AddNotification(NotificationInfo)
39 Вызывает RecalcSensorAspectRatios()
```

<a id="sym-1185654"></a>

## UCineCameraSettings::PostEditChangeProperty

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 43 · function

```
void UCineCameraSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 43–51

```
45 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UCineCameraSettings, FilmbackPresets))
47   Вызывает RecalcSensorAspectRatios()
50 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1185655"></a>

## UCineCameraSettings::SetDefaultLensPresetName

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 54 · function

```
void UCineCameraSettings::SetDefaultLensPresetName(const FString InDefaultLensPresetName)
```

AST · строки 54–58

```
56 Записывает в DefaultLensPresetName значение InDefaultLensPresetName
57 Вызывает SaveConfig()
```

<a id="sym-1185656"></a>

## UCineCameraSettings::SetDefaultLensFocalLength

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 60 · function

```
void UCineCameraSettings::SetDefaultLensFocalLength(const float InDefaultLensFocalLength)
```

AST · строки 60–64

```
62 Записывает в DefaultLensFocalLength значение InDefaultLensFocalLength
63 Вызывает SaveConfig()
```

<a id="sym-1185657"></a>

## UCineCameraSettings::SetDefaultLensFStop

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 66 · function

```
void UCineCameraSettings::SetDefaultLensFStop(const float InDefaultLensFStop)
```

AST · строки 66–70

```
68 Записывает в DefaultLensFStop значение InDefaultLensFStop
69 Вызывает SaveConfig()
```

<a id="sym-1185658"></a>

## UCineCameraSettings::SetLensPresets

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 72 · function

```
void UCineCameraSettings::SetLensPresets(const TArray<FNamedLensPreset> & InLensPresets)
```

AST · строки 72–76

```
74 Записывает в LensPresets значение InLensPresets
75 Вызывает SaveConfig()
```

<a id="sym-1185659"></a>

## UCineCameraSettings::SetDefaultFilmbackPreset

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 78 · function

```
void UCineCameraSettings::SetDefaultFilmbackPreset(const FString InDefaultFilmbackPreset)
```

AST · строки 78–82

```
80 Записывает в DefaultFilmbackPreset значение InDefaultFilmbackPreset
81 Вызывает SaveConfig()
```

<a id="sym-1185660"></a>

## UCineCameraSettings::SetFilmbackPresets

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 84 · function

```
void UCineCameraSettings::SetFilmbackPresets(const TArray<FNamedFilmbackPreset> & InFilmbackPresets)
```

AST · строки 84–89

```
86 Записывает в FilmbackPresets значение InFilmbackPresets
87 Вызывает RecalcSensorAspectRatios()
88 Вызывает SaveConfig()
```

<a id="sym-1185661"></a>

## UCineCameraSettings::SetDefaultCropPresetName

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 91 · function

```
void UCineCameraSettings::SetDefaultCropPresetName(const FString InDefaultCropPresetName)
```

AST · строки 91–95

```
93 Записывает в DefaultCropPresetName значение InDefaultCropPresetName
94 Вызывает SaveConfig()
```

<a id="sym-1185662"></a>

## UCineCameraSettings::SetCropPresets

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 97 · function

```
void UCineCameraSettings::SetCropPresets(const TArray<FNamedPlateCropPreset> & InCropPresets)
```

AST · строки 97–101

```
99 Записывает в CropPresets значение InCropPresets
100 Вызывает SaveConfig()
```

<a id="sym-1185663"></a>

## UCineCameraSettings::GetLensPresets

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 103 · function

```
TArray<FNamedLensPreset> const & UCineCameraSettings::GetLensPresets()
```

Границы Ctags · строки 103–106

```
105 Возвращает GetDefault<UCineCameraSettings>()->LensPresets
```

<a id="sym-1185664"></a>

## UCineCameraSettings::GetFilmbackPresets

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 108 · function

```
TArray<FNamedFilmbackPreset> const & UCineCameraSettings::GetFilmbackPresets()
```

Границы Ctags · строки 108–111

```
110 Возвращает GetDefault<UCineCameraSettings>()->FilmbackPresets
```

<a id="sym-1185665"></a>

## UCineCameraSettings::GetCropPresets

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 113 · function

```
TArray<FNamedPlateCropPreset> const & UCineCameraSettings::GetCropPresets()
```

Границы Ctags · строки 113–116

```
115 Возвращает GetDefault<UCineCameraSettings>()->CropPresets
```

<a id="sym-1185666"></a>

## UCineCameraSettings::GetLensPresetByName

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 118 · function

```
bool UCineCameraSettings::GetLensPresetByName(const FString PresetName,FCameraLensSettings & LensSettings)
```

AST · строки 118–127

```
120 Объявляет — FNamedLensPreset* NamedLensPreset = LensPresets.FindByPredicate([PresetName](const FNamedLensPreset& Preset) { return Preset.Name == PresetName; });
125 Записывает в LensSettings значение NamedLensPreset ? NamedLensPreset->LensSettings : FCameraLensSettings()
126 Возвращает NamedLensPreset != nullptr
```

<a id="sym-1185667"></a>

## UCineCameraSettings::GetLensPresetByName::__anonb00c7ad10102

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 121 · function

```
UCineCameraSettings::GetLensPresetByName::__anonb00c7ad10102(const FNamedLensPreset& Preset)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [PresetName]
122 Возвращает Preset.Name == PresetName
```

<a id="sym-1185668"></a>

## UCineCameraSettings::GetFilmbackPresetByName

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 129 · function

```
bool UCineCameraSettings::GetFilmbackPresetByName(const FString PresetName,FCameraFilmbackSettings & FilmbackSettings)
```

AST · строки 129–138

```
131 Объявляет — FNamedFilmbackPreset* NamedFilmbackPreset = FilmbackPresets.FindByPredicate([PresetName](const FNamedFilmbackPreset& Preset) { return Preset.Name == PresetName; });
136 Записывает в FilmbackSettings значение NamedFilmbackPreset ? NamedFilmbackPreset->FilmbackSettings : FCameraFilmbackSettings()
137 Возвращает NamedFilmbackPreset != nullptr
```

<a id="sym-1185669"></a>

## UCineCameraSettings::GetFilmbackPresetByName::__anonb00c7ad10202

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 132 · function

```
UCineCameraSettings::GetFilmbackPresetByName::__anonb00c7ad10202(const FNamedFilmbackPreset& Preset)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [PresetName]
133 Возвращает Preset.Name == PresetName
```

<a id="sym-1185670"></a>

## UCineCameraSettings::GetCropPresetByName

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 140 · function

```
bool UCineCameraSettings::GetCropPresetByName(const FString PresetName,FPlateCropSettings & CropSettings)
```

AST · строки 140–149

```
142 Объявляет — FNamedPlateCropPreset* NamedCropPreset = CropPresets.FindByPredicate([PresetName](const FNamedPlateCropPreset& Preset) { return Preset.Name == PresetName; });
147 Записывает в CropSettings значение NamedCropPreset ? NamedCropPreset->CropSettings : FPlateCropSettings()
148 Возвращает NamedCropPreset != nullptr
```

<a id="sym-1185671"></a>

## UCineCameraSettings::GetCropPresetByName::__anonb00c7ad10302

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 143 · function

```
UCineCameraSettings::GetCropPresetByName::__anonb00c7ad10302(const FNamedPlateCropPreset& Preset)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [PresetName]
144 Возвращает Preset.Name == PresetName
```

<a id="sym-1185672"></a>

## UCineCameraSettings::GetCineCameraSettings

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 151 · function

```
UCineCameraSettings * UCineCameraSettings::GetCineCameraSettings()
```

AST · строки 151–154

```
153 Возвращает GetMutableDefault<UCineCameraSettings>()
```

<a id="sym-1185673"></a>

## UCineCameraSettings::GetLensPresetNames

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 156 · function

```
TArray<FString> UCineCameraSettings::GetLensPresetNames() const
```

AST · строки 156–165

```
158 Объявляет — TArray<FString> LensPresetNames;
159 Перебор — for (const FNamedLensPreset& LensPreset : LensPresets)
161   Вызывает LensPresetNames.Emplace(LensPreset.Name)
164 Возвращает LensPresetNames
```

<a id="sym-1185674"></a>

## UCineCameraSettings::GetFilmbackPresetNames

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 167 · function

```
TArray<FString> UCineCameraSettings::GetFilmbackPresetNames() const
```

AST · строки 167–176

```
169 Объявляет — TArray<FString> FilmbackPresetNames;
170 Перебор — for (const FNamedFilmbackPreset& FilmbackPreset : FilmbackPresets)
172   Вызывает FilmbackPresetNames.Emplace(FilmbackPreset.Name)
175 Возвращает FilmbackPresetNames
```

<a id="sym-1185675"></a>

## UCineCameraSettings::GetCropPresetNames

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 178 · function

```
TArray<FString> UCineCameraSettings::GetCropPresetNames() const
```

AST · строки 178–187

```
180 Объявляет — TArray<FString> CropPresetNames;
181 Перебор — for (const FNamedPlateCropPreset& CropPreset : CropPresets)
183   Вызывает CropPresetNames.Emplace(CropPreset.Name)
186 Возвращает CropPresetNames
```

<a id="sym-1185676"></a>

## UCineCameraSettings::CloseNotification

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 189 · function

```
void UCineCameraSettings::CloseNotification()
```

AST · строки 189–202

```
191 Если (Notification)
193   Вызывает Notification->ExpireAndFadeout()
194   Записывает в Notification значение nullptr
197 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("SettingsMergeCancelled", "Please manually fix up and remove the values from the CineCameraComponent section"));
198 Записывает в NotificationInfo.ExpireDuration значение 8.0f
199 Записывает в NotificationInfo.bFireAndForget значение true
201 Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-1185677"></a>

## UCineCameraSettings::RecalcSensorAspectRatios

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 204 · function

```
void UCineCameraSettings::RecalcSensorAspectRatios()
```

AST · строки 204–210

```
206 Перебор — for (FNamedFilmbackPreset& FilmbackPreset : FilmbackPresets)
208   Вызывает FilmbackPreset.FilmbackSettings.RecalcSensorAspectRatio()
```

<a id="sym-1185678"></a>

## UCineCameraSettings::CopyOldConfigSettings

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 212 · function

```
void UCineCameraSettings::CopyOldConfigSettings()
```

AST · строки 212–299

```
214 Объявляет — const FString SettingsConfigSection("/Script/CinematicCamera.CineCameraSettings");
216 Объявляет — FString OldDefaultLensPresetName;
217 Если (GConfig->GetString(*CineCameraConfigSection, TEXT("DefaultLensPresetName"), OldDefaultLensPresetName, GEngineIni))
219   Вызывает GConfig->SetString(*SettingsConfigSection, TEXT("DefaultLensPresetName"), *OldDefaultLensPresetName, GEngineIni)
222 Объявляет — float OldDefaultLensFocalLength;
223 Если (GConfig->GetFloat(*CineCameraConfigSection, TEXT("DefaultLensFocalLength"), OldDefaultLensFocalLength, GEngineIni))
225   Вызывает GConfig->SetFloat(*SettingsConfigSection, TEXT("DefaultLensFocalLength"), OldDefaultLensFocalLength, GEngineIni)
228 Объявляет — float OldDefaultLensFStop;
229 Если (GConfig->GetFloat(*CineCameraConfigSection, TEXT("DefaultLensFStop"), OldDefaultLensFStop, GEngineIni))
231   Вызывает GConfig->SetFloat(*SettingsConfigSection, TEXT("DefaultLensFStop"), OldDefaultLensFStop, GEngineIni)
234 Объявляет — TArray<FString> OldLensPresets;
235 Если (GConfig->GetArray(*CineCameraConfigSection, TEXT("LensPresets"), OldLensPresets, GEngineIni))
237   Объявляет — TArray<FString> CurrentLensPresets;
238   Вызывает GConfig->GetArray(*SettingsConfigSection, TEXT("LensPresets"), CurrentLensPresets, GEngineIni)
239   Перебор — for (const FString& OldLensPreset : OldLensPresets)
243     Объявляет — FString PresetName, PresetValue;
244     Вызывает OldLensPreset.Split(",", &PresetName, &PresetValue)
245     Если (FString* MatchingLensPreset = CurrentLensPresets.FindByPredicate([PresetName](const FString& CurrentPreset){ return CurrentPreset.StartsWith(PresetName); }))
247       Записывает в *MatchingLensPreset значение OldLensPreset
249     Иначе
251       Вызывает CurrentLensPresets.Add(OldLensPreset)
254   Вызывает GConfig->SetArray(*SettingsConfigSection, TEXT("LensPresets"), CurrentLensPresets, GEngineIni)
257 Объявляет — FString OldDefaultFilmbackPreset;
258 Если (GConfig->GetString(*CineCameraConfigSection, TEXT("DefaultFilmbackPreset"), OldDefaultFilmbackPreset, GEngineIni))
260   Вызывает GConfig->SetString(*SettingsConfigSection, TEXT("DefaultFilmbackPreset"), *OldDefaultFilmbackPreset, GEngineIni)
263 Объявляет — TArray<FString> OldFilmbackPresets;
264 Если (GConfig->GetArray(*CineCameraConfigSection, TEXT("FilmbackPresets"), OldFilmbackPresets, GEngineIni))
266   Объявляет — TArray<FString> CurrentFilmbackPresets;
267   Вызывает GConfig->GetArray(*SettingsConfigSection, TEXT("FilmbackPresets"), CurrentFilmbackPresets, GEngineIni)
268   Перебор — for (const FString& OldFilmbackPreset : OldFilmbackPresets)
272     Объявляет — FString PresetName, PresetValue;
273     Вызывает OldFilmbackPreset.Split(",", &PresetName, &PresetValue)
274     Если (FString* MatchingPreset = CurrentFilmbackPresets.FindByPredicate([PresetName](const FString& CurrentPreset){ return CurrentPreset.StartsWith(PresetName); }))
276       Записывает в *MatchingPreset значение OldFilmbackPreset
278     Иначе
280       Вызывает CurrentFilmbackPresets.Add(OldFilmbackPreset)
283   Вызывает GConfig->SetArray(*SettingsConfigSection, TEXT("FilmbackPresets"), CurrentFilmbackPresets, GEngineIni)
286 Вызывает LoadConfig()
288 Если (Notification)
290   Вызывает Notification->ExpireAndFadeout()
291   Записывает в Notification значение nullptr
294 Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("NotifySettingsUpdated", "CineCamera Settings have been successfully merged.\n\nPlease remove the old config values from the CineCameraComponent section"));
295 Записывает в NotificationInfo.ExpireDuration значение 8.0f
296 Записывает в NotificationInfo.bFireAndForget значение true
298 Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-1185679"></a>

## UCineCameraSettings::CopyOldConfigSettings::__anonb00c7ad10402

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 245 · function

```
UCineCameraSettings::CopyOldConfigSettings::__anonb00c7ad10402(const FString& CurrentPreset)
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [PresetName]
245 Возвращает CurrentPreset.StartsWith(PresetName)
```

<a id="sym-1185680"></a>

## UCineCameraSettings::CopyOldConfigSettings::__anonb00c7ad10502

Source/Runtime/CinematicCamera/Private/CineCameraSettings.cpp, строка 274 · function

```
UCineCameraSettings::CopyOldConfigSettings::__anonb00c7ad10502(const FString& CurrentPreset)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [PresetName]
274 Возвращает CurrentPreset.StartsWith(PresetName)
```

<a id="sym-1185681"></a>

## FCinematicCameraModule::StartupModule

Source/Runtime/CinematicCamera/Private/CinematicCameraModule.cpp, строка 12 · function

```
void FCinematicCameraModule::StartupModule()
```

AST · строки 12–25

```
14 Объявляет — using namespace UE::MovieScene;
16 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
18 Вызывает TracksComponents->Accessors.Float.Add( UCineCameraComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UCineCameraComponent, CurrentAperture), GetCurrentAperture, SetCurrentAperture)
22 Вызывает TracksComponents->Accessors.Float.Add( UCineCameraComponent::StaticClass(), GET_MEMBER_NAME_CHECKED(UCineCameraComponent, CurrentFocalLength), GetCurrentFocalLength, SetCurrentFocalLength)
```

<a id="sym-1185682"></a>

## FCinematicCameraModule::GetCurrentAperture

Source/Runtime/CinematicCamera/Private/CinematicCameraModule.cpp, строка 27 · function

```
float FCinematicCameraModule::GetCurrentAperture(const UObject * Object)
```

AST · строки 27–30

```
29 Возвращает CastChecked<const UCineCameraComponent>(Object)->CurrentAperture
```

<a id="sym-1185683"></a>

## FCinematicCameraModule::SetCurrentAperture

Source/Runtime/CinematicCamera/Private/CinematicCameraModule.cpp, строка 32 · function

```
void FCinematicCameraModule::SetCurrentAperture(UObject * Object,float InNewAperture)
```

AST · строки 32–35

```
34 Вызывает CastChecked<UCineCameraComponent>(Object)->SetCurrentAperture(InNewAperture)
```

<a id="sym-1185684"></a>

## FCinematicCameraModule::GetCurrentFocalLength

Source/Runtime/CinematicCamera/Private/CinematicCameraModule.cpp, строка 37 · function

```
float FCinematicCameraModule::GetCurrentFocalLength(const UObject * Object)
```

AST · строки 37–40

```
39 Возвращает CastChecked<const UCineCameraComponent>(Object)->CurrentFocalLength
```

<a id="sym-1185685"></a>

## FCinematicCameraModule::SetCurrentFocalLength

Source/Runtime/CinematicCamera/Private/CinematicCameraModule.cpp, строка 42 · function

```
void FCinematicCameraModule::SetCurrentFocalLength(UObject * Object,float InNewFocalLength)
```

AST · строки 42–45

```
44 Вызывает CastChecked<UCineCameraComponent>(Object)->SetCurrentFocalLength(InNewFocalLength)
```

<a id="sym-1185686"></a>

## IMPLEMENT_MODULE

Source/Runtime/CinematicCamera/Private/CinematicCameraModule.cpp, строка 49 · prototype

```
IMPLEMENT_MODULE(FCinematicCameraModule,CinematicCamera)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1185687"></a>

## ACameraRig_Crane::ACameraRig_Crane

Source/Runtime/CinematicCamera/Public/CameraRig_Crane.h, строка 25 · prototype

```
ACameraRig_Crane::ACameraRig_Crane(const FObjectInitializer & ObjectInitialier)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185579)

Комментарий исходника

```
ctor
```

<a id="sym-1185688"></a>

## ACameraRig_Crane::Tick

Source/Runtime/CinematicCamera/Public/CameraRig_Crane.h, строка 27 · prototype

```
void ACameraRig_Crane::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185582)

<a id="sym-1185689"></a>

## ACameraRig_Crane::ShouldTickIfViewportsOnly

Source/Runtime/CinematicCamera/Public/CameraRig_Crane.h, строка 28 · prototype

```
bool ACameraRig_Crane::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185586)

<a id="sym-1185690"></a>

## ACameraRig_Crane::PostEditChangeProperty

Source/Runtime/CinematicCamera/Public/CameraRig_Crane.h, строка 51 · prototype

```
void ACameraRig_Crane::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185583)

<a id="sym-1185691"></a>

## ACameraRig_Crane::PostEditUndo

Source/Runtime/CinematicCamera/Public/CameraRig_Crane.h, строка 52 · prototype

```
void ACameraRig_Crane::PostEditUndo()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185584)

<a id="sym-1185692"></a>

## ACameraRig_Crane::GetDefaultAttachComponent

Source/Runtime/CinematicCamera/Public/CameraRig_Crane.h, строка 54 · prototype

```
class:USceneComponent * ACameraRig_Crane::GetDefaultAttachComponent() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185585)

<a id="sym-1185693"></a>

## ACameraRig_Crane::UpdatePreviewMeshes

Source/Runtime/CinematicCamera/Public/CameraRig_Crane.h, строка 58 · prototype

```
void ACameraRig_Crane::UpdatePreviewMeshes()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185580)

<a id="sym-1185694"></a>

## ACameraRig_Crane::UpdateCraneComponents

Source/Runtime/CinematicCamera/Public/CameraRig_Crane.h, строка 60 · prototype

```
void ACameraRig_Crane::UpdateCraneComponents()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185581)

<a id="sym-1185695"></a>

## ACameraRig_Rail::ACameraRig_Rail

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 25 · prototype

```
ACameraRig_Rail::ACameraRig_Rail(const FObjectInitializer & ObjectInitialier)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185587)

Комментарий исходника

```
ctor
```

<a id="sym-1185696"></a>

## ACameraRig_Rail::Tick

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 27 · prototype

```
void ACameraRig_Rail::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185596)

<a id="sym-1185697"></a>

## ACameraRig_Rail::ShouldTickIfViewportsOnly

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 28 · prototype

```
bool ACameraRig_Rail::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185597)

<a id="sym-1185698"></a>

## ACameraRig_Rail::GetDefaultAttachComponent

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 48 · prototype

```
class:USceneComponent * ACameraRig_Rail::GetDefaultAttachComponent() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185592)

<a id="sym-1185699"></a>

## ACameraRig_Rail::PostEditChangeProperty

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 50 · prototype

```
void ACameraRig_Rail::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185593)

<a id="sym-1185700"></a>

## ACameraRig_Rail::PostEditUndo

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 51 · prototype

```
void ACameraRig_Rail::PostEditUndo()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185594)

<a id="sym-1185701"></a>

## ACameraRig_Rail::PostEditMove

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 52 · prototype

```
void ACameraRig_Rail::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185595)

<a id="sym-1185702"></a>

## ACameraRig_Rail::GetRailSplineComponent

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 57 · function

```
USplineComponent * ACameraRig_Rail::GetRailSplineComponent()
```

AST · строки 57–57

```
57 Возвращает RailSplineComponent
```

<a id="sym-1185703"></a>

## ACameraRig_Rail::UpdateRailComponents

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 61 · prototype

```
void ACameraRig_Rail::UpdateRailComponents()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185591)

Комментарий исходника

```
Makes sure all components are arranged properly. Call when something changes that might affect components.
```

<a id="sym-1185704"></a>

## ACameraRig_Rail::UpdatePreviewMeshes

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 63 · prototype

```
void ACameraRig_Rail::UpdatePreviewMeshes()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185589)

<a id="sym-1185705"></a>

## ACameraRig_Rail::CreateSplinePreviewSegment

Source/Runtime/CinematicCamera/Public/CameraRig_Rail.h, строка 65 · prototype

```
USplineMeshComponent * ACameraRig_Rail::CreateSplinePreviewSegment()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185588)

<a id="sym-1185706"></a>

## FCameraLookatTrackingSettings::FCameraLookatTrackingSettings

Source/Runtime/CinematicCamera/Public/CineCameraActor.h, строка 27 · function

```
GENERATED_USTRUCT_BODY () FCameraLookatTrackingSettings::FCameraLookatTrackingSettings()
```

AST · строки 27–36

```
28 Инициализирует — : bEnableLookAtTracking(false) , bDrawDebugLookAtTrackingPosition(false) , LookAtTrackingInterpSpeed(0.f) , LastLookatTrackingRotation(FRotator::ZeroRotator) , LastLookatTrackingRotationFrame(-1) , RelativeOffset(FVector::ZeroVector) , bAllowRoll(false)
35 Пустое тело функции.
```

<a id="sym-1185707"></a>

## ACineCameraActor::ACineCameraActor

Source/Runtime/CinematicCamera/Public/CineCameraActor.h, строка 79 · prototype

```
ACineCameraActor::ACineCameraActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185598)

Комментарий исходника

```
Ctor
```

<a id="sym-1185708"></a>

## ACineCameraActor::Tick

Source/Runtime/CinematicCamera/Public/CineCameraActor.h, строка 81 · prototype

```
void ACineCameraActor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185602)

<a id="sym-1185709"></a>

## ACineCameraActor::ShouldTickIfViewportsOnly

Source/Runtime/CinematicCamera/Public/CineCameraActor.h, строка 82 · prototype

```
bool ACineCameraActor::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185600)

<a id="sym-1185710"></a>

## ACineCameraActor::PostInitializeComponents

Source/Runtime/CinematicCamera/Public/CineCameraActor.h, строка 83 · prototype

```
void ACineCameraActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185599)

<a id="sym-1185711"></a>

## ACineCameraActor::GetCineCameraComponent

Source/Runtime/CinematicCamera/Public/CineCameraActor.h, строка 90 · function

```
UCineCameraComponent * ACineCameraActor::GetCineCameraComponent() const
```

AST · строки 90–90

```
90 Возвращает CineCameraComponent
```

<a id="sym-1185712"></a>

## ACineCameraActor::GetLookatLocation

Source/Runtime/CinematicCamera/Public/CineCameraActor.h, строка 96 · prototype

```
FVector ACineCameraActor::GetLookatLocation() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185601)

<a id="sym-1185713"></a>

## ACineCameraActor::NotifyCameraCut

Source/Runtime/CinematicCamera/Public/CineCameraActor.h, строка 98 · prototype

```
void ACineCameraActor::NotifyCameraCut()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185603)

<a id="sym-1185714"></a>

## ACineCameraActor::ShouldTickForTracking

Source/Runtime/CinematicCamera/Public/CineCameraActor.h, строка 100 · prototype

```
bool ACineCameraActor::ShouldTickForTracking() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185604)

<a id="sym-1185715"></a>

## UCineCameraComponent::UCineCameraComponent

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 27 · prototype

```
UCineCameraComponent::UCineCameraComponent()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185605)

Комментарий исходника

```
Default constuctor.
```

<a id="sym-1185716"></a>

## UCineCameraComponent::GetCameraView

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 29 · prototype

```
void UCineCameraComponent::GetCameraView(float DeltaTime,FMinimalViewInfo & DesiredView)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185637)

<a id="sym-1185717"></a>

## UCineCameraComponent::GetFilmbackText

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 31 · prototype

```
FText UCineCameraComponent::GetFilmbackText() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185638)

<a id="sym-1185718"></a>

## UCineCameraComponent::SetFilmback

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 41 · prototype

```
void UCineCameraComponent::SetFilmback(const FCameraFilmbackSettings & NewFilmback)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185640)

<a id="sym-1185719"></a>

## UCineCameraComponent::SetLensSettings

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 48 · prototype

```
void UCineCameraComponent::SetLensSettings(const FCameraLensSettings & NewLensSettings)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185641)

<a id="sym-1185720"></a>

## UCineCameraComponent::SetFocusSettings

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 55 · prototype

```
void UCineCameraComponent::SetFocusSettings(const FCameraFocusSettings & NewFocusSettings)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185642)

<a id="sym-1185721"></a>

## UCineCameraComponent::SetCropSettings

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 62 · prototype

```
void UCineCameraComponent::SetCropSettings(const FPlateCropSettings & NewCropSettings)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185643)

<a id="sym-1185722"></a>

## UCineCameraComponent::SetCurrentAperture

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 73 · prototype

```
void UCineCameraComponent::SetCurrentAperture(const float NewCurrentAperture)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185644)

<a id="sym-1185723"></a>

## UCineCameraComponent::SetFieldOfView

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 97 · prototype

```
void UCineCameraComponent::SetFieldOfView(float InFieldOfView)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185612)

Комментарий исходника

```
Override setting FOV to manipulate Focal Length.
```

<a id="sym-1185724"></a>

## UCineCameraComponent::SetCurrentFocalLength

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 100 · prototype

```
void UCineCameraComponent::SetCurrentFocalLength(float InFocalLength)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185613)

<a id="sym-1185725"></a>

## UCineCameraComponent::SetCustomNearClippingPlane

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 104 · prototype

```
void UCineCameraComponent::SetCustomNearClippingPlane(const float NewCustomNearClippingPlane)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185645)

Комментарий исходника

```
Sets near clipping plane of the cine camera.
```

<a id="sym-1185726"></a>

## UCineCameraComponent::GetHorizontalFieldOfView

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 108 · prototype

```
float UCineCameraComponent::GetHorizontalFieldOfView() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185614)

Комментарий исходника

```
Returns the horizonal FOV of the camera with current settings.
```

<a id="sym-1185727"></a>

## UCineCameraComponent::GetVerticalFieldOfView

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 112 · prototype

```
float UCineCameraComponent::GetVerticalFieldOfView() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185616)

Комментарий исходника

```
Returns the vertical FOV of the camera with current settings.
```

<a id="sym-1185728"></a>

## UCineCameraComponent::GetHorizontalProjectionOffset

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 115 · prototype

```
float UCineCameraComponent::GetHorizontalProjectionOffset() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185618)

<a id="sym-1185729"></a>

## UCineCameraComponent::GetVerticalProjectionOffset

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 118 · prototype

```
float UCineCameraComponent::GetVerticalProjectionOffset() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185619)

<a id="sym-1185730"></a>

## UCineCameraComponent::GetFilmbackPresetName

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 122 · prototype

```
FString UCineCameraComponent::GetFilmbackPresetName() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185620)

Комментарий исходника

```
Returns the filmback name of the camera with the current settings.
```

<a id="sym-1185731"></a>

## UCineCameraComponent::GetDefaultFilmbackPresetName

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 127 · prototype

```
FString UCineCameraComponent::GetDefaultFilmbackPresetName() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185621)

Комментарий исходника

```
Returns the name of the default filmback preset.
```

<a id="sym-1185732"></a>

## UCineCameraComponent::SetFilmbackPresetByName

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 131 · prototype

```
void UCineCameraComponent::SetFilmbackPresetByName(const FString & InPresetName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185622)

Комментарий исходника

```
Set the current preset settings by preset name.
```

<a id="sym-1185733"></a>

## UCineCameraComponent::GetLensPresetName

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 135 · prototype

```
FString UCineCameraComponent::GetLensPresetName() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185624)

Комментарий исходника

```
Returns the lens name of the camera with the current settings.
```

<a id="sym-1185734"></a>

## UCineCameraComponent::SetLensPresetByName

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 139 · prototype

```
void UCineCameraComponent::SetLensPresetByName(const FString & InPresetName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185625)

Комментарий исходника

```
Set the current lens settings by preset name.
```

<a id="sym-1185735"></a>

## UCineCameraComponent::GetCropPresetName

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 143 · prototype

```
FString UCineCameraComponent::GetCropPresetName() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185627)

Комментарий исходника

```
Returns the lens name of the camera with the current settings.
```

<a id="sym-1185736"></a>

## UCineCameraComponent::SetCropPresetByName

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 147 · prototype

```
void UCineCameraComponent::SetCropPresetByName(const FString & InPresetName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185628)

Комментарий исходника

```
Set the current lens settings by preset name.
```

<a id="sym-1185737"></a>

## UCineCameraComponent::GetFilmbackPresetsCopy

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 152 · prototype

```
TArray<FNamedFilmbackPreset> UCineCameraComponent::GetFilmbackPresetsCopy()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185631)

Комментарий исходника

```
Returns a copy of the list of available filmback presets.
```

<a id="sym-1185738"></a>

## UCineCameraComponent::GetLensPresetsCopy

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 157 · prototype

```
TArray<FNamedLensPreset> UCineCameraComponent::GetLensPresetsCopy()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185632)

Комментарий исходника

```
Returns a copy of the list of available lens presets.
```

<a id="sym-1185739"></a>

## UCineCameraComponent::GetFilmbackPresets

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 161 · prototype

```
TArray<FNamedFilmbackPreset> const & UCineCameraComponent::GetFilmbackPresets()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185633)

Комментарий исходника

```
Returns a list of available filmback presets.
```

<a id="sym-1185740"></a>

## UCineCameraComponent::GetLensPresets

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 165 · prototype

```
TArray<FNamedLensPreset> const & UCineCameraComponent::GetLensPresets()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185634)

Комментарий исходника

```
Returns a list of available lens presets.
```

<a id="sym-1185741"></a>

## UCineCameraComponent::UpdateDebugFocusPlane

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 169 · prototype

```
void UCineCameraComponent::UpdateDebugFocusPlane()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185646)

Комментарий исходника

```
Update the debug focus plane position and orientation.
```

<a id="sym-1185742"></a>

## UCineCameraComponent::GetWorldToMetersScale

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 173 · prototype

```
float UCineCameraComponent::GetWorldToMetersScale() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185630)

Комментарий исходника

```
Returns the world to meters scale for the current UWorld
```

<a id="sym-1185743"></a>

## UCineCameraComponent::PostLoad

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 185 · prototype

```
void UCineCameraComponent::PostLoad()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185608)

<a id="sym-1185744"></a>

## UCineCameraComponent::Serialize

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 189 · prototype

```
void UCineCameraComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185606)

<a id="sym-1185745"></a>

## UCineCameraComponent::PostInitProperties

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 190 · prototype

```
void UCineCameraComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185607)

<a id="sym-1185746"></a>

## UCineCameraComponent::OnRegister

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 191 · prototype

```
void UCineCameraComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185651)

<a id="sym-1185747"></a>

## UCineCameraComponent::TickComponent

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 192 · prototype

```
void UCineCameraComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185609)

<a id="sym-1185748"></a>

## UCineCameraComponent::OnComponentDestroyed

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 195 · prototype

```
void UCineCameraComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185652)

<a id="sym-1185749"></a>

## UCineCameraComponent::PostEditChangeProperty

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 215 · prototype

```
void UCineCameraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185610)

<a id="sym-1185750"></a>

## UCineCameraComponent::ResetProxyMeshTransform

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 216 · prototype

```
void UCineCameraComponent::ResetProxyMeshTransform()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185611)

<a id="sym-1185751"></a>

## UCineCameraComponent::UpdateCameraLens

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 254 · prototype

```
void UCineCameraComponent::UpdateCameraLens(float DeltaTime,FMinimalViewInfo & DesiredView)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185647)

<a id="sym-1185752"></a>

## UCineCameraComponent::NotifyCameraCut

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 256 · prototype

```
void UCineCameraComponent::NotifyCameraCut()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185648)

<a id="sym-1185753"></a>

## UCineCameraComponent::RecalcDerivedData

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 258 · prototype

```
void UCineCameraComponent::RecalcDerivedData()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185635)

<a id="sym-1185754"></a>

## UCineCameraComponent::GetDesiredFocusDistance

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 261 · prototype

```
float UCineCameraComponent::GetDesiredFocusDistance(const FVector & InLocation) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185636)

<a id="sym-1185755"></a>

## UCineCameraComponent::SetLensPresetByNameInternal

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 262 · prototype

```
void UCineCameraComponent::SetLensPresetByNameInternal(const FString & InPresetName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185626)

<a id="sym-1185756"></a>

## UCineCameraComponent::SetFilmbackPresetByNameInternal

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 263 · prototype

```
void UCineCameraComponent::SetFilmbackPresetByNameInternal(const FString & InPresetName,FCameraFilmbackSettings & InOutFilmbackSettings)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185623)

<a id="sym-1185757"></a>

## UCineCameraComponent::SetCropPresetByNameInternal

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 264 · prototype

```
void UCineCameraComponent::SetCropPresetByNameInternal(const FString & InPresetName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185629)

<a id="sym-1185758"></a>

## UCineCameraComponent::GetHorizontalFieldOfViewInternal

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 265 · prototype

```
float UCineCameraComponent::GetHorizontalFieldOfViewInternal(bool bIncludeOverscan=true) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185615)

<a id="sym-1185759"></a>

## UCineCameraComponent::GetVerticalFieldOfViewInternal

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 266 · prototype

```
float UCineCameraComponent::GetVerticalFieldOfViewInternal(bool bIncludeOverscan) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185617)

<a id="sym-1185760"></a>

## UCineCameraComponent::CreateDebugFocusPlane

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 269 · prototype

```
void UCineCameraComponent::CreateDebugFocusPlane()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185649)

<a id="sym-1185761"></a>

## UCineCameraComponent::DestroyDebugFocusPlane

Source/Runtime/CinematicCamera/Public/CineCameraComponent.h, строка 270 · prototype

```
void UCineCameraComponent::DestroyDebugFocusPlane()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185650)

<a id="sym-1185762"></a>

## FCameraFilmbackSettings::GENERATED_USTRUCT_BODY

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 17 · prototype

```
FCameraFilmbackSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1185763"></a>

## FCameraFilmbackSettings::operator ==

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 39 · function

```
bool FCameraFilmbackSettings::operator ==(const FCameraFilmbackSettings & Other) const
```

AST · строки 39–45

```
41 Возвращает (SensorWidth == Other.SensorWidth) && (SensorHeight == Other.SensorHeight) && (SensorHorizontalOffset == Other.SensorHorizontalOffset) && (SensorVerticalOffset == Other.SensorVerticalOffset)
```

<a id="sym-1185764"></a>

## FCameraFilmbackSettings::operator !=

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 47 · function

```
bool FCameraFilmbackSettings::operator !=(const FCameraFilmbackSettings & Other) const
```

AST · строки 47–50

```
49 Возвращает !operator==(Other)
```

<a id="sym-1185765"></a>

## FCameraFilmbackSettings::RecalcSensorAspectRatio

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 52 · function

```
void FCameraFilmbackSettings::RecalcSensorAspectRatio()
```

AST · строки 52–55

```
54 Записывает в SensorAspectRatio значение (SensorHeight > 0.f) ? (SensorWidth / SensorHeight) : 0.f
```

<a id="sym-1185766"></a>

## FCameraFilmbackSettings::FCameraFilmbackSettings

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 57 · function

```
FCameraFilmbackSettings::FCameraFilmbackSettings()
```

AST · строки 57–64

```
58 Инициализирует — : SensorWidth(24.89f) , SensorHeight(18.67f) , SensorHorizontalOffset(0.0f) , SensorVerticalOffset(0.0f) , SensorAspectRatio(1.33f)
63 Пустое тело функции.
```

<a id="sym-1185767"></a>

## FNamedFilmbackPreset::GENERATED_USTRUCT_BODY

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 71 · prototype

```
FNamedFilmbackPreset::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1185768"></a>

## FCameraLensSettings::FCameraLensSettings

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 94 · function

```
GENERATED_USTRUCT_BODY () FCameraLensSettings::FCameraLensSettings()
```

AST · строки 94–102

```
95 Инициализирует — : MinFocalLength(50.f) , MaxFocalLength(50.f) , MinFStop(2.f) , MaxFStop(2.f) , MinimumFocusDistance(15.f) , DiaphragmBladeCount(FPostProcessSettings::kDefaultDepthOfFieldBladeCount)
101 Пустое тело функции.
```

<a id="sym-1185769"></a>

## FCameraLensSettings::operator ==

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 132 · function

```
bool FCameraLensSettings::operator ==(const FCameraLensSettings & Other) const
```

AST · строки 132–141

```
134 Возвращает (MinFocalLength == Other.MinFocalLength) && (MaxFocalLength == Other.MaxFocalLength) && (MinFStop == Other.MinFStop) && (MaxFStop == Other.MaxFStop) && (MinimumFocusDistance == Other.MinimumFocusDistance) && (SqueezeFactor == Other.SqueezeFactor) && (DiaphragmBladeCount == Other.DiaphragmBladeCount)
```

<a id="sym-1185770"></a>

## FNamedLensPreset::GENERATED_USTRUCT_BODY

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 148 · prototype

```
FNamedLensPreset::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1185771"></a>

## FPlateCropSettings::GENERATED_USTRUCT_BODY

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 164 · prototype

```
FPlateCropSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1185772"></a>

## FPlateCropSettings::operator ==

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 169 · function

```
bool FPlateCropSettings::operator ==(const FPlateCropSettings & Other) const
```

AST · строки 169–172

```
171 Возвращает (AspectRatio == Other.AspectRatio)
```

<a id="sym-1185773"></a>

## FNamedPlateCropPreset::GENERATED_USTRUCT_BODY

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 179 · prototype

```
FNamedPlateCropPreset::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1185774"></a>

## FCameraTrackingFocusSettings::GENERATED_USTRUCT_BODY

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 212 · prototype

```
FCameraTrackingFocusSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1185775"></a>

## FCameraTrackingFocusSettings::FCameraTrackingFocusSettings

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 226 · function

```
FCameraTrackingFocusSettings::FCameraTrackingFocusSettings()
```

AST · строки 226–229

```
227 Инициализирует — : RelativeOffset(ForceInitToZero), bDrawDebugTrackingFocusPoint(false)
229 Пустое тело функции.
```

<a id="sym-1185776"></a>

## FCameraFocusSettings::GENERATED_USTRUCT_BODY

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 236 · prototype

```
FCameraFocusSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1185777"></a>

## FCameraFocusSettings::FCameraFocusSettings

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 272 · function

```
FCameraFocusSettings::FCameraFocusSettings()
```

AST · строки 272–283

```
272 Инициализирует — : FocusMethod(ECameraFocusMethod::Manual), ManualFocusDistance(100000.f), TrackingFocusSettings(), #if WITH_EDITORONLY_DATA bDrawDebugFocusPlane(false), DebugFocusPlaneColor(102, 26, 204, 153), // purple #endif bSmoothFocusChanges(false), FocusSmoothingInterpSpeed(8.f), FocusOffset(0.f)
283 Пустое тело функции.
```

<a id="sym-1185778"></a>

## UCineCameraSettings::PostInitProperties

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 305 · prototype

```
void UCineCameraSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185653)

<a id="sym-1185779"></a>

## UCineCameraSettings::PostEditChangeProperty

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 308 · prototype

```
void UCineCameraSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185654)

<a id="sym-1185780"></a>

## UCineCameraSettings::GetLensPresets

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 343 · prototype

```
TArray<FNamedLensPreset> const & UCineCameraSettings::GetLensPresets()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185663)

<a id="sym-1185781"></a>

## UCineCameraSettings::GetFilmbackPresets

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 344 · prototype

```
TArray<FNamedFilmbackPreset> const & UCineCameraSettings::GetFilmbackPresets()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185664)

<a id="sym-1185782"></a>

## UCineCameraSettings::GetCropPresets

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 345 · prototype

```
TArray<FNamedPlateCropPreset> const & UCineCameraSettings::GetCropPresets()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185665)

<a id="sym-1185783"></a>

## UCineCameraSettings::GetLensPresetByName

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 350 · prototype

```
bool UCineCameraSettings::GetLensPresetByName(const FString PresetName,FCameraLensSettings & LensSettings)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185666)

Комментарий исходника

```
Gets the Lens settings associated with a given preset name
Returns true if a preset with the given name was found
```

<a id="sym-1185784"></a>

## UCineCameraSettings::GetFilmbackPresetByName

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 355 · prototype

```
bool UCineCameraSettings::GetFilmbackPresetByName(const FString PresetName,FCameraFilmbackSettings & FilmbackSettings)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185668)

Комментарий исходника

```
Gets the Filmback settings associated with a given preset name
Returns true if a preset with the given name was found
```

<a id="sym-1185785"></a>

## UCineCameraSettings::GetCropPresetByName

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 360 · prototype

```
bool UCineCameraSettings::GetCropPresetByName(const FString PresetName,FPlateCropSettings & CropSettings)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185670)

Комментарий исходника

```
Gets the Crop settings associated with a given preset name
Returns true if a preset with the given name was found
```

<a id="sym-1185786"></a>

## UCineCameraSettings::GetCineCameraSettings

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 364 · prototype

```
UCineCameraSettings * UCineCameraSettings::GetCineCameraSettings()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185672)

<a id="sym-1185787"></a>

## UCineCameraSettings::SetDefaultLensPresetName

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 369 · prototype

```
void UCineCameraSettings::SetDefaultLensPresetName(const FString InDefaultLensPresetName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185655)

<a id="sym-1185788"></a>

## UCineCameraSettings::SetDefaultLensFocalLength

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 372 · prototype

```
void UCineCameraSettings::SetDefaultLensFocalLength(const float InDefaultLensFocalLength)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185656)

<a id="sym-1185789"></a>

## UCineCameraSettings::SetDefaultLensFStop

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 375 · prototype

```
void UCineCameraSettings::SetDefaultLensFStop(const float InDefaultLensFStop)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185657)

<a id="sym-1185790"></a>

## UCineCameraSettings::SetLensPresets

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 378 · prototype

```
void UCineCameraSettings::SetLensPresets(const TArray<FNamedLensPreset> & InLensPresets)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185658)

<a id="sym-1185791"></a>

## UCineCameraSettings::SetDefaultFilmbackPreset

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 381 · prototype

```
void UCineCameraSettings::SetDefaultFilmbackPreset(const FString InDefaultFilmbackPreset)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185659)

<a id="sym-1185792"></a>

## UCineCameraSettings::SetFilmbackPresets

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 384 · prototype

```
void UCineCameraSettings::SetFilmbackPresets(const TArray<FNamedFilmbackPreset> & InFilmbackPresets)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185660)

<a id="sym-1185793"></a>

## UCineCameraSettings::SetDefaultCropPresetName

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 387 · prototype

```
void UCineCameraSettings::SetDefaultCropPresetName(const FString InDefaultCropPresetName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185661)

<a id="sym-1185794"></a>

## UCineCameraSettings::SetCropPresets

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 390 · prototype

```
void UCineCameraSettings::SetCropPresets(const TArray<FNamedPlateCropPreset> & InCropPresets)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185662)

<a id="sym-1185795"></a>

## UCineCameraSettings::GetLensPresetNames

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 395 · prototype

```
TArray<FString> UCineCameraSettings::GetLensPresetNames() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185673)

<a id="sym-1185796"></a>

## UCineCameraSettings::GetFilmbackPresetNames

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 398 · prototype

```
TArray<FString> UCineCameraSettings::GetFilmbackPresetNames() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185674)

<a id="sym-1185797"></a>

## UCineCameraSettings::GetCropPresetNames

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 401 · prototype

```
TArray<FString> UCineCameraSettings::GetCropPresetNames() const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185675)

<a id="sym-1185798"></a>

## UCineCameraSettings::CopyOldConfigSettings

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 405 · prototype

```
void UCineCameraSettings::CopyOldConfigSettings()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185678)

<a id="sym-1185799"></a>

## UCineCameraSettings::CloseNotification

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 406 · prototype

```
void UCineCameraSettings::CloseNotification()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185676)

<a id="sym-1185800"></a>

## UCineCameraSettings::RecalcSensorAspectRatios

Source/Runtime/CinematicCamera/Public/CineCameraSettings.h, строка 409 · prototype

```
void UCineCameraSettings::RecalcSensorAspectRatios()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185677)

Комментарий исходника

```
Sensor aspect ratio is derived from Sensor Height and Width so needs to be updated when either property is updated
```

<a id="sym-1185801"></a>

## UClientPilotBlackboard::InitializeFromProfile

Source/Runtime/ClientPilot/Private/ClientPilotBlackboard.cpp, строка 7 · function

```
void UClientPilotBlackboard::InitializeFromProfile(FString ProfileCategoryAndName)
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-1185802"></a>

## UClientPilotBlackboard::GetStringValue

Source/Runtime/ClientPilot/Private/ClientPilotBlackboard.cpp, строка 12 · function

```
FString UClientPilotBlackboard::GetStringValue(FString KeyName)
```

AST · строки 12–20

```
14 Объявляет — FString RetVal;
15 Если (Blackboard.Contains(KeyName))
17   Записывает в RetVal значение Blackboard[KeyName]
19 Возвращает RetVal
```

<a id="sym-1185803"></a>

## UClientPilotBlackboard::GetVectorValue

Source/Runtime/ClientPilot/Private/ClientPilotBlackboard.cpp, строка 22 · function

```
FVector UClientPilotBlackboard::GetVectorValue(FString KeyName)
```

AST · строки 22–30

```
24 Объявляет — FVector RetVal = FVector::ZeroVector;
25 Если (Blackboard.Contains(KeyName))
27   Вызывает RetVal.InitFromString(*Blackboard[KeyName])
29 Возвращает RetVal
```

<a id="sym-1185804"></a>

## UClientPilotBlackboard::GetFloatValue

Source/Runtime/ClientPilot/Private/ClientPilotBlackboard.cpp, строка 32 · function

```
float UClientPilotBlackboard::GetFloatValue(FString KeyName)
```

AST · строки 32–40

```
34 Объявляет — float RetVal = 0.f;
35 Если (Blackboard.Contains(KeyName))
37   Записывает в RetVal значение FCString::Atof(*Blackboard[KeyName])
39 Возвращает RetVal
```

<a id="sym-1185805"></a>

## UClientPilotBlackboard::GetIntValue

Source/Runtime/ClientPilot/Private/ClientPilotBlackboard.cpp, строка 42 · function

```
int UClientPilotBlackboard::GetIntValue(FString KeyName)
```

AST · строки 42–50

```
44 Объявляет — int RetVal = 0;
45 Если (Blackboard.Contains(KeyName))
47   Записывает в RetVal значение FCString::Atoi(*Blackboard[KeyName])
49 Возвращает RetVal
```

<a id="sym-1185806"></a>

## UClientPilotBlackboard::AddOrUpdateValue

Source/Runtime/ClientPilot/Private/ClientPilotBlackboard.cpp, строка 52 · function

```
void UClientPilotBlackboard::AddOrUpdateValue(FString KeyName,float Value)
```

AST · строки 52–55

```
54 Вызывает Blackboard.Emplace(KeyName, FString::SanitizeFloat(Value))
```

<a id="sym-1185807"></a>

## UClientPilotBlackboard::AddOrUpdateValue

Source/Runtime/ClientPilot/Private/ClientPilotBlackboard.cpp, строка 57 · function

```
void UClientPilotBlackboard::AddOrUpdateValue(FString KeyName,int Value)
```

AST · строки 57–60

```
59 Вызывает Blackboard.Emplace(KeyName, FString::FromInt(Value))
```

<a id="sym-1185808"></a>

## UClientPilotBlackboard::AddOrUpdateValue

Source/Runtime/ClientPilot/Private/ClientPilotBlackboard.cpp, строка 62 · function

```
void UClientPilotBlackboard::AddOrUpdateValue(FString KeyName,FString Value)
```

Передаёт управление Blackboard.Emplace с аргументами KeyName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Blackboard.Emplace(KeyName, Value)
```

<a id="sym-1185809"></a>

## UClientPilotBlackboard::AddOrUpdateValue

Source/Runtime/ClientPilot/Private/ClientPilotBlackboard.cpp, строка 67 · function

```
void UClientPilotBlackboard::AddOrUpdateValue(FString KeyName,FVector Value)
```

AST · строки 67–70

```
69 Вызывает Blackboard.Emplace(KeyName, Value.ToString())
```

<a id="sym-1185810"></a>

## UClientPilotBlackboardManager::GetInstance

Source/Runtime/ClientPilot/Private/ClientPilotBlackboardManager.cpp, строка 9 · function

```
UClientPilotBlackboardManager * UClientPilotBlackboardManager::GetInstance()
```

AST · строки 9–19

```
11 Ветка препроцессора — #if !UE_BUILD_SHIPPING
12   Если (ObjectInstance == nullptr)
14     Записывает в ObjectInstance значение NewObject<UClientPilotBlackboardManager>()
15     Вызывает ObjectInstance->AddToRoot()
18 Возвращает ObjectInstance
```

<a id="sym-1185811"></a>

## UClientPilotComponent::UClientPilotComponent

Source/Runtime/ClientPilot/Private/ClientPilotComponent.cpp, строка 9 · function

```
UClientPilotComponent::UClientPilotComponent()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1185812"></a>

## UClientPilotComponent::GetBlackboardInstance

Source/Runtime/ClientPilot/Private/ClientPilotComponent.cpp, строка 13 · function

```
UClientPilotBlackboard * UClientPilotComponent::GetBlackboardInstance()
```

AST · строки 13–16

```
15 Возвращает UClientPilotBlackboardManager::GetInstance() ? UClientPilotBlackboardManager::GetInstance()->PilotBlackboard : nullptr
```

<a id="sym-1185813"></a>

## UClientPilotComponent::ThinkAndAct

Source/Runtime/ClientPilot/Private/ClientPilotComponent.cpp, строка 18 · function

```
void UClientPilotComponent::ThinkAndAct()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1185814"></a>

## IMPLEMENT_MODULE

Source/Runtime/ClientPilot/Private/ClientPilotComponent.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ClientPilot)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1185815"></a>

## UClientPilotBlackboard::InitializeFromProfile

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 18 · prototype

```
void UClientPilotBlackboard::InitializeFromProfile(FString CategoryToUse)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185801)

<a id="sym-1185816"></a>

## UClientPilotBlackboard::AddOrUpdateValue

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 20 · prototype

```
void UClientPilotBlackboard::AddOrUpdateValue(FString KeyName,float Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185806)

<a id="sym-1185817"></a>

## UClientPilotBlackboard::AddOrUpdateValue

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 21 · prototype

```
void UClientPilotBlackboard::AddOrUpdateValue(FString KeyName,int Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185807)

<a id="sym-1185818"></a>

## UClientPilotBlackboard::AddOrUpdateValue

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 22 · prototype

```
void UClientPilotBlackboard::AddOrUpdateValue(FString KeyName,FString Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185808)

<a id="sym-1185819"></a>

## UClientPilotBlackboard::AddOrUpdateValue

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 23 · prototype

```
void UClientPilotBlackboard::AddOrUpdateValue(FString KeyName,FVector Value)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185809)

<a id="sym-1185820"></a>

## UClientPilotBlackboard::GetStringValue

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 25 · prototype

```
FString UClientPilotBlackboard::GetStringValue(FString KeyName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185802)

<a id="sym-1185821"></a>

## UClientPilotBlackboard::GetIntValue

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 26 · prototype

```
int UClientPilotBlackboard::GetIntValue(FString KeyName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185805)

<a id="sym-1185822"></a>

## UClientPilotBlackboard::GetFloatValue

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 27 · prototype

```
float UClientPilotBlackboard::GetFloatValue(FString KeyName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185804)

<a id="sym-1185823"></a>

## UClientPilotBlackboard::GetVectorValue

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 28 · prototype

```
FVector UClientPilotBlackboard::GetVectorValue(FString KeyName)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185803)

<a id="sym-1185824"></a>

## UClientPilotBlackboard::RemoveKey

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 30 · function

```
void UClientPilotBlackboard::RemoveKey(FString Key)
```

Передаёт управление Blackboard.Remove с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Blackboard.Remove(Key)
```

<a id="sym-1185825"></a>

## UClientPilotBlackboard::ResetBlackboard

Source/Runtime/ClientPilot/Public/ClientPilotBlackboard.h, строка 34 · function

```
void UClientPilotBlackboard::ResetBlackboard()
```

Передаёт управление Blackboard.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Blackboard.Empty()
```

<a id="sym-1185826"></a>

## UClientPilotBlackboardManager::GetInstance

Source/Runtime/ClientPilot/Public/ClientPilotBlackboardManager.h, строка 23 · prototype

```
UClientPilotBlackboardManager * UClientPilotBlackboardManager::GetInstance()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185810)

<a id="sym-1185827"></a>

## UClientPilotComponent::UClientPilotComponent

Source/Runtime/ClientPilot/Public/ClientPilotComponent.h, строка 18 · prototype

```
UClientPilotComponent::UClientPilotComponent()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185811)

<a id="sym-1185828"></a>

## UClientPilotComponent::GetBlackboardInstance

Source/Runtime/ClientPilot/Public/ClientPilotComponent.h, строка 19 · prototype

```
UClientPilotBlackboard * UClientPilotComponent::GetBlackboardInstance()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185812)

<a id="sym-1185829"></a>

## UClientPilotComponent::ThinkAndAct

Source/Runtime/ClientPilot/Public/ClientPilotComponent.h, строка 20 · prototype

```
void UClientPilotComponent::ThinkAndAct()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185813)

<a id="sym-1185830"></a>

## UClothConfigCommon::UClothConfigCommon

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothConfig.cpp, строка 6 · function

```
UClothConfigCommon::UClothConfigCommon()
```

AST · строки 6–7

```
7 Пустое тело функции.
```

<a id="sym-1185831"></a>

## UClothConfigCommon::~UClothConfigCommon

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothConfig.cpp, строка 9 · function

```
UClothConfigCommon::~UClothConfigCommon()
```

AST · строки 9–10

```
10 Пустое тело функции.
```

<a id="sym-1185832"></a>

## UClothSharedConfigCommon::UClothSharedConfigCommon

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothConfig.cpp, строка 12 · function

```
UClothSharedConfigCommon::UClothSharedConfigCommon()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-1185833"></a>

## UClothSharedConfigCommon::~UClothSharedConfigCommon

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothConfig.cpp, строка 15 · function

```
UClothSharedConfigCommon::~UClothSharedConfigCommon()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-1185834"></a>

## FClothLODDataCommon::GetParameterMasksForTarget

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData.cpp, строка 10 · function

```
void FClothLODDataCommon::GetParameterMasksForTarget(const uint8 InTarget,TArray<FPointWeightMap * > & OutMasks)
```

AST · строки 10–21

```
14 Перебор — for(FPointWeightMap& Mask : PointWeightMaps)
16   Если (Mask.CurrentTarget == InTarget)
18     Вызывает OutMasks.Add(&Mask)
```

<a id="sym-1185835"></a>

## FClothLODDataCommon::Serialize

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData.cpp, строка 24 · function

```
bool FClothLODDataCommon::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 24–67

```
26 Вызывает Ar.UsingCustomVersion(FClothingAssetCustomVersion::GUID)
29 Если (Ar.IsLoading() || Ar.IsSaving())
31   Объявляет — UScriptStruct* const Struct = FClothLODDataCommon::StaticStruct();
32   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
36 Операция — Ar << TransitionUpSkinData << TransitionDownSkinData
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA
40   Объявляет — const int32 ClothingCustomVersion = Ar.CustomVer(FClothingAssetCustomVersion::GUID);
41   Если (Ar.IsLoading() && ClothingCustomVersion < FClothingAssetCustomVersion::MovePropertiesToCommonBaseClasses)
43     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Migrate maps PhysicalMeshData.GetWeightMap(EWeightMapTargetCommon::MaxDistance).Values = MoveTemp(PhysicalMeshData.MaxDistances_DEPRECATED);
46     Записывает в PhysicalMeshData.GetWeightMap(EWeightMapTargetCommon::BackstopDistance).Values значение MoveTemp(PhysicalMeshData.BackstopDistances_DEPRECATED)
47     Записывает в PhysicalMeshData.GetWeightMap(EWeightMapTargetCommon::BackstopRadius).Values значение MoveTemp(PhysicalMeshData.BackstopRadiuses_DEPRECATED)
48     Записывает в PhysicalMeshData.GetWeightMap(EWeightMapTargetCommon::AnimDriveStiffness).Values значение MoveTemp(PhysicalMeshData.AnimDriveMultipliers_DEPRECATED)
51     Вызывает PointWeightMaps.SetNum(ParameterMasks_DEPRECATED.Num())
52     Цикл — for (int32 i = 0; i < PointWeightMaps.Num(); ++i)
54       Вызывает ParameterMasks_DEPRECATED[i].MigrateTo(PointWeightMaps[i])
56     Вызывает ParameterMasks_DEPRECATED.Empty()
59     Вызывает CollisionData_DEPRECATED.Spheres.Empty()
60     Вызывает CollisionData_DEPRECATED.SphereConnections.Empty()
61     Вызывает CollisionData_DEPRECATED.Convexes.Empty()
62     Вызывает CollisionData_DEPRECATED.Boxes.Empty()
63     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
66 Возвращает true
```

<a id="sym-1185836"></a>

## FClothLODDataCommon::PushWeightsToMesh

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData.cpp, строка 70 · function

```
void FClothLODDataCommon::PushWeightsToMesh()
```

AST · строки 70–81

```
72 Вызывает PhysicalMeshData.ClearWeightMaps()
73 Перебор — for (const FPointWeightMap& Weights : PointWeightMaps)
75   Если (Weights.bEnabled)
77     Объявляет — FPointWeightMap& TargetWeightMap = PhysicalMeshData.FindOrAddWeightMap(Weights.CurrentTarget);
78     Записывает в TargetWeightMap.Values значение Weights.Values
```

<a id="sym-1185837"></a>

## FClothParameterMask_Legacy::FClothParameterMask_Legacy

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData_Legacy.cpp, строка 9 · function

```
FClothParameterMask_Legacy::FClothParameterMask_Legacy()
```

AST · строки 9–15

```
10 Инициализирует — : MaskName(NAME_None) , CurrentTarget(EWeightMapTargetCommon::None) , MaxValue_DEPRECATED(0.0) , MinValue_DEPRECATED(100.0) , bEnabled(false)
15 Пустое тело функции.
```

<a id="sym-1185838"></a>

## FClothParameterMask_Legacy::MigrateTo

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData_Legacy.cpp, строка 17 · function

```
void FClothParameterMask_Legacy::MigrateTo(FPointWeightMap & PointWeightMap)
```

AST · строки 17–25

```
19 Записывает в PointWeightMap.Values значение MoveTemp(Values)
20 Ветка препроцессора — #if WITH_EDITORONLY_DATA
21   Записывает в PointWeightMap.Name значение MaskName
22   Записывает в PointWeightMap.CurrentTarget значение static_cast<uint8>(CurrentTarget)
23   Записывает в PointWeightMap.bEnabled значение bEnabled
```

<a id="sym-1185839"></a>

## UClothLODDataCommon_Legacy::UClothLODDataCommon_Legacy

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData_Legacy.cpp, строка 27 · function

```
UClothLODDataCommon_Legacy::UClothLODDataCommon_Legacy(const FObjectInitializer & Init)
```

AST · строки 27–31

```
28 Инициализирует — : Super(Init) , PhysicalMeshData_DEPRECATED(nullptr)
30 Пустое тело функции.
```

<a id="sym-1185840"></a>

## UClothLODDataCommon_Legacy::~UClothLODDataCommon_Legacy

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData_Legacy.cpp, строка 33 · function

```
UClothLODDataCommon_Legacy::~UClothLODDataCommon_Legacy()
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-1185841"></a>

## UClothLODDataCommon_Legacy::Serialize

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData_Legacy.cpp, строка 36 · function

```
void UClothLODDataCommon_Legacy::Serialize(FArchive & Ar)
```

AST · строки 36–43

```
38 Вызывает Super::Serialize(Ar)
41 Операция — Ar << TransitionUpSkinData << TransitionDownSkinData
```

<a id="sym-1185842"></a>

## UClothLODDataCommon_Legacy::PostLoad

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData_Legacy.cpp, строка 45 · function

```
void UClothLODDataCommon_Legacy::PostLoad()
```

AST · строки 45–55

```
47 Вызывает Super::PostLoad()
49 Если (PhysicalMeshData_DEPRECATED)
51   Вызывает PhysicalMeshData_DEPRECATED->ConditionalPostLoad()
52   Вызывает ClothPhysicalMeshData.MigrateFrom(PhysicalMeshData_DEPRECATED)
53   Записывает в PhysicalMeshData_DEPRECATED значение nullptr
```

<a id="sym-1185843"></a>

## UClothLODDataCommon_Legacy::MigrateTo

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothLODData_Legacy.cpp, строка 57 · function

```
void UClothLODDataCommon_Legacy::MigrateTo(FClothLODDataCommon & LodData)
```

AST · строки 57–80

```
60 Если (PhysicalMeshData_DEPRECATED)
63   Вызывает PhysicalMeshData_DEPRECATED->ConditionalPostLoad()
64   Вызывает LodData.PhysicalMeshData.MigrateFrom(PhysicalMeshData_DEPRECATED)
66 Иначе
69   Вызывает LodData.PhysicalMeshData.MigrateFrom(ClothPhysicalMeshData)
72 Ветка препроцессора — #if WITH_EDITORONLY_DATA
74   Записывает в LodData.PointWeightMaps значение MoveTemp(ParameterMasks)
78 Записывает в LodData.TransitionUpSkinData значение MoveTemp(TransitionUpSkinData)
79 Записывает в LodData.TransitionDownSkinData значение MoveTemp(TransitionDownSkinData)
```

<a id="sym-1185844"></a>

## FClothPhysicalMeshData::FClothPhysicalMeshData

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 10 · function

```
FClothPhysicalMeshData::FClothPhysicalMeshData()
```

AST · строки 10–15

```
11 Инициализирует — : MaxBoneWeights(0) , NumFixedVerts(0)
14 Вызывает ClearWeightMaps()
```

<a id="sym-1185845"></a>

## FClothPhysicalMeshData::MigrateFrom

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 17 · function

```
void FClothPhysicalMeshData::MigrateFrom(FClothPhysicalMeshData & ClothPhysicalMeshData)
```

AST · строки 17–34

```
19 Если (this != &ClothPhysicalMeshData)
21   Записывает в Vertices значение MoveTemp(ClothPhysicalMeshData.Vertices)
22   Записывает в Normals значение MoveTemp(ClothPhysicalMeshData.Normals)
23   Ветка препроцессора — #if WITH_EDITORONLY_DATA
24     Записывает в VertexColors значение MoveTemp(ClothPhysicalMeshData.VertexColors)
26   Записывает в Indices значение MoveTemp(ClothPhysicalMeshData.Indices)
27   Записывает в WeightMaps значение MoveTemp(ClothPhysicalMeshData.WeightMaps)
28   Записывает в InverseMasses значение MoveTemp(ClothPhysicalMeshData.InverseMasses)
29   Записывает в BoneData значение MoveTemp(ClothPhysicalMeshData.BoneData)
30   Записывает в NumFixedVerts значение ClothPhysicalMeshData.NumFixedVerts
31   Записывает в MaxBoneWeights значение ClothPhysicalMeshData.MaxBoneWeights
32   Записывает в SelfCollisionVertexSet значение MoveTemp(ClothPhysicalMeshData.SelfCollisionVertexSet)
```

<a id="sym-1185846"></a>

## FClothPhysicalMeshData::MigrateFrom

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 36 · function

```
void FClothPhysicalMeshData::MigrateFrom(UClothPhysicalMeshDataBase_Legacy * ClothPhysicalMeshDataBase)
```

AST · строки 36–62

```
38 Записывает в Vertices значение MoveTemp(ClothPhysicalMeshDataBase->Vertices)
39 Записывает в Normals значение MoveTemp(ClothPhysicalMeshDataBase->Normals)
40 Ветка препроцессора — #if WITH_EDITORONLY_DATA
41   Записывает в VertexColors значение MoveTemp(ClothPhysicalMeshDataBase->VertexColors)
43 Записывает в Indices значение MoveTemp(ClothPhysicalMeshDataBase->Indices)
44 Записывает в InverseMasses значение MoveTemp(ClothPhysicalMeshDataBase->InverseMasses)
45 Записывает в BoneData значение MoveTemp(ClothPhysicalMeshDataBase->BoneData)
46 Записывает в NumFixedVerts значение ClothPhysicalMeshDataBase->NumFixedVerts
47 Записывает в MaxBoneWeights значение ClothPhysicalMeshDataBase->MaxBoneWeights
48 Вызывает SelfCollisionVertexSet.Empty(ClothPhysicalMeshDataBase->SelfCollisionIndices.Num())
49 Перебор — for (uint32 Index : ClothPhysicalMeshDataBase->SelfCollisionIndices)
51   Вызывает SelfCollisionVertexSet.Add((int32)Index)
54 Объявляет — const TArray<uint32> FloatArrayIds = ClothPhysicalMeshDataBase->GetFloatArrayIds();
55 Перебор — for (uint32 FloatArrayId : FloatArrayIds)
57   Если (TArray<float>* const FloatArray = ClothPhysicalMeshDataBase->GetFloatArray(FloatArrayId))
59     Записывает в FindOrAddWeightMap(FloatArrayId).Values значение MoveTemp(*FloatArray)
```

<a id="sym-1185847"></a>

## FClothPhysicalMeshData::Reset

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 64 · function

```
void FClothPhysicalMeshData::Reset(const int32 InNumVerts,const int32 InNumIndices)
```

AST · строки 64–82

```
66 Вызывает Vertices.Init(FVector3f::ZeroVector, InNumVerts)
67 Вызывает Normals.Init(FVector3f::ZeroVector, InNumVerts)
68 Ветка препроцессора — #if WITH_EDITORONLY_DATA
69   Вызывает VertexColors.Init(FColor::Black, InNumVerts)
71 Вызывает InverseMasses.Init(0.f, InNumVerts)
72 Вызывает BoneData.Reset(InNumVerts)
73 Вызывает BoneData.AddDefaulted(InNumVerts)
74 Вызывает Indices.Init(0, InNumIndices)
76 Вызывает SelfCollisionVertexSet.Reset()
78 Записывает в NumFixedVerts значение 0
79 Записывает в MaxBoneWeights значение 0
81 Вызывает ClearWeightMaps()
```

<a id="sym-1185848"></a>

## FClothPhysicalMeshData::ClearWeightMaps

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 84 · function

```
void FClothPhysicalMeshData::ClearWeightMaps()
```

AST · строки 84–94

```
87 Вызывает WeightMaps.Empty(4)
90 Вызывает AddWeightMap(EWeightMapTargetCommon::MaxDistance)
91 Вызывает AddWeightMap(EWeightMapTargetCommon::BackstopDistance)
92 Вызывает AddWeightMap(EWeightMapTargetCommon::BackstopRadius)
93 Вызывает AddWeightMap(EWeightMapTargetCommon::AnimDriveStiffness)
```

<a id="sym-1185849"></a>

## FClothPhysicalMeshData::BuildSelfCollisionData

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 96 · function

```
void FClothPhysicalMeshData::BuildSelfCollisionData(float SelfCollisionRadius)
```

AST · строки 96–148

```
98 Объявляет — const float SelfCollisionDiamSq = 4.f *SelfCollisionRadius * SelfCollisionRadius;
101 Объявляет — const int32 NumVerts = Vertices.Num();
102 Объявляет — TArray<bool> VertexIsValid;
103 Вызывает VertexIsValid.Init(true, NumVerts)
105 Объявляет — const FPointWeightMap& MaxDistances = GetWeightMap(EWeightMapTargetCommon::MaxDistance);
106 Цикл — for (int32 Index = 0; Index < NumVerts; ++Index)
108   Если (MaxDistances.IsBelowThreshold(Index))
110     Записывает в VertexIsValid[Index] значение false
115 Вызывает SelfCollisionVertexSet.Reset()
116 Цикл — for (int32 V0Index = 0; V0Index < NumVerts; ++V0Index)
118   Если (!VertexIsValid[V0Index])
120     Переходит к следующей итерации — continue;
122   Вызывает SelfCollisionVertexSet.Add(V0Index)
124   Объявляет — const FVector& V0Pos = (FVector)Vertices[V0Index];
127   Цикл — for (int32 V1Index = V0Index + 1; V1Index < NumVerts; ++V1Index)
129     Если (!VertexIsValid[V1Index])
131       Переходит к следующей итерации — continue;
134     Объявляет — const FVector& V1Pos = (FVector)Vertices[V1Index];
135     Объявляет — const float V0ToV1DistSq = (V1Pos - V0Pos).SizeSquared();
136     Если (V0ToV1DistSq < SelfCollisionDiamSq)
143       Записывает в VertexIsValid[V1Index] значение false
144       Переходит к следующей итерации — continue;
```

<a id="sym-1185850"></a>

## FClothPhysicalMeshData::CalculateInverseMasses

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 150 · function

```
void FClothPhysicalMeshData::CalculateInverseMasses()
```

AST · строки 150–212

```
153 Вызывает check(Indices.Num() % 3 == 0)
155 Объявляет — const int32 NumVerts = Vertices.Num();
156 Вызывает InverseMasses.Empty(NumVerts)
157 Вызывает InverseMasses.AddZeroed(NumVerts)
159 Цикл — for (int32 TriBaseIndex = 0; TriBaseIndex < Indices.Num(); TriBaseIndex += 3)
161   Объявляет — const int32 Index0 = Indices[TriBaseIndex];
162   Объявляет — const int32 Index1 = Indices[TriBaseIndex + 1];
163   Объявляет — const int32 Index2 = Indices[TriBaseIndex + 2];
165   Объявляет — const FVector AB = FVector(Vertices[Index1] - Vertices[Index0]);
166   Объявляет — const FVector AC = FVector(Vertices[Index2] - Vertices[Index0]);
167   Объявляет — const float TriArea = FVector::CrossProduct(AB, AC).Size();
169   Обновляет InverseMasses[Index0] операцией += с TriArea
170   Обновляет InverseMasses[Index1] операцией += с TriArea
171   Обновляет InverseMasses[Index2] операцией += с TriArea
174 Записывает в NumFixedVerts значение 0
176 Объявляет — const FPointWeightMap* const MaxDistances = FindWeightMap(EWeightMapTargetCommon::MaxDistance);
177 Объявляет — const TFunction<bool(int32)> IsKinematic = (!MaxDistances || !MaxDistances->Num()) ? TFunction<bool(int32)>([](int32)->bool { return false; }) : TFunction<bool(int32)>([&MaxDistances](int32 Index)->bool { return (*MaxDistances)[Index] < SMALL_NUMBER; });
181 Объявляет — float MassSum = 0.0f;
182 Цикл — for (int32 CurrVertIndex = 0; CurrVertIndex < NumVerts; ++CurrVertIndex)
184   Объявляет — float& InverseMass = InverseMasses[CurrVertIndex];
186   Если (IsKinematic(CurrVertIndex))
188     Записывает в InverseMass значение 0.0f
189     Операция — ++NumFixedVerts
191   Иначе
193     Обновляет MassSum операцией += с InverseMass
197 Если (MassSum > 0.0f)
199   Объявляет — const float MassScale = (float)(NumVerts - NumFixedVerts) / MassSum;
200   Перебор — for (float& InverseMass : InverseMasses)
202     Если (InverseMass != 0.0f)
204       Обновляет InverseMass операцией *= с MassScale
205       Записывает в InverseMass значение 1.0f / InverseMass
```

<a id="sym-1185851"></a>

## FClothPhysicalMeshData::CalculateInverseMasses::__anon40fe290a0102

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 178 · function

```
bool FClothPhysicalMeshData::CalculateInverseMasses::__anon40fe290a0102(int32)
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — []
178 Возвращает false
```

<a id="sym-1185852"></a>

## FClothPhysicalMeshData::CalculateInverseMasses::__anon40fe290a0202

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 179 · function

```
bool FClothPhysicalMeshData::CalculateInverseMasses::__anon40fe290a0202(int32 Index)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [&MaxDistances]
179 Возвращает (*MaxDistances)[Index] < SMALL_NUMBER
```

<a id="sym-1185853"></a>

## FClothPhysicalMeshData::CalculateNumInfluences

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 214 · function

```
void FClothPhysicalMeshData::CalculateNumInfluences()
```

AST · строки 214–236

```
217 Цикл — for (int32 VertIndex = 0; VertIndex < Vertices.Num(); ++VertIndex)
219   Объявляет — FClothVertBoneData& BoneDatum = BoneData[VertIndex];
220   Объявляет — const uint16* BoneIndices = BoneDatum.BoneIndices;
221   Объявляет — const float* BoneWeights = BoneDatum.BoneWeights;
223   Записывает в BoneDatum.NumInfluences значение MAX_TOTAL_INFLUENCES
225   Объявляет — int32 NumInfluences = 0;
226   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
228     Если (BoneWeights[InfluenceIndex] == 0.0f || BoneIndices[InfluenceIndex] == INDEX_NONE)
230       Записывает в BoneDatum.NumInfluences значение NumInfluences
231       Выходит из ближайшего цикла или switch — break;
233     Операция — ++NumInfluences
```

<a id="sym-1185854"></a>

## FClothPhysicalMeshData::CalculateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothPhysicalMeshData.cpp, строка 238 · function

```
void FClothPhysicalMeshData::CalculateTethers(bool bUseEuclideanDistance,bool bUseGeodesicDistance)
```

AST · строки 238–274

```
240 Объявляет — const FPointWeightMap* const MaxDistances = FindWeightMap(EWeightMapTargetCommon::MaxDistance);
241 Объявляет — const FPointWeightMap* const TetherEnds = FindWeightMap(EWeightMapTargetCommon::TetherEndsMask);
243 Если (TetherEnds)
247   Если (bUseEuclideanDistance)
249     Объявляет — constexpr bool bGenerateGeodesic = false;
250     Вызывает EuclideanTethers.GenerateTethers(Vertices, Indices, TetherEnds->Values, bGenerateGeodesic)
252   Если (bUseGeodesicDistance)
254     Объявляет — constexpr bool bGenegateGeodesic = true;
255     Вызывает GeodesicTethers.GenerateTethers(Vertices, Indices, TetherEnds->Values, bGenegateGeodesic)
259 Иначе
259   Если (MaxDistances)
263     Если (bUseEuclideanDistance)
265       Объявляет — constexpr bool bGenerateGeodesic = false;
266       Вызывает EuclideanTethers.GenerateTethers(Vertices, Indices, MaxDistances->Values, bGenerateGeodesic)
268     Если (bUseGeodesicDistance)
270       Объявляет — constexpr bool bGenegateGeodesic = true;
271       Вызывает GeodesicTethers.GenerateTethers(Vertices, Indices, MaxDistances->Values, bGenegateGeodesic)
```

<a id="sym-1185855"></a>

## FClothTetherDataPrivate::FClothTetherDataPrivate

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 17 · prototype

```
FClothTetherDataPrivate::FClothTetherDataPrivate(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,TFunctionRef<bool (int32 Index)> IsKinematic,TFunctionRef<bool (int32 Index)> IsDynamicTetherEnd,TFunctionRef<bool (int32 Index)> IsKinematicTetherEnd,bool bUseGeodesicDistance)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185880)

<a id="sym-1185856"></a>

## FClothTetherDataPrivate::FClothTetherDataPrivate

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 25 · prototype

```
FClothTetherDataPrivate::FClothTetherDataPrivate(TArray<TArray<TPair<float,int32>>> && PerDynamicNodeTethers)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185881)

<a id="sym-1185857"></a>

## FClothTetherDataPrivate::GetBatchedTetherData

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 28 · prototype

```
void FClothTetherDataPrivate::GetBatchedTetherData(TArray<TArray<TTuple<int32,int32,float>>> & Tethers) const
```

[Разбор связанной реализации](symbols-1186.md#sym-1185883)

<a id="sym-1185858"></a>

## FClothTetherDataPrivate::ComputeKinematicNodeIslands

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 33 · prototype

```
void FClothTetherDataPrivate::ComputeKinematicNodeIslands()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185884)

Комментарий исходника

```
Generate an array of unconnected islands from a selection of points.
```

<a id="sym-1185859"></a>

## FClothTetherDataPrivate::GenerateEuclideanTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 37 · prototype

```
void FClothTetherDataPrivate::GenerateEuclideanTethers(const TConstArrayView<FVector3f> & Points)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185885)

Комментарий исходника

```
Generate a map of tethers by following the triangle mesh network
The choice of the tether is determined by the shortest euclidean (beeline) distance.
```

<a id="sym-1185860"></a>

## FClothTetherDataPrivate::GenerateGeodesicTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 41 · prototype

```
void FClothTetherDataPrivate::GenerateGeodesicTethers(const TConstArrayView<FVector3f> & Points,TFunctionRef<bool (int32 Index)> IsKinematic)
```

[Разбор связанной реализации](symbols-1186.md#sym-1185887)

Комментарий исходника

```
Generate a map of tethers by following the triangle mesh network
The choice of the tether is determined by the shortest geodesic (curvature) distance.
```

<a id="sym-1185861"></a>

## FClothTetherDataPrivate::UpdateCounts

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 45 · prototype

```
void FClothTetherDataPrivate::UpdateCounts()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185892)

Комментарий исходника

```
Update TetherNums after computing tethers.
```

<a id="sym-1185862"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 57 · function

```
void FClothTetherData::GenerateTethers(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,const TConstArrayView<float> & MaxDistances,bool bUseGeodesicDistance)
```

AST · строки 57–86

```
64 Если (Points.Num() != MaxDistances.Num())
66   Вызывает Tethers.Empty()
67   Завершает вызов без значения
71 Объявляет — const FClothTetherDataPrivate ClothTetherData(Points, Indices, [&MaxDistances](int32 Node) { return MaxDistances[Node] < FClothTetherDataPrivate::KinematicDistanceThreshold; }, [&MaxDistances](int32 Node) { return MaxDistances[Node] >= FClothTetherDataPrivate::KinematicDistanceThreshold; }, [&MaxDistances](int32 Node) { return MaxDistances[Node] < FClothTetherDataPrivate::KinematicDistanceThreshold; }, bUseGeodesicDistance);
85 Вызывает ClothTetherData.GetBatchedTetherData(Tethers)
```

<a id="sym-1185863"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0102

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 73 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0102(int32 Node)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [&MaxDistances]
74 Возвращает MaxDistances[Node] < FClothTetherDataPrivate::KinematicDistanceThreshold
```

<a id="sym-1185864"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0202

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 77 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0202(int32 Node)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&MaxDistances]
78 Возвращает MaxDistances[Node] >= FClothTetherDataPrivate::KinematicDistanceThreshold
```

<a id="sym-1185865"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0302

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 81 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0302(int32 Node)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [&MaxDistances]
82 Возвращает MaxDistances[Node] < FClothTetherDataPrivate::KinematicDistanceThreshold
```

<a id="sym-1185866"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 88 · function

```
void FClothTetherData::GenerateTethers(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,const TConstArrayView<float> & MaxDistances,const TConstArrayView<float> & TetherEnds,bool bUseGeodesicDistance)
```

AST · строки 88–118

```
96 Если (Points.Num() != MaxDistances.Num())
98   Вызывает Tethers.Empty()
99   Завершает вызов без значения
103 Объявляет — const FClothTetherDataPrivate ClothTetherData(Points, Indices, [&MaxDistances](int32 Node) { return MaxDistances[Node] < FClothTetherDataPrivate::KinematicDistanceThreshold; }, [&MaxDistances](int32 Node) { return MaxDistances[Node] >= FClothTetherDataPrivate::KinematicDistanceThreshold; }, [&TetherEnds](int32 Node) { return TetherEnds[Node] < FClothTetherDataPrivate::KinematicDistanceThreshold; }, bUseGeodesicDistance);
117 Вызывает ClothTetherData.GetBatchedTetherData(Tethers)
```

<a id="sym-1185867"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0402

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 105 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0402(int32 Node)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [&MaxDistances]
106 Возвращает MaxDistances[Node] < FClothTetherDataPrivate::KinematicDistanceThreshold
```

<a id="sym-1185868"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0502

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 109 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0502(int32 Node)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [&MaxDistances]
110 Возвращает MaxDistances[Node] >= FClothTetherDataPrivate::KinematicDistanceThreshold
```

<a id="sym-1185869"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0602

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 113 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0602(int32 Node)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [&TetherEnds]
114 Возвращает TetherEnds[Node] < FClothTetherDataPrivate::KinematicDistanceThreshold
```

<a id="sym-1185870"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 120 · function

```
void FClothTetherData::GenerateTethers(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,const TSet<int32> & KinematicNodes,bool bUseGeodesicDistance)
```

AST · строки 120–149

```
127 Если (KinematicNodes.IsEmpty())
129   Вызывает Tethers.Empty()
130   Завершает вызов без значения
134 Объявляет — const FClothTetherDataPrivate ClothTetherData(Points, Indices, [&KinematicNodes](int32 Node) { return KinematicNodes.Contains(Node); }, [&KinematicNodes](int32 Node) { return !KinematicNodes.Contains(Node); }, [&KinematicNodes](int32 Node) { return KinematicNodes.Contains(Node); }, bUseGeodesicDistance);
148 Вызывает ClothTetherData.GetBatchedTetherData(Tethers)
```

<a id="sym-1185871"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0702

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 136 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0702(int32 Node)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&KinematicNodes]
137 Возвращает KinematicNodes.Contains(Node)
```

<a id="sym-1185872"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0802

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 140 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0802(int32 Node)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [&KinematicNodes]
141 Возвращает !KinematicNodes.Contains(Node)
```

<a id="sym-1185873"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0902

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 144 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0902(int32 Node)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [&KinematicNodes]
145 Возвращает KinematicNodes.Contains(Node)
```

<a id="sym-1185874"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 151 · function

```
void FClothTetherData::GenerateTethers(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,const TSet<int32> & KinematicNodes,const TSet<int32> & FixedEndNodes,const TSet<int32> & DynamicEndNodes,bool bUseGeodesicDistance)
```

AST · строки 151–183

```
160 Если (FixedEndNodes.IsEmpty() || DynamicEndNodes.IsEmpty() || KinematicNodes.IsEmpty())
162   Вызывает Tethers.Empty()
163   Завершает вызов без значения
167 Объявляет — const FClothTetherDataPrivate ClothTetherData(Points, Indices, [&KinematicNodes](int32 Node) { return KinematicNodes.Contains(Node); }, [&KinematicNodes, &DynamicEndNodes](int32 Node) { return DynamicEndNodes.Contains(Node) && !KinematicNodes.Contains(Node); }, [&KinematicNodes, &FixedEndNodes](int32 Node) { return FixedEndNodes.Contains(Node) && KinematicNodes.Contains(Node); }, bUseGeodesicDistance);
181 Вызывает ClothTetherData.GetBatchedTetherData(Tethers)
```

<a id="sym-1185875"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0a02

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 169 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0a02(int32 Node)
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [&KinematicNodes]
170 Возвращает KinematicNodes.Contains(Node)
```

<a id="sym-1185876"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0b02

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 173 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0b02(int32 Node)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [&KinematicNodes, &DynamicEndNodes]
174 Возвращает DynamicEndNodes.Contains(Node) && !KinematicNodes.Contains(Node)
```

<a id="sym-1185877"></a>

## FClothTetherData::GenerateTethers::__anon282b3dac0c02

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 177 · function

```
FClothTetherData::GenerateTethers::__anon282b3dac0c02(int32 Node)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [&KinematicNodes, &FixedEndNodes]
178 Возвращает FixedEndNodes.Contains(Node) && KinematicNodes.Contains(Node)
```

<a id="sym-1185878"></a>

## FClothTetherData::GenerateTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 185 · function

```
void FClothTetherData::GenerateTethers(TArray<TArray<TPair<float,int32>>> && PerDynamicNodeTethers)
```

AST · строки 185–190

```
188 Объявляет — const FClothTetherDataPrivate ClothTetherData(MoveTemp(PerDynamicNodeTethers));
189 Вызывает ClothTetherData.GetBatchedTetherData(Tethers)
```

<a id="sym-1185879"></a>

## FClothTetherData::Serialize

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 192 · function

```
bool FClothTetherData::Serialize(FArchive & Ar)
```

AST · строки 192–205

```
195 Если (Ar.IsLoading() || Ar.IsSaving())
197   Объявляет — UScriptStruct* const Struct = FClothTetherData::StaticStruct();
198   Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)this, Struct, nullptr)
202 Операция — Ar << Tethers
204 Возвращает true
```

<a id="sym-1185880"></a>

## FClothTetherDataPrivate::FClothTetherDataPrivate

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 207 · function

```
FClothTetherDataPrivate::FClothTetherDataPrivate(const TConstArrayView<FVector3f> & Points,const TConstArrayView<uint32> & Indices,TFunctionRef<bool (int32 Index)> IsKinematic,TFunctionRef<bool (int32 Index)> IsDynamicTetherEnd,TFunctionRef<bool (int32 Index)> IsKinematicTetherEnd,bool bUseGeodesicDistance)
```

AST · строки 207–279

```
216 Вызывает NodeToNeighbors.Reserve(Points.Num())
218 Цикл — for (int32 i = 0; i < Indices.Num(); i += 3)
220   Объявляет — const int32 Index0 = Indices[i];
221   Объявляет — const int32 Index1 = Indices[i + 1];
222   Объявляет — const int32 Index2 = Indices[i + 2];
224   Вызывает NodeToNeighbors.FindOrAdd(Index0).Append({ Index1, Index2 })
225   Вызывает NodeToNeighbors.FindOrAdd(Index1).Append({ Index0, Index2 })
226   Вызывает NodeToNeighbors.FindOrAdd(Index2).Append({ Index0, Index1 })
230 Объявляет — TArray<int32> Nodes;
231 Вызывает NodeToNeighbors.GenerateKeyArray(Nodes)
234 Вызывает AllDynamicNodes.Reserve(Points.Num())
235 Вызывает DynamicTetherNodesDynamicIndex.Reserve(Points.Num())
236 Вызывает KinematicTetherNodes.Reserve(Points.Num())
237 Перебор — for (const int32 Node : Nodes)
239   Если (!IsKinematic(Node))
241     Объявляет — const int32 DynamicIndex = AllDynamicNodes.Add(Node);
242     Если (IsDynamicTetherEnd(Node))
244       Вызывает DynamicTetherNodesDynamicIndex.Add(DynamicIndex)
248   Иначе
248     Если (IsKinematicTetherEnd(Node))
250       Вызывает KinematicTetherNodes.Add(Node)
254 Если (KinematicTetherNodes.Num())
257   Вызывает ComputeKinematicNodeIslands()
260   Вызывает TetherSlots.SetNum(DynamicTetherNodesDynamicIndex.Num())
262   Перебор — for (TArray<FTether>& TetherSlot : TetherSlots)
264     Вызывает TetherSlot.Reserve(MaxNumAttachments)
268   Если (!bUseGeodesicDistance)
270     Вызывает GenerateEuclideanTethers(Points)
272   Иначе
274     Вызывает GenerateGeodesicTethers(Points, IsKinematic)
277   Вызывает UpdateCounts()
```

<a id="sym-1185881"></a>

## FClothTetherDataPrivate::FClothTetherDataPrivate

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 281 · function

```
FClothTetherDataPrivate::FClothTetherDataPrivate(TArray<TArray<TPair<float,int32>>> && PerDynamicNodeTethers)
```

AST · строки 281–312

```
283 Вызывает TetherSlots.SetNum(PerDynamicNodeTethers.Num())
286 Вызывает ParallelFor(PerDynamicNodeTethers.Num(), [this, &PerDynamicNodeTethers](int32 Index) { const int32 DynamicNode = Index; TArray<TPair<float, int32>>& ClosestKinematicNodes = PerDynamicNodeTethers[Index]; // Only keep the first MaxNumAttachments closest kinematic nodes if (ClosestKinematicNodes.Num() > MaxNumAttachments) { // Order all by distance, smallest first ClosestKinematicNodes.Sort(); // Shrink the list... but not the array ClosestKinematicNodes.SetNum(MaxNumAttachments, EAllowShrinking::No); } // Finally create the tethers between this dynamic node and the N closests kinematic ones TetherSlots[Index].Reserve(ClosestKinematicNodes.Num()); for (const TPair<float, int32> ClosestKinematicNode : ClosestKinematicNodes) { const float Length = ClosestKinematicNode.Key; const int32 KinematicNode = ClosestKinematicNode.Value; TetherSlots[Index].Emplace(KinematicNode, DynamicNode, Length); } })
311 Вызывает UpdateCounts()
```

<a id="sym-1185882"></a>

## FClothTetherDataPrivate::FClothTetherDataPrivate::__anon282b3dac0d02

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 287 · function

```
FClothTetherDataPrivate::FClothTetherDataPrivate::__anon282b3dac0d02(int32 Index)
```

Лямбда AST · строки 287–309

```
286 Захват лямбды — [this, &PerDynamicNodeTethers]
288 Объявляет — const int32 DynamicNode = Index;
289 Объявляет — TArray<TPair<float, int32>>& ClosestKinematicNodes = PerDynamicNodeTethers[Index];
291 Если (ClosestKinematicNodes.Num() > MaxNumAttachments)
294   Вызывает ClosestKinematicNodes.Sort()
297   Вызывает ClosestKinematicNodes.SetNum(MaxNumAttachments, EAllowShrinking::No)
300 Вызывает TetherSlots[Index].Reserve(ClosestKinematicNodes.Num())
302 Перебор — for (const TPair<float, int32> ClosestKinematicNode : ClosestKinematicNodes)
304   Объявляет — const float Length = ClosestKinematicNode.Key;
305   Объявляет — const int32 KinematicNode = ClosestKinematicNode.Value;
307   Вызывает TetherSlots[Index].Emplace(KinematicNode, DynamicNode, Length)
```

<a id="sym-1185883"></a>

## FClothTetherDataPrivate::GetBatchedTetherData

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 314 · function

```
void FClothTetherDataPrivate::GetBatchedTetherData(TArray<TArray<TTuple<int32,int32,float>>> & Tethers) const
```

AST · строки 314–334

```
317 Объявляет — const int32 NumDynamicNodes = TetherSlots.Num();
318 Объявляет — const int32 MaxNumUsedSlots = TetherNums.Num();
319 Вызывает Tethers.Reset(MaxNumUsedSlots)
320 Вызывает Tethers.SetNum(MaxNumUsedSlots)
322 Цикл — for (int32 Slot = 0; Slot < MaxNumUsedSlots; ++Slot)
324   Вызывает Tethers[Slot].Reserve(TetherNums[Slot])
326   Цикл — for (int32 Index = 0; Index < NumDynamicNodes; ++Index)
328     Если (TetherSlots[Index].IsValidIndex(Slot))
330       Вызывает Tethers[Slot].Emplace(TetherSlots[Index][Slot])
```

<a id="sym-1185884"></a>

## FClothTetherDataPrivate::ComputeKinematicNodeIslands

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 336 · function

```
void FClothTetherDataPrivate::ComputeKinematicNodeIslands()
```

AST · строки 336–419

```
338 Вызывает KinematicNodeIslands.Reset()
340 Объявляет — int32 NextIslandIndex = 0;
341 Объявляет — TArray<int32> FreeIslandIndices;
343 Объявляет — TMap<int32, int32> NodeToIslands;
344 Вызывает NodeToIslands.Reserve(KinematicTetherNodes.Num())
346 Перебор — for (const int32 KinematicNode : KinematicTetherNodes)
349   Объявляет — int32 IslandIndex = TNumericLimits<int32>::Max();
351   Объявляет — const TSet<int32>& NeighborNodes = NodeToNeighbors[KinematicNode];
352   Перебор — for (const int32 NeighborNode : NeighborNodes)
354     Если (const int32* const NeighborIslandIndexPtr = NodeToIslands.Find(NeighborNode))
356       Объявляет — const int32 NeighborIslandIndex = *NeighborIslandIndexPtr;
358       Если (IslandIndex == TNumericLimits<int32>::Max())
361         Записывает в IslandIndex значение NeighborIslandIndex
363       Иначе
363         Если (NeighborIslandIndex != IslandIndex)
366           Объявляет — TArray<int32>& NeighborIsland = KinematicNodeIslands[NeighborIslandIndex];
367           Перебор — for (const int32 NeighborIslandNode : NeighborIsland)
369             Вызывает check(NodeToIslands[NeighborIslandNode] == NeighborIslandIndex)
370             Записывает в NodeToIslands[NeighborIslandNode] значение IslandIndex
372           Вызывает KinematicNodeIslands[IslandIndex].Append(NeighborIsland)
373           Вызывает NeighborIsland.Reset()
374           Вызывает FreeIslandIndices.AddUnique(NeighborIslandIndex)
381   Если (IslandIndex == TNumericLimits<int32>::Max())
383     Если (!FreeIslandIndices.Num())
385       Записывает в IslandIndex значение NextIslandIndex++
386       Вызывает KinematicNodeIslands.SetNum(NextIslandIndex)
388     Иначе
391       Записывает в IslandIndex значение FreeIslandIndices.Pop()
395   Записывает в NodeToIslands.FindOrAdd(KinematicNode) значение IslandIndex
396   Вызывает check(KinematicNodeIslands.IsValidIndex(IslandIndex))
397   Вызывает KinematicNodeIslands[IslandIndex].Add(KinematicNode)
401 Объявляет — int32 TotalNumIslandKinematicNodes = 0;
402 Цикл — for (int32 IslandIndex = 0; IslandIndex < KinematicNodeIslands.Num(); )
404   Объявляет — const int32 NumIslandKinematicNodes = KinematicNodeIslands[IslandIndex].Num();
405   Если (!NumIslandKinematicNodes)
407     Вызывает KinematicNodeIslands.RemoveAtSwap(IslandIndex, EAllowShrinking::No)
410   Иначе
412     Обновляет TotalNumIslandKinematicNodes операцией += с NumIslandKinematicNodes
413     Операция — ++IslandIndex
418 Вызывает check(TotalNumIslandKinematicNodes == KinematicTetherNodes.Num())
```

<a id="sym-1185885"></a>

## FClothTetherDataPrivate::GenerateEuclideanTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 421 · function

```
void FClothTetherDataPrivate::GenerateEuclideanTethers(const TConstArrayView<FVector3f> & Points)
```

AST · строки 421–475

```
423 Вызывает check(KinematicNodeIslands.Num())
426 Вызывает ParallelFor(DynamicTetherNodesDynamicIndex.Num(), [this, &Points](int32 Index) { const int32 DynamicNode = AllDynamicNodes[DynamicTetherNodesDynamicIndex[Index]]; // Measure the distance to all kinematic nodes, and keep the closest from each island TArray<TPair<float, int32>> ClosestKinematicNodes; ClosestKinematicNodes.Reserve(KinematicNodeIslands.Num()); for (const TArray<int32>& KinematicNodeIsland : KinematicNodeIslands) { check(KinematicNodeIsland.Num()); // Island must not be an empty array int32 ClosestKinematicNode = TNumericLimits<int32>::Max(); float ClosestSquareDistance = TNumericLimits<float>::Max(); for (const int32 KinematicNode : KinematicNodeIsland) { const float SquareDistance = (Points[KinematicNode] - Points[DynamicNode]).SizeSquared(); if (SquareDistance < ClosestSquareDistance) { ClosestKinematicNode = KinematicNode; ClosestSquareDistance = SquareDistance; } } check(ClosestKinematicNode != TNumericLimits<int32>::Max()); ClosestKinematicNodes.Emplace(FMath::Sqrt(ClosestSquareDistance), ClosestKinematicNode); } // Only keep the first MaxNumAttachments closest kinematic nodes if (ClosestKinematicNodes.Num() > MaxNumAttachments) { // Order all by distance, smallest first ClosestKinematicNodes.Sort(); // Shrink the list... but not the array ClosestKinematicNodes.SetNum(MaxNumAttachments, EAllowShrinking::No); } // Finally create the tethers between this dynamic node and the N closests kinematic ones TetherSlots[Index].Reserve(ClosestKinematicNodes.Num()); for (const TPair<float, int32> ClosestKinematicNode : ClosestKinematicNodes) { const float Length = ClosestKinematicNode.Key; const int32 KinematicNode = ClosestKinematicNode.Value; TetherSlots[Index].Emplace(KinematicNode, DynamicNode, Length); } })
```

<a id="sym-1185886"></a>

## FClothTetherDataPrivate::GenerateEuclideanTethers::__anon282b3dac0e02

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 427 · function

```
FClothTetherDataPrivate::GenerateEuclideanTethers::__anon282b3dac0e02(int32 Index)
```

Лямбда AST · строки 427–474

```
426 Захват лямбды — [this, &Points]
428 Объявляет — const int32 DynamicNode = AllDynamicNodes[DynamicTetherNodesDynamicIndex[Index]];
431 Объявляет — TArray<TPair<float, int32>> ClosestKinematicNodes;
432 Вызывает ClosestKinematicNodes.Reserve(KinematicNodeIslands.Num())
434 Перебор — for (const TArray<int32>& KinematicNodeIsland : KinematicNodeIslands)
436   Вызывает check(KinematicNodeIsland.Num())
438   Объявляет — int32 ClosestKinematicNode = TNumericLimits<int32>::Max();
439   Объявляет — float ClosestSquareDistance = TNumericLimits<float>::Max();
440   Перебор — for (const int32 KinematicNode : KinematicNodeIsland)
442     Объявляет — const float SquareDistance = (Points[KinematicNode] - Points[DynamicNode]).SizeSquared();
443     Если (SquareDistance < ClosestSquareDistance)
445       Записывает в ClosestKinematicNode значение KinematicNode
446       Записывает в ClosestSquareDistance значение SquareDistance
449   Вызывает check(ClosestKinematicNode != TNumericLimits<int32>::Max())
451   Вызывает ClosestKinematicNodes.Emplace(FMath::Sqrt(ClosestSquareDistance), ClosestKinematicNode)
455 Если (ClosestKinematicNodes.Num() > MaxNumAttachments)
458   Вызывает ClosestKinematicNodes.Sort()
461   Вызывает ClosestKinematicNodes.SetNum(MaxNumAttachments, EAllowShrinking::No)
465 Вызывает TetherSlots[Index].Reserve(ClosestKinematicNodes.Num())
467 Перебор — for (const TPair<float, int32> ClosestKinematicNode : ClosestKinematicNodes)
469   Объявляет — const float Length = ClosestKinematicNode.Key;
470   Объявляет — const int32 KinematicNode = ClosestKinematicNode.Value;
472   Вызывает TetherSlots[Index].Emplace(KinematicNode, DynamicNode, Length)
```

<a id="sym-1185887"></a>

## FClothTetherDataPrivate::GenerateGeodesicTethers

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 477 · function

```
void FClothTetherDataPrivate::GenerateGeodesicTethers(const TConstArrayView<FVector3f> & Points,TFunctionRef<bool (int32 Index)> IsKinematic)
```

AST · строки 477–664

```
480 Вызывает check(KinematicNodeIslands.Num())
483 Объявляет — int32 NumSeeds = 0;
484 Объявляет — TArray<TArray<int32>> SeedIslands;
485 Вызывает SeedIslands.SetNum(KinematicNodeIslands.Num())
487 Цикл — for (int32 IslandIndex = 0; IslandIndex < KinematicNodeIslands.Num(); ++IslandIndex)
489   Объявляет — const TArray<int32>& KinematicNodeIsland = KinematicNodeIslands[IslandIndex];
490   Вызывает SeedIslands[IslandIndex].Reserve(KinematicNodeIsland.Num())
492   Перебор — for (const int32 KinematicNode : KinematicNodeIsland)
494     Объявляет — const TSet<int32>& Neighbors = NodeToNeighbors[KinematicNode];
495     Перебор — for (const int32 Neighbor : Neighbors)
497       Если (!IsKinematic(Neighbor))
499         Вызывает SeedIslands[IslandIndex].Add(KinematicNode)
500         Операция — ++NumSeeds
501         Выходит из ближайшего цикла или switch — break;
508 Объявляет — TArray<int32> Seeds;
509 Вызывает Seeds.Reserve(NumSeeds)
511 Перебор — for (const TArray<int32>& SeedIsland : SeedIslands)
513   Вызывает Seeds.Append(SeedIsland)
515 Вызывает check(Seeds.Num() == NumSeeds)
519 Объявляет — TMap<int32, TMap<int32, float>> GeodesicDistances;
520 Вызывает GeodesicDistances.Reserve(Seeds.Num())
522 Перебор — for (const int32 Seed : Seeds)
524   Объявляет — TMap<int32, float>& SeedGeodesicDistances = GeodesicDistances.Emplace(Seed);
525   Вызывает SeedGeodesicDistances.Reserve(AllDynamicNodes.Num())
527   Перебор — for (const int32 DynamicNode : AllDynamicNodes)
529     Вызывает SeedGeodesicDistances.Emplace(DynamicNode, TNumericLimits<float>::Max())
533 Вызывает ParallelFor(Seeds.Num(), [this, &Seeds, &GeodesicDistances, &Points, &IsKinematic](int32 Index) { const int32 Seed = Seeds[Index]; TMap<int32, float>& SeedGeodesicDistances = GeodesicDistances[Seed]; // Keep track of all visited nodes in a bit array TBitArray<> VisitedNodes(false, Points.Num()); // Priority queue based implementation of the Dijkstra algorithm #define CLOTHTETHERDATA_PROFILE_HEAPSIZE 0 #if CLOTHTETHERDATA_PROFILE_HEAPSIZE static int32 MaxHeapSize = 1; // Record the max heap size #else static const int32 MaxHeapSize = 512; // Set the queue size to something large enough to avoid reallocations in most cases #endif auto LessPredicate = [&SeedGeodesicDistances](int32 Node1, int32 Node2) -> bool { return SeedGeodesicDistances[Node1] < SeedGeodesicDistances[Node2]; // Less for node priority }; TArray<int32> Queue; Queue.Reserve(MaxHeapSize); Queue.Heapify(LessPredicate); // Turn the array into a priority queue // Initiate the graph progression VisitedNodes[Seed] = true; Queue.HeapPush(Seed, LessPredicate); do { int32 ParentNode; Queue.HeapPop(ParentNode, LessPredicate, EAllowShrinking::No); check(VisitedNodes[ParentNode]); const float ParentDistance = (ParentNode != Seed) ? SeedGeodesicDistances[ParentNode] : 0.f; const TSet<int32>& NeighborNodes = NodeToNeighbors[ParentNode]; for (const int32 NeighborNode : NeighborNodes) { check(NeighborNode != ParentNode); // Do not progress onto kinematic nodes if (IsKinematic(NeighborNode)) { continue; } // Update the geodesic distance if this path is a shorter one const float NewDistance = ParentDistance + (Points[NeighborNode] - Points[ParentNode]).Size(); float& GeodesicDistance = SeedGeodesicDistances[NeighborNode]; if (NewDistance < GeodesicDistance) { // Update this path distance GeodesicDistance = NewDistance; // Progress to this node position if it hasn't yet been visited if (!VisitedNodes[NeighborNode]) { VisitedNodes[NeighborNode] = true; Queue.HeapPush(NeighborNode, LessPredicate); #if CLOTHTETHERDATA_PROFILE_HEAPSIZE MaxHeapSize = FMath::Max(Queue.Num(), MaxHeapSize); #endif } } } } while (Queue.Num()); })
608 Вызывает TetherSlots.SetNum(DynamicTetherNodesDynamicIndex.Num())
610 Перебор — for (TArray<FTether>& NewTethers : TetherSlots)
612   Вызывает NewTethers.Reserve(MaxNumAttachments)
616 Вызывает ParallelFor(DynamicTetherNodesDynamicIndex.Num(), [this, &SeedIslands, &GeodesicDistances](int32 Index) { const int32 DynamicNode = AllDynamicNodes[DynamicTetherNodesDynamicIndex[Index]]; // Find the closest seeds in each island TArray<int32, TInlineAllocator<32>> ClosestSeeds; ClosestSeeds.Reserve(KinematicNodeIslands.Num()); for (const TArray<int32>& SeedIsland : SeedIslands) { int32 ClosestSeed = INDEX_NONE; float ClosestDistance = TNumericLimits<float>::Max(); for (const int32 Seed : SeedIsland) { const float Distance = GeodesicDistances[Seed][DynamicNode]; if (Distance < ClosestDistance) { ClosestDistance = Distance; ClosestSeed = Seed; } } if (ClosestSeed != INDEX_NONE) { ClosestSeeds.Add(ClosestSeed); } } // Sort all the tethers for this node based on smallest distance ClosestSeeds.Sort([&GeodesicDistances, DynamicNode](int32 Seed1, int32 Seed2) { return GeodesicDistances[Seed1][DynamicNode] < GeodesicDistances[Seed2][DynamicNode]; }); // Keep only N closest tethers if (ClosestSeeds.Num() > MaxNumAttachments) { ClosestSeeds.SetNum(MaxNumAttachments); } // Add these tethers to the N (or less) available slots for (const int32 Seed : ClosestSeeds) { const float RefLength = GeodesicDistances[Seed][DynamicNode]; TetherSlots[Index].Emplace(Seed, DynamicNode, RefLength); } check(TetherSlots[Index].Num() <= MaxNumAttachments); })
```

<a id="sym-1185888"></a>

## FClothTetherDataPrivate::GenerateGeodesicTethers::__anon282b3dac0f02

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 534 · function

```
FClothTetherDataPrivate::GenerateGeodesicTethers::__anon282b3dac0f02(int32 Index)
```

Лямбда AST · строки 534–605

```
533 Захват лямбды — [this, &Seeds, &GeodesicDistances, &Points, &IsKinematic]
535 Объявляет — const int32 Seed = Seeds[Index];
536 Объявляет — TMap<int32, float>& SeedGeodesicDistances = GeodesicDistances[Seed];
539 Объявляет — TBitArray<> VisitedNodes(false, Points.Num());
542 Операция — #define CLOTHTETHERDATA_PROFILE_HEAPSIZE 0
543 Ветка препроцессора — #if CLOTHTETHERDATA_PROFILE_HEAPSIZE
544   Объявляет — static int32 MaxHeapSize = 1;
545   Ветка препроцессора — #else
546     Объявляет — static const int32 MaxHeapSize = 512;
548 Объявляет — auto LessPredicate = [&SeedGeodesicDistances](int32 Node1, int32 Node2) -> bool { return SeedGeodesicDistances[Node1] < SeedGeodesicDistances[Node2]; // Less for node priority };
553 Объявляет — TArray<int32> Queue;
554 Вызывает Queue.Reserve(MaxHeapSize)
555 Вызывает Queue.Heapify(LessPredicate)
558 Записывает в VisitedNodes[Seed] значение true
559 Вызывает Queue.HeapPush(Seed, LessPredicate)
561 Тело цикла — do
563   Объявляет — int32 ParentNode;
564   Вызывает Queue.HeapPop(ParentNode, LessPredicate, EAllowShrinking::No)
566   Вызывает check(VisitedNodes[ParentNode])
568   Объявляет — const float ParentDistance = (ParentNode != Seed) ? SeedGeodesicDistances[ParentNode] : 0.f;
570   Объявляет — const TSet<int32>& NeighborNodes = NodeToNeighbors[ParentNode];
571   Перебор — for (const int32 NeighborNode : NeighborNodes)
573     Вызывает check(NeighborNode != ParentNode)
576     Если (IsKinematic(NeighborNode))
578       Переходит к следующей итерации — continue;
582     Объявляет — const float NewDistance = ParentDistance + (Points[NeighborNode] - Points[ParentNode]).Size();
584     Объявляет — float& GeodesicDistance = SeedGeodesicDistances[NeighborNode];
586     Если (NewDistance < GeodesicDistance)
589       Записывает в GeodesicDistance значение NewDistance
592       Если (!VisitedNodes[NeighborNode])
594         Записывает в VisitedNodes[NeighborNode] значение true
596         Вызывает Queue.HeapPush(NeighborNode, LessPredicate)
598         Ветка препроцессора — #if CLOTHTETHERDATA_PROFILE_HEAPSIZE
599           Записывает в MaxHeapSize значение FMath::Max(Queue.Num(), MaxHeapSize)
561 Условие продолжения — (Queue.Num())
```

<a id="sym-1185889"></a>

## FClothTetherDataPrivate::GenerateGeodesicTethers::__anon282b3dac0f02::__anon282b3dac1002

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 549 · function

```
bool FClothTetherDataPrivate::GenerateGeodesicTethers::__anon282b3dac0f02::__anon282b3dac1002(int32 Node1, int32 Node2)
```

Лямбда AST · строки 549–551

```
548 Захват лямбды — [&SeedGeodesicDistances]
550 Возвращает SeedGeodesicDistances[Node1] < SeedGeodesicDistances[Node2]
```

<a id="sym-1185890"></a>

## FClothTetherDataPrivate::GenerateGeodesicTethers::__anon282b3dac1102

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 617 · function

```
FClothTetherDataPrivate::GenerateGeodesicTethers::__anon282b3dac1102(int32 Index)
```

Лямбда AST · строки 617–663

```
616 Захват лямбды — [this, &SeedIslands, &GeodesicDistances]
618 Объявляет — const int32 DynamicNode = AllDynamicNodes[DynamicTetherNodesDynamicIndex[Index]];
621 Объявляет — TArray<int32, TInlineAllocator<32>> ClosestSeeds;
622 Вызывает ClosestSeeds.Reserve(KinematicNodeIslands.Num())
624 Перебор — for (const TArray<int32>& SeedIsland : SeedIslands)
626   Объявляет — int32 ClosestSeed = INDEX_NONE;
627   Объявляет — float ClosestDistance = TNumericLimits<float>::Max();
629   Перебор — for (const int32 Seed : SeedIsland)
631     Объявляет — const float Distance = GeodesicDistances[Seed][DynamicNode];
632     Если (Distance < ClosestDistance)
634       Записывает в ClosestDistance значение Distance
635       Записывает в ClosestSeed значение Seed
638   Если (ClosestSeed != INDEX_NONE)
640     Вызывает ClosestSeeds.Add(ClosestSeed)
645 Вызывает ClosestSeeds.Sort([&GeodesicDistances, DynamicNode](int32 Seed1, int32 Seed2) { return GeodesicDistances[Seed1][DynamicNode] < GeodesicDistances[Seed2][DynamicNode]; })
651 Если (ClosestSeeds.Num() > MaxNumAttachments)
653   Вызывает ClosestSeeds.SetNum(MaxNumAttachments)
657 Перебор — for (const int32 Seed : ClosestSeeds)
659   Объявляет — const float RefLength = GeodesicDistances[Seed][DynamicNode];
660   Вызывает TetherSlots[Index].Emplace(Seed, DynamicNode, RefLength)
662 Вызывает check(TetherSlots[Index].Num() <= MaxNumAttachments)
```

<a id="sym-1185891"></a>

## FClothTetherDataPrivate::GenerateGeodesicTethers::__anon282b3dac1102::__anon282b3dac1202

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 646 · function

```
FClothTetherDataPrivate::GenerateGeodesicTethers::__anon282b3dac1102::__anon282b3dac1202(int32 Seed1, int32 Seed2)
```

Лямбда AST · строки 646–648

```
645 Захват лямбды — [&GeodesicDistances, DynamicNode]
647 Возвращает GeodesicDistances[Seed1][DynamicNode] < GeodesicDistances[Seed2][DynamicNode]
```

<a id="sym-1185892"></a>

## FClothTetherDataPrivate::UpdateCounts

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothTetherData.cpp, строка 666 · function

```
void FClothTetherDataPrivate::UpdateCounts()
```

AST · строки 666–682

```
669 Вызывает TetherNums.Reserve(MaxNumAttachments)
670 Перебор — for (const TArray<FTether>& TetherSlot : TetherSlots)
673   Объявляет — const int32 NumUsedSlots = TetherSlot.Num();
674   Вызывает TetherNums.SetNum(FMath::Max(TetherNums.Num(), NumUsedSlots))
677   Цикл — for (int32 UsedSlot = 0; UsedSlot < NumUsedSlots; ++UsedSlot)
679     Операция — ++TetherNums[UsedSlot]
```

<a id="sym-1185893"></a>

## ClothingAssetUtils::UnbindFromSkeletalMesh

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 44 · function

```
void ClothingAssetUtils::UnbindFromSkeletalMesh(const UClothingAssetBase & Asset,USkeletalMesh & SkeletalMesh,const int32 MeshLodIndex,const int32 LodSectionIndex)
```

AST с фрагментами · строки 44–156

```
46 Объявляет — FSkeletalMeshModel* const Mesh = SkeletalMesh.GetImportedModel();
47 Если (!Mesh)
49   Вызывает UE_LOGF(LogClothingAsset, Warning, "UnbindFromSkeletalMesh: Failed to unbind Clothing Data [%ls] from Skeletal Mesh [%ls], the Skeletal Mesh imported model doesn't exist.", *Asset.GetName(), *SkeletalMesh.GetName())
53   Завершает вызов без значения
56 Объявляет — int32 StartMeshLodIndex = 0;
57 Объявляет — int32 EndMeshLodIndex = -1;
58 Если (MeshLodIndex == INDEX_NONE)
60   Обновляет EndMeshLodIndex операцией += с Mesh->LODModels.Num()
62 Иначе
62   Если (Mesh->LODModels.IsValidIndex(MeshLodIndex))
64     Записывает в StartMeshLodIndex значение EndMeshLodIndex = MeshLodIndex
66   Иначе
68     Вызывает UE_LOGF(LogClothingAsset, Warning, "UnbindFromSkeletalMesh: Failed to unbind Clothing Data [%ls] from Skeletal Mesh [%ls], LOD%d doesn't exist.", *Asset.GetName(), *SkeletalMesh.GetName(), MeshLodIndex)
73     Завершает вызов без значения
76 Объявляет — bool bChangedMesh = false;
77 Операция — ON_SCOPE_EXIT // If the mesh changed we need to re-register any components that use it to reflect the changes { if (bChangedMesh) { FScopedSkeletalMeshPostEditChange SkeletalMeshPostEditChange(&SkeletalMesh); } }
84 Цикл — for (int32 LodIndex = StartMeshLodIndex; LodIndex <= EndMeshLodIndex; ++LodIndex)
86   Объявляет — FSkeletalMeshLODModel& LodModel = Mesh->LODModels[LodIndex];
88   Объявляет — int32 StartLodSectionIndex = 0;
89   Объявляет — int32 EndLodSectionIndex = -1;
91   Если (MeshLodIndex == INDEX_NONE || LodSectionIndex == INDEX_NONE)
93     Обновляет EndLodSectionIndex операцией += с LodModel.Sections.Num()
95   Иначе
95     Если (LodModel.Sections.IsValidIndex(LodSectionIndex))
97       Записывает в StartLodSectionIndex значение EndLodSectionIndex = LodSectionIndex
99     Иначе
101       Вызывает UE_LOGF(LogClothingAsset, Warning, "UnbindFromSkeletalMesh: Failed to unbind Clothing Data [%ls] from Skeletal Mesh [%ls], LOD%d section %d doesn't exist.", *Asset.GetName(), *SkeletalMesh.GetName(), MeshLodIndex, LodSectionIndex)
107       Завершает вызов без значения
110   Цикл — for (int32 SectionIndex = EndLodSectionIndex; SectionIndex >= StartLodSectionIndex; --SectionIndex)
112     Объявляет — FSkelMeshSection& Section = LodModel.Sections[SectionIndex];
113     Если (Section.HasClothingData() && Section.ClothingData.AssetGuid == Asset.GetAssetGuid())
116       Если (IsInGameThread() && !bChangedMesh)
118         Вызывает SkeletalMesh.PreEditChange(nullptr)
122       Цикл — for (int32 BiasLodIndex = 0; BiasLodIndex < LodIndex; ++BiasLodIndex)
124         Объявляет — const int32 LodBias = LodIndex - BiasLodIndex;
126         Вызывает UE_CLOGF(Section.ClothMappingDataLODs.IsValidIndex(LodBias) && Section.ClothMappingDataLODs[LodBias].Num(), LogClothingAsset, Verbose, "Removed deformer data for [%ls/%ls], section %d LOD bias = %d, render mesh LOD = %d, sim mesh LOD = %d", *SkeletalMesh.GetName(), *Asset.GetName(), SectionIndex, LodBias, LodIndex, BiasLodIndex)
137       Записывает в Section.ClothingData.AssetGuid значение FGuid()
138       Записывает в Section.ClothingData.AssetLodIndex значение INDEX_NONE
139       Записывает в Section.CorrespondClothAssetIndex значение INDEX_NONE
140       Вызывает Section.ClothMappingDataLODs.Empty()
142       Если (FSkelMeshSourceSectionUserData* const UserSectionData = LodModel.UserSectionsData.Find(Section.OriginalDataSectionIndex))
144         Записывает в UserSectionData->CorrespondClothAssetIndex значение INDEX_NONE
145         Записывает в UserSectionData->ClothingData.AssetLodIndex значение INDEX_NONE
146         Записывает в UserSectionData->ClothingData.AssetGuid значение FGuid()
150       Вызывает ClothingAssetUtils::ClearLODBiasMappings(SkeletalMesh, LodIndex, SectionIndex)
152       Записывает в bChangedMesh значение true
```

<a id="sym-1185894"></a>

## ClothingAssetUtils::HasAnyMeshClothingAssetBindings

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 158 · function

```
bool ClothingAssetUtils::HasAnyMeshClothingAssetBindings(const USkeletalMesh * SkeletalMesh)
```

AST · строки 158–171

```
160 Если (const FSkeletalMeshModel* const MeshModel = SkeletalMesh ? SkeletalMesh->GetImportedModel() : nullptr)
162   Цикл — for (int32 LodIndex = 0; LodIndex < MeshModel->LODModels.Num(); ++LodIndex)
164     Если (MeshModel->LODModels[LodIndex].HasClothData())
166       Возвращает true
170 Возвращает false
```

<a id="sym-1185895"></a>

## ClothingAssetUtils::HasAnyLodMeshClothingAssetBindings

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 173 · function

```
bool ClothingAssetUtils::HasAnyLodMeshClothingAssetBindings(const USkeletalMesh * SkeletalMesh,int32 LodIndex)
```

AST · строки 173–183

```
175 Если (const FSkeletalMeshModel* const MeshModel = SkeletalMesh ? SkeletalMesh->GetImportedModel() : nullptr)
177   Если (MeshModel->LODModels.IsValidIndex(LodIndex) && MeshModel->LODModels[LodIndex].HasClothData())
179     Возвращает true
182 Возвращает false
```

<a id="sym-1185896"></a>

## ClothingAssetUtils::GetAllMeshClothingAssetBindings

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 185 · function

```
void ClothingAssetUtils::GetAllMeshClothingAssetBindings(const USkeletalMesh * SkeletalMesh,TArray<FClothingAssetMeshBinding> & OutBindings)
```

AST · строки 185–206

```
187 Вызывает OutBindings.Empty()
188 Если (!SkeletalMesh)
190   Завершает вызов без значения
192 Если (const FSkeletalMeshModel* MeshModel = SkeletalMesh->GetImportedModel())
194   Объявляет — int32 LODNum = MeshModel->LODModels.Num();
195   Цикл — for (int32 LODIndex = 0; LODIndex < LODNum; ++LODIndex)
197     Объявляет — const FSkeletalMeshLODModel& MeshLODModel = MeshModel->LODModels[LODIndex];
198     Если (MeshLODModel.HasClothData())
200       Объявляет — TArray<FClothingAssetMeshBinding> LodBindings;
201       Вызывает GetAllLodMeshClothingAssetBindings(SkeletalMesh, LodBindings, LODIndex)
202       Вызывает OutBindings.Append(LodBindings)
```

<a id="sym-1185897"></a>

## ClothingAssetUtils::GetAllLodMeshClothingAssetBindings

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 208 · function

```
void ClothingAssetUtils::GetAllLodMeshClothingAssetBindings(const USkeletalMesh * SkeletalMesh,TArray<FClothingAssetMeshBinding> & OutBindings,int32 InLodIndex)
```

AST · строки 208–241

```
210 Вызывает OutBindings.Empty()
211 Если (!SkeletalMesh || !SkeletalMesh->GetImportedModel())
213   Завершает вызов без значения
215 Объявляет — const FSkeletalMeshModel* MeshModel = SkeletalMesh->GetImportedModel();
216 Если (!MeshModel || !MeshModel->LODModels.IsValidIndex(InLodIndex))
218   Завершает вызов без значения
220 Объявляет — const FSkeletalMeshLODModel& MeshLODModel = MeshModel->LODModels[InLodIndex];
222 Если (MeshLODModel.HasClothData())
224   Объявляет — TArray<FClothingAssetMeshBinding> LodBindings;
225   Объявляет — int32 SectionNum = MeshLODModel.Sections.Num();
226   Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionNum; ++SectionIndex)
228     Объявляет — const FSkelMeshSection& Section = MeshLODModel.Sections[SectionIndex];
229     Если (Section.HasClothingData())
231       Объявляет — FClothingAssetMeshBinding ClothBinding;
232       Записывает в ClothBinding.Asset значение SkeletalMesh->GetClothingAsset(Section.ClothingData.AssetGuid)
233       Записывает в ClothBinding.AssetInternalLodIndex значение Section.ClothingData.AssetLodIndex
234       Вызывает check(ClothBinding.AssetInternalLodIndex == Section.ClothingData.AssetLodIndex)
235       Записывает в ClothBinding.LODIndex значение InLodIndex
236       Записывает в ClothBinding.SectionIndex значение SectionIndex
237       Вызывает OutBindings.Add(ClothBinding)
```

<a id="sym-1185898"></a>

## ClothingAssetUtils::UpdateLODBiasMappings

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 243 · function

```
void ClothingAssetUtils::UpdateLODBiasMappings(const UClothingAssetBase & Asset,const USkeletalMesh * SkeletalMesh,const int32 UpdatedLODIndex,const int32 SectionIndex,const bool bSmoothTransition,const bool bUseMultipleInfluences,const float SkinningKernelRadius)
```

AST · строки 243–460

```
252 Вызывает check(SkeletalMesh)
253 Вызывает check(UpdatedLODIndex >= 0)
255 Объявляет — FSkeletalMeshModel* const SkeletalMeshModel = SkeletalMesh->GetImportedModel();
256 Вызывает check(SkeletalMeshModel)
258 Объявляет — const bool bAddMappingsToAnyLOD = (SkeletalMesh->GetClothLODBiasMode() == EClothLODBiasMode::MappingsToAnyLOD);
259 Объявляет — const bool bAddMappingsToMinLOD = (SkeletalMesh->GetClothLODBiasMode() == EClothLODBiasMode::MappingsToMinLOD && SkeletalMesh->GetRayTracingMinLOD() > 0);
261 Объявляет — TIndirectArray<FSkeletalMeshLODModel>& LODModels = SkeletalMeshModel->LODModels;
264 Объявляет — TArray<FVector3f> RenderPositions;
265 Объявляет — TArray<FVector3f> RenderNormals;
266 Объявляет — TArray<FVector3f> RenderTangents;
267 Объявляет — TArray<uint32> RenderIndices;
269 Объявляет — auto PrepareDeformerTargetDescriptor = [&LODModels, &RenderPositions, &RenderNormals, &RenderTangents, &RenderIndices]( int32 LODIndex, int32 SectionIndex) -> ClothingMeshUtils::ClothMeshDesc { FSkeletalMeshLODModel& LODModel = LODModels[LODIndex]; FSkelMeshSection& Section = LODModel.Sections[SectionIndex]; RenderPositions.Reset(Section.SoftVertices.Num()); RenderNormals.Reset(Section.SoftVertices.Num()); RenderTangents.Reset(Section.SoftVertices.Num()); for (const FSoftSkinVertex& SoftSkinVertex : Section.SoftVertices) { RenderPositions.Add(SoftSkinVertex.Position); RenderNormals.Add(SoftSkinVertex.TangentZ); RenderTangents.Add(SoftSkinVertex.TangentX); } const TConstArrayView<uint32> Indices = TConstArrayView<uint32>(LODModel.IndexBuffer).Slice(Section.BaseIndex, Section.NumTriangles * 3); RenderIndices.Reset(Section.NumTriangles * 3); for (uint32 VertexIndex : Indices) { RenderIndices.Add(VertexIndex - Section.BaseVertexIndex); } return ClothingMeshUtils::ClothMeshDesc(RenderPositions, RenderNormals, RenderTangents, RenderIndices); };
299 Объявляет — TArray<FVector3f> SimPositions;
300 Объявляет — TArray<uint32> SimIndices;
301 Объявляет — FPointWeightMap SimMaxDistances;
303 Объявляет — auto PrepareDeformerSourceDescriptor = [&SimPositions, &SimIndices, &SimMaxDistances]( const UClothingAssetBase& ClothingAsset, const int32 LODIndex, FPointWeightMap*& OutMaxDistances) -> ClothingMeshUtils::ClothMeshDesc { TArray<float> TempMaxDistances; ClothingAsset.GetSimulationMesh(LODIndex, SimPositions, SimIndices, TempMaxDistances); if (TempMaxDistances.Num() == SimPositions.Num()) { SimMaxDistances.Values = MoveTemp(TempMaxDistances); OutMaxDistances = &SimMaxDistances; } else { OutMaxDistances = nullptr; // Null max distance will safely disable smoothing transition calculations } return ClothingMeshUtils::ClothMeshDesc(SimPositions, SimIndices); // Calculate averaged normals };
323 Объявляет — int32 MinLOD = 0;
324 Объявляет — int32 MaxLOD = 0;
326 Если (bAddMappingsToAnyLOD)
328   Записывает в MinLOD значение UpdatedLODIndex + 1
329   Записывает в MaxLOD значение LODModels.Num() - 1
331 Иначе
333   Объявляет — const int32 RayTracingMinLOD = SkeletalMesh->GetRayTracingMinLOD();
334   Если (bAddMappingsToMinLOD && LODModels.IsValidIndex(RayTracingMinLOD))
336     Записывает в MinLOD значение MaxLOD = RayTracingMinLOD
339 Если (UpdatedLODIndex < MinLOD && MinLOD <= MaxLOD)
342   Объявляет — FPointWeightMap* MaxDistances;
343   Объявляет — const ClothingMeshUtils::ClothMeshDesc SourceMesh = PrepareDeformerSourceDescriptor(Asset, UpdatedLODIndex, MaxDistances);
347   Цикл — for (int32 LODIndex = MinLOD; LODIndex <= MaxLOD; ++LODIndex)
349     Объявляет — FSkeletalMeshLODModel& LODModel = LODModels[LODIndex];
351     Если (!LODModel.Sections.IsValidIndex(SectionIndex))
353       Переходит к следующей итерации — continue;
356     Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
358     Если (!Section.HasClothingData())
360       Переходит к следующей итерации — continue;
364     Объявляет — const int32 LODBias = LODIndex - UpdatedLODIndex;
365     Вызывает check(LODBias > 0)
367     Вызывает Section.ClothMappingDataLODs.SetNum(FMath::Max(LODBias + 1, Section.ClothMappingDataLODs.Num()))
369     Объявляет — TArray<FMeshToMeshVertData>& MeshToMeshData = Section.ClothMappingDataLODs[LODBias];
370     Вызывает MeshToMeshData.Reset()
373     Объявляет — const ClothingMeshUtils::ClothMeshDesc TargetMesh = PrepareDeformerTargetDescriptor(LODIndex, SectionIndex);
376     Вызывает ClothingMeshUtils::GenerateMeshToMeshVertData( MeshToMeshData, TargetMesh, SourceMesh, MaxDistances, bSmoothTransition, bUseMultipleInfluences, SkinningKernelRadius)
385     Вызывает UE_LOGF(LogClothingAsset, Verbose, "Added deformer data for [%ls/%ls], section %d, LODBias = %d, render mesh LOD = %d, sim mesh LOD = %d", *SkeletalMesh->GetName(), *Asset.GetName(), SectionIndex, LODBias, LODIndex, UpdatedLODIndex)
396 Если (bAddMappingsToAnyLOD || (bAddMappingsToMinLOD && UpdatedLODIndex == SkeletalMesh->GetRayTracingMinLOD()))
398   Объявляет — FSkeletalMeshLODModel& LODModel = LODModels[UpdatedLODIndex];
399   Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
400   Вызывает check(Section.HasClothingData())
403   Объявляет — const ClothingMeshUtils::ClothMeshDesc TargetMesh = PrepareDeformerTargetDescriptor(UpdatedLODIndex, SectionIndex);
406   Цикл — for (int32 LODIndex = 0; LODIndex < UpdatedLODIndex; ++LODIndex)
408     Объявляет — FSkeletalMeshLODModel& SourceLODModel = LODModels[LODIndex];
410     Если (!SourceLODModel.Sections.IsValidIndex(SectionIndex))
412       Переходит к следующей итерации — continue;
415     Объявляет — FSkelMeshSection& SourceSection = SourceLODModel.Sections[SectionIndex];
418     Объявляет — const UClothingAssetBase* const ClothingAsset = SkeletalMesh->GetClothingAsset(SourceSection.ClothingData.AssetGuid);
419     Если (!ClothingAsset)
421       Вызывает UE_LOGF(LogClothingAsset, Warning, "Incomplete raytracing cloth LOD bias mappings generation on [%ls/%ls], section %d, LOD %d due to no clothing data set to LOD %d.", *SkeletalMesh->GetName(), *Asset.GetName(), SectionIndex, UpdatedLODIndex, LODIndex)
427       Переходит к следующей итерации — continue;
431     Объявляет — FPointWeightMap* MaxDistances;
432     Объявляет — const ClothingMeshUtils::ClothMeshDesc SourceMesh = PrepareDeformerSourceDescriptor(*ClothingAsset, LODIndex, MaxDistances);
435     Объявляет — const int32 LODBias = UpdatedLODIndex - LODIndex;
436     Вызывает check(LODBias > 0)
438     Вызывает Section.ClothMappingDataLODs.SetNum(FMath::Max(LODBias + 1, Section.ClothMappingDataLODs.Num()))
439     Объявляет — TArray<FMeshToMeshVertData>& MeshToMeshData = Section.ClothMappingDataLODs[LODBias];
440     Вызывает MeshToMeshData.Reset()
442     Вызывает ClothingMeshUtils::GenerateMeshToMeshVertData( MeshToMeshData, TargetMesh, SourceMesh, MaxDistances, bSmoothTransition, bUseMultipleInfluences, SkinningKernelRadius)
451     Вызывает UE_LOGF(LogClothingAsset, Verbose, "Added deformer data for [%ls/%ls], section %d, LODBias = %d, render mesh LOD = %d, sim mesh LOD = %d", *SkeletalMesh->GetName(), *Asset.GetName(), SectionIndex, LODBias, UpdatedLODIndex, LODIndex)
```

<a id="sym-1185899"></a>

## ClothingAssetUtils::UpdateLODBiasMappings::__anon1d331c240102

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 272 · function

```
ClothingMeshUtils::ClothMeshDesc ClothingAssetUtils::UpdateLODBiasMappings::__anon1d331c240102( int32 LODIndex, int32 SectionIndex)
```

Лямбда AST · строки 272–296

```
269 Захват лямбды — [&LODModels, &RenderPositions, &RenderNormals, &RenderTangents, &RenderIndices]
273 Объявляет — FSkeletalMeshLODModel& LODModel = LODModels[LODIndex];
274 Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
276 Вызывает RenderPositions.Reset(Section.SoftVertices.Num())
277 Вызывает RenderNormals.Reset(Section.SoftVertices.Num())
278 Вызывает RenderTangents.Reset(Section.SoftVertices.Num())
280 Перебор — for (const FSoftSkinVertex& SoftSkinVertex : Section.SoftVertices)
282   Вызывает RenderPositions.Add(SoftSkinVertex.Position)
283   Вызывает RenderNormals.Add(SoftSkinVertex.TangentZ)
284   Вызывает RenderTangents.Add(SoftSkinVertex.TangentX)
287 Объявляет — const TConstArrayView<uint32> Indices = TConstArrayView<uint32>(LODModel.IndexBuffer).Slice(Section.BaseIndex, Section.NumTriangles * 3);
289 Вызывает RenderIndices.Reset(Section.NumTriangles * 3)
290 Перебор — for (uint32 VertexIndex : Indices)
292   Вызывает RenderIndices.Add(VertexIndex - Section.BaseVertexIndex)
295 Возвращает ClothingMeshUtils::ClothMeshDesc(RenderPositions, RenderNormals, RenderTangents, RenderIndices)
```

<a id="sym-1185900"></a>

## ClothingAssetUtils::UpdateLODBiasMappings::__anon1d331c240202

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 307 · function

```
ClothingMeshUtils::ClothMeshDesc ClothingAssetUtils::UpdateLODBiasMappings::__anon1d331c240202( const UClothingAssetBase& ClothingAsset, const int32 LODIndex, FPointWeightMap*& OutMaxDistances)
```

Лямбда AST · строки 307–320

```
303 Захват лямбды — [&SimPositions, &SimIndices, &SimMaxDistances]
308 Объявляет — TArray<float> TempMaxDistances;
309 Вызывает ClothingAsset.GetSimulationMesh(LODIndex, SimPositions, SimIndices, TempMaxDistances)
310 Если (TempMaxDistances.Num() == SimPositions.Num())
312   Записывает в SimMaxDistances.Values значение MoveTemp(TempMaxDistances)
313   Записывает в OutMaxDistances значение &SimMaxDistances
315 Иначе
317   Записывает в OutMaxDistances значение nullptr
319 Возвращает ClothingMeshUtils::ClothMeshDesc(SimPositions, SimIndices)
```

<a id="sym-1185901"></a>

## ClothingAssetUtils::ClearSectionClothingData

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 463 · function

```
void ClothingAssetUtils::ClearSectionClothingData(FSkelMeshSection & Section)
```

AST · строки 463–470

```
465 Записывает в Section.ClothingData.AssetGuid значение FGuid()
466 Записывает в Section.ClothingData.AssetLodIndex значение INDEX_NONE
467 Записывает в Section.CorrespondClothAssetIndex значение INDEX_NONE
469 Вызывает Section.ClothMappingDataLODs.Empty()
```

<a id="sym-1185902"></a>

## ClothingAssetUtils::ClearLODBiasMappings

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 472 · function

```
void ClothingAssetUtils::ClearLODBiasMappings(USkeletalMesh & SkeletalMesh,const int32 UpdatedLodIndex,const int32 SectionIndex)
```

AST · строки 472–504

```
474 Если (FSkeletalMeshModel* const SkeletalMeshModel = SkeletalMesh.GetImportedModel())
476   Если (SkeletalMeshModel->LODModels.IsValidIndex(UpdatedLodIndex))
478     Цикл — for (int32 LODIndex = UpdatedLodIndex + 1; LODIndex < SkeletalMeshModel->LODModels.Num(); ++LODIndex)
480       Объявляет — FSkeletalMeshLODModel& BiasLodModel = SkeletalMeshModel->LODModels[LODIndex];
481       Если (BiasLodModel.Sections.IsValidIndex(SectionIndex))
483         Объявляет — FSkelMeshSection& BiasSection = BiasLodModel.Sections[SectionIndex];
484         Объявляет — const int32 LODBias = LODIndex - UpdatedLodIndex;
486         Если (BiasSection.ClothMappingDataLODs.IsValidIndex(LODBias))
488           Вызывает BiasSection.ClothMappingDataLODs[LODBias].Empty()
490           Объявляет — const UClothingAssetBase* const Asset = SkeletalMesh.GetClothingAsset(BiasSection.ClothingData.AssetGuid);
492           Вызывает UE_LOGF(LogClothingAsset, Verbose, "Removed deformer data for [%ls/%ls], section %d LODBias = %d, render mesh LOD = %d, sim mesh LOD = %d", *SkeletalMesh.GetName(), Asset ? *Asset->GetName() : TEXT("?"), SectionIndex, LODBias, LODIndex, UpdatedLodIndex)
```

<a id="sym-1185903"></a>

## UClothingAssetCommon::UClothingAssetCommon

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 511 · function

```
UClothingAssetCommon::UClothingAssetCommon(const FObjectInitializer & ObjectInitializer)
```

AST · строки 511–520

```
512 Инициализирует — : Super(ObjectInitializer) , PhysicsAsset(nullptr) #if WITH_EDITORONLY_DATA , ClothSimConfig_DEPRECATED(nullptr) , ChaosClothSimConfig_DEPRECATED(nullptr) #endif , ReferenceBoneIndex(0)
519 Пустое тело функции.
```

<a id="sym-1185904"></a>

## UClothingAssetCommon::BindToSkeletalMesh

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 523 · function

```
bool UClothingAssetCommon::BindToSkeletalMesh(USkeletalMesh * InSkelMesh,const int32 InMeshLodIndex,const int32 InSectionIndex,const int32 InAssetLodIndex)
```

AST · строки 523–737

```
530 Перебор — for (UClothLODDataCommon_Legacy* LodDeprecated : ClothLodData_DEPRECATED)
532   Если (LodDeprecated)
534     Вызывает LodDeprecated->ConditionalPostLoad()
536     Объявляет — const int32 Idx = AddNewLod();
537     Вызывает LodDeprecated->MigrateTo(LodData[Idx])
540 Вызывает ClothLodData_DEPRECATED.Empty()
543 Если (InSkelMesh != GetOuter())
545   Объявляет — const FText Error = FText::Format( LOCTEXT("Error_WrongMesh", "Failed to bind clothing asset {0} as the provided mesh is not the owner of this asset."), FText::FromString(GetName()));
548   Вызывает WarningNotification(Error)
549   Возвращает false
553 Если (!LodData.IsValidIndex(InAssetLodIndex))
555   Объявляет — const FText Error = FText::Format( LOCTEXT("Error_NoClothingLod", "Failed to bind clothing asset {0} LOD{1} as LOD{2} does not exist."), FText::FromString(GetName()), InAssetLodIndex, InAssetLodIndex);
560   Вызывает WarningNotification(Error)
561   Возвращает false
565 Если (!InSkelMesh)
567   Объявляет — const FText Error = FText::Format( LOCTEXT("Error_NoMesh", "Failed to bind clothing asset {0} as provided skel mesh does not exist."), FText::FromString(GetName()));
570   Вызывает WarningNotification(Error)
571   Возвращает false
575 Если (!InSkelMesh->GetImportedModel()->LODModels.IsValidIndex(InMeshLodIndex))
577   Объявляет — const FText Error = FText::Format( LOCTEXT("Error_InvalidMeshLOD", "Failed to bind clothing asset {0} as mesh LOD{1} does not exist."), FText::FromString(GetName()), InMeshLodIndex);
581   Вызывает WarningNotification(Error)
582   Возвращает false
585 Объявляет — const int32 NumMapEntries = LodMap.Num();
586 Цикл — for(int MapIndex = 0; MapIndex < NumMapEntries; ++MapIndex)
588   Объявляет — const int32& MappedLod = LodMap[MapIndex];
589   Если (MappedLod == InAssetLodIndex)
591     Объявляет — const FText Error = FText::Format( LOCTEXT("Error_LodMapped", "Failed to bind clothing asset {0} LOD{1} as LOD{2} is already mapped to mesh LOD{3}."), FText::FromString(GetName()), InAssetLodIndex, InAssetLodIndex, MapIndex);
597     Вызывает WarningNotification(Error)
598     Возвращает false
602 Если (LodMap.IsValidIndex(InMeshLodIndex) && LodMap[InMeshLodIndex] != INDEX_NONE)
605   Возвращает false
608 Вызывает CalculateReferenceBoneIndex()
611 Объявляет — FClothLODDataCommon& ClothLodData = LodData[InAssetLodIndex];
612 Объявляет — FSkeletalMeshLODModel& SkelLod = InSkelMesh->GetImportedModel()->LODModels[InMeshLodIndex];
614 Объявляет — FSkelMeshSection& OriginalSection = SkelLod.Sections[InSectionIndex];
617 Объявляет — TArray<FMeshToMeshVertData> MeshToMeshData;
618 Объявляет — TArray<FVector3f> RenderPositions;
619 Объявляет — TArray<FVector3f> RenderNormals;
620 Объявляет — TArray<FVector3f> RenderTangents;
622 Вызывает RenderPositions.Reserve(OriginalSection.SoftVertices.Num())
623 Вызывает RenderNormals.Reserve(OriginalSection.SoftVertices.Num())
624 Вызывает RenderTangents.Reserve(OriginalSection.SoftVertices.Num())
627 Перебор — for(FSoftSkinVertex& UnrealVert : OriginalSection.SoftVertices)
629   Вызывает RenderPositions.Add(UnrealVert.Position)
630   Вызывает RenderNormals.Add(UnrealVert.TangentZ)
631   Вызывает RenderTangents.Add(UnrealVert.TangentX)
634 Объявляет — TArrayView<uint32> IndexView(SkelLod.IndexBuffer);
635 Записывает в IndexView значение IndexView.Slice(OriginalSection.BaseIndex, OriginalSection.NumTriangles * 3)
637 Объявляет — TArray<uint32> RenderIndices;
638 Вызывает RenderIndices.Reserve(OriginalSection.NumTriangles * 3)
639 Перебор — for (uint32 OriginalIndex : IndexView)
641   Объявляет — const int32 TempIndex = (int32)OriginalIndex - (int32)OriginalSection.BaseVertexIndex;
642   Если (ensure(RenderPositions.IsValidIndex(TempIndex)))
644     Вызывает RenderIndices.Add(TempIndex)
648 Объявляет — const ClothingMeshUtils::ClothMeshDesc TargetMesh(RenderPositions, RenderNormals, RenderTangents, RenderIndices);
649 Объявляет — const ClothingMeshUtils::ClothMeshDesc SourceMesh(ClothLodData.PhysicalMeshData.Vertices, ClothLodData.PhysicalMeshData.Indices);
651 Объявляет — const FPointWeightMap* const MaxDistances = ClothLodData.PhysicalMeshData.FindWeightMap(EWeightMapTargetCommon::MaxDistance);
653 Вызывает ClothingMeshUtils::GenerateMeshToMeshVertData(MeshToMeshData, TargetMesh, SourceMesh, MaxDistances, ClothLodData.bSmoothTransition, ClothLodData.bUseMultipleInfluences, ClothLodData.SkinningKernelRadius)
657 Объявляет — TArray<FBoneIndexType> TempBoneMap = OriginalSection.BoneMap;
658 Перебор — for(FName& BoneName : UsedBoneNames)
660   Объявляет — const int32 BoneIndex = InSkelMesh->GetRefSkeleton().FindBoneIndex(BoneName);
661   Если (BoneIndex != INDEX_NONE)
663     Вызывает TempBoneMap.AddUnique(BoneIndex)
668 Записывает в OriginalSection.BoneMap значение TempBoneMap
671 Объявляет — FScopedSkeletalMeshPostEditChange SkeletalMeshPostEditChange(InSkelMesh);
674 Объявляет — uint32 NumLodVertices = 0;
675 Перебор — for(const FSkelMeshSection& CurSection : SkelLod.Sections)
677   Обновляет NumLodVertices операцией += с CurSection.GetNumVertices()
681 Объявляет — int32 AssetIndex = INDEX_NONE;
682 Объявляет — const bool bMeshClothingAssetsWasFound = InSkelMesh->GetMeshClothingAssets().Find(this, AssetIndex);
683 Вызывает check(bMeshClothingAssetsWasFound)
684 Записывает в OriginalSection.CorrespondClothAssetIndex значение AssetIndex
687 Вызывает OriginalSection.ClothMappingDataLODs.SetNum(1)
688 Записывает в OriginalSection.ClothMappingDataLODs[0] значение MeshToMeshData
689 Записывает в OriginalSection.ClothingData.AssetGuid значение AssetGuid
690 Записывает в OriginalSection.ClothingData.AssetLodIndex значение InAssetLodIndex
692 Объявляет — bool bRequireBoneChange = false;
693 Перебор — for(FBoneIndexType& BoneIndex : OriginalSection.BoneMap)
695   Если (!SkelLod.RequiredBones.Contains(BoneIndex))
697     Записывает в bRequireBoneChange значение true
698     Если (InSkelMesh->GetRefSkeleton().IsValidIndex(BoneIndex))
700       Вызывает SkelLod.RequiredBones.Add(BoneIndex)
701       Вызывает SkelLod.ActiveBoneIndices.AddUnique(BoneIndex)
705 Если (bRequireBoneChange)
707   Вызывает SkelLod.RequiredBones.Sort()
708   Вызывает InSkelMesh->GetRefSkeleton().EnsureParentsExistAndSort(SkelLod.ActiveBoneIndices)
713 Цикл с условием — while(LodMap.Num() - 1 < InMeshLodIndex)
715   Вызывает LodMap.Add(INDEX_NONE)
718 Записывает в LodMap[InMeshLodIndex] значение InAssetLodIndex
721 Если (InSkelMesh->GetSupportRayTracing())
723   Вызывает check(LodMap[InMeshLodIndex] == InAssetLodIndex)
724   Вызывает ClothingAssetUtils::UpdateLODBiasMappings( *this, InSkelMesh, InMeshLodIndex, InSectionIndex, ClothLodData.bSmoothTransition, ClothLodData.bUseMultipleInfluences, ClothLodData.SkinningKernelRadius)
734 Возвращает true
```

<a id="sym-1185905"></a>

## UClothingAssetCommon::UpdateAllLODBiasMappings

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 739 · function

```
void UClothingAssetCommon::UpdateAllLODBiasMappings(USkeletalMesh * SkeletalMesh)
```

AST · строки 739–783

```
741 Вызывает check(SkeletalMesh)
743 Объявляет — FSkeletalMeshModel* const SkeletalMeshModel = SkeletalMesh->GetImportedModel();
744 Если (!SkeletalMeshModel)
746   Завершает вызов без значения
750 Объявляет — TIndirectArray<FSkeletalMeshLODModel>& LODModels = SkeletalMeshModel->LODModels;
752 Цикл — for (int32 LODIndex = LODModels.Num() - 1; LODIndex >= 0; --LODIndex) // Iterate in reverse order to allow shrinking the mapping array first
754   Если (LodMap.IsValidIndex(LODIndex) && LodData.IsValidIndex(LodMap[LODIndex]))
756     Объявляет — const FClothLODDataCommon& ClothLodData = LodData[LodMap[LODIndex]];
759     Объявляет — TArray<FSkelMeshSection>& Sections = LODModels[LODIndex].Sections;
761     Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
763       Если (Sections[SectionIndex].ClothingData.AssetGuid == GetAssetGuid())
765         Вызывает Sections[SectionIndex].ClothMappingDataLODs.SetNum(1)
767         Если (SkeletalMesh->GetSupportRayTracing())
770           Вызывает ClothingAssetUtils::UpdateLODBiasMappings( *this, SkeletalMesh, LODIndex, SectionIndex, ClothLodData.bSmoothTransition, ClothLodData.bUseMultipleInfluences, ClothLodData.SkinningKernelRadius)
```

<a id="sym-1185906"></a>

## UClothingAssetCommon::GetSimulationMesh

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 785 · function

```
void UClothingAssetCommon::GetSimulationMesh(const int32 InMeshLodIndex,TArray<FVector3f> & OutPositions,TArray<uint32> & OutIndices,TArray<float> & OutMaxDistances) const
```

AST · строки 785–803

```
787 Вызывает OutPositions.Reset()
788 Вызывает OutIndices.Reset()
789 Вызывает OutMaxDistances.Reset()
791 Если (LodMap.IsValidIndex(InMeshLodIndex) && LodData.IsValidIndex(LodMap[InMeshLodIndex]))
793   Объявляет — const FClothPhysicalMeshData& PhysicalMeshData = LodData[LodMap[InMeshLodIndex]].PhysicalMeshData;
795   Записывает в OutPositions значение PhysicalMeshData.Vertices
796   Записывает в OutIndices значение PhysicalMeshData.Indices
797   Если (const FPointWeightMap* const MaxDistances = PhysicalMeshData.FindWeightMap(EWeightMapTargetCommon::MaxDistance); MaxDistances && MaxDistances->Num() == OutPositions.Num())
800     Записывает в OutMaxDistances значение MaxDistances->Values
```

<a id="sym-1185907"></a>

## UClothingAssetCommon::UnbindFromSkeletalMesh

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 805 · function

```
void UClothingAssetCommon::UnbindFromSkeletalMesh(USkeletalMesh * InSkelMesh,const int32 InMeshLodIndex,const int32 InSectionIndex)
```

AST · строки 805–824

```
808 Если (InMeshLodIndex == INDEX_NONE)
810   Перебор — for (int32& LodMapIndex : LodMap)
812     Записывает в LodMapIndex значение INDEX_NONE
815 Иначе
815   Если (LodMap.IsValidIndex(InMeshLodIndex))
817     Записывает в LodMap[InMeshLodIndex] значение INDEX_NONE
820 Если (InSkelMesh)
822   Вызывает ClothingAssetUtils::UnbindFromSkeletalMesh(*this, *InSkelMesh, InMeshLodIndex, InSectionIndex)
```

<a id="sym-1185908"></a>

## UClothingAssetCommon::ReregisterComponentsUsingClothing

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 826 · function

```
void UClothingAssetCommon::ReregisterComponentsUsingClothing()
```

AST · строки 826–842

```
828 Если (USkeletalMesh* OwnerMesh = Cast<USkeletalMesh>(GetOuter()))
830   Цикл — for(TObjectIterator<USkeletalMeshComponent> It; It; ++It)
832     Если (USkeletalMeshComponent* Component = *It)
834       Если (Component->GetSkeletalMeshAsset() == OwnerMesh)
836         Объявляет — FComponentReregisterContext Context(Component);
```

<a id="sym-1185909"></a>

## UClothingAssetCommon::ForEachInteractorUsingClothing

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 844 · function

```
void UClothingAssetCommon::ForEachInteractorUsingClothing(TFunction<void (UClothingSimulationInteractor *)> Func)
```

AST · строки 844–862

```
846 Если (USkeletalMesh* OwnerMesh = Cast<USkeletalMesh>(GetOuter()))
848   Цикл — for(TObjectIterator<USkeletalMeshComponent> It; It; ++It)
850     Если (USkeletalMeshComponent* Component = *It)
852       Если (Component->GetSkeletalMeshAsset() == OwnerMesh)
854         Если (UClothingSimulationInteractor* CurInteractor = Component->GetClothingSimulationInteractor(GetFName()))
856           Вызывает Func(CurInteractor)
```

<a id="sym-1185910"></a>

## UClothingAssetCommon::ApplyParameterMasks

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 864 · function

```
void UClothingAssetCommon::ApplyParameterMasks(bool bUpdateFixedVertData,bool bInvalidateDerivedDataCache)
```

AST · строки 864–907

```
866 Перебор — for(FClothLODDataCommon& Lod : LodData)
868   Вызывает Lod.PushWeightsToMesh()
871 Вызывает InvalidateFlaggedCachedData(EClothingCachedDataFlagsCommon::InverseMasses | EClothingCachedDataFlagsCommon::Tethers)
874 Объявляет — USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(GetOuter());
876 Если (bUpdateFixedVertData && SkeletalMesh)
878   Если (FSkeletalMeshModel* const Resource = SkeletalMesh->GetImportedModel())
880     Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshPostEditChange(SkeletalMesh);
882     Вызывает SkeletalMesh->PreEditChange(nullptr)
884     Перебор — for (FSkeletalMeshLODModel& LodModel : Resource->LODModels)
886       Перебор — for (FSkelMeshSection& Section : LodModel.Sections)
888         Если (!Section.HasClothingData() || Cast<UClothingAssetCommon>(SkeletalMesh->GetClothingAsset(Section.ClothingData.AssetGuid)) != this)
890           Переходит к следующей итерации — continue;
892         Объявляет — const FClothLODDataCommon& LodDatum = LodData[Section.ClothingData.AssetLodIndex];
893         Объявляет — const FPointWeightMap* const MaxDistances = LodDatum.PhysicalMeshData.FindWeightMap(EWeightMapTargetCommon::MaxDistance);
895         Перебор — for (TArray<FMeshToMeshVertData>& ClothMappingData : Section.ClothMappingDataLODs)
897           Вызывает ClothingMeshUtils::ComputeVertexContributions(ClothMappingData, MaxDistances, LodDatum.bSmoothTransition, LodDatum.bUseMultipleInfluences)
901     Если (bInvalidateDerivedDataCache)
903       Вызывает SkeletalMesh->InvalidateDeriveDataCacheGUID()
```

<a id="sym-1185911"></a>

## UClothingAssetCommon::BuildLodTransitionData

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 909 · function

```
void UClothingAssetCommon::BuildLodTransitionData()
```

AST · строки 909–950

```
911 Объявляет — const int32 NumLods = GetNumLods();
912 Цикл — for(int32 LodIndex = 0; LodIndex < NumLods; ++LodIndex)
914   Объявляет — const bool bHasPrevLod = LodIndex > 0;
915   Объявляет — const bool bHasNextLod = LodIndex < NumLods - 1;
917   Объявляет — FClothLODDataCommon& CurrentLod = LodData[LodIndex];
918   Объявляет — const FClothPhysicalMeshData& CurrentPhysMesh = CurrentLod.PhysicalMeshData;
920   Объявляет — FClothLODDataCommon* const PrevLod = bHasPrevLod ? &LodData[LodIndex - 1] : nullptr;
921   Объявляет — FClothLODDataCommon* const NextLod = bHasNextLod ? &LodData[LodIndex + 1] : nullptr;
923   Объявляет — const int32 CurrentLodNumVerts = CurrentPhysMesh.Vertices.Num();
925   Объявляет — ClothingMeshUtils::ClothMeshDesc CurrentMeshDesc(CurrentPhysMesh.Vertices, CurrentPhysMesh.Normals, CurrentPhysMesh.Indices);
927   Объявляет — const FPointWeightMap* MaxDistances = nullptr;
928   Объявляет — constexpr bool bUseSmoothTransitions = false;
929   Объявляет — constexpr bool bUseMultipleInfluences = false;
930   Объявляет — constexpr float SkinningKernelRadius = 0.f;
932   Если (PrevLod)
934     Объявляет — FClothPhysicalMeshData& PrevPhysMesh = PrevLod->PhysicalMeshData;
935     Вызывает CurrentLod.TransitionUpSkinData.Empty(CurrentLodNumVerts)
936     Объявляет — ClothingMeshUtils::ClothMeshDesc PrevMeshDesc(PrevPhysMesh.Vertices, PrevPhysMesh.Indices);
938     Вызывает ClothingMeshUtils::GenerateMeshToMeshVertData(CurrentLod.TransitionUpSkinData, CurrentMeshDesc, PrevMeshDesc, MaxDistances, bUseSmoothTransitions, bUseMultipleInfluences, SkinningKernelRadius)
941   Если (NextLod)
943     Объявляет — FClothPhysicalMeshData& NextPhysMesh = NextLod->PhysicalMeshData;
944     Вызывает CurrentLod.TransitionDownSkinData.Empty(CurrentLodNumVerts)
945     Объявляет — ClothingMeshUtils::ClothMeshDesc NextMeshDesc(NextPhysMesh.Vertices, NextPhysMesh.Indices);
946     Вызывает ClothingMeshUtils::GenerateMeshToMeshVertData(CurrentLod.TransitionDownSkinData, CurrentMeshDesc, NextMeshDesc, MaxDistances, bUseSmoothTransitions, bUseMultipleInfluences, SkinningKernelRadius)
```

<a id="sym-1185912"></a>

## UClothingAssetCommon::PreEditUndo

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 952 · function

```
void UClothingAssetCommon::PreEditUndo()
```

AST · строки 952–970

```
954 Вызывает Super::PreEditUndo()
957 Если (const USkeletalMesh* const OwnerMesh = Cast<USkeletalMesh>(GetOuter()))
959   Цикл — for (TObjectIterator<USkeletalMeshComponent> It; It; ++It)
961     Если (USkeletalMeshComponent* const Component = *It)
963       Если (Component->GetSkeletalMeshAsset() == OwnerMesh)
965         Вызывает Component->ReleaseAllClothingResources()
```

<a id="sym-1185913"></a>

## UClothingAssetCommon::PostEditUndo

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 972 · function

```
void UClothingAssetCommon::PostEditUndo()
```

AST · строки 972–990

```
974 Вызывает Super::PostEditUndo()
977 Если (const USkeletalMesh* const OwnerMesh = Cast<USkeletalMesh>(GetOuter()))
979   Цикл — for (TObjectIterator<USkeletalMeshComponent> It; It; ++It)
981     Если (USkeletalMeshComponent* const Component = *It)
983       Если (Component->GetSkeletalMeshAsset() == OwnerMesh)
985         Вызывает Component->RecreateClothingActors()
```

<a id="sym-1185914"></a>

## UClothingAssetCommon::GetStats

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 992 · function

```
TArray<TPair<FText,FText>> UClothingAssetCommon::GetStats() const
```

AST · строки 992–1006

```
994 Объявляет — TArray<TPair<FText, FText>> Stats;
996 Цикл — for (int32 LodIndex = 0; LodIndex < LodData.Num(); ++LodIndex)
998   Вызывает Stats.Emplace(FText::Format(LOCTEXT("LodIndexLabel", "LOD {0}"), FText::AsNumber(LodIndex)), FText{})
999   Объявляет — const FClothPhysicalMeshData& PhysMeshData = LodData[LodIndex].PhysicalMeshData;
1000   Вызывает Stats.Emplace(LOCTEXT("SimulVertexCount", "Simul Verts"), FText::AsNumber(PhysMeshData.Vertices.Num() - PhysMeshData.NumFixedVerts))
1001   Вызывает Stats.Emplace(LOCTEXT("FixedVertexCount", "Fixed Verts"), FText::AsNumber(PhysMeshData.NumFixedVerts))
1002   Вызывает Stats.Emplace(LOCTEXT("TriangleCount", "Sim Triangles"), FText::AsNumber(PhysMeshData.Indices.Num() / 3))
1003   Вызывает Stats.Emplace(LOCTEXT("MaxBoneWeights", "Bone Weights"), FText::AsNumber(PhysMeshData.MaxBoneWeights))
1005 Возвращает Stats
```

<a id="sym-1185915"></a>

## UClothingAssetCommon::RefreshBoneMapping

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1009 · function

```
void UClothingAssetCommon::RefreshBoneMapping(USkeletalMesh * InSkelMesh)
```

AST · строки 1009–1029

```
1012 Если (!InSkelMesh)
1014   Завершает вызов без значения
1017 Если (UsedBoneNames.Num() != UsedBoneIndices.Num())
1019   Вызывает UsedBoneIndices.Reset()
1020   Вызывает UsedBoneIndices.AddDefaulted(UsedBoneNames.Num())
1024 Цикл — for(int32 BoneNameIndex = 0; BoneNameIndex < UsedBoneNames.Num(); ++BoneNameIndex)
1026   Объявляет — const int32 BoneIndex = InSkelMesh->GetRefSkeleton().FindBoneIndex(UsedBoneNames[BoneNameIndex]);
1027   Записывает в UsedBoneIndices[BoneNameIndex] значение (BoneIndex != INDEX_NONE) ? BoneIndex : 0
```

<a id="sym-1185916"></a>

## UClothingAssetCommon::CalculateReferenceBoneIndex

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1031 · function

```
void UClothingAssetCommon::CalculateReferenceBoneIndex()
```

AST · строки 1031–1135

```
1034 Записывает в ReferenceBoneIndex значение 0
1037 Операция — typedef TArray<int32> BoneIndexArray;
1040 Объявляет — TArray<BoneIndexArray> PathsToRoot;
1042 Объявляет — const USkeletalMesh* OwnerMesh = Cast<USkeletalMesh>(GetOuter());
1044 Если (OwnerMesh)
1047   Объявляет — TArray<int32> WeightedBones;
1049   Перебор — for(FClothLODDataCommon& CurLod : LodData)
1051     Объявляет — const FClothPhysicalMeshData& MeshData = CurLod.PhysicalMeshData;
1052     Перебор — for(const FClothVertBoneData& VertBoneData : MeshData.BoneData)
1054       Цикл — for(int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
1056         Если (VertBoneData.BoneWeights[InfluenceIndex] > SMALL_NUMBER)
1058           Объявляет — const int32 UnmappedBoneIndex = VertBoneData.BoneIndices[InfluenceIndex];
1059           Вызывает check(UsedBoneIndices.IsValidIndex(UnmappedBoneIndex))
1060           Вызывает WeightedBones.AddUnique(UsedBoneIndices[UnmappedBoneIndex])
1062         Иначе
1065           Выходит из ближайшего цикла или switch — break;
1071   Объявляет — const int32 NumWeightedBones = WeightedBones.Num();
1072   Вызывает PathsToRoot.Reserve(NumWeightedBones)
1075   Объявляет — const FReferenceSkeleton& RefSkel = OwnerMesh->GetRefSkeleton();
1076   Цикл — for(int32 WeightedBoneIndex = 0; WeightedBoneIndex < NumWeightedBones; ++WeightedBoneIndex)
1078     Вызывает PathsToRoot.AddDefaulted()
1079     Объявляет — BoneIndexArray& Path = PathsToRoot.Last();
1081     Объявляет — int32 CurrentBone = WeightedBones[WeightedBoneIndex];
1082     Вызывает Path.Add(CurrentBone)
1084     Цикл с условием — while(CurrentBone != 0 && CurrentBone != INDEX_NONE)
1086       Записывает в CurrentBone значение RefSkel.GetParentIndex(CurrentBone)
1087       Вызывает Path.Add(CurrentBone)
1092   Перебор — for(BoneIndexArray& Path : PathsToRoot)
1094     Вызывает Algo::Reverse(Path)
1098   Объявляет — const int32 NumPaths = PathsToRoot.Num();
1099   Если (NumPaths > 0)
1101     Объявляет — BoneIndexArray& FirstPath = PathsToRoot[0];
1103     Объявляет — const int32 FirstPathSize = FirstPath.Num();
1104     Цикл — for(int32 PathEntryIndex = 0; PathEntryIndex < FirstPathSize; ++PathEntryIndex)
1106       Объявляет — const int32 CurrentQueryIndex = FirstPath[PathEntryIndex];
1107       Объявляет — bool bValidRoot = true;
1109       Цикл — for(int32 PathIndex = 1; PathIndex < NumPaths; ++PathIndex)
1111         Если (!PathsToRoot[PathIndex].Contains(CurrentQueryIndex))
1113           Записывает в bValidRoot значение false
1114           Выходит из ближайшего цикла или switch — break;
1118       Если (bValidRoot)
1120         Записывает в ReferenceBoneIndex значение CurrentQueryIndex
1122       Иначе
1125         Выходит из ближайшего цикла или switch — break;
1129   Иначе
1132     Записывает в ReferenceBoneIndex значение 0
```

<a id="sym-1185917"></a>

## UClothingAssetCommon::IsValidLod

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1137 · function

```
bool UClothingAssetCommon::IsValidLod(int32 InLodIndex) const
```

Возвращает результат LodData.IsValidIndex с аргументами InLodIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1137–1140

```
1139 Возвращает LodData.IsValidIndex(InLodIndex)
```

<a id="sym-1185918"></a>

## UClothingAssetCommon::GetNumLods

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1142 · function

```
int32 UClothingAssetCommon::GetNumLods() const
```

Возвращает результат LodData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1142–1145

```
1144 Возвращает LodData.Num()
```

<a id="sym-1185919"></a>

## UClothingAssetCommon::PostLoad

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1147 · function

```
void UClothingAssetCommon::PostLoad()
```

AST · строки 1147–1372

```
1149 Вызывает Super::PostLoad()
1151 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1155   Перебор — for (UClothLODDataCommon_Legacy* LodDeprecated : ClothLodData_DEPRECATED)
1157     Если (LodDeprecated)
1159       Вызывает LodDeprecated->ConditionalPostLoad()
1161       Объявляет — const int32 Idx = AddNewLod();
1162       Вызывает LodDeprecated->MigrateTo(LodData[Idx])
1165   Вызывает ClothLodData_DEPRECATED.Empty()
1167   Объявляет — const int32 AnimPhysCustomVersion = GetLinkerCustomVersion(FAnimPhysObjectVersion::GUID);
1168   Если (AnimPhysCustomVersion < FAnimPhysObjectVersion::AddedClothingMaskWorkflow)
1171     Перебор — for (FClothLODDataCommon& Lod : LodData)
1173       Объявляет — const FClothPhysicalMeshData& PhysMesh = Lod.PhysicalMeshData;
1177       Вызывает Lod.PointWeightMaps.Reset(3)
1180       Объявляет — const FPointWeightMap* const MaxDistances = PhysMesh.FindWeightMap(EWeightMapTargetCommon::MaxDistance);
1181       Если (MaxDistances)
1183         Вызывает Lod.PointWeightMaps.AddDefaulted()
1184         Объявляет — FPointWeightMap& MaxDistanceMask = Lod.PointWeightMaps.Last();
1185         Вызывает MaxDistanceMask.Initialize(*MaxDistances, EWeightMapTargetCommon::MaxDistance)
1190       Объявляет — const FPointWeightMap* const BackstopRadiuses = PhysMesh.FindWeightMap(EWeightMapTargetCommon::BackstopRadius);
1191       Если (BackstopRadiuses && !BackstopRadiuses->IsZeroed())
1194         Вызывает Lod.PointWeightMaps.AddDefaulted()
1195         Объявляет — FPointWeightMap& BackstopRadiusMask = Lod.PointWeightMaps.Last();
1196         Вызывает BackstopRadiusMask.Initialize(*BackstopRadiuses, EWeightMapTargetCommon::BackstopRadius)
1199         Вызывает Lod.PointWeightMaps.AddDefaulted()
1200         Объявляет — FPointWeightMap& BackstopDistanceMask = Lod.PointWeightMaps.Last();
1201         Объявляет — const FPointWeightMap& BackstopDistances = PhysMesh.GetWeightMap(EWeightMapTargetCommon::BackstopDistance);
1202         Вызывает BackstopDistanceMask.Initialize(BackstopDistances, EWeightMapTargetCommon::BackstopDistance)
1207     Вызывает SetFlags(RF_Transactional)
1210   Объявляет — const int32 ClothingCustomVersion = GetLinkerCustomVersion(FClothingAssetCustomVersion::GUID);
1212   Если (ClothingCustomVersion < FClothingAssetCustomVersion::AddVertexColorsToPhysicalMesh)
1214     Перебор — for (FClothLODDataCommon& Lod : LodData)
1216       Объявляет — const int32 NumVerts = Lod.PhysicalMeshData.Vertices.Num();
1218       Вызывает Lod.PhysicalMeshData.VertexColors.Reset()
1219       Вызывает Lod.PhysicalMeshData.VertexColors.AddUninitialized(NumVerts)
1220       Цикл — for (int32 VertIdx = 0; VertIdx < NumVerts; VertIdx++)
1222         Записывает в Lod.PhysicalMeshData.VertexColors[VertIdx] значение FColor::White
1227   Объявляет — EClothingCachedDataFlagsCommon ClothingCachedDataFlags = EClothingCachedDataFlagsCommon::None;
1229   Если (USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(GetOuter()))
1233     Если (SkeletalMesh->GetLinkerCustomVersion(FSkeletalMeshCustomVersion::GUID) < FSkeletalMeshCustomVersion::CachedClothInverseMasses)
1235       Обновляет ClothingCachedDataFlags операцией |= с EClothingCachedDataFlagsCommon::All
1239   Если (AnimPhysCustomVersion < FAnimPhysObjectVersion::CacheClothMeshInfluences)
1241     Обновляет ClothingCachedDataFlags операцией |= с EClothingCachedDataFlagsCommon::NumInfluences
1247   Перебор — for (auto& ClothConfig : ClothConfigs)
1249     Если (ClothConfig.Value)
1251       Вызывает ClothConfig.Value->ConditionalPostLoad()
1255   Если (ClothSimConfig_DEPRECATED)
1257     Вызывает ClothSimConfig_DEPRECATED->ConditionalPostLoad()
1258     Вызывает ClothSimConfig_DEPRECATED->Rename(nullptr, nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
1260   Если (ChaosClothSimConfig_DEPRECATED)
1262     Вызывает ChaosClothSimConfig_DEPRECATED->ConditionalPostLoad()
1263     Вызывает ChaosClothSimConfig_DEPRECATED->Rename(nullptr, nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
1265   Если (ClothSharedSimConfig_DEPRECATED)
1267     Вызывает ClothSharedSimConfig_DEPRECATED->ConditionalPostLoad()
1268     Вызывает ClothSharedSimConfig_DEPRECATED->Rename(nullptr, nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
1271   Если (AddClothConfigs())
1274     Обновляет ClothingCachedDataFlags операцией |= с EClothingCachedDataFlagsCommon::All
1278   Объявляет — bool bMigrateSharedConfigToConfig = true;
1280   Если (ClothingCustomVersion < FClothingAssetCustomVersion::MovePropertiesToCommonBaseClasses)
1283     Перебор — for (auto& ClothConfig : ClothConfigs)
1285       Если (UClothConfigCommon* const ClothConfigCommon = Cast<UClothConfigCommon>(ClothConfig.Value))
1287         Вызывает ClothConfigCommon->ConditionalPostLoad()
1288         Вызывает ClothConfigCommon->MigrateFrom(ClothConfig_DEPRECATED)
1291     Записывает в bMigrateSharedConfigToConfig значение false
1293   Иначе
1296     Если (ClothSimConfig_DEPRECATED)
1299       Если (const UClothConfigCommon* const ClothSimConfigCommon = Cast<UClothConfigCommon>(ClothSimConfig_DEPRECATED))
1301         Объявляет — FClothConfig_Legacy ClothConfigLegacy;
1302         Если (ClothSimConfigCommon->MigrateTo(ClothConfigLegacy))
1304           Перебор — for (auto& ClothConfig : ClothConfigs)
1306             Если (UClothConfigCommon* const ClothConfigCommon = Cast<UClothConfigCommon>(ClothConfig.Value))
1308               Вызывает ClothConfigCommon->ConditionalPostLoad()
1309               Вызывает ClothConfigCommon->MigrateFrom(ClothConfigLegacy)
1315       Вызывает SetClothConfig(ToRawPtr(ClothSimConfig_DEPRECATED))
1316       Записывает в ClothSimConfig_DEPRECATED значение nullptr
1317       Записывает в bMigrateSharedConfigToConfig значение false
1319     Если (ChaosClothSimConfig_DEPRECATED)
1321       Вызывает SetClothConfig(ToRawPtr(ChaosClothSimConfig_DEPRECATED))
1322       Записывает в ChaosClothSimConfig_DEPRECATED значение nullptr
1323       Записывает в bMigrateSharedConfigToConfig значение false
1325     Если (ClothSharedSimConfig_DEPRECATED)
1327       Вызывает SetClothConfig(ToRawPtr(ClothSharedSimConfig_DEPRECATED))
1328       Записывает в ClothSharedSimConfig_DEPRECATED значение nullptr
1329       Записывает в bMigrateSharedConfigToConfig значение false
1334   Вызывает PropagateSharedConfigs(bMigrateSharedConfigToConfig)
1337   Объявляет — const int32 FortniteReleaseBranchCustomObjectVersion = GetLinkerCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID);
1338   Объявляет — const int32 SpecialProjectBranchObjectVersion = GetLinkerCustomVersion(FUE5SpecialProjectStreamObjectVersion::GUID);
1339   Если (SpecialProjectBranchObjectVersion < FUE5SpecialProjectStreamObjectVersion::ChaosClothRemoveKinematicTethers)
1341     Обновляет ClothingCachedDataFlags операцией |= с EClothingCachedDataFlagsCommon::Tethers
1344   Если (FortniteReleaseBranchCustomObjectVersion < FFortniteReleaseBranchCustomObjectVersion::ChaosClothAddTethersToCachedData && SpecialProjectBranchObjectVersion < FUE5SpecialProjectStreamObjectVersion::ChaosClothAddTethersToCachedData)
1347     Обновляет ClothingCachedDataFlags операцией |= с EClothingCachedDataFlagsCommon::Tethers
1350     Если (USkeletalMesh* const OwnerMesh = Cast<USkeletalMesh>(GetOuter()))
1352       Вызывает RefreshBoneMapping(OwnerMesh)
1353       Вызывает CalculateReferenceBoneIndex()
1358   Если (ClothingCachedDataFlags != EClothingCachedDataFlagsCommon::None)
1361     Вызывает InvalidateFlaggedCachedData(ClothingCachedDataFlags)
1364   Объявляет — const int32 PhysicsObjectVersion = GetLinkerCustomVersion(FPhysicsObjectVersion::GUID);
1365   Объявляет — const int32 FortniteMainBranchObjectVersion = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID);
1366   Если (PhysicsObjectVersion < FPhysicsObjectVersion::ChaosClothFixLODTransitionMaps || FortniteMainBranchObjectVersion < FFortniteMainBranchObjectVersion::ChaosClothFixLODTransitionMaps)
1369     Вызывает BuildLodTransitionData()
```

<a id="sym-1185920"></a>

## UClothingAssetCommon::DeclareConstructClasses

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1375 · function

```
void UClothingAssetCommon::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

AST · строки 1375–1392

```
1377 Вызывает Super::DeclareConstructClasses(OutConstructClasses, SpecificSubclass)
1378 Объявляет — const TArray<IClothingSimulationFactoryClassProvider*> ClassProviders = IModularFeatures::Get().GetModularFeatureImplementations<IClothingSimulationFactoryClassProvider>(IClothingSimulationFactoryClassProvider::FeatureName);
1380 Перебор — for (IClothingSimulationFactoryClassProvider* Provider : ClassProviders)
1382   Вызывает check(Provider)
1383   Если (UClass* const ClothingSimulationFactoryClass = *TSubclassOf<class UClothingSimulationFactory>(Provider->GetClothingSimulationFactoryClass()))
1385     Объявляет — const UClothingSimulationFactory* const ClothingSimulationFactory = ClothingSimulationFactoryClass->GetDefaultObject<UClothingSimulationFactory>();
1386     Перебор — for (TSubclassOf<UClothConfigBase> ClothConfigClass : ClothingSimulationFactory->GetClothConfigClasses())
1388       Вызывает OutConstructClasses.Add(FTopLevelAssetPath(ClothConfigClass))
```

<a id="sym-1185921"></a>

## UClothingAssetCommon::Serialize

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1395 · function

```
void UClothingAssetCommon::Serialize(FArchive & Ar)
```

AST · строки 1395–1403

```
1397 Вызывает Super::Serialize(Ar)
1398 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
1399 Вызывает Ar.UsingCustomVersion(FClothingAssetCustomVersion::GUID)
1400 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1401 Вызывает Ar.UsingCustomVersion(FPhysicsObjectVersion::GUID)
1402 Вызывает Ar.UsingCustomVersion(FUE5SpecialProjectStreamObjectVersion::GUID)
```

<a id="sym-1185922"></a>

## UClothingAssetCommon::AddClothConfigs

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1405 · function

```
bool UClothingAssetCommon::AddClothConfigs()
```

AST · строки 1405–1468

```
1407 Объявляет — bool bNewConfigAdded = false;
1409 Объявляет — const TArray<IClothingSimulationFactoryClassProvider*> ClassProviders = IModularFeatures::Get().GetModularFeatureImplementations<IClothingSimulationFactoryClassProvider>(IClothingSimulationFactoryClassProvider::FeatureName);
1412 Перебор — for (IClothingSimulationFactoryClassProvider* Provider : ClassProviders)
1414   Вызывает check(Provider)
1415   Если (UClass* const ClothingSimulationFactoryClass = *TSubclassOf<class UClothingSimulationFactory>(Provider->GetClothingSimulationFactoryClass()))
1417     Объявляет — const UClothingSimulationFactory* const ClothingSimulationFactory = ClothingSimulationFactoryClass->GetDefaultObject<UClothingSimulationFactory>();
1418     Если (!ClothingSimulationFactory || !ClothingSimulationFactory->SupportsAsset(this))
1420       Переходит к следующей итерации — continue;
1422     Перебор — for (TSubclassOf<UClothConfigBase> ClothConfigClass : ClothingSimulationFactory->GetClothConfigClasses())
1424       Объявляет — const FName ClothConfigName = ClothConfigClass->GetFName();
1426       Объявляет — TObjectPtr<UClothConfigBase>* const ClothConfigPtr = ClothConfigs.Find(ClothConfigName);
1427       Если (!ClothConfigPtr || !*ClothConfigPtr)
1430         Вызывает checkf(!StaticFindObject(ClothConfigClass, this, *ClothConfigClass->GetName(), EFindObjectFlags::ExactClass), TEXT("Found an existing instance of ClothConfigClass in %s. Class:%s"), *GetPathNameSafe(this), *ClothConfigClass->GetName())
1431         Объявляет — UClothConfigBase* const ClothConfig = NewObject<UClothConfigBase>(this, ClothConfigClass, ClothConfigClass->GetFName(), RF_Transactional);
1436         Если (UClothConfigCommon* const ClothConfigCommon = Cast<UClothConfigCommon>(ClothConfig))
1438           Перебор — for (auto ClothConfigPair : ClothConfigs)
1440             Если (const UClothConfigCommon* SourceConfig = Cast<UClothConfigCommon>(ClothConfigPair.Value))
1442               Объявляет — FClothConfig_Legacy LegacyConfig;
1443               Если (SourceConfig->MigrateTo(LegacyConfig))
1445                 Вызывает ClothConfigCommon->MigrateFrom(LegacyConfig)
1446                 Выходит из ближайшего цикла или switch — break;
1453         Вызывает check(ClothConfig)
1454         Если (ClothConfigPtr)
1456           Записывает в *ClothConfigPtr значение ClothConfig
1458         Иначе
1460           Вызывает ClothConfigs.Emplace(ClothConfigName, ClothConfig)
1462         Записывает в bNewConfigAdded значение true
1467 Возвращает bNewConfigAdded
```

<a id="sym-1185923"></a>

## UClothingAssetCommon::PropagateSharedConfigs

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1470 · function

```
void UClothingAssetCommon::PropagateSharedConfigs(bool bMigrateSharedConfigToConfig)
```

AST · строки 1470–1556

```
1473 Если (USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(GetOuter()))
1475   Объявляет — const TArray<UClothingAssetBase*>& ClothingAssets = SkeletalMesh->GetMeshClothingAssets();
1478   Объявляет — decltype(ClothConfigs) ClothSharedConfigs;
1480   Перебор — for (const UClothingAssetBase* ClothingAssetBase : ClothingAssets)
1482     Если (ClothingAssetBase == static_cast<UClothingAssetBase* >(this))
1484       Переходит к следующей итерации — continue;
1488     Если (const UClothingAssetCommon* const ClothingAsset = Cast<UClothingAssetCommon>(ClothingAssetBase))
1491       Объявляет — const int32 Max = ClothSharedConfigs.Num() + ClothingAsset->ClothConfigs.Num();
1492       Вызывает ClothSharedConfigs.Reserve(Max)
1495       Перебор — for (const auto& ClothSharedConfigItem : ClothingAsset->ClothConfigs)
1497         Если (Cast<UClothSharedConfigCommon>(ClothSharedConfigItem.Value) && // Only needs shared configs !ClothSharedConfigs.Find(ClothSharedConfigItem.Key))
1500           Вызывает ClothSharedConfigs.Add(ClothSharedConfigItem)
1507   Перебор — for (const auto& ClothSharedConfigItem : ClothSharedConfigs)
1510     Если (TObjectPtr<UClothConfigBase>* const ClothConfigBase = ClothConfigs.Find(ClothSharedConfigItem.Key))
1513       Записывает в *ClothConfigBase значение ClothSharedConfigItem.Value
1515     Иначе
1518       Вызывает ClothConfigs.Add(ClothSharedConfigItem)
1523   Перебор — for (TPair<FName, TObjectPtr<UClothConfigBase>>& ClothSharedConfigItem : ClothConfigs)
1525     Если (UClothSharedConfigCommon* const ClothSharedConfig = Cast<UClothSharedConfigCommon>(ClothSharedConfigItem.Value))
1528       Если (bMigrateSharedConfigToConfig)
1530         Перебор — for (const TPair<FName, TObjectPtr<UClothConfigBase>>& ClothConfigItem : ClothConfigs)
1532           Если (Cast<UClothSharedConfigCommon>(ClothConfigItem.Value))
1534             Переходит к следующей итерации — continue;
1536           Если (UClothConfigCommon* const ClothConfig = Cast<UClothConfigCommon>(ClothConfigItem.Value))
1538             Вызывает ClothConfig->MigrateFrom(ClothSharedConfig)
1543       Если (Cast<UClothingAssetCommon>(ClothSharedConfig->GetOuter()))
1545         Вызывает ClothSharedConfig->Rename(nullptr, SkeletalMesh, REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
1549       Если (ClothSharedConfig->GetOuter() != SkeletalMesh)
1551         Записывает в ClothSharedConfigItem.Value значение DuplicateObject<UClothSharedConfigCommon>(ClothSharedConfig, SkeletalMesh, ClothSharedConfig->GetFName())
```

<a id="sym-1185924"></a>

## UClothingAssetCommon::PostUpdateAllAssets

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1558 · function

```
void UClothingAssetCommon::PostUpdateAllAssets()
```

AST · строки 1558–1573

```
1561 Объявляет — const bool bInvalidateCachedData = AddClothConfigs();
1564 Вызывает PropagateSharedConfigs()
1566 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1568   Если (bInvalidateCachedData)
1570     Вызывает InvalidateAllCachedData()
```

<a id="sym-1185925"></a>

## UClothingAssetCommon::InvalidateFlaggedCachedData

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1577 · function

```
void UClothingAssetCommon::InvalidateFlaggedCachedData(EClothingCachedDataFlagsCommon Flags)
```

AST · строки 1577–1656

```
1579 Объявляет — const bool bNeedsInverseMasses = EnumHasAllFlags((EClothingCachedDataFlagsCommon)Flags, EClothingCachedDataFlagsCommon::InverseMasses) && AnyOfClothConfigs([](UClothConfigBase& Config) { return Config.NeedsInverseMasses(); });
1580 Объявляет — const bool bNeedsNumInfluences = EnumHasAllFlags((EClothingCachedDataFlagsCommon)Flags, EClothingCachedDataFlagsCommon::NumInfluences) && AnyOfClothConfigs([](UClothConfigBase& Config) { return Config.NeedsNumInfluences(); });
1581 Объявляет — const bool bNeedsSelfCollisionData = EnumHasAllFlags((EClothingCachedDataFlagsCommon)Flags, EClothingCachedDataFlagsCommon::SelfCollisionData) && AnyOfClothConfigs([](UClothConfigBase& Config) { return Config.NeedsSelfCollisionData(); });
1582 Объявляет — const bool bNeedsTethers = EnumHasAllFlags((EClothingCachedDataFlagsCommon)Flags, EClothingCachedDataFlagsCommon::Tethers) && AnyOfClothConfigs([](UClothConfigBase& Config) { return Config.NeedsTethers(); });
1584 Объявляет — float SelfCollisionRadius = 0.f;
1585 Если (bNeedsSelfCollisionData)
1588   Перебор — for (const TPair<FName, TObjectPtr<UClothConfigBase>>& ClothConfig : ClothConfigs)
1590     Записывает в SelfCollisionRadius значение FMath::Max(SelfCollisionRadius, ClothConfig.Value->GetSelfCollisionRadius())
1594 Объявляет — bool bThethersUseEuclideanDistance = false;
1595 Объявляет — bool bThethersUseGeodesicDistance = false;
1596 Если (bNeedsTethers)
1598   Перебор — for (const TPair<FName, TObjectPtr<UClothConfigBase>>& ClothConfig : ClothConfigs)
1600     Если (ClothConfig.Value->NeedsTethers())
1602       Если (ClothConfig.Value->TethersUseGeodesicDistance())
1604         Записывает в bThethersUseGeodesicDistance значение true
1606       Иначе
1608         Записывает в bThethersUseEuclideanDistance значение true
1615 Объявляет — bool bHasClothChanged = false;
1616 Перебор — for (FClothLODDataCommon& CurrentLodData : LodData)
1618   Объявляет — FClothPhysicalMeshData& PhysMesh = CurrentLodData.PhysicalMeshData;
1620   Если (bNeedsInverseMasses)
1622     Вызывает PhysMesh.CalculateInverseMasses()
1623     Записывает в bHasClothChanged значение true
1626   Если (bNeedsNumInfluences)
1628     Вызывает PhysMesh.CalculateNumInfluences()
1629     Записывает в bHasClothChanged значение true
1632   Если (bNeedsSelfCollisionData)
1634     Вызывает PhysMesh.BuildSelfCollisionData(SelfCollisionRadius)
1635     Записывает в bHasClothChanged значение true
1638   Если (bNeedsTethers)
1640     Вызывает PhysMesh.CalculateTethers(bThethersUseEuclideanDistance, bThethersUseGeodesicDistance)
1641     Записывает в bHasClothChanged значение true
1646 Если (bHasClothChanged)
1648   Вызывает ForEachInteractorUsingClothing([](UClothingSimulationInteractor* InInteractor) { if (InInteractor) { InInteractor->ClothConfigUpdated(); } })
```

<a id="sym-1185926"></a>

## UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240302

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1579 · function

```
UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240302(UClothConfigBase& Config)
```

Лямбда AST · строки 1579–1579

```
1579 Захват лямбды — []
1579 Возвращает Config.NeedsInverseMasses()
```

<a id="sym-1185927"></a>

## UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240402

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1580 · function

```
UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240402(UClothConfigBase& Config)
```

Лямбда AST · строки 1580–1580

```
1580 Захват лямбды — []
1580 Возвращает Config.NeedsNumInfluences()
```

<a id="sym-1185928"></a>

## UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240502

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1581 · function

```
UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240502(UClothConfigBase& Config)
```

Лямбда AST · строки 1581–1581

```
1581 Захват лямбды — []
1581 Возвращает Config.NeedsSelfCollisionData()
```

<a id="sym-1185929"></a>

## UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240602

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1582 · function

```
UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240602(UClothConfigBase& Config)
```

Лямбда AST · строки 1582–1582

```
1582 Захват лямбды — []
1582 Возвращает Config.NeedsTethers()
```

<a id="sym-1185930"></a>

## UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240702

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1649 · function

```
UClothingAssetCommon::InvalidateFlaggedCachedData::__anon1d331c240702(UClothingSimulationInteractor* InInteractor)
```

Лямбда AST · строки 1649–1654

```
1648 Захват лямбды — []
1650 Если (InInteractor)
1652   Вызывает InInteractor->ClothConfigUpdated()
```

<a id="sym-1185931"></a>

## UClothingAssetCommon::AddNewLod

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1660 · function

```
int32 UClothingAssetCommon::AddNewLod()
```

Возвращает результат LodData.AddDefaulted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1660–1663

```
1662 Возвращает LodData.AddDefaulted()
```

<a id="sym-1185932"></a>

## UClothingAssetCommon::RemoveLastLod

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1665 · function

```
void UClothingAssetCommon::RemoveLastLod()
```

AST · строки 1665–1690

```
1667 Объявляет — const int32 LodIndex = LodData.Num() - 1;
1668 Если (LodIndex > 0)
1670   Объявляет — TOptional<FScopedSkeletalMeshPostEditChange> SkeletalMeshPostEditChange;
1671   Объявляет — USkeletalMesh* const SkeletalMesh = Cast<USkeletalMesh>(GetOuter());
1672   Если (SkeletalMesh)
1674     Вызывает SkeletalMeshPostEditChange.Emplace(SkeletalMesh)
1677   Объявляет — int32 MeshLodIndex;
1678   Цикл с условием — while (LodMap.Find(LodIndex, MeshLodIndex))
1680     Записывает в LodMap[MeshLodIndex] значение INDEX_NONE
1682     Если (SkeletalMesh)
1685       Вызывает ClothingAssetUtils::UnbindFromSkeletalMesh(*this, *SkeletalMesh, MeshLodIndex, INDEX_NONE)
1688   Вызывает LodData.RemoveAt(LodIndex, EAllowShrinking::Yes)
```

<a id="sym-1185933"></a>

## UClothingAssetCommon::PostEditChangeChainProperty

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1692 · function

```
void UClothingAssetCommon::PostEditChangeChainProperty(FPropertyChangedChainEvent & ChainEvent)
```

AST · строки 1692–1736

```
1694 Вызывает Super::PostEditChangeChainProperty(ChainEvent)
1696 Объявляет — bool bReregisterComponents = false;
1698 Если (ChainEvent.ChangeType != EPropertyChangeType::Interactive)
1700   Объявляет — const FName& PropertyName = ChainEvent.PropertyChain.GetActiveMemberNode() && ChainEvent.PropertyChain.GetActiveMemberNode()->GetNextNode() ? ChainEvent.PropertyChain.GetActiveMemberNode()->GetNextNode()->GetValue()->GetFName() : NAME_None;
1703   Если (PropertyName == FName("bUseSelfCollisionSpheres") || PropertyName == FName("SelfCollisionSphereRadius") || PropertyName == FName("SelfCollisionSphereRadiusCullMultiplier"))
1707     Вызывает InvalidateFlaggedCachedData(EClothingCachedDataFlagsCommon::SelfCollisionData)
1708     Записывает в bReregisterComponents значение true
1710   Иначе
1710     Если (PropertyName == FName("bUseGeodesicDistance"))
1712       Вызывает InvalidateFlaggedCachedData(EClothingCachedDataFlagsCommon::Tethers)
1713       Записывает в bReregisterComponents значение true
1715     Иначе
1715       Если (ChainEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UClothingAssetCommon, PhysicsAsset))
1717         Записывает в bReregisterComponents значение true
1719       Иначе
1722         Вызывает ForEachInteractorUsingClothing([](UClothingSimulationInteractor* InInteractor) { if (InInteractor) { InInteractor->ClothConfigUpdated(); } })
1732 Если (bReregisterComponents)
1734   Вызывает ReregisterComponentsUsingClothing()
```

<a id="sym-1185934"></a>

## UClothingAssetCommon::PostEditChangeChainProperty::__anon1d331c240802

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAsset.cpp, строка 1723 · function

```
UClothingAssetCommon::PostEditChangeChainProperty::__anon1d331c240802(UClothingSimulationInteractor* InInteractor)
```

Лямбда AST · строки 1723–1728

```
1722 Захват лямбды — []
1724 Если (InInteractor)
1726   Вызывает InInteractor->ClothConfigUpdated()
```

<a id="sym-1185935"></a>

## FClothingAssetCustomVersion::FClothingAssetCustomVersion

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingAssetCustomVersion.h, строка 29 · function

```
FClothingAssetCustomVersion::FClothingAssetCustomVersion()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1185936"></a>

## DEFINE_STAT

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 11 · prototype

```
DEFINE_STAT(STAT_ClothComputeNormals)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
==============================================================================
FClothingSimulationContextCommon
==============================================================================
```

<a id="sym-1185937"></a>

## DEFINE_STAT

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 12 · prototype

```
DEFINE_STAT(STAT_ClothInternalSolve)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1185938"></a>

## DEFINE_STAT

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 13 · prototype

```
DEFINE_STAT(STAT_ClothUpdateCollisions)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1185939"></a>

## DEFINE_STAT

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 14 · prototype

```
DEFINE_STAT(STAT_ClothSkinPhysMesh)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1185940"></a>

## DEFINE_STAT

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 15 · prototype

```
DEFINE_STAT(STAT_ClothFillContext)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1185941"></a>

## FClothingSimulationContextCommon::FClothingSimulationContextCommon

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 32 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FClothingSimulationContextCommon::FClothingSimulationContextCommon()
```

AST · строки 32–42

```
33 Инициализирует — : ComponentToWorld(FTransform::Identity) , WorldGravity(FVector::ZeroVector) , WindVelocity(FVector::ZeroVector) , WindAdaption(0.f) , DeltaSeconds(0.f) , VelocityScale(1.f) , TeleportMode(EClothingTeleportMode::None) , MaxDistanceScale(1.f) , PredictedLod(INDEX_NONE)
42 Пустое тело функции.
```

<a id="sym-1185942"></a>

## FClothingSimulationContextCommon::~FClothingSimulationContextCommon

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 46 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FClothingSimulationContextCommon::~FClothingSimulationContextCommon()
```

AST · строки 46–47

```
47 Пустое тело функции.
```

<a id="sym-1185943"></a>

## FClothingSimulationContextCommon::Fill

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 50 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FClothingSimulationContextCommon::Fill(const USkeletalMeshComponent * InComponent,float InDeltaSeconds,float InMaxPhysicsDelta,bool bIsInitialization)
```

AST · строки 50–67

```
52 Вызывает SCOPE_CYCLE_COUNTER(STAT_ClothFillContext)
53 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
55 Вызывает check(InComponent)
56 Вызывает FillBoneTransforms(InComponent)
57 Вызывает FillRefToLocals(InComponent, bIsInitialization)
58 Вызывает FillComponentToWorld(InComponent)
59 Вызывает FillWorldGravity(InComponent)
60 Вызывает FillWindVelocity(InComponent)
61 Вызывает FillDeltaSeconds(InDeltaSeconds, InMaxPhysicsDelta)
62 Вызывает FillTeleportMode(InComponent, InDeltaSeconds, InMaxPhysicsDelta)
63 Вызывает FillMaxDistanceScale(InComponent)
64 Вызывает FillSolverGeometryScale(InComponent)
66 Записывает в PredictedLod значение InComponent->GetPredictedLODLevel()
```

<a id="sym-1185944"></a>

## FClothingSimulationContextCommon::FillBoneTransforms

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 69 · function

```
void FClothingSimulationContextCommon::FillBoneTransforms(const USkeletalMeshComponent * InComponent)
```

AST · строки 69–124

```
71 Объявляет — const USkeletalMesh* const SkeletalMesh = InComponent->GetSkeletalMeshAsset();
73 Если (USkinnedMeshComponent* const LeaderComponent = InComponent->LeaderPoseComponent.Get())
75   Объявляет — const TArray<int32>& LeaderBoneMap = InComponent->GetLeaderBoneMap();
76   Объявляет — int32 NumBones = LeaderBoneMap.Num();
78   Если (NumBones == 0)
80     Если (SkeletalMesh)
83       Записывает в NumBones значение SkeletalMesh->GetRefSkeleton().GetNum()
85       Вызывает BoneTransforms.Empty(NumBones)
86       Вызывает BoneTransforms.AddDefaulted(NumBones)
89   Иначе
91     Вызывает BoneTransforms.Reset(NumBones)
92     Вызывает BoneTransforms.AddDefaulted(NumBones)
94     Объявляет — const TArray<FTransform>& LeaderTransforms = LeaderComponent->GetComponentSpaceTransforms();
95     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
97       Объявляет — bool bFoundLeader = false;
98       Если (LeaderBoneMap.IsValidIndex(BoneIndex))
100         Объявляет — const int32 LeaderIndex = LeaderBoneMap[BoneIndex];
101         Если (LeaderIndex != INDEX_NONE && LeaderIndex < LeaderTransforms.Num())
103           Записывает в BoneTransforms[BoneIndex] значение LeaderTransforms[LeaderIndex]
104           Записывает в bFoundLeader значение true
108       Если (!bFoundLeader && SkeletalMesh)
110         Объявляет — const int32 ParentIndex = SkeletalMesh->GetRefSkeleton().GetParentIndex(BoneIndex);
112         Записывает в BoneTransforms[BoneIndex] значение BoneTransforms.IsValidIndex(ParentIndex) && ParentIndex < BoneIndex ? BoneTransforms[ParentIndex] * SkeletalMesh->GetRefSkeleton().GetRefBonePose()[BoneIndex] : SkeletalMesh->GetRefSkeleton().GetRefBonePose()[BoneIndex]
120 Иначе
122   Записывает в BoneTransforms значение InComponent->GetComponentSpaceTransforms()
```

<a id="sym-1185945"></a>

## FClothingSimulationContextCommon::FillRefToLocals

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 126 · function

```
void FClothingSimulationContextCommon::FillRefToLocals(const USkeletalMeshComponent * InComponent,bool bIsInitialization)
```

AST · строки 126–147

```
128 Вызывает RefToLocals.Reset()
131 Если (bIsInitialization)
133   Объявляет — const USkeletalMesh* const SkeletalMesh = InComponent->GetSkeletalMeshAsset();
134   Если (SkeletalMesh)
136     Объявляет — const int32 NumBones = SkeletalMesh->GetRefSkeleton().GetNum();
137     Вызывает RefToLocals.AddUninitialized(NumBones)
138     Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
140       Записывает в RefToLocals[BoneIndex] значение FMatrix44f::Identity
143   Завершает вызов без значения
146 Вызывает InComponent->GetCurrentRefToLocalMatrices(RefToLocals, InComponent->GetPredictedLODLevel())
```

<a id="sym-1185946"></a>

## FClothingSimulationContextCommon::FillComponentToWorld

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 149 · function

```
void FClothingSimulationContextCommon::FillComponentToWorld(const USkeletalMeshComponent * InComponent)
```

AST · строки 149–152

```
151 Записывает в ComponentToWorld значение InComponent->GetComponentTransform()
```

<a id="sym-1185947"></a>

## FClothingSimulationContextCommon::FillWorldGravity

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 154 · function

```
void FClothingSimulationContextCommon::FillWorldGravity(const USkeletalMeshComponent * InComponent)
```

AST · строки 154–159

```
156 Объявляет — const UWorld* const ComponentWorld = InComponent->GetWorld();
157 Вызывает check(ComponentWorld)
158 Записывает в WorldGravity значение FVector(0.f, 0.f, ComponentWorld->GetGravityZ())
```

<a id="sym-1185948"></a>

## FClothingSimulationContextCommon::FillWindVelocity

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 161 · function

```
void FClothingSimulationContextCommon::FillWindVelocity(const USkeletalMeshComponent * InComponent)
```

Передаёт управление InComponent->GetWindForCloth_GameThread с аргументами WindVelocity, WindAdaption. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает InComponent->GetWindForCloth_GameThread(WindVelocity, WindAdaption)
```

<a id="sym-1185949"></a>

## FClothingSimulationContextCommon::FillDeltaSeconds

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 166 · function

```
void FClothingSimulationContextCommon::FillDeltaSeconds(float InDeltaSeconds,float InMaxPhysicsDelta)
```

AST · строки 166–169

```
168 Записывает в DeltaSeconds значение FMath::Min(InDeltaSeconds, InMaxPhysicsDelta)
```

<a id="sym-1185950"></a>

## FClothingSimulationContextCommon::FillTeleportMode

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 171 · function

```
void FClothingSimulationContextCommon::FillTeleportMode(const USkeletalMeshComponent * InComponent,float InDeltaSeconds,float InMaxPhysicsDelta)
```

AST · строки 171–182

```
173 Записывает в TeleportMode значение (InComponent->ClothTeleportMode < EClothingTeleportMode::Teleport && (InDeltaSeconds > InMaxPhysicsDelta * GClothMaxDeltaTimeTeleportMultiplier.GetValueOnGameThread())) ? EClothingTeleportMode::Teleport : InComponent->ClothTeleportMode
177 Объявляет — const float MaxVelocityScale = FMath::Clamp(GClothMaxVelocityScale.GetValueOnGameThread(), 0.f, 1.f);
178 Объявляет — const float ComponentVelocityScale = InComponent->ClothVelocityScale;
180 Записывает в VelocityScale значение (TeleportMode == EClothingTeleportMode::None && InDeltaSeconds > 0.f) ? FMath::Clamp(ComponentVelocityScale, 0.f, MaxVelocityScale) * FMath::Min(InDeltaSeconds, InMaxPhysicsDelta) / InDeltaSeconds : 0.f
```

<a id="sym-1185951"></a>

## FClothingSimulationContextCommon::FillMaxDistanceScale

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 184 · function

```
void FClothingSimulationContextCommon::FillMaxDistanceScale(const USkeletalMeshComponent * InComponent)
```

AST · строки 184–187

```
186 Записывает в MaxDistanceScale значение InComponent->GetClothMaxDistanceScale()
```

<a id="sym-1185952"></a>

## FClothingSimulationContextCommon::FillSolverGeometryScale

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 189 · function

```
void FClothingSimulationContextCommon::FillSolverGeometryScale(const USkeletalMeshComponent * InComponent)
```

Выполняет присваивание SolverGeometryScale из InComponent->ClothGeometryScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в SolverGeometryScale значение InComponent->ClothGeometryScale
```

<a id="sym-1185953"></a>

## FClothingSimulationCommon::FClothingSimulationCommon

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 199 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FClothingSimulationCommon::FClothingSimulationCommon()
```

AST · строки 199–202

```
201 Записывает в MaxPhysicsDelta значение UPhysicsSettings::Get()->MaxPhysicsDeltaTime
```

<a id="sym-1185954"></a>

## FClothingSimulationCommon::~FClothingSimulationCommon

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 204 · function

```
FClothingSimulationCommon::~FClothingSimulationCommon()
```

AST · строки 204–205

```
205 Пустое тело функции.
```

<a id="sym-1185955"></a>

## FClothingSimulationCommon::FillContextAndPrepareTick

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSimulation.cpp, строка 208 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FClothingSimulationCommon::FillContextAndPrepareTick(const USkeletalMeshComponent * InComponent,float InDeltaTime,IClothingSimulationContext * InOutContext,bool bIsInitialization,bool bForceTeleportResetOnly)
```

AST · строки 208–237

```
210 Вызывает check(InOutContext)
211 Объявляет — FClothingSimulationContextCommon* const Context = static_cast<FClothingSimulationContextCommon*>(InOutContext);
213 Вызывает Context->Fill(InComponent, InDeltaTime, MaxPhysicsDelta, bIsInitialization)
216 Если (!IsValid(InComponent))
218   Объявляет — const AActor* const CompOwner = InComponent->GetOwner();
219   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Attempting to fill a clothing simulation context for a PendingKill skeletal mesh component (Comp: %ls, Actor: %ls). " "Pending kill skeletal mesh components should be unregistered before marked pending kill.", *InComponent->GetName(), CompOwner ? *CompOwner->GetName() : TEXT("None"))
225   Вызывает Context->BoneTransforms.Reset()
228 Если (Context->BoneTransforms.Num() == 0)
230   Объявляет — const AActor* const CompOwner = InComponent->GetOwner();
231   Объявляет — const USkinnedMeshComponent* const Leader = InComponent->LeaderPoseComponent.Get();
232   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Attempting to fill a clothing simulation context for a skeletal mesh component that has zero bones (Comp: %ls, Leader: %ls, Actor: %ls).", *InComponent->GetName(), Leader ? *Leader->GetName() : TEXT("None"), CompOwner ? *CompOwner->GetName() : TEXT("None"))
235   Вызывает Context->BoneTransforms.Reset()
```

<a id="sym-1185956"></a>

## IMPLEMENT_MODULE

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSystemRuntimeCommonModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FClothingSystemRuntimeCommonModule,ClothingSystemRuntimeCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1185957"></a>

## FClothingSystemRuntimeCommonModule::FClothingSystemRuntimeCommonModule

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSystemRuntimeCommonModule.cpp, строка 8 · function

```
FClothingSystemRuntimeCommonModule::FClothingSystemRuntimeCommonModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1185958"></a>

## FClothingSystemRuntimeCommonModule::StartupModule

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSystemRuntimeCommonModule.cpp, строка 12 · function

```
void FClothingSystemRuntimeCommonModule::StartupModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1185959"></a>

## FClothingSystemRuntimeCommonModule::ShutdownModule

Source/Runtime/ClothingSystemRuntimeCommon/Private/ClothingSystemRuntimeCommonModule.cpp, строка 16 · function

```
void FClothingSystemRuntimeCommonModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1185960"></a>

## ClothingMeshUtils::ClothMeshDesc::FClothBvEntry::HasBoundingBox

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 32 · function

```
bool ClothingMeshUtils::ClothMeshDesc::FClothBvEntry::HasBoundingBox() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1185961"></a>

## ClothingMeshUtils::ClothMeshDesc::FClothBvEntry::BoundingBox

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 34 · function

```
Chaos::FAABB3 ClothingMeshUtils::ClothMeshDesc::FClothBvEntry::BoundingBox() const
```

AST · строки 34–52

```
36 Объявляет — int32 TriBaseIdx = Index * 3;
38 Объявляет — const uint32 IA = TmData->Indices[TriBaseIdx + 0];
39 Объявляет — const uint32 IB = TmData->Indices[TriBaseIdx + 1];
40 Объявляет — const uint32 IC = TmData->Indices[TriBaseIdx + 2];
42 Объявляет — const FVector3f& A = TmData->Positions[IA];
43 Объявляет — const FVector3f& B = TmData->Positions[IB];
44 Объявляет — const FVector3f& C = TmData->Positions[IC];
46 Объявляет — Chaos::FAABB3 Bounds(A, A);
48 Вызывает Bounds.GrowToInclude(B)
49 Вызывает Bounds.GrowToInclude(C)
51 Возвращает Bounds
```

<a id="sym-1185962"></a>

## ClothingMeshUtils::ClothMeshDesc::FClothBvEntry::GetPayload

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 55 · function

```
int32 ClothingMeshUtils::ClothMeshDesc::FClothBvEntry::GetPayload(int32 Idx) const
```

AST · строки 55–55

```
55 Возвращает Idx
```

<a id="sym-1185963"></a>

## ClothingMeshUtils::ClothMeshDesc::GatherAllSourceTrianglesForTargetVertex

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 58 · function

```
void ClothingMeshUtils::ClothMeshDesc::GatherAllSourceTrianglesForTargetVertex(const TArray<FMeshToMeshFilterSet> & FilterSets,int32 TargetVertex) const
```

AST · строки 58–77

```
60 Объявляет — TSet<int32> FilteredTriangleSet;
61 Вызывает FilteredTriangleSet.Reserve(FilteredTriangles.Num())
63 Перебор — for (const FMeshToMeshFilterSet& FilterSet : FilterSets)
65   Если (FilterSet.TargetVertices.Contains(TargetVertex))
67     Вызывает FilteredTriangleSet.Append(FilterSet.SourceTriangles)
71 Если (FilteredTriangles.Num() != 0 || FilteredTriangleSet.Num() != 0)
73   Записывает в bHasValidBVH значение false
76 Записывает в FilteredTriangles значение FilteredTriangleSet.Array()
```

<a id="sym-1185964"></a>

## ClothingMeshUtils::ClothMeshDesc::DistanceToTriangle

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 79 · function

```
float ClothingMeshUtils::ClothMeshDesc::DistanceToTriangle(const FVector & Position,int32 TriangleBaseIndex) const
```

AST · строки 79–91

```
81 Объявляет — const uint32 IA = Indices[TriangleBaseIndex + 0];
82 Объявляет — const uint32 IB = Indices[TriangleBaseIndex + 1];
83 Объявляет — const uint32 IC = Indices[TriangleBaseIndex + 2];
85 Объявляет — const FVector& A = (FVector)Positions[IA];
86 Объявляет — const FVector& B = (FVector)Positions[IB];
87 Объявляет — const FVector& C = (FVector)Positions[IC];
89 Объявляет — const FVector PointOnTri = FMath::ClosestPointOnTriangleToPoint(Position, A, B, C);
90 Возвращает (PointOnTri - Position).Size()
```

<a id="sym-1185965"></a>

## ClothingMeshUtils::ClothMeshDesc::FindCandidateTriangles

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 93 · function

```
TArray<int32> ClothingMeshUtils::ClothMeshDesc::FindCandidateTriangles(const FVector & InPoint,float InTolerance) const
```

AST · строки 93–145

```
95 Вызывает ensure(HasValidMesh())
96 Объявляет — static const int32 MinNumTrianglesForBVHCreation = 100;
98 Объявляет — const int32 NumFilteredTriangles = FilteredTriangles.Num();
100 Объявляет — const int32 NumTris = NumFilteredTriangles ? NumFilteredTriangles : Indices.Num() / 3;
102 Если (!NumFilteredTriangles && NumTris > MinNumTrianglesForBVHCreation)
105   Если (!bHasValidBVH)
107     Объявляет — TArray<FClothBvEntry> BVEntries;
108     Вызывает BVEntries.Reset(NumTris)
110     Если (NumFilteredTriangles)
112       Перебор — for (int32 Tri : FilteredTriangles)
114         Вызывает BVEntries.Add({ this, Tri })
117     Иначе
119       Цикл — for (int32 Tri = 0; Tri < NumTris; ++Tri)
121         Вызывает BVEntries.Add({ this, Tri })
124     Вызывает BVH.Reinitialize(BVEntries)
125     Записывает в bHasValidBVH значение true
127   Объявляет — Chaos::FAABB3 TmpAABB(InPoint, InPoint);
128   Вызывает TmpAABB.Thicken(InTolerance)
129   Объявляет — TArray<int32> Triangles = BVH.FindAllIntersections(TmpAABB);
132   Если (Triangles.Num())
134     Объявляет — float ClosestDistance = TNumericLimits<float>::Max();
135     Перебор — for (const int32 Triangle : Triangles)
137       Записывает в ClosestDistance значение FMath::Min(ClosestDistance, DistanceToTriangle(InPoint, Triangle * 3))
140     Вызывает TmpAABB.Thicken(ClosestDistance)
141     Возвращает BVH.FindAllIntersections(TmpAABB)
144 Возвращает NumFilteredTriangles ? FilteredTriangles : TArray<int32>()
```

<a id="sym-1185966"></a>

## ClothingMeshUtils::ClothMeshDesc::GetMaxEdgeLengths

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 147 · function

```
TConstArrayView<float> ClothingMeshUtils::ClothMeshDesc::GetMaxEdgeLengths() const
```

AST · строки 147–176

```
149 Если (!MaxEdgeLengths.Num())
151   Вызывает ensure(Indices.Num() % 3 == 0)
153   Объявляет — const int32 NumMesh0Verts = Positions.Num();
154   Объявляет — const int32 NumMesh0Tris = Indices.Num() / 3;
156   Вызывает MaxEdgeLengths.Init(0.f, NumMesh0Verts)
158   Цикл — for (int32 TriangleIdx = 0; TriangleIdx < NumMesh0Tris; ++TriangleIdx)
160     Объявляет — const uint32* const Triangle = &Indices[TriangleIdx * 3];
162     Цикл — for (int32 Vertex0Idx = 0; Vertex0Idx < 3; ++Vertex0Idx)
164       Объявляет — const int32 Vertex1Idx = (Vertex0Idx + 1) % 3;
166       Объявляет — const FVector& P0 = (FVector)Positions[Triangle[Vertex0Idx]];
167       Объявляет — const FVector& P1 = (FVector)Positions[Triangle[Vertex1Idx]];
169       Объявляет — const float EdgeLength = FVector::Distance(P0, P1);
170       Записывает в MaxEdgeLengths[Triangle[Vertex0Idx]] значение FMath::Max(MaxEdgeLengths[Triangle[Vertex0Idx]], EdgeLength)
171       Записывает в MaxEdgeLengths[Triangle[Vertex1Idx]] значение FMath::Max(MaxEdgeLengths[Triangle[Vertex1Idx]], EdgeLength)
175 Возвращает TConstArrayView<float>(MaxEdgeLengths)
```

<a id="sym-1185967"></a>

## ClothingMeshUtils::ClothMeshDesc::ComputeAveragedNormals

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 178 · function

```
void ClothingMeshUtils::ClothMeshDesc::ComputeAveragedNormals()
```

AST · строки 178–209

```
180 Вызывает AveragedNormals.Init(FVector3f::ZeroVector, Positions.Num())
182 Объявляет — const int32 NumTriangles = Indices.Num() / 3;
183 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
185   Объявляет — const uint32 Index0 = Indices[3 * TriangleIndex + 0];
186   Объявляет — const uint32 Index1 = Indices[3 * TriangleIndex + 1];
187   Объявляет — const uint32 Index2 = Indices[3 * TriangleIndex + 2];
188   Объявляет — const FVector3f& Position0 = Positions[Index0];
189   Объявляет — const FVector3f& Position1 = Positions[Index1];
190   Объявляет — const FVector3f& Position2 = Positions[Index2];
192   Объявляет — FVector3f Normal = FVector3f::CrossProduct(Position2 - Position0, Position1 - Position0);
193   Если (Normal.Normalize())
195     Обновляет AveragedNormals[Index0] операцией += с Normal
196     Обновляет AveragedNormals[Index1] операцией += с Normal
197     Обновляет AveragedNormals[Index2] операцией += с Normal
201 Цикл — for (int32 Index = 0; Index < AveragedNormals.Num(); ++Index)
203   Объявляет — FVector3f& Normal = AveragedNormals[Index];
204   Если (!Normal.Normalize())
206     Записывает в Normal значение FVector3f::XAxisVector
```

<a id="sym-1185968"></a>

## ClothingMeshUtils::AddInfluence

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 212 · function

```
void ClothingMeshUtils::AddInfluence(FVector3f & OutPosition,FVector3f & OutNormal,const FVector3f & RefParticle,const FVector3f & RefNormal,const FMatrix44f & BoneMatrix,const float Weight)
```

AST · строки 212–216

```
214 Обновляет OutPosition операцией += с BoneMatrix.TransformPosition(RefParticle) * Weight
215 Обновляет OutNormal операцией += с BoneMatrix.TransformVector(RefNormal) * Weight
```

<a id="sym-1185969"></a>

## ClothingMeshUtils::SkinPhysicsMesh

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 218 · function

```
void ClothingMeshUtils::SkinPhysicsMesh(const TArray<int32> & InBoneMap,const FClothPhysicalMeshData & InMesh,const FTransform & PostTransform,const FMatrix44f * InBoneMatrices,const int32 InNumBoneMatrices,TArray<FVector3f> & OutPositions,TArray<FVector3f> & OutNormals)
```

AST с фрагментами · строки 218–286

```
227 Объявляет — const uint32 NumVerts = InMesh.Vertices.Num();
229 Вызывает OutPositions.Reset(NumVerts)
230 Вызывает OutNormals.Reset(NumVerts)
231 Вызывает OutPositions.AddZeroed(NumVerts)
232 Вызывает OutNormals.AddZeroed(NumVerts)
234 Объявляет — const int32 MaxInfluences = InMesh.MaxBoneWeights;
235 Вызывает UE_CLOGF(MaxInfluences > 12, LogClothingMeshUtils, Warning, "The cloth physics mesh skinning code can't cope with more than 12 bone influences.")
237 Объявляет — const int32* const RESTRICT BoneMap = InBoneMap.GetData();
238 Объявляет — const FMatrix44f* const RESTRICT BoneMatrices = InBoneMatrices;
240 Объявляет — static const uint32 MinParallelVertices = 500;
242 Вызывает ParallelFor(NumVerts, [&InMesh, &PostTransform, BoneMap, BoneMatrices, &OutPositions, &OutNormals](uint32 VertIndex) { // Fixed particle, needs to be skinned const uint16* const RESTRICT BoneIndices = InMesh.BoneData[VertIndex].BoneIndices; const float* const RESTRICT BoneWeights = InMesh.BoneData[VertIndex].BoneWeights; // WARNING - HORRIBLE UNROLLED LOOP + JUMP TABLE BELOW // done this way because this is a pretty tight and perf critical loop. essentially // rather than checking each influence we can just jump into this switch and fall through // everything to compose the final skinned data const FVector3f& RefParticle = InMesh.Vertices[VertIndex]; const FVector3f& RefNormal = InMesh.Normals[VertIndex]; FVector3f& OutPosition = OutPositions[VertIndex]; FVector3f& OutNormal = OutNormals[VertIndex]; switch (InMesh.BoneData[VertIndex].NumInfluences) { case 12: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[11]]], BoneWeights[11]); // Intentional fall through case 11: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[10]]], BoneWeights[10]); // Intentional fall through case 10: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 9]]], BoneWeights[ 9]); // Intentional fall through case 9: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 8]]], BoneWeights[ 8]); // Intentional fall through case 8: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 7]]], BoneWeights[ 7]); // Intentional fall through case 7: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 6]]], BoneWeights[ 6]); // Intentional fall through case 6: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 5]]], BoneWeights[ 5]); // Intentional fall through case 5: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 4]]], BoneWeights[ 4]); // Intentional fall through case 4: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 3]]], BoneWeights[ 3]); // Intentional fall through case 3: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 2]]], BoneWeights[ 2]); // Intentional fall through case 2: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 1]]], BoneWeights[ 1]); // Intentional fall through case 1: AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 0]]], BoneWeights[ 0]); // Intentional fall through default: break; } // Ignore any user scale. It's already accounted for in our skinning matrices // This is the use case for NVcloth FTransform PostTransformInternal = PostTransform; PostTransformInternal.SetScale3D(FVector(1.0f)); OutPosition = (FVector3f)PostTransformInternal.InverseTransformPosition((FVector)OutPosition); OutNormal = (FVector3f)PostTransformInternal.InverseTransformVector((FVector)OutNormal); if (OutNormal.SizeSquared() > SMALL_NUMBER) { OutNormal = OutNormal.GetUnsafeNormal(); } }, NumVerts > MinParallelVertices ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
```

<a id="sym-1185970"></a>

## ClothingMeshUtils::SkinPhysicsMesh::__anon4285ca020102

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 243 · function

```
ClothingMeshUtils::SkinPhysicsMesh::__anon4285ca020102(uint32 VertIndex)
```

Лямбда AST с фрагментами · строки 243–285

```
242 Захват лямбды — [&InMesh, &PostTransform, BoneMap, BoneMatrices, &OutPositions, &OutNormals]
245 Объявляет — const uint16* const RESTRICT BoneIndices = InMesh.BoneData[VertIndex].BoneIndices;
246 Объявляет — const float* const RESTRICT BoneWeights = InMesh.BoneData[VertIndex].BoneWeights;
252 Объявляет — const FVector3f& RefParticle = InMesh.Vertices[VertIndex];
253 Объявляет — const FVector3f& RefNormal = InMesh.Normals[VertIndex];
254 Объявляет — FVector3f& OutPosition = OutPositions[VertIndex];
255 Объявляет — FVector3f& OutNormal = OutNormals[VertIndex];
256 Выбор ветви — switch (InMesh.BoneData[VertIndex].NumInfluences)
258   Ветка 12
258     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[11]]], BoneWeights[11])
259   Ветка 11
259     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[10]]], BoneWeights[10])
260   Ветка 10
260     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 9]]], BoneWeights[ 9])
261   Ветка 9
261     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 8]]], BoneWeights[ 8])
262   Ветка 8
262     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 7]]], BoneWeights[ 7])
263   Ветка 7
263     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 6]]], BoneWeights[ 6])
264   Ветка 6
264     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 5]]], BoneWeights[ 5])
265   Ветка 5
265     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 4]]], BoneWeights[ 4])
266   Ветка 4
266     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 3]]], BoneWeights[ 3])
267   Ветка 3
267     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 2]]], BoneWeights[ 2])
268   Ветка 2
268     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 1]]], BoneWeights[ 1])
269   Ветка 1
269     Вызывает AddInfluence(OutPosition, OutNormal, RefParticle, RefNormal, BoneMatrices[BoneMap[BoneIndices[ 0]]], BoneWeights[ 0])
270   Ветка default
270     Выходит из ближайшего цикла или switch — break;
275 Объявляет — FTransform PostTransformInternal = PostTransform;
276 Вызывает PostTransformInternal.SetScale3D(FVector(1.0f))
278 Записывает в OutPosition значение (FVector3f)PostTransformInternal.InverseTransformPosition((FVector)OutPosition)
279 Записывает в OutNormal значение (FVector3f)PostTransformInternal.InverseTransformVector((FVector)OutNormal)
281 Если (OutNormal.SizeSquared() > SMALL_NUMBER)
283   Записывает в OutNormal значение OutNormal.GetUnsafeNormal()
```

<a id="sym-1185971"></a>

## ClothingMeshUtils::GetBestTriangleBaseIndex

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 293 · function

```
int32 ClothingMeshUtils::GetBestTriangleBaseIndex(const ClothMeshDesc & Mesh,const FVector & Position,float InTolerance=KINDA_SMALL_NUMBER)
```

AST · строки 293–327

```
295 Объявляет — float MinimumDistanceSq = MAX_flt;
296 Объявляет — int32 ClosestBaseIndex = INDEX_NONE;
298 Объявляет — const TArray<int32> Tris = Mesh.FindCandidateTriangles(Position, InTolerance);
299 Объявляет — int32 NumTriangles = Tris.Num();
300 Если (!NumTriangles)
302   Записывает в NumTriangles значение Mesh.GetIndices().Num() / 3
304 Цикл — for (int32 TriIdx = 0; TriIdx < NumTriangles; ++TriIdx)
306   Объявляет — int32 TriBaseIdx = (Tris.Num() ? Tris[TriIdx] : TriIdx) * 3;
308   Объявляет — const uint32 IA = Mesh.GetIndices()[TriBaseIdx + 0];
309   Объявляет — const uint32 IB = Mesh.GetIndices()[TriBaseIdx + 1];
310   Объявляет — const uint32 IC = Mesh.GetIndices()[TriBaseIdx + 2];
312   Объявляет — const FVector& A = (FVector)Mesh.GetPositions()[IA];
313   Объявляет — const FVector& B = (FVector)Mesh.GetPositions()[IB];
314   Объявляет — const FVector& C = (FVector)Mesh.GetPositions()[IC];
316   Объявляет — FVector PointOnTri = FMath::ClosestPointOnTriangleToPoint(Position, A, B, C);
317   Объявляет — float DistSq = (PointOnTri - Position).SizeSquared();
319   Если (DistSq < MinimumDistanceSq)
321     Записывает в MinimumDistanceSq значение DistSq
322     Записывает в ClosestBaseIndex значение TriBaseIdx
326 Возвращает ClosestBaseIndex
```

<a id="sym-1185972"></a>

## ClothingMeshUtils::__anon4285ca020211::GetNBestTrianglesBaseIndices

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 335 · function

```
TStaticArray<TriangleDistance,N> ClothingMeshUtils::__anon4285ca020211::GetNBestTrianglesBaseIndices(const ClothMeshDesc & Mesh,const FVector & Position)
```

AST · строки 335–421

```
337 Объявляет — const TArray<int32> Tris = Mesh.FindCandidateTriangles(Position);
338 Объявляет — int32 NumTriangles = Tris.Num();
340 Объявляет — const TArray<int32>& FilteredTriangles = Mesh.GetFilteredTriangles();
341 Объявляет — const int32 NumFilteredTriangles = FilteredTriangles.Num();
342 Объявляет — const bool bHasFilteredTriangles = (NumFilteredTriangles > 0);
344 Объявляет — auto GetTriangleIndex = [bHasFilteredTriangles, &FilteredTriangles](int32 Index) -> int32 { return bHasFilteredTriangles ? FilteredTriangles[Index] : Index; };
349 Если (NumTriangles < N)
354   Записывает в NumTriangles значение bHasFilteredTriangles ? NumFilteredTriangles : Mesh.GetIndices().Num() / 3
356   Если (NumTriangles < N)
359     Объявляет — TStaticArray<TriangleDistance, N> ClosestTriangles;
361     Объявляет — int32 i = 0;
362     Цикл — for ( ; i < NumTriangles; ++i)
364       Объявляет — const int32 TriBaseIdx = 3 * GetTriangleIndex(i);
365       Объявляет — const float CurrentDistance = Mesh.DistanceToTriangle(Position, TriBaseIdx);
366       Записывает в ClosestTriangles[i] значение TPair<int32, float>{ TriBaseIdx, CurrentDistance }
370     Цикл — for (; i < N; ++i)
372       Записывает в ClosestTriangles[i] значение TPair<int32, float>{ INDEX_NONE, 0.0f }
375     Возвращает ClosestTriangles
379 Вызывает check(NumTriangles >= N)
382 Объявляет — TStaticArray<TriangleDistance, N> ClosestTriangles;
385 Объявляет — int32 i = 0;
386 Цикл — for (; i < N; ++i)
388   Объявляет — int32 TriBaseIdx = (Tris.Num() >= N ? Tris[i] : GetTriangleIndex(i)) * 3;
389   Объявляет — float CurrentDistance = Mesh.DistanceToTriangle(Position, TriBaseIdx);
390   Записывает в ClosestTriangles[i] значение TPair<int32, float>{ TriBaseIdx, CurrentDistance }
394 Вызывает Algo::Heapify(ClosestTriangles, [](const TriangleDistance& A, const TriangleDistance& B) { return A.Value > B.Value; })
400 Цикл — for (; i < NumTriangles; ++i)
402   Объявляет — int32 TriBaseIdx = (Tris.Num() >= N ? Tris[i] : GetTriangleIndex(i)) * 3;
403   Объявляет — float CurrentDistance = Mesh.DistanceToTriangle(Position, TriBaseIdx);
405   Если (CurrentDistance < ClosestTriangles[0].Value)
410     Записывает в ClosestTriangles[0] значение TPair<int32, float>{ TriBaseIdx, CurrentDistance }
413     Вызывает Algo::Heapify(ClosestTriangles, [](const TriangleDistance& A, const TriangleDistance& B) { return A.Value > B.Value; })
420 Возвращает ClosestTriangles
```

<a id="sym-1185973"></a>

## ClothingMeshUtils::__anon4285ca020211::GetNBestTrianglesBaseIndices::__anon4285ca020302

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 345 · function

```
int32 ClothingMeshUtils::__anon4285ca020211::GetNBestTrianglesBaseIndices::__anon4285ca020302(int32 Index)
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — [bHasFilteredTriangles, &FilteredTriangles]
346 Возвращает bHasFilteredTriangles ? FilteredTriangles[Index] : Index
```

<a id="sym-1185974"></a>

## ClothingMeshUtils::__anon4285ca020211::GetNBestTrianglesBaseIndices::__anon4285ca020402

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 395 · function

```
ClothingMeshUtils::__anon4285ca020211::GetNBestTrianglesBaseIndices::__anon4285ca020402(const TriangleDistance& A, const TriangleDistance& B)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — []
396 Возвращает A.Value > B.Value
```

<a id="sym-1185975"></a>

## ClothingMeshUtils::__anon4285ca020211::GetNBestTrianglesBaseIndices::__anon4285ca020502

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 414 · function

```
ClothingMeshUtils::__anon4285ca020211::GetNBestTrianglesBaseIndices::__anon4285ca020502(const TriangleDistance& A, const TriangleDistance& B)
```

Лямбда AST · строки 414–416

```
413 Захват лямбды — []
415 Возвращает A.Value > B.Value
```

<a id="sym-1185976"></a>

## ClothingMeshUtils::__anon4285ca020211::Kernel

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 427 · function

```
float ClothingMeshUtils::__anon4285ca020211::Kernel(float Distance,float MaxDistance)
```

AST · строки 427–437

```
429 Если (MaxDistance == 0.0f)
431   Возвращает 0.0f
434 Объявляет — float R = FMath::Max(0.0f, FMath::Min(1.0f, Distance / MaxDistance));
435 Объявляет — float OneMinusR2 = 1.0f - R * R;
436 Возвращает OneMinusR2 * OneMinusR2 * OneMinusR2
```

<a id="sym-1185977"></a>

## ClothingMeshUtils::__anon4285ca020211::SingleSkinningDataForVertex

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 440 · function

```
bool ClothingMeshUtils::__anon4285ca020211::SingleSkinningDataForVertex(const FVector3f & VertPosition,const FVector3f & VertNormal,const FVector3f & VertTangent,const ClothMeshDesc & SourceMesh,int32 ClosestTriangleBaseIdx,FMeshToMeshVertData & OutSkinningData)
```

AST · строки 440–486

```
447 Вызывает check(SourceMesh.HasAveragedNormals())
449 Объявляет — const FVector3f& A = SourceMesh.GetPositions()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx]];
450 Объявляет — const FVector3f& B = SourceMesh.GetPositions()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 1]];
451 Объявляет — const FVector3f& C = SourceMesh.GetPositions()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 2]];
453 Объявляет — const FVector3f& NA = SourceMesh.GetNormals()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx]];
454 Объявляет — const FVector3f& NB = SourceMesh.GetNormals()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 1]];
455 Объявляет — const FVector3f& NC = SourceMesh.GetNormals()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 2]];
459 Объявляет — const FVector3f TriNormal = FVector3f::CrossProduct(B - A, C - A);
460 Если (TriNormal.SizeSquared() < SMALL_NUMBER)
465   Объявляет — const uint32 IndexA = SourceMesh.GetIndices()[ClosestTriangleBaseIdx];
466   Объявляет — const uint32 IndexB = SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 1];
467   Объявляет — const uint32 IndexC = SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 2];
468   Объявляет — FText Error = FText::Format(LOCTEXT("DegenerateTriangleError", "Failed to generate skinning data, found coincident vertices in triangle ({0}, {1}, {2}), points A={3} B={4} C={5}"), IndexA, IndexB, IndexC, FText::FromString(A.ToString()), FText::FromString(B.ToString()), FText::FromString(C.ToString()));
471   Вызывает UE_LOGF(LogClothingMeshUtils, Warning, "%ls", *Error.ToString())
473   Возвращает false
476 Записывает в OutSkinningData.PositionBaryCoordsAndDist значение GetPointBaryAndDistWithNormals(A, B, C, NA, NB, NC, VertPosition)
477 Записывает в OutSkinningData.NormalBaryCoordsAndDist значение GetPointBaryAndDistWithNormals(A, B, C, NA, NB, NC, VertPosition + VertNormal)
478 Записывает в OutSkinningData.TangentBaryCoordsAndDist значение GetPointBaryAndDistWithNormals(A, B, C, NA, NB, NC, VertPosition + VertTangent)
479 Записывает в OutSkinningData.SourceMeshVertIndices[0] значение SourceMesh.GetIndices()[ClosestTriangleBaseIdx]
480 Записывает в OutSkinningData.SourceMeshVertIndices[1] значение SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 1]
481 Записывает в OutSkinningData.SourceMeshVertIndices[2] значение SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 2]
482 Записывает в OutSkinningData.SourceMeshVertIndices[3] значение 0
483 Записывает в OutSkinningData.Weight значение 1.0f
485 Возвращает true
```

<a id="sym-1185978"></a>

## ClothingMeshUtils::__anon4285ca020211::MultipleSkinningDataForVertex

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 490 · function

```
bool ClothingMeshUtils::__anon4285ca020211::MultipleSkinningDataForVertex(TStaticArray<FMeshToMeshVertData,NUM_INFLUENCES> & SkinningData,const ClothMeshDesc & TargetMesh,const ClothMeshDesc & SourceMesh,int32 VertIdx0,float KernelMaxDistance,float MaxIncidentEdgeLength)
```

AST · строки 490–579

```
497 Вызывает check(SourceMesh.HasAveragedNormals())
499 Объявляет — const FVector3f& VertPosition = TargetMesh.GetPositions()[VertIdx0];
500 Объявляет — const FVector3f& VertNormal = TargetMesh.GetNormals()[VertIdx0];
502 Объявляет — FVector VertTangent;
503 Если (TargetMesh.HasTangents())
505   Записывает в VertTangent значение (FVector)TargetMesh.GetTangents()[VertIdx0]
507 Иначе
509   Объявляет — FVector3f Tan0, Tan1;
510   Вызывает VertNormal.FindBestAxisVectors(Tan0, Tan1)
511   Записывает в VertTangent значение (FVector)Tan0
514 Объявляет — TStaticArray<TriangleDistance, NUM_INFLUENCES> NearestTriangles = GetNBestTrianglesBaseIndices<NUM_INFLUENCES>(SourceMesh, (FVector)VertPosition);
517 Объявляет — float SumWeight = 0.0f;
519 Цикл — for (int j = 0; j < NUM_INFLUENCES; ++j)
521   Объявляет — FMeshToMeshVertData& CurrentData = SkinningData[j];
523   Объявляет — int ClosestTriangleBaseIdx = NearestTriangles[j].Key;
524   Если (ClosestTriangleBaseIdx == INDEX_NONE)
526     Записывает в CurrentData.Weight значение 0.0f
527     Записывает в CurrentData.SourceMeshVertIndices[3] значение 0xFFFF
528     Переходит к следующей итерации — continue;
531   Объявляет — const FVector3f& A = SourceMesh.GetPositions()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx]];
532   Объявляет — const FVector3f& B = SourceMesh.GetPositions()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 1]];
533   Объявляет — const FVector3f& C = SourceMesh.GetPositions()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 2]];
535   Объявляет — const FVector3f& NA = SourceMesh.GetNormals()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx]];
536   Объявляет — const FVector3f& NB = SourceMesh.GetNormals()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 1]];
537   Объявляет — const FVector3f& NC = SourceMesh.GetNormals()[SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 2]];
541   Объявляет — const FVector3f TriNormal = FVector3f::CrossProduct(B - A, C - A);
542   Если (TriNormal.SizeSquared() < SMALL_NUMBER)
546     Объявляет — const uint32 IndexA = SourceMesh.GetIndices()[ClosestTriangleBaseIdx];
547     Объявляет — const uint32 IndexB = SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 1];
548     Объявляет — const uint32 IndexC = SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 2];
549     Объявляет — FText Error = FText::Format(LOCTEXT("DegenerateTriangleErrorMultipleInfluences", "Failed to generate skinning data, found coincident vertices in triangle ({0}, {1}, {2}), points A={3} B={4} C={5}"), IndexA, IndexB, IndexC, FText::FromString(A.ToString()), FText::FromString(B.ToString()), FText::FromString(C.ToString()));
552     Вызывает UE_LOGF(LogClothingMeshUtils, Warning, "%ls", *Error.ToString())
554     Возвращает false
557   Записывает в CurrentData.PositionBaryCoordsAndDist значение GetPointBaryAndDistWithNormals(A, B, C, NA, NB, NC, VertPosition)
558   Записывает в CurrentData.NormalBaryCoordsAndDist значение GetPointBaryAndDistWithNormals(A, B, C, NA, NB, NC, VertPosition + VertNormal)
559   Записывает в CurrentData.TangentBaryCoordsAndDist значение GetPointBaryAndDistWithNormals(A, B, C, NA, NB, NC, VertPosition + (FVector3f)VertTangent)
560   Записывает в CurrentData.SourceMeshVertIndices[0] значение SourceMesh.GetIndices()[ClosestTriangleBaseIdx]
561   Записывает в CurrentData.SourceMeshVertIndices[1] значение SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 1]
562   Записывает в CurrentData.SourceMeshVertIndices[2] значение SourceMesh.GetIndices()[ClosestTriangleBaseIdx + 2]
563   Записывает в CurrentData.SourceMeshVertIndices[3] значение 0
565   Записывает в CurrentData.Weight значение Kernel(NearestTriangles[j].Value, KernelMaxDistance)
566   Обновляет SumWeight операцией += с CurrentData.Weight
570 Если (SumWeight > 0.0f)
572   Перебор — for (FMeshToMeshVertData& CurrentData : SkinningData)
574     Обновляет CurrentData.Weight операцией /= с SumWeight
578 Возвращает true
```

<a id="sym-1185979"></a>

## ClothingMeshUtils::__anon4285ca020211::FixZeroWeightVertices

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 581 · function

```
void ClothingMeshUtils::__anon4285ca020211::FixZeroWeightVertices(TArray<FMeshToMeshVertData> & InOutSkinningData,const ClothMeshDesc & TargetMesh,const ClothMeshDesc & SourceMesh,const TArray<FMeshToMeshFilterSet> & FilterSets)
```

AST · строки 581–674

```
587 Если (!ensure(InOutSkinningData.Num() > 0))
589   Завершает вызов без значения
592 Объявляет — const int32 NumTargetMeshVerts = TargetMesh.GetPositions().Num();
594 Если (!ensure(NumTargetMeshVerts * NUM_INFLUENCES_PER_VERTEX == InOutSkinningData.Num()))
596   Завершает вызов без значения
599 Объявляет — const TConstArrayView<float> MaxEdgeLengths = TargetMesh.GetMaxEdgeLengths();
600 Вызывает check(NumTargetMeshVerts == MaxEdgeLengths.Num())
602 Объявляет — bool bAnySmallTriangleEncountered = false;
604 Цикл — for (int32 VID = 0; VID < NumTargetMeshVerts; ++VID)
606   Объявляет — float SumWeight = 0.0f;
607   Цикл — for (int Inf = 0; Inf < NUM_INFLUENCES_PER_VERTEX; ++Inf)
609     Объявляет — const FMeshToMeshVertData& Data = InOutSkinningData[NUM_INFLUENCES_PER_VERTEX * VID + Inf];
610     Если (Data.SourceMeshVertIndices[3] < 0xFFFF)
612       Обновляет SumWeight операцией += с Data.Weight
616   Если (SumWeight < KINDA_SMALL_NUMBER)
619     Объявляет — const FVector3f& VertPosition = TargetMesh.GetPositions()[VID];
620     Объявляет — const FVector3f& VertNormal = TargetMesh.GetNormals()[VID];
622     Объявляет — FVector3f VertTangent;
623     Если (TargetMesh.HasTangents())
625       Записывает в VertTangent значение TargetMesh.GetTangents()[VID]
627     Иначе
629       Объявляет — FVector3f Tan0, Tan1;
630       Вызывает VertNormal.FindBestAxisVectors(Tan0, Tan1)
631       Записывает в VertTangent значение Tan0
635     Объявляет — FMeshToMeshVertData& FirstData = InOutSkinningData[NUM_INFLUENCES_PER_VERTEX * VID];
637     Объявляет — const int32 ClosestTriangleBaseIdx = ClothingMeshUtils::GetBestTriangleBaseIndex(SourceMesh, (FVector)VertPosition, MaxEdgeLengths[VID]);
638     Если (!ensure(ClosestTriangleBaseIdx != INDEX_NONE))
640       Записывает в FirstData.Weight значение 0.0f
642     Иначе
644       Объявляет — const uint16 PreviousFlag = FirstData.SourceMeshVertIndices[3];
645       Объявляет — const bool bSkinningSuccess = SingleSkinningDataForVertex(VertPosition, VertNormal, VertTangent, SourceMesh, ClosestTriangleBaseIdx, FirstData);
646       Записывает в FirstData.SourceMeshVertIndices[3] значение PreviousFlag
648       Если (!bSkinningSuccess)
650         Записывает в bAnySmallTriangleEncountered значение true
655     Цикл — for (int Inf = 1; Inf < NUM_INFLUENCES_PER_VERTEX; ++Inf)
657       Объявляет — FMeshToMeshVertData& CurrentData = InOutSkinningData[NUM_INFLUENCES_PER_VERTEX * VID + Inf];
658       Записывает в CurrentData.SourceMeshVertIndices[3] значение 0xFFFF
659       Записывает в CurrentData.Weight значение 0.0f
664 Ветка препроцессора — #if WITH_EDITOR
665   Если (bAnySmallTriangleEncountered)
667     Объявляет — const FText ErrorMsg = LOCTEXT("DegenerateTriangleErrorToast", "Failed to generate skinning data, found conincident vertices in at least one triangle. See Log for details");
668     Объявляет — FNotificationInfo Info(ErrorMsg);
669     Записывает в Info.ExpireDuration значение 5.0f
670     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1185980"></a>

## ClothingMeshUtils::GenerateMeshToMeshVertData

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 678 · function

```
void ClothingMeshUtils::GenerateMeshToMeshVertData(TArray<FMeshToMeshVertData> & OutMeshToMeshVertData,const ClothMeshDesc & TargetMesh,const ClothMeshDesc & SourceMesh,const FPointWeightMap * MaxDistances,bool bUseSmoothTransitions,bool bUseMultipleInfluences,float KernelMaxDistance,const TArray<FMeshToMeshFilterSet> & FilterSets)
```

AST · строки 678–826

```
688 Вызывает check(SourceMesh.HasAveragedNormals())
690 Вызывает OutMeshToMeshVertData.Reset()
692 Если (!SourceMesh.GetIndices().Num() || !TargetMesh.GetPositions().Num())
694   Завершает вызов без значения
697 Если (!TargetMesh.HasValidMesh())
699   Вызывает UE_LOGF(LogClothingMeshUtils, Warning, "Failed to generate mesh to mesh skinning data. Invalid Target Mesh.")
700   Завершает вызов без значения
703 Если (!SourceMesh.HasValidMesh())
705   Вызывает UE_LOGF(LogClothingMeshUtils, Warning, "Failed to generate mesh to mesh skinning data. Invalid Source Mesh.")
706   Завершает вызов без значения
709 Объявляет — const int32 NumMesh0Verts = TargetMesh.GetPositions().Num();
711 Объявляет — const TConstArrayView<float> MaxEdgeLengths = TargetMesh.GetMaxEdgeLengths();
712 Вызывает check(NumMesh0Verts == MaxEdgeLengths.Num())
714 Объявляет — constexpr int32 SlowTaskDivider = 100;
715 Объявляет — const float NumSteps = (float)(NumMesh0Verts / SlowTaskDivider);
716 Объявляет — FScopedSlowTask SlowTask(NumSteps, LOCTEXT("GenerateMeshToMeshVertData", "Generating cloth deformer data..."));
717 Вызывает SlowTask.MakeDialogDelayed(1.f)
719 Если (bUseMultipleInfluences)
721   Вызывает OutMeshToMeshVertData.Reserve(NumMesh0Verts * NUM_INFLUENCES_PER_VERTEX)
724   Цикл — for (int32 VertIdx0 = 0; VertIdx0 < NumMesh0Verts; ++VertIdx0)
726     Вызывает SourceMesh.GatherAllSourceTrianglesForTargetVertex(FilterSets, VertIdx0)
728     Объявляет — TStaticArray<FMeshToMeshVertData, NUM_INFLUENCES_PER_VERTEX> SkinningData;
729     Объявляет — const bool bOK = MultipleSkinningDataForVertex( SkinningData, TargetMesh, SourceMesh, VertIdx0, KernelMaxDistance, MaxEdgeLengths[VertIdx0]);
738     Если (!bOK)
740       Вызывает UE_LOGF(LogClothingMeshUtils, Warning, "Error generating mesh-to-mesh skinning data")
741       Вызывает OutMeshToMeshVertData.Reset()
742       Завершает вызов без значения
745     Вызывает OutMeshToMeshVertData.Append(SkinningData.GetData(), NUM_INFLUENCES_PER_VERTEX)
747     Если ((VertIdx0 + 1) % SlowTaskDivider == 0)
749       Вызывает SlowTask.EnterProgressFrame()
753   Вызывает check(OutMeshToMeshVertData.Num() == NumMesh0Verts * NUM_INFLUENCES_PER_VERTEX)
755 Иначе
757   Вызывает OutMeshToMeshVertData.Reserve(NumMesh0Verts)
760   Объявляет — bool bAnySmallTriangleEncountered = false;
761   Цикл — for (int32 VertIdx0 = 0; VertIdx0 < NumMesh0Verts; ++VertIdx0)
763     Вызывает SourceMesh.GatherAllSourceTrianglesForTargetVertex(FilterSets, VertIdx0)
765     Вызывает OutMeshToMeshVertData.AddZeroed()
766     Объявляет — FMeshToMeshVertData& SkinningData = OutMeshToMeshVertData.Last();
768     Объявляет — const FVector3f& VertPosition = TargetMesh.GetPositions()[VertIdx0];
769     Объявляет — const FVector3f& VertNormal = TargetMesh.GetNormals()[VertIdx0];
771     Объявляет — FVector VertTangent;
772     Если (TargetMesh.HasTangents())
774       Записывает в VertTangent значение (FVector)TargetMesh.GetTangents()[VertIdx0]
776     Иначе
778       Объявляет — FVector3f Tan0, Tan1;
779       Вызывает VertNormal.FindBestAxisVectors(Tan0, Tan1)
780       Записывает в VertTangent значение (FVector)Tan0
783     Объявляет — const int32 ClosestTriangleBaseIdx = GetBestTriangleBaseIndex(SourceMesh, (FVector)VertPosition, MaxEdgeLengths[VertIdx0]);
784     Вызывает check(ClosestTriangleBaseIdx != INDEX_NONE)
786     Объявляет — const bool bSkinningSuccess = SingleSkinningDataForVertex(VertPosition, VertNormal, (FVector3f)VertTangent, SourceMesh, ClosestTriangleBaseIdx, SkinningData);
788     Если (!bSkinningSuccess)
790       Записывает в bAnySmallTriangleEncountered значение true
793     Если ((VertIdx0 + 1) % SlowTaskDivider == 0)
795       Вызывает SlowTask.EnterProgressFrame()
799   Вызывает check(OutMeshToMeshVertData.Num() == NumMesh0Verts)
801   Ветка препроцессора — #if WITH_EDITOR
802     Если (bAnySmallTriangleEncountered)
804       Объявляет — const FText ErrorMsg = LOCTEXT("DegenerateTriangleErrorToast", "Failed to generate skinning data, found conincident vertices in at least one triangle. See Log for details");
805       Объявляет — FNotificationInfo *Info = new FNotificationInfo(ErrorMsg);
806       Записывает в Info->ExpireDuration значение 5.0f
808       Вызывает FSlateNotificationManager::Get().QueueNotification(Info)
814 Если (OutMeshToMeshVertData.Num())
816   Если (bUseMultipleInfluences)
818     Вызывает FixZeroWeightVertices(OutMeshToMeshVertData, TargetMesh, SourceMesh, FilterSets)
821   Если (MaxDistances)
823     Вызывает ComputeVertexContributions(OutMeshToMeshVertData, MaxDistances, bUseSmoothTransitions, bUseMultipleInfluences)
```

<a id="sym-1185981"></a>

## ClothingMeshUtils::GetPointBaryAndDist

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 829 · function

```
FVector4f ClothingMeshUtils::GetPointBaryAndDist(const FVector3f & A,const FVector3f & B,const FVector3f & C,const FVector3f & Point)
```

AST · строки 829–835

```
831 Объявляет — FPlane4f TrianglePlane(A, B, C);
832 Объявляет — const FVector3f PointOnTriPlane = FVector3f::PointPlaneProject(Point, TrianglePlane);
833 Объявляет — const FVector3f BaryCoords = (FVector3f)FMath::ComputeBaryCentric2D((FVector)PointOnTriPlane, (FVector)A, (FVector)B, (FVector)C);
834 Возвращает FVector4f(BaryCoords, TrianglePlane.PlaneDot(Point))
```

<a id="sym-1185982"></a>

## ClothingMeshUtils::TripleProduct

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 839 · function

```
double ClothingMeshUtils::TripleProduct(const FVector3f & A,const FVector3f & B,const FVector3f & C)
```

AST · строки 839–842

```
841 Возвращает FVector3f::DotProduct(A, FVector3f::CrossProduct(B,C))
```

<a id="sym-1185983"></a>

## ClothingMeshUtils::QuadraticRoots

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 847 · function

```
int32 ClothingMeshUtils::QuadraticRoots(double A,double B,double Result[])
```

AST · строки 847–858

```
849 Объявляет — double D = 0.25 * A * A - B;
850 Если (D >= 0.0)
852   Записывает в D значение FMath::Sqrt(D)
853   Записывает в Result[0] значение -0.5 * A - D
854   Записывает в Result[1] значение -0.5 * A + D
855   Возвращает 2
857 Возвращает 0
```

<a id="sym-1185984"></a>

## ClothingMeshUtils::CubicRoots

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 863 · function

```
int32 ClothingMeshUtils::CubicRoots(double A,double B,double C,double Result[])
```

AST · строки 863–908

```
865 Объявляет — double A2 = A * A;
866 Объявляет — double P = (A2 - 3.0 * B) / 9.0;
867 Объявляет — double Q = (A * (2.0 * A2 - 9.0 * B) + 27.0 * C) / 54.0;
868 Объявляет — double P3 = P * P * P;
869 Объявляет — double Q2 = Q * Q;
870 Если (Q2 <= (P3 + SMALL_NUMBER))
873   Объявляет — double T = Q / FMath::Sqrt(P3);
875   Записывает в T значение FMath::Acos(T)
876   Обновляет A операцией /= с 3.0
877   Записывает в P значение -2.0 * FMath::Sqrt(P)
878   Записывает в Result[0] значение P * FMath::Cos(T / 3.0) - A
879   Записывает в Result[1] значение P * FMath::Cos((T + 2.0 * PI) / 3.0) - A
880   Записывает в Result[2] значение P * FMath::Cos((T - 2.0 * PI) / 3.0) - A
881   Возвращает 3
883 Иначе
886   Объявляет — double R_1 = FMath::Pow(FMath::Abs(Q) + FMath::Sqrt(Q2 - P3), 1.0 / 3.0);
887   Если (Q > 0.0)
889     Записывает в R_1 значение -R_1
891   Объявляет — double R_2 = 0.0;
892   Если (!FMath::IsNearlyZero(A))
894     Записывает в R_2 значение P / R_1
896   Обновляет A операцией /= с 3.0
897   Записывает в Result[0] значение (R_1 + R_2) - A
899   Если (!FMath::IsNearlyZero(UE_HALF_SQRT_3 * (R_1 - R_2)))
901     Возвращает 1
905   Записывает в Result[1] значение -0.5 * (R_1 + R_2) - A
906   Возвращает 2
```

<a id="sym-1185985"></a>

## ClothingMeshUtils::QuadraticSolve

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 911 · function

```
int32 ClothingMeshUtils::QuadraticSolve(const double Coeffs[3],double Out[])
```

AST · строки 911–938

```
913 Объявляет — const double A = Coeffs[0], B = Coeffs[1], C = Coeffs[2];
914 Если (FMath::IsNearlyZero(A))
918   Если (FMath::IsNearlyZero(B))
921     Возвращает 0
923   Иначе
927     Записывает в Out[0] значение -C / B
928     Возвращает 1
931 Иначе
936   Возвращает QuadraticRoots(B / A, C / A, Out)
```

<a id="sym-1185986"></a>

## ClothingMeshUtils::CubicSolve

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 941 · function

```
int32 ClothingMeshUtils::CubicSolve(const double Coeffs[4],double Out[])
```

AST · строки 941–956

```
943 Объявляет — const double A = Coeffs[0], B = Coeffs[1], C = Coeffs[2], D = Coeffs[3];
945 Если (FMath::IsNearlyZero(A))
948   Объявляет — double QCoeffs[3] = { B, C, D };
949   Возвращает QuadraticSolve(QCoeffs, Out)
951 Иначе
954   Возвращает CubicRoots(B/A, C/A, D/A, Out)
```

<a id="sym-1185987"></a>

## ClothingMeshUtils::CubicExtrema

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 960 · function

```
int32 ClothingMeshUtils::CubicExtrema(double A,double B,double C,double Out[])
```

AST · строки 960–964

```
962 Объявляет — double Coeffs[3] = { 3.0 * A, 2.0 * B, C };
963 Возвращает QuadraticSolve(Coeffs, Out)
```

<a id="sym-1185988"></a>

## ClothingMeshUtils::CoplanarityParam

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 968 · function

```
int32 ClothingMeshUtils::CoplanarityParam(const FVector3f & A,const FVector3f & B,const FVector3f & C,const FVector3f & OffsetA,const FVector3f & OffsetB,const FVector3f & OffsetC,const FVector3f & Point,double Out[MaxNumRootsAndExtrema])
```

AST · строки 968–1033

```
973 Объявляет — FVector3f PA = A - Point;
974 Объявляет — FVector3f PB = B - Point;
975 Объявляет — FVector3f PC = C - Point;
977 Объявляет — double Coeffs[4] = { TripleProduct(OffsetA, OffsetB, OffsetC), TripleProduct(PA, OffsetB, OffsetC) + TripleProduct(OffsetA, PB, OffsetC) + TripleProduct(OffsetA, OffsetB, PC), TripleProduct(PA, PB, OffsetC) + TripleProduct(PA, OffsetB, PC) + TripleProduct(OffsetA, PB, PC), TripleProduct(PA, PB, PC) };
986 Если (FMath::IsNearlyZero(Coeffs[3], double(SMALL_NUMBER)))
991   Объявляет — const FPlane4f TrianglePlane(A, B, C);
992   Записывает в Out[0] значение -TrianglePlane.PlaneDot(Point)
993   Возвращает 1
995 Иначе
999   Объявляет — double Extrema[2];
1000   Объявляет — const double CloseToZeroTolerance = 0.1 * (FMath::Abs(Coeffs[0]) + FMath::Abs(Coeffs[1]) + FMath::Abs(Coeffs[2]) + FMath::Abs(Coeffs[3]));
1001   Объявляет — const int32 NumExtrema = CubicExtrema(Coeffs[0], Coeffs[1], Coeffs[2], Extrema);
1003   Объявляет — int32 NumExtremaUsed = 0;
1004   Цикл — for (int32 I = 0; I < NumExtrema; ++I)
1006     Объявляет — const double X = Extrema[I];
1007     Объявляет — const double FuncValue = Coeffs[0] * X * X * X + Coeffs[1] * X * X + Coeffs[2] * X + Coeffs[3];
1008     Если (FMath::IsNearlyZero(FuncValue, CloseToZeroTolerance))
1010       Записывает в Out[NumExtremaUsed++] значение Extrema[I]
1015   Объявляет — double Roots[3];
1016   Объявляет — const int32 NumRoots = CubicSolve(Coeffs, Roots);
1019   Цикл — for (int32 I = 0; I < NumRoots; ++I)
1021     Объявляет — int NextI = NumExtremaUsed + I;
1022     Вызывает check(NextI < MaxNumRootsAndExtrema)
1023     Записывает в Out[NextI] значение Roots[I]
1027   Вызывает Algo::Sort(TArrayView<double>(Out, NumExtremaUsed + NumRoots), [](const double& A, const double& B) { return FMath::Abs(A) < FMath::Abs(B); })
1031   Возвращает NumExtremaUsed + NumRoots
```

<a id="sym-1185989"></a>

## ClothingMeshUtils::CoplanarityParam::__anon4285ca020602

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 1027 · function

```
ClothingMeshUtils::CoplanarityParam::__anon4285ca020602(const double& A, const double& B)
```

Лямбда AST · строки 1027–1029

```
1027 Захват лямбды — []
1028 Возвращает FMath::Abs(A) < FMath::Abs(B)
```

<a id="sym-1185990"></a>

## ClothingMeshUtils::GetPointBaryAndDistWithNormals

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 1035 · function

```
FVector4f ClothingMeshUtils::GetPointBaryAndDistWithNormals(const FVector3f & A,const FVector3f & B,const FVector3f & C,const FVector3f & InputNA,const FVector3f & InputNB,const FVector3f & InputNC,const FVector3f & Point)
```

AST · строки 1035–1148

```
1042 Объявляет — const FVector3f UseNA = -InputNA;
1043 Объявляет — const FVector3f UseNB = -InputNB;
1044 Объявляет — const FVector3f UseNC = -InputNC;
1048 Объявляет — double W[MaxNumRootsAndExtrema];
1049 Объявляет — const int32 CoplanarityParamCount = CoplanarityParam(A, B, C, UseNA, UseNB, UseNC, Point, W);
1051 Если (CoplanarityParamCount == 0)
1055   Возвращает GetPointBaryAndDist(A, B, C, Point)
1058 Объявляет — const FVector3f ClosestPoint = (FVector3f)FMath::ClosestPointOnTriangleToPoint((FVector)Point, (FVector)A, (FVector)B, (FVector)C);
1059 Объявляет — const float DistanceToTriangle = FVector3f::Distance(Point, ClosestPoint);
1061 Объявляет — FVector4f BaryAndDist;
1062 Объявляет — float MinDistanceSq = TNumericLimits<float>::Max();
1063 Объявляет — bool bAnySolutionFound = false;
1068 Цикл — for (int32 CoplanarityParamIndex = 0; CoplanarityParamIndex < CoplanarityParamCount; ++CoplanarityParamIndex)
1070   Если (FMath::Abs(W[CoplanarityParamIndex]) > 3.0f * DistanceToTriangle)
1072     Переходит к следующей итерации — continue;
1076   Объявляет — FVector3f AW = A + W[CoplanarityParamIndex] * UseNA;
1077   Объявляет — FVector3f BW = B + W[CoplanarityParamIndex] * UseNB;
1078   Объявляет — FVector3f CW = C + W[CoplanarityParamIndex] * UseNC;
1080   Объявляет — FPlane4f TrianglePlane(AW, BW, CW);
1082   Объявляет — const FVector3f PointOnTriPlane = FVector3f::PointPlaneProject(Point, TrianglePlane);
1085   Объявляет — const FVector TriNorm = ((FVector)BW - (FVector)AW).Cross((FVector)CW - (FVector)AW);
1086   Объявляет — const double TriNormSizeSquared = TriNorm.SizeSquared();
1087   Если (TriNormSizeSquared <= UE_DOUBLE_SMALL_NUMBER)
1089     Переходит к следующей итерации — continue;
1092   Объявляет — const FVector3f BaryCoords = (FVector3f)FMath::ComputeBaryCentric2D((FVector)PointOnTriPlane, (FVector)AW, (FVector)BW, (FVector)CW);
1094   Вызывает checkf(!(BaryCoords.X == BaryCoords.Y && BaryCoords.Y == BaryCoords.Z && BaryCoords.Z == 0.0f), TEXT("ComputeBaryCentric2D returned all zeros despite triangle area being non-zero"))
1097   Записывает в bAnySolutionFound значение true
1099   Если (BaryCoords.X >= 0.0f && BaryCoords.X <= 1.0f && BaryCoords.Y >= 0.0f && BaryCoords.Y <= 1.0f && BaryCoords.Z >= 0.0f && BaryCoords.Z <= 1.0f)
1103     Записывает в BaryAndDist значение FVector4f(BaryCoords, (float)W[CoplanarityParamIndex])
1104     Выходит из ближайшего цикла или switch — break;
1107   Объявляет — const float DistSq = FMath::Square(BaryCoords.X - 0.5) + FMath::Square(BaryCoords.Y - 0.5) + FMath::Square(BaryCoords.Z - 0.5);
1111   Если (DistSq < MinDistanceSq)
1113     Записывает в BaryAndDist значение FVector4f(BaryCoords, (float)W[CoplanarityParamIndex])
1114     Записывает в MinDistanceSq значение DistSq
1119 Объявляет — bool bRequireFallback = false;
1121 Если (bAnySolutionFound)
1123   Объявляет — const FVector3f ReprojectedPoint = BaryAndDist.X * (A + UseNA * BaryAndDist.W) + BaryAndDist.Y * (B + UseNB * BaryAndDist.W) + BaryAndDist.Z * (C + UseNC * BaryAndDist.W);
1128   Объявляет — const float Distance = FVector3f::Distance(Point, ReprojectedPoint);
1134   Записывает в bRequireFallback значение !FMath::IsNearlyZero(Distance, KINDA_SMALL_NUMBER)
1136 Иначе
1139   Записывает в bRequireFallback значение true
1142 Если (bRequireFallback)
1144   Возвращает GetPointBaryAndDist(A, B, C, Point)
1147 Возвращает BaryAndDist
```

<a id="sym-1185991"></a>

## ClothingMeshUtils::ComputeVertexContributions

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 1150 · function

```
void ClothingMeshUtils::ComputeVertexContributions(TArray<FMeshToMeshVertData> & InOutSkinningData,const FPointWeightMap * const InMaxDistances,const bool bInSmoothTransition,const bool bInUseMultipleInfluences)
```

AST · строки 1150–1201

```
1157 Если (InMaxDistances && InMaxDistances->Num())
1159   Перебор — for (FMeshToMeshVertData& VertData : InOutSkinningData)
1161     Объявляет — const bool IsStatic0 = InMaxDistances->IsBelowThreshold(VertData.SourceMeshVertIndices[0]);
1162     Объявляет — const bool IsStatic1 = InMaxDistances->IsBelowThreshold(VertData.SourceMeshVertIndices[1]);
1163     Объявляет — const bool IsStatic2 = InMaxDistances->IsBelowThreshold(VertData.SourceMeshVertIndices[2]);
1166     Если ((IsStatic0 && IsStatic1 && IsStatic2) || (bInUseMultipleInfluences && VertData.Weight == 0.f))
1168       Записывает в VertData.SourceMeshVertIndices[3] значение 0xFFFF
1173     Иначе
1173       Если ((!IsStatic0 && !IsStatic1 && !IsStatic2) || !bInSmoothTransition)
1175         Записывает в VertData.SourceMeshVertIndices[3] значение 0
1177       Иначе
1182         Объявляет — float StaticAlpha = IsStatic0 * VertData.PositionBaryCoordsAndDist.X + IsStatic1 * VertData.PositionBaryCoordsAndDist.Y + IsStatic2 * VertData.PositionBaryCoordsAndDist.Z;
1186         Записывает в StaticAlpha значение FMath::Clamp(StaticAlpha, 0.0f, 1.0f)
1188         Записывает в VertData.SourceMeshVertIndices[3] значение static_cast<uint16>(StaticAlpha * 0xFFFF)
1192 Иначе
1195   Перебор — for (FMeshToMeshVertData& VertData : InOutSkinningData)
1197     Записывает в VertData.SourceMeshVertIndices[3] значение 0
```

<a id="sym-1185992"></a>

## ClothingMeshUtils::FVertexParameterMapper::Map

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 1203 · function

```
void ClothingMeshUtils::FVertexParameterMapper::Map(TConstArrayView<float> Source,TArray<float> & Dest)
```

AST · строки 1203–1209

```
1205 Вызывает Map(Source, Dest, [](FVector3f Bary, float A, float B, float C) { return Bary.X * A + Bary.Y * B + Bary.Z * C; })
```

<a id="sym-1185993"></a>

## ClothingMeshUtils::FVertexParameterMapper::Map::__anon4285ca020702

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 1206 · function

```
ClothingMeshUtils::FVertexParameterMapper::Map::__anon4285ca020702(FVector3f Bary, float A, float B, float C)
```

Лямбда AST · строки 1206–1208

```
1205 Захват лямбды — []
1207 Возвращает Bary.X * A + Bary.Y * B + Bary.Z * C
```

<a id="sym-1185994"></a>

## ClothingMeshUtils::FVertexParameterMapper::GenerateEmbeddedPositions

Source/Runtime/ClothingSystemRuntimeCommon/Private/Utils/ClothingMeshUtils.cpp, строка 1211 · function

```
void ClothingMeshUtils::FVertexParameterMapper::GenerateEmbeddedPositions(TArray<FVector4> & OutEmbeddedPositions,TArray<int32> & OutSourceIndices)
```

AST · строки 1211–1245

```
1213 Объявляет — const ClothMeshDesc SourceMesh(Mesh1Positions, Mesh1Normals, Mesh1Indices);
1215 Объявляет — const int32 NumPositions = Mesh0Positions.Num();
1217 Вызывает OutEmbeddedPositions.Reset()
1218 Вызывает OutEmbeddedPositions.AddUninitialized(NumPositions)
1220 Вызывает OutSourceIndices.Reset(NumPositions * 3)
1222 Цикл — for(int32 PositionIndex = 0 ; PositionIndex < NumPositions ; ++PositionIndex)
1224   Объявляет — const FVector3f& Position = Mesh0Positions[PositionIndex];
1226   Объявляет — const int32 TriBaseIndex = GetBestTriangleBaseIndex(SourceMesh, (FVector)Position);
1228   Объявляет — const int32 IA = Mesh1Indices[TriBaseIndex];
1229   Объявляет — const int32 IB = Mesh1Indices[TriBaseIndex + 1];
1230   Объявляет — const int32 IC = Mesh1Indices[TriBaseIndex + 2];
1232   Объявляет — const FVector3f& A = Mesh1Positions[IA];
1233   Объявляет — const FVector3f& B = Mesh1Positions[IB];
1234   Объявляет — const FVector3f& C = Mesh1Positions[IC];
1236   Объявляет — const FVector3f& NA = Mesh1Normals[IA];
1237   Объявляет — const FVector3f& NB = Mesh1Normals[IB];
1238   Объявляет — const FVector3f& NC = Mesh1Normals[IC];
1240   Записывает в OutEmbeddedPositions[PositionIndex] значение (FVector4)GetPointBaryAndDistWithNormals(A, B, C, NA, NB, NC, Position)
1241   Вызывает OutSourceIndices.Add(IA)
1242   Вызывает OutSourceIndices.Add(IB)
1243   Вызывает OutSourceIndices.Add(IC)
```

<a id="sym-1185995"></a>

## UClothConfigCommon::UClothConfigCommon

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 33 · prototype

```
UClothConfigCommon::UClothConfigCommon()
```

[Разбор связанной реализации](symbols-1186.md#sym-1185830)

<a id="sym-1185996"></a>

## UClothConfigCommon::MigrateFrom

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 37 · function

```
void UClothConfigCommon::MigrateFrom(const FClothConfig_Legacy &)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1185997"></a>

## UClothConfigCommon::MigrateFrom

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 40 · function

```
void UClothConfigCommon::MigrateFrom(const class UClothSharedConfigCommon *)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1185998"></a>

## UClothConfigCommon::MigrateTo

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 47 · function

```
bool UClothConfigCommon::MigrateTo(FClothConfig_Legacy &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1185999"></a>

## UClothConfigCommon::NeedsSelfCollisionData

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 51 · function

```
bool UClothConfigCommon::NeedsSelfCollisionData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1186000"></a>

## UClothConfigCommon::NeedsInverseMasses

Source/Runtime/ClothingSystemRuntimeCommon/Public/ClothConfig.h, строка 54 · function

```
bool UClothConfigCommon::NeedsInverseMasses() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

