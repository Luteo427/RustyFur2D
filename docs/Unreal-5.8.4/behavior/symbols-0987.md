# Записи 986001–987000

[По модулям](README.md) · [Предыдущий том](symbols-0986.md) · [Следующий том](symbols-0988.md)

<a id="sym-986001"></a>

## TraceServices::FMiscTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.cpp, строка 105 · function

```
bool TraceServices::FMiscTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 105–335

```
107 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FMiscTraceAnalyzer"))
109 Объявляет — FAnalysisSessionEditScope _(Session);
111 Объявляет — const auto& EventData = Context.EventData;
113 Если (Session.GetBaseDateTime() == 0.0)
115   Вызывает Session.SetBaseDateTime(Context.EventTime.GetBaseDateTimestamp())
118 Выбор ветви — switch (RouteId)
120   Ветка RouteId_BeginFrame
122     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
123     Объявляет — uint8 FrameType = EventData.GetValue<uint8>("FrameType");
124     Вызывает check(FrameType < TraceFrameType_Count)
125     Вызывает FrameProvider.BeginFrame(ETraceFrameType(FrameType), Context.EventTime.AsSeconds(Cycle))
126     Выходит из ближайшего цикла или switch — break;
129   Ветка RouteId_EndFrame
131     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
132     Объявляет — uint8 FrameType = EventData.GetValue<uint8>("FrameType");
133     Вызывает check(FrameType < TraceFrameType_Count)
134     Вызывает FrameProvider.EndFrame(ETraceFrameType(FrameType), Context.EventTime.AsSeconds(Cycle))
135     Выходит из ближайшего цикла или switch — break;
138   Ветка RouteId_BeginGameFrame
139   Ветка RouteId_EndGameFrame
140   Ветка RouteId_BeginRenderFrame
141   Ветка RouteId_EndRenderFrame
143     Объявляет — ETraceFrameType FrameType;
144     Если (RouteId == RouteId_BeginGameFrame || RouteId == RouteId_EndGameFrame)
146       Записывает в FrameType значение TraceFrameType_Game
148     Иначе
150       Записывает в FrameType значение TraceFrameType_Rendering
152     Объявляет — const uint8* BufferPtr = EventData.GetAttachment();
153     Объявляет — uint64 CycleDiff = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
154     Объявляет — uint64 Cycle = LastFrameCycle[FrameType] + CycleDiff;
155     Записывает в LastFrameCycle[FrameType] значение Cycle
156     Если (RouteId == RouteId_BeginGameFrame || RouteId == RouteId_BeginRenderFrame)
158       Вызывает FrameProvider.BeginFrame(FrameType, Context.EventTime.AsSeconds(Cycle))
160     Иначе
162       Вызывает FrameProvider.EndFrame(FrameType, Context.EventTime.AsSeconds(Cycle))
164     Выходит из ближайшего цикла или switch — break;
167   Ветка RouteId_ChannelAnnounce
168     Вызывает OnChannelAnnounce(Context)
169     Выходит из ближайшего цикла или switch — break;
171   Ветка RouteId_ChannelToggle
172     Вызывает OnChannelToggle(Context)
173     Выходит из ближайшего цикла или switch — break;
175   Ветка RouteId_ScreenshotHeader
177     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
178     Объявляет — TSharedPtr<FScreenshot> Screenshot = ScreenshotProvider.AddScreenshot(Id);
179     Записывает в Screenshot->Id значение Id
181     Вызывает EventData.GetString("Name", Screenshot->Name)
183     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
184     Записывает в Screenshot->Timestamp значение Context.EventTime.AsSeconds(Cycle)
186     Записывает в Screenshot->Width значение EventData.GetValue<uint32>("Width")
187     Записывает в Screenshot->Height значение EventData.GetValue<uint32>("Height")
188     Записывает в Screenshot->ChunkNum значение EventData.GetValue<uint32>("TotalChunkNum")
189     Записывает в Screenshot->Size значение EventData.GetValue<uint32>("Size")
190     Вызывает Screenshot->Data.Reserve(Screenshot->Size)
192     Объявляет — FLogMessageSpec& LogMessageSpec = LogProvider.GetMessageSpec(Cycle);
193     Записывает в LogMessageSpec.Category значение &LogProvider.GetCategory(ScreenshotLogCategoryId)
194     Записывает в LogMessageSpec.Line значение Id
195     Записывает в LogMessageSpec.File значение nullptr
196     Записывает в LogMessageSpec.FormatString значение nullptr
197     Записывает в LogMessageSpec.Verbosity значение ELogVerbosity::Log
199     Вызывает LogProvider.AppendMessage(Cycle, Screenshot->Timestamp, Screenshot->Name)
201     Выходит из ближайшего цикла или switch — break;
204   Ветка RouteId_ScreenshotChunk
206     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
207     Объявляет — uint16 ChunkNum = EventData.GetValue<uint16>("ChunkNum");
208     Объявляет — uint16 Size = EventData.GetValue<uint16>("Size");
209     Объявляет — TArrayView<const uint8> Data = EventData.GetArrayView<uint8>("Data");
211     Вызывает ScreenshotProvider.AddScreenshotChunk(Id, ChunkNum, Size, Data)
213     Выходит из ближайшего цикла или switch — break;
218   Ветка RouteId_RegisterGameThread
220     Объявляет — const uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
221     Вызывает ThreadProvider.AddGameThread(ThreadId)
222     Выходит из ближайшего цикла или switch — break;
225   Ветка RouteId_CreateThread
227     Объявляет — const uint32 CreatedThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context, "CreatedThreadId");
228     Объявляет — const EThreadPriority Priority = static_cast<EThreadPriority>(EventData.GetValue<uint32>("Priority"));
229     Объявляет — const TCHAR* CreatedThreadName = reinterpret_cast<const TCHAR*>(EventData.GetAttachment());
230     Вызывает ThreadProvider.AddThread(CreatedThreadId, CreatedThreadName, Priority)
231     Объявляет — const uint32 CurrentThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context, "CurrentThreadId");
232     Объявляет — FThreadState* ThreadState = GetThreadState(CurrentThreadId);
233     Если (ThreadState->ThreadGroupStack.Num())
235       Вызывает ThreadProvider.SetThreadGroup(CreatedThreadId, ThreadState->ThreadGroupStack.Top())
237     Выходит из ближайшего цикла или switch — break;
240   Ветка RouteId_SetThreadGroup
242     Объявляет — const TCHAR* GroupName = Session.StoreString(ANSI_TO_TCHAR(reinterpret_cast<const char*>(EventData.GetAttachment())));
243     Объявляет — const uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
244     Вызывает ThreadProvider.SetThreadGroup(ThreadId, GroupName)
245     Выходит из ближайшего цикла или switch — break;
248   Ветка RouteId_BeginThreadGroupScope
250     Объявляет — const TCHAR* GroupName = Session.StoreString(ANSI_TO_TCHAR(reinterpret_cast<const char*>(EventData.GetAttachment())));
251     Объявляет — const uint32 CurrentThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context, "CurrentThreadId");
252     Объявляет — FThreadState* ThreadState = GetThreadState(CurrentThreadId);
253     Вызывает ThreadState->ThreadGroupStack.Push(GroupName)
254     Выходит из ближайшего цикла или switch — break;
257   Ветка RouteId_EndThreadGroupScope
259     Объявляет — const uint32 CurrentThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context, "CurrentThreadId");
260     Объявляет — FThreadState* ThreadState = GetThreadState(CurrentThreadId);
261     Вызывает ThreadState->ThreadGroupStack.Pop()
262     Выходит из ближайшего цикла или switch — break;
267   Ветка RouteId_RegionBegin
269     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
270     Объявляет — FString Name;
271     Вызывает check(EventData.GetString("RegionName", Name))
274     Объявляет — FString Category;
275     Вызывает EventData.GetString("Category", Category)
276     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
278     Объявляет — FProviderEditScopeLock RegionProviderScopedLock(RegionProvider);
279     Вызывает RegionProvider.AppendRegionBegin(*Name, Time, Category.IsEmpty() ? nullptr : *Category)
281     Вызывает Session.UpdateDurationSeconds(Time)
282     Выходит из ближайшего цикла или switch — break;
285   Ветка RouteId_RegionBeginWithId
287     Объявляет — uint64 CycleAndId = EventData.GetValue<uint64>("CycleAndId");
288     Объявляет — FString Name;
289     Вызывает check(EventData.GetString("RegionName", Name))
292     Объявляет — FString Category;
293     Вызывает EventData.GetString("Category", Category)
294     Объявляет — double Time = Context.EventTime.AsSeconds(CycleAndId);
296     Объявляет — FProviderEditScopeLock RegionProviderScopedLock(RegionProvider);
297     Вызывает RegionProvider.AppendRegionBeginWithId(*Name, CycleAndId, Time, Category.IsEmpty() ? nullptr : *Category)
300     Вызывает Session.UpdateDurationSeconds(Time)
301     Выходит из ближайшего цикла или switch — break;
304   Ветка RouteId_RegionEnd
306     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
307     Объявляет — FString Name;
308     Вызывает EventData.GetString("RegionName", Name)
309     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
311     Объявляет — FProviderEditScopeLock RegionProviderScopedLock(RegionProvider);
312     Вызывает RegionProvider.AppendRegionEnd(*Name, Time)
315     Вызывает Session.UpdateDurationSeconds(Time)
316     Выходит из ближайшего цикла или switch — break;
319   Ветка RouteId_RegionEndWithId
321     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
322     Объявляет — uint64 RegionId = EventData.GetValue<uint64>("RegionId", 0);
323     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
325     Объявляет — FProviderEditScopeLock RegionProviderScopedLock(RegionProvider);
326     Вызывает RegionProvider.AppendRegionEndWithId(RegionId, Time)
329     Вызывает Session.UpdateDurationSeconds(Time)
330     Выходит из ближайшего цикла или switch — break;
334 Возвращает true
```

<a id="sym-986002"></a>

## TraceServices::FMiscTraceAnalyzer::OnChannelAnnounce

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.cpp, строка 337 · function

```
void TraceServices::FMiscTraceAnalyzer::OnChannelAnnounce(const FOnEventContext & Context)
```

AST · строки 337–346

```
339 Объявляет — FString ChannelName = FTraceAnalyzerUtils::LegacyAttachmentString<ANSICHAR>("Name", Context);
340 Объявляет — uint32 ChannelId = Context.EventData.GetValue<uint32>("Id");
341 Объявляет — bool bEnabled = Context.EventData.GetValue<bool>("IsEnabled");
342 Объявляет — bool bReadOnly = Context.EventData.GetValue<bool>("ReadOnly", false);
344 Вызывает ChannelProvider.AnnounceChannel(*ChannelName, ChannelId, bReadOnly)
345 Вызывает ChannelProvider.UpdateChannel(ChannelId, bEnabled)
```

<a id="sym-986003"></a>

## TraceServices::FMiscTraceAnalyzer::OnChannelToggle

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.cpp, строка 348 · function

```
void TraceServices::FMiscTraceAnalyzer::OnChannelToggle(const FOnEventContext & Context)
```

AST · строки 348–353

```
350 Объявляет — uint32 ChannelId = Context.EventData.GetValue<uint32>("Id");
351 Объявляет — bool bEnabled = Context.EventData.GetValue<bool>("IsEnabled");
352 Вызывает ChannelProvider.UpdateChannel(ChannelId, bEnabled)
```

<a id="sym-986004"></a>

## TraceServices::FMiscTraceAnalyzer::GetThreadState

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.cpp, строка 355 · function

```
FMiscTraceAnalyzer::FThreadState * TraceServices::FMiscTraceAnalyzer::GetThreadState(uint32 ThreadId)
```

AST · строки 355–363

```
357 Если (!ThreadStateMap.Contains(ThreadId))
359   Объявляет — TSharedRef<FThreadState> ThreadState = MakeShared<FThreadState>();
360   Вызывает ThreadStateMap.Add(ThreadId, ThreadState)
362 Возвращает &ThreadStateMap[ThreadId].Get()
```

<a id="sym-986005"></a>

## TraceServices::FMiscTraceAnalyzer::FMiscTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.h, строка 25 · prototype

```
TraceServices::FMiscTraceAnalyzer::FMiscTraceAnalyzer(IAnalysisSession & Session,FThreadProvider & ThreadProvider,FLogProvider & LogProvider,FFrameProvider & FrameProvider,FChannelProvider & ChannelProvider,FScreenshotProvider & ScreenshotProvider,FRegionProvider & RegionProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985997)

<a id="sym-986006"></a>

## TraceServices::FMiscTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.h, строка 32 · prototype

```
void TraceServices::FMiscTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985998)

<a id="sym-986007"></a>

## TraceServices::FMiscTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.h, строка 33 · prototype

```
void TraceServices::FMiscTraceAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985999)

<a id="sym-986008"></a>

## TraceServices::FMiscTraceAnalyzer::OnThreadInfo

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.h, строка 34 · prototype

```
void TraceServices::FMiscTraceAnalyzer::OnThreadInfo(const FThreadInfo & ThreadInfo)
```

[Разбор связанной реализации](symbols-0986.md#sym-986000)

<a id="sym-986009"></a>

## TraceServices::FMiscTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.h, строка 35 · prototype

```
bool TraceServices::FMiscTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986001)

<a id="sym-986010"></a>

## TraceServices::FMiscTraceAnalyzer::GetThreadState

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.h, строка 66 · prototype

```
FThreadState * TraceServices::FMiscTraceAnalyzer::GetThreadState(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986004)

<a id="sym-986011"></a>

## TraceServices::FMiscTraceAnalyzer::OnChannelAnnounce

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.h, строка 67 · prototype

```
void TraceServices::FMiscTraceAnalyzer::OnChannelAnnounce(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986002)

<a id="sym-986012"></a>

## TraceServices::FMiscTraceAnalyzer::OnChannelToggle

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.h, строка 68 · prototype

```
void TraceServices::FMiscTraceAnalyzer::OnChannelToggle(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986003)

<a id="sym-986013"></a>

## TraceServices::FModuleAnalyzer::FModuleAnalyzer

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.cpp, строка 24 · function

```
TraceServices::FModuleAnalyzer::FModuleAnalyzer(IAnalysisSession & InSession)
```

AST · строки 24–29

```
25 Инициализирует — : Session(InSession) , Provider(nullptr) , ModuleBaseShift(0)
28 Пустое тело функции.
```

<a id="sym-986014"></a>

## TraceServices::FModuleAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.cpp, строка 33 · function

```
void TraceServices::FModuleAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 33–39

```
35 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
36 Вызывает Builder.RouteEvent(RouteId_ModuleInit, "Diagnostics", "ModuleInit")
37 Вызывает Builder.RouteEvent(RouteId_ModuleLoad, "Diagnostics", "ModuleLoad")
38 Вызывает Builder.RouteEvent(RouteId_ModuleUnload, "Diagnostics", "ModuleUnload")
```

<a id="sym-986015"></a>

## TraceServices::FModuleAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.cpp, строка 43 · function

```
void TraceServices::FModuleAnalyzer::OnAnalysisEnd()
```

AST · строки 43–49

```
45 Если (Provider)
47   Вызывает Provider->OnAnalysisComplete()
```

<a id="sym-986016"></a>

## TraceServices::FModuleAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.cpp, строка 53 · function

```
bool TraceServices::FModuleAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 53–99

```
55 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FModuleAnalyzer"))
57 Выбор ветви — switch (RouteId)
59   Ветка RouteId_ModuleInit
61     Записывает в ModuleBaseShift значение IntCastChecked<uint8>(Context.EventData.GetValue("ModuleBaseShift", 16))
62     Объявляет — FAnsiStringView SymbolFormat;
63     Если (Context.EventData.GetString("SymbolFormat", SymbolFormat))
65       Вызывает check(Provider == nullptr)
66       Объявляет — TSharedPtr<IModuleAnalysisProvider> ModuleProvider = CreateModuleProvider(Session, SymbolFormat);
67       Если (ModuleProvider)
69         Вызывает Session.AddProvider(GetModuleProviderName(), ModuleProvider, ModuleProvider)
70         Записывает в Provider значение ModuleProvider.Get()
74     Выходит из ближайшего цикла или switch — break;
76   Ветка RouteId_ModuleLoad
77     Если (Provider != nullptr)
79       Объявляет — FStringView ModuleName;
80       Если (Context.EventData.GetString("Name", ModuleName))
82         Объявляет — const uint64 Base = GetBaseAddress(Context.EventData);
83         Объявляет — const uint32 Size = Context.EventData.GetValue<uint32>("Size");
84         Объявляет — const TArrayReader<uint8>& ImageId = Context.EventData.GetArray<uint8>("ImageId");
85         Вызывает Provider->OnModuleLoad(ModuleName, Base, Size, ImageId.GetData(), ImageId.Num())
88     Выходит из ближайшего цикла или switch — break;
90   Ветка RouteId_ModuleUnload
91     Если (Provider != nullptr)
93       Объявляет — const uint64 Base = GetBaseAddress(Context.EventData);
94       Вызывает Provider->OnModuleUnload(Base)
96     Выходит из ближайшего цикла или switch — break;
98 Возвращает true
```

<a id="sym-986017"></a>

## TraceServices::FModuleAnalyzer::GetBaseAddress

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.cpp, строка 103 · function

```
uint64 TraceServices::FModuleAnalyzer::GetBaseAddress(const FEventData & EventData) const
```

AST · строки 103–116

```
105 Если (ModuleBaseShift == 0)
108   Возвращает EventData.GetValue<uint64>("Base")
110 Иначе
113   Объявляет — uint64 Base = uint64(EventData.GetValue<uint32>("Base"));
114   Возвращает Base << ModuleBaseShift
```

<a id="sym-986018"></a>

## TraceServices::FModuleAnalyzer::FModuleAnalyzer

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.h, строка 17 · prototype

```
TraceServices::FModuleAnalyzer::FModuleAnalyzer(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986013)

<a id="sym-986019"></a>

## TraceServices::FModuleAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.h, строка 18 · prototype

```
void TraceServices::FModuleAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986014)

<a id="sym-986020"></a>

## TraceServices::FModuleAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.h, строка 19 · prototype

```
void TraceServices::FModuleAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0987.md#sym-986015)

<a id="sym-986021"></a>

## TraceServices::FModuleAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.h, строка 20 · prototype

```
bool TraceServices::FModuleAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986016)

<a id="sym-986022"></a>

## TraceServices::FModuleAnalyzer::GetBaseAddress

Source/Developer/TraceServices/Private/Analyzers/ModuleAnalysis.h, строка 23 · prototype

```
uint64 TraceServices::FModuleAnalyzer::GetBaseAddress(const FEventData & EventData) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986017)

<a id="sym-986023"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNetTrace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-986024"></a>

## TraceServices::FNetTraceAnalyzer::FNetTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 28 · function

```
TraceServices::FNetTraceAnalyzer::FNetTraceAnalyzer(IAnalysisSession & InSession,FNetProfilerProvider & InNetProfilerProvider)
```

AST · строки 28–35

```
29 Инициализирует — : Session(InSession) , NetProfilerProvider(InNetProfilerProvider) , FrameProvider(ReadFrameProvider(InSession)) , NetTraceVersion(0) , NetTraceReporterVersion(0)
34 Пустое тело функции.
```

<a id="sym-986025"></a>

## TraceServices::FNetTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 37 · function

```
void TraceServices::FNetTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 37–66

```
39 Объявляет — auto& Builder = Context.InterfaceBuilder;
41 Вызывает Builder.RouteEvent(RouteId_InitEvent, "NetTrace", "InitEvent")
42 Вызывает Builder.RouteEvent(RouteId_InstanceDestroyedEvent, "NetTrace", "InstanceDestroyedEvent")
43 Вызывает Builder.RouteEvent(RouteId_NameEvent, "NetTrace", "NameEvent")
44 Вызывает Builder.RouteEvent(RouteId_PacketContentEvent, "NetTrace", "PacketContentEvent")
45 Вызывает Builder.RouteEvent(RouteId_PacketEvent, "NetTrace", "PacketEvent")
46 Вызывает Builder.RouteEvent(RouteId_PacketDroppedEvent, "NetTrace", "PacketDroppedEvent")
47 Вызывает Builder.RouteEvent(RouteId_ConnectionCreatedEvent, "NetTrace", "ConnectionCreatedEvent")
48 Вызывает Builder.RouteEvent(RouteId_ConnectionUpdatedEvent, "NetTrace", "ConnectionUpdatedEvent")
51 Вызывает Builder.RouteEvent(RouteId_ConnectionClosedEvent, "NetTrace", "ConnectionClosedEvent")
52 Вызывает Builder.RouteEvent(RouteId_PacketStatsCounterEvent, "NetTrace", "PacketStatsCounterEvent")
53 Вызывает Builder.RouteEvent(RouteId_FrameStatsCounterEvent, "NetTrace", "FrameStatsCounterEvent")
54 Вызывает Builder.RouteEvent(RouteId_ObjectCreatedEvent, "NetTrace", "ObjectCreatedEvent")
55 Вызывает Builder.RouteEvent(RouteId_ObjectExistsEvent, "NetTrace", "ObjectExistsEvent")
56 Вызывает Builder.RouteEvent(RouteId_ObjectDestroyedEvent, "NetTrace", "ObjectDestroyedEvent")
57 Вызывает Builder.RouteEvent(RouteId_ConnectionStateUpdatedEvent, "NetTrace", "ConnectionStateUpdatedEvent")
58 Вызывает Builder.RouteEvent(RouteId_InstanceUpdatedEvent, "NetTrace", "InstanceUpdatedEvent")
62 Объявляет — FAnalysisSessionEditScope _(Session);
63 Записывает в BunchHeaderNameIndex значение NetProfilerProvider.AddNetProfilerName(TEXT("BunchHeader"))
64 Записывает в PendingNameIndex значение NetProfilerProvider.AddNetProfilerName(TEXT("Pending"))
```

<a id="sym-986026"></a>

## TraceServices::FNetTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 68 · function

```
void TraceServices::FNetTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-986027"></a>

## TraceServices::FNetTraceAnalyzer::GetTracedEventTypeIndex

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 72 · function

```
uint32 TraceServices::FNetTraceAnalyzer::GetTracedEventTypeIndex(FNetProfilerNameIndexType NameIndex,uint8 Level)
```

AST · строки 72–88

```
74 Объявляет — const uint64 TracedEventTypeKey = (((uint64)NameIndex) << 8U) | (uint64)Level;
76 Если (const uint32* NetProfilerEventTypeIndex = TraceEventTypeToNetProfilerEventTypeIndexMap.Find(TracedEventTypeKey))
78   Возвращает *NetProfilerEventTypeIndex
80 Иначе
83   Объявляет — uint32 NewEventTypeIndex = NetProfilerProvider.AddNetProfilerEventType(NameIndex, Level);
84   Вызывает TraceEventTypeToNetProfilerEventTypeIndexMap.Add(TracedEventTypeKey, NewEventTypeIndex)
86   Возвращает NewEventTypeIndex
```

<a id="sym-986028"></a>

## TraceServices::FNetTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 90 · function

```
bool TraceServices::FNetTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 90–223

```
92 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FNetTraceAnalyzer"))
94 Объявляет — FAnalysisSessionEditScope _(Session);
98 Если ((NetTraceVersion == 0) && (RouteId != RouteId_InitEvent) && (RouteId != RouteId_NameEvent))
100   Возвращает true
103 Объявляет — const auto& EventData = Context.EventData;
104 Выбор ветви — switch (RouteId)
106   Ветка RouteId_InitEvent
108     Объявляет — const uint64 TimestampCycles = EventData.GetValue<uint64>("Timestamp");
109     Записывает в StartTimeStamp значение Context.EventTime.AsSeconds(TimestampCycles)
110     Записывает в LastTimeStamp значение StartTimeStamp
113     Записывает в NetTraceVersion значение EventData.GetValue<uint32>("NetTraceVersion")
114     Записывает в NetTraceReporterVersion значение EventData.GetValue<uint32>("NetTraceReporterVersion")
116     Вызывает NetProfilerProvider.SetNetTraceVersion(NetTraceVersion)
118     Выходит из ближайшего цикла или switch — break;
120   Ветка RouteId_InstanceDestroyedEvent
122     Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
123     Вызывает DestroyActiveGameInstanceState(GameInstanceId)
125     Выходит из ближайшего цикла или switch — break;
127   Ветка RouteId_NameEvent
129     Объявляет — FNetProfilerNameIndexType TraceNameId = EventData.GetValue<FNetProfilerNameIndexType>("NameId");
130     Если (TracedNameIdToNetProfilerNameIdMap.Contains(TraceNameId))
133       Вызывает check(false)
135     Иначе
137       Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<UTF8CHAR>("Name", Context);
138       Вызывает TracedNameIdToNetProfilerNameIdMap.Add(TraceNameId, NetProfilerProvider.AddNetProfilerName(*Name))
141     Выходит из ближайшего цикла или switch — break;
143   Ветка RouteId_PacketContentEvent
145     Вызывает HandlePacketContentEvent(Context, EventData)
147     Выходит из ближайшего цикла или switch — break;
149   Ветка RouteId_PacketEvent
151     Вызывает HandlePacketEvent(Context, EventData)
153     Выходит из ближайшего цикла или switch — break;
155   Ветка RouteId_PacketDroppedEvent
157     Вызывает HandlePacketDroppedEvent(Context, EventData)
159     Выходит из ближайшего цикла или switch — break;
161   Ветка RouteId_ConnectionCreatedEvent
163     Вызывает HandleConnectionCreatedEvent(Context, EventData)
165     Выходит из ближайшего цикла или switch — break;
167   Ветка RouteId_PacketStatsCounterEvent
169     Вызывает HandlePacketStatsCounterEvent(Context, EventData)
171     Выходит из ближайшего цикла или switch — break;
173   Ветка RouteId_FrameStatsCounterEvent
175     Вызывает HandleFrameStatsCounterEvent(Context, EventData)
177     Выходит из ближайшего цикла или switch — break;
179   Ветка RouteId_ConnectionStateUpdatedEvent
181     Вызывает HandleConnectionStateUpdatedEvent(Context, EventData)
183     Выходит из ближайшего цикла или switch — break;
185   Ветка RouteId_ConnectionUpdatedEvent
187     Вызывает HandleConnectionUpdatedEvent(Context, EventData)
189     Выходит из ближайшего цикла или switch — break;
191   Ветка RouteId_ConnectionClosedEvent
193     Вызывает HandleConnectionClosedEvent(Context, EventData)
195     Выходит из ближайшего цикла или switch — break;
197   Ветка RouteId_ObjectCreatedEvent
199     Вызывает HandleObjectCreatedEvent(Context, EventData)
201     Выходит из ближайшего цикла или switch — break;
203   Ветка RouteId_ObjectExistsEvent
205     Вызывает HandleObjectExistsEvent(Context, EventData)
207     Выходит из ближайшего цикла или switch — break;
209   Ветка RouteId_ObjectDestroyedEvent
211     Вызывает HandleObjectDestroyedEvent(Context, EventData)
213     Выходит из ближайшего цикла или switch — break;
215   Ветка RouteId_InstanceUpdatedEvent
217     Вызывает HandleGameInstanceUpdatedEvent(Context, EventData)
219     Выходит из ближайшего цикла или switch — break;
222 Возвращает true
```

<a id="sym-986029"></a>

## TraceServices::FNetTraceAnalyzer::HandlePacketContentEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 225 · function

```
void TraceServices::FNetTraceAnalyzer::HandlePacketContentEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 225–412

```
227 Объявляет — const uint16 ConnectionId = EventData.GetValue<uint16>("ConnectionId");
228 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
229 Объявляет — const uint8 PacketType = EventData.GetValue<uint8>("PacketType");
233 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
234 Объявляет — FNetTraceConnectionState* ConnectionState = GetActiveConnectionState(GameInstanceId, ConnectionId);
235 Если (!ConnectionState)
237   Завершает вызов без значения
240 Объявляет — const ENetProfilerConnectionMode ConnectionMode = ENetProfilerConnectionMode(PacketType);
242 Объявляет — TArray<FNetProfilerContentEvent>& Events = (ConnectionState->BunchEvents)[ConnectionMode];
243 Объявляет — TArray<FBunchInfo>& BunchInfos = (ConnectionState->BunchInfos)[ConnectionMode];
246 Объявляет — TArrayView<const uint8> DataView = FTraceAnalyzerUtils::LegacyAttachmentArray("Data", Context);
247 Объявляет — uint64 BufferSize = DataView.Num();
248 Объявляет — const uint8* BufferPtr = DataView.GetData();
249 Объявляет — const uint8* BufferEnd = BufferPtr + BufferSize;
250 Объявляет — uint64 LastOffset = 0;
252 Объявляет — uint64 CurrentBunchOffset = 0U;
254 Цикл с условием — while (BufferPtr < BufferEnd)
257   Объявляет — const EContentEventType DecodedEventType = EContentEventType(*BufferPtr++);
258   Выбор ветви — switch (DecodedEventType)
260     Ветка EContentEventType::Object
261     Ветка EContentEventType::NameId
263       Объявляет — FNetProfilerContentEvent& Event = Events.Emplace_GetRef();
265       Объявляет — const uint8 DecodedNestingLevel = *BufferPtr++;
267       Объявляет — const uint64 DecodedNameOrObjectId = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
268       Объявляет — const uint64 DecodedEventStartPos = FTraceAnalyzerUtils::Decode7bit(BufferPtr) + LastOffset;
269       Записывает в LastOffset значение DecodedEventStartPos
270       Объявляет — const uint64 DecodedEventEndPos = FTraceAnalyzerUtils::Decode7bit(BufferPtr) + DecodedEventStartPos;
273       Записывает в Event.StartPos значение DecodedEventStartPos + CurrentBunchOffset
274       Записывает в Event.EndPos значение DecodedEventEndPos + CurrentBunchOffset
275       Записывает в Event.Level значение DecodedNestingLevel
277       Записывает в Event.ObjectInstanceIndex значение 0
278       Записывает в Event.NameIndex значение 0
279       Записывает в Event.BunchInfo.Value значение 0
281       Вызывает checkSlow(Event.EndPos > Event.StartPos)
283       Если (DecodedEventType == EContentEventType::Object)
286         Если (const FNetTraceActiveObjectState* ActiveObjectState = GameInstanceState->ActiveObjects.Find(DecodedNameOrObjectId))
288           Записывает в Event.NameIndex значение ActiveObjectState->NameIndex
289           Записывает в Event.ObjectInstanceIndex значение ActiveObjectState->ObjectIndex
291         Иначе
291           Если (DecodedNameOrObjectId != 0)
294             Объявляет — FNetProfilerObjectInstance& ObjectInstance = NetProfilerProvider.CreateObject(GameInstanceState->GameInstanceIndex);
297             Записывает в ObjectInstance.LifeTime.Begin значение GetLastTimestamp()
298             Записывает в ObjectInstance.NameIndex значение PendingNameIndex
299             Записывает в ObjectInstance.NetObjectId значение DecodedNameOrObjectId
300             Записывает в ObjectInstance.TypeId значение 0
303             Вызывает GameInstanceState->ActiveObjects.Add(DecodedNameOrObjectId, { ObjectInstance.ObjectIndex, ObjectInstance.NameIndex })
305             Записывает в Event.NameIndex значение ObjectInstance.NameIndex
306             Записывает в Event.ObjectInstanceIndex значение ObjectInstance.ObjectIndex
309       Иначе
309         Если (DecodedEventType == EContentEventType::NameId)
311           Если (const FNetProfilerNameIndexType* NetProfilerNameIndex = TracedNameIdToNetProfilerNameIdMap.Find(IntCastChecked<FNetProfilerNameIndexType>(DecodedNameOrObjectId)))
313             Записывает в Event.NameIndex значение *NetProfilerNameIndex
315           Иначе
317             Вызывает UE_LOGF(LogNetTrace, Warning, "PacketContentEvent GameInstanceId: %u, ConnectionId: %u %ls, Missing NameIndex: %llu", (uint32)GameInstanceId, (uint32)ConnectionId, ConnectionMode ? TEXT("Incoming") : TEXT("Outgoing"), DecodedNameOrObjectId)
322       Записывает в Event.EventTypeIndex значение GetTracedEventTypeIndex(Event.NameIndex, static_cast<uint8>(Event.Level))
324       Выходит из ближайшего цикла или switch — break;
326     Ветка EContentEventType::BunchEvent
328       Объявляет — const FNetProfilerNameIndexType DecodedNameId = IntCastChecked<FNetProfilerNameIndexType>(FTraceAnalyzerUtils::Decode7bit(BufferPtr));
330       Объявляет — uint32 DecodedBunchBits = 0U;
331       Если (NetTraceVersion >= ENetTraceAnalyzerVersion_FixedBunchSizeEncoding)
333         Записывает в DecodedBunchBits значение IntCastChecked<uint32>(FTraceAnalyzerUtils::Decode7bit(BufferPtr))
335       Иначе
337         Объявляет — const uint64 DecodedEventStartPos = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
338         Объявляет — const uint64 DecodedEventEndPos = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
339         Записывает в DecodedBunchBits значение IntCastChecked<uint32>((uint32)DecodedEventEndPos + (uint32)DecodedEventStartPos)
342       Объявляет — const FNetProfilerNameIndexType* NetProfilerNameIndex = DecodedNameId ? TracedNameIdToNetProfilerNameIdMap.Find(DecodedNameId) : nullptr;
344       Объявляет — FBunchInfo BunchInfo;
346       Записывает в BunchInfo.BunchInfo.Value значение 0
347       Записывает в BunchInfo.HeaderBits значение 0U
348       Записывает в BunchInfo.BunchBits значение DecodedBunchBits
349       Записывает в BunchInfo.FirstBunchEventIndex значение Events.Num()
350       Записывает в BunchInfo.NameIndex значение NetProfilerNameIndex ? *NetProfilerNameIndex : 0U
352       Вызывает BunchInfos.Add(BunchInfo)
355       Записывает в LastOffset значение 0U
357       Выходит из ближайшего цикла или switch — break;
359     Ветка EContentEventType::BunchHeaderEvent
361       Объявляет — const uint32 DecodedEventCount = IntCastChecked<uint32>(FTraceAnalyzerUtils::Decode7bit(BufferPtr));
362       Объявляет — const uint32 DecodedHeaderBits = IntCastChecked<uint32>(FTraceAnalyzerUtils::Decode7bit(BufferPtr));
364       Объявляет — FBunchInfo& BunchInfo = BunchInfos.Last();
366       Записывает в BunchInfo.EventCount значение DecodedEventCount
367       Записывает в BunchInfo.FirstBunchEventIndex значение Events.Num() - DecodedEventCount
370       Если (DecodedHeaderBits)
372         Если (NetTraceVersion >= ENetTraceAnalyzerVersion_BunchChannelIndex)
374           Объявляет — const uint64 DecodedBunchInfo = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
375           Если (NetTraceVersion >= ENetTraceAnalyzerVersion_BunchChannelInfo)
377             Записывает в BunchInfo.BunchInfo.Value значение DecodedBunchInfo
379           Иначе
381             Записывает в BunchInfo.BunchInfo.Value значение uint64(0)
382             Записывает в BunchInfo.BunchInfo.ChannelIndex значение DecodedBunchInfo
385           Если (BunchInfo.NameIndex)
387             Записывает в GameInstanceState->ChannelNames.FindOrAdd(BunchInfo.BunchInfo.ChannelIndex) значение BunchInfo.NameIndex
389           Иначе
391             Объявляет — const FNetProfilerNameIndexType* ExistingChannelNameIndex = GameInstanceState->ChannelNames.Find(BunchInfo.BunchInfo.ChannelIndex);
392             Записывает в BunchInfo.NameIndex значение ExistingChannelNameIndex ? *ExistingChannelNameIndex : 0U
395           Записывает в BunchInfo.BunchInfo.bIsValid значение 1U
398         Записывает в BunchInfo.HeaderBits значение DecodedHeaderBits
399         Записывает в CurrentBunchOffset значение 0U
401       Иначе
404         Записывает в CurrentBunchOffset значение BunchInfo.BunchBits
407       Выходит из ближайшего цикла или switch — break;
408   Операция — ;
411 Вызывает check(BufferPtr == BufferEnd)
```

<a id="sym-986030"></a>

## TraceServices::FNetTraceAnalyzer::AddEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 414 · function

```
void TraceServices::FNetTraceAnalyzer::AddEvent(TPagedArray<FNetProfilerContentEvent> & Events,const FNetProfilerContentEvent & InEvent,uint32 Offset,uint32 LevelOffset)
```

AST · строки 414–425

```
416 Объявляет — FNetProfilerContentEvent& Event = Events.PushBack();
418 Записывает в Event.EventTypeIndex значение GetTracedEventTypeIndex(InEvent.NameIndex, IntCastChecked<uint8>(InEvent.Level + LevelOffset))
419 Записывает в Event.NameIndex значение InEvent.NameIndex
420 Записывает в Event.ObjectInstanceIndex значение InEvent.ObjectInstanceIndex
421 Записывает в Event.StartPos значение InEvent.StartPos + Offset
422 Записывает в Event.EndPos значение InEvent.EndPos + Offset
423 Записывает в Event.Level значение InEvent.Level + LevelOffset
424 Записывает в Event.BunchInfo значение InEvent.BunchInfo
```

<a id="sym-986031"></a>

## TraceServices::FNetTraceAnalyzer::AddEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 427 · function

```
void TraceServices::FNetTraceAnalyzer::AddEvent(TPagedArray<FNetProfilerContentEvent> & Events,uint32 StartPos,uint32 EndPos,uint32 Level,FNetProfilerNameIndexType NameIndex,FNetProfilerBunchInfo BunchInfo)
```

AST · строки 427–438

```
429 Объявляет — FNetProfilerContentEvent& Event = Events.PushBack();
431 Записывает в Event.EventTypeIndex значение GetTracedEventTypeIndex(NameIndex, IntCastChecked<uint8>(Level))
432 Записывает в Event.NameIndex значение NameIndex
433 Записывает в Event.ObjectInstanceIndex значение 0
434 Записывает в Event.StartPos значение StartPos
435 Записывает в Event.EndPos значение EndPos
436 Записывает в Event.Level значение Level
437 Записывает в Event.BunchInfo значение BunchInfo
```

<a id="sym-986032"></a>

## TraceServices::FNetTraceAnalyzer::FlushPacketEvents

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 440 · function

```
void TraceServices::FNetTraceAnalyzer::FlushPacketEvents(FNetTraceConnectionState & ConnectionState,FNetProfilerConnectionData & ConnectionData,const ENetProfilerConnectionMode ConnectionMode)
```

AST · строки 440–501

```
442 Объявляет — TPagedArray<FNetProfilerContentEvent>& Events = ConnectionData.ContentEvents;
444 Объявляет — TArray<FNetProfilerContentEvent>& BunchEvents = ConnectionState.BunchEvents[ConnectionMode];
446 Объявляет — int32 CurrentBunchEventIndex = 0;
449 Объявляет — uint32 NextBunchOffset = 0U;
451 Объявляет — int32 NonBunchEventCount = ConnectionState.BunchInfos[ConnectionMode].Num() ? ConnectionState.BunchInfos[ConnectionMode][0].FirstBunchEventIndex : BunchEvents.Num();
454 Цикл с условием — while (CurrentBunchEventIndex < NonBunchEventCount)
456   Объявляет — const FNetProfilerContentEvent& BunchEvent = BunchEvents[CurrentBunchEventIndex];
458   Вызывает AddEvent(Events, BunchEvent, 0U, 0U)
460   Записывает в NextBunchOffset значение FMath::Max(static_cast<uint32>(BunchEvent.EndPos), NextBunchOffset)
461   Операция — ++CurrentBunchEventIndex
462   Операция — ++ConnectionData.ContentEventChangeCount
465 Объявляет — uint32 EventsToAdd = 0U;
466 Перебор — for (const FBunchInfo& Bunch : ConnectionState.BunchInfos[ConnectionMode])
468   Объявляет — uint32 BunchOffset = NextBunchOffset + Bunch.HeaderBits;
469   Обновляет EventsToAdd операцией += с Bunch.EventCount
472   Если (Bunch.HeaderBits)
475     Вызывает AddEvent(Events, NextBunchOffset, NextBunchOffset + Bunch.HeaderBits + Bunch.BunchBits, 0, Bunch.NameIndex, Bunch.BunchInfo)
478     Вызывает AddEvent(Events, NextBunchOffset, NextBunchOffset + Bunch.HeaderBits, 1, BunchHeaderNameIndex, FNetProfilerBunchInfo::MakeBunchInfo(0))
481     Цикл — for (uint32 EventIt = 0; EventIt < EventsToAdd; ++EventIt)
483       Объявляет — const FNetProfilerContentEvent& BunchEvent = BunchEvents[CurrentBunchEventIndex];
485       Вызывает AddEvent(Events, BunchEvent, BunchOffset, 1U)
486       Операция — ++CurrentBunchEventIndex
490     Обновляет NextBunchOffset операцией += с Bunch.BunchBits + Bunch.HeaderBits
493     Записывает в EventsToAdd значение 0U
496   Операция — ++ConnectionData.ContentEventChangeCount
499 Вызывает ConnectionState.BunchEvents[ConnectionMode].Reset()
500 Вызывает ConnectionState.BunchInfos[ConnectionMode].Reset()
```

<a id="sym-986033"></a>

## TraceServices::FNetTraceAnalyzer::HandlePacketEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 503 · function

```
void TraceServices::FNetTraceAnalyzer::HandlePacketEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 503–596

```
505 Объявляет — const uint64 TimestampCycles = EventData.GetValue<uint64>("Timestamp");
506 Объявляет — const uint32 PacketBits = EventData.GetValue<uint32>("PacketBits");
507 Объявляет — const uint32 SequenceNumber = EventData.GetValue<uint32>("SequenceNumber");
508 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
509 Объявляет — const uint16 ConnectionId = EventData.GetValue<uint16>("ConnectionId");
510 Объявляет — const uint8 PacketType = EventData.GetValue<uint8>("PacketType");
512 Объявляет — const ENetProfilerConnectionMode ConnectionMode = ENetProfilerConnectionMode(PacketType);
515 Записывает в LastTimeStamp значение Context.EventTime.AsSeconds(TimestampCycles)
518 Объявляет — const uint32 NetProfilerFrameIndex = GetCurrentNetProfilerFrameIndexAndFlushFrameStatsCountersIfNeeded( GameInstanceId, FrameProvider.GetFrameNumberForTimestamp(ETraceFrameType::TraceFrameType_Game, LastTimeStamp) );
523 Объявляет — FNetTraceConnectionState* ConnectionState = GetActiveConnectionState(GameInstanceId, ConnectionId);
524 Если (!ConnectionState)
526   Завершает вызов без значения
530 Объявляет — FNetProfilerConnectionData& ConnectionData = NetProfilerProvider.EditConnectionData(ConnectionState->ConnectionIndex, ConnectionMode);
532 Если (ConnectionMode == ENetProfilerConnectionMode::Incoming)
534   Если (ConnectionData.Packets.Num() > 0)
536     Объявляет — uint32 ExpectedSequenceNumber = ConnectionData.Packets.Last().SequenceNumber + 1U;
537     Цикл с условием — while (ExpectedSequenceNumber < SequenceNumber)
540       Объявляет — FNetProfilerPacket& Packet = ConnectionData.Packets.PushBack();
541       Записывает в Packet.SequenceNumber значение ExpectedSequenceNumber
544       Записывает в Packet.StartEventIndex значение ConnectionState->CurrentPacketStartIndex[ConnectionMode]
545       Записывает в Packet.EventCount значение 0
546       Записывает в Packet.TimeStamp значение GetLastTimestamp()
547       Записывает в Packet.DeliveryStatus значение ENetProfilerDeliveryStatus::Dropped
548       Записывает в Packet.ConnectionState значение ConnectionState->ConnectionState
549       Записывает в Packet.ContentSizeInBits значение 0
550       Записывает в Packet.TotalPacketSizeInBytes значение (Packet.ContentSizeInBits + 7u) >> 3u
552       Операция — ++ExpectedSequenceNumber
553       Операция — ++ConnectionData.PacketChangeCount
558 Объявляет — FNetProfilerPacket& Packet = ConnectionData.Packets.PushBack();
559 Операция — ++ConnectionData.PacketChangeCount
562 Вызывает FlushPacketEvents(*ConnectionState, ConnectionData, ConnectionMode)
564 Записывает в Packet.NetProfilerFrameIndex значение NetProfilerFrameIndex
567 Записывает в Packet.StartEventIndex значение ConnectionState->CurrentPacketStartIndex[ConnectionMode]
568 Записывает в Packet.EventCount значение static_cast<uint32>(ConnectionData.ContentEvents.Num()) - Packet.StartEventIndex
569 Записывает в Packet.TimeStamp значение GetLastTimestamp()
570 Записывает в Packet.SequenceNumber значение SequenceNumber
571 Записывает в Packet.DeliveryStatus значение ENetProfilerDeliveryStatus::Unknown
572 Записывает в Packet.ConnectionState значение ConnectionState->ConnectionState
574 Записывает в Packet.ContentSizeInBits значение PacketBits
575 Записывает в Packet.TotalPacketSizeInBytes значение (Packet.ContentSizeInBits + 7u) >> 3u
576 Записывает в Packet.DeliveryStatus значение ENetProfilerDeliveryStatus::Delivered
579 Записывает в Packet.StartStatsIndex значение static_cast<uint32>(ConnectionData.PacketStats.Num())
580 Записывает в Packet.StatsCount значение ConnectionState->PacketStats.Num()
581 Перебор — for (const FNetProfilerStats& Stat : ConnectionState->PacketStats)
583   Вызывает ConnectionData.PacketStats.EmplaceBack(Stat)
586 Вызывает ConnectionState->PacketStats.Reset()
587 Операция — ++ConnectionData.PacketStatsChangeCount
591 Записывает в ConnectionState->CurrentPacketStartIndex[ConnectionMode] значение static_cast<uint32>(ConnectionData.ContentEvents.Num())
592 Записывает в ConnectionState->CurrentPacketBitOffset[ConnectionMode] значение 0U
593 Записывает в ConnectionState->CurrentPacketStatsStartIndex[ConnectionMode] значение static_cast<uint32>(ConnectionData.PacketStats.Num())
```

<a id="sym-986034"></a>

## TraceServices::FNetTraceAnalyzer::FlushFrameStatsCounters

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 598 · function

```
void TraceServices::FNetTraceAnalyzer::FlushFrameStatsCounters(FNetTraceAnalyzer::FNetTraceGameInstanceState & GameInstanceState)
```

AST · строки 598–629

```
600 Если (FNetProfilerGameInstanceInternal* GameInstance = NetProfilerProvider.EditGameInstance(GameInstanceState.GameInstanceIndex))
602   Объявляет — const bool bIsNewFrame = (GameInstance->Frames->Num() == 0) || (GameInstance->Frames->Last().EngineFrameNumber != GameInstanceState.CurrentEngineFrameIndex);
604   Если (bIsNewFrame)
606     Объявляет — FNetProfilerFrame& Frame = GameInstance->Frames->EmplaceBack();
607     Записывает в Frame.EngineFrameNumber значение GameInstanceState.CurrentEngineFrameIndex
608     Записывает в Frame.StartStatsIndex значение static_cast<uint32>(GameInstance->FrameStats->Num())
609     Записывает в Frame.StatsCount значение GameInstanceState.FrameStatsCounters.Num()
610     Записывает в Frame.TimeStamp значение LastTimeStamp
612   Иначе
614     Объявляет — FNetProfilerFrame& Frame = GameInstance->Frames->Last();
615     Обновляет Frame.StatsCount операцией += с GameInstanceState.FrameStatsCounters.Num()
618   Перебор — for (const FNetProfilerStats& Stat : GameInstanceState.FrameStatsCounters)
620     Вызывает GameInstance->FrameStats->EmplaceBack(Stat)
623   Вызывает GameInstanceState.FrameStatsCounters.Reset()
624   Записывает в GameInstanceState.CurrentNetProfilerFrameIndex значение static_cast<uint32>(GameInstance->Frames->Num())
627   Операция — ++GameInstance->FramesChangeCount
```

<a id="sym-986035"></a>

## TraceServices::FNetTraceAnalyzer::GetCurrentNetProfilerFrameIndexAndFlushFrameStatsCountersIfNeeded

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 631 · function

```
uint32 TraceServices::FNetTraceAnalyzer::GetCurrentNetProfilerFrameIndexAndFlushFrameStatsCountersIfNeeded(uint32 GameInstanceId,uint32 EngineFrameIndex)
```

AST · строки 631–642

```
633 Объявляет — TSharedRef<FNetTraceAnalyzer::FNetTraceGameInstanceState> GameInstanceStateRef = GetOrCreateActiveGameInstanceState(GameInstanceId);
634 Объявляет — FNetTraceAnalyzer::FNetTraceGameInstanceState& GameInstanceState = GameInstanceStateRef.Get();
635 Если (EngineFrameIndex > GameInstanceState.CurrentEngineFrameIndex)
637   Вызывает FlushFrameStatsCounters(GameInstanceState)
638   Записывает в GameInstanceState.CurrentEngineFrameIndex значение EngineFrameIndex
641 Возвращает GameInstanceState.CurrentNetProfilerFrameIndex
```

<a id="sym-986036"></a>

## TraceServices::FNetTraceAnalyzer::HandlePacketDroppedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 644 · function

```
void TraceServices::FNetTraceAnalyzer::HandlePacketDroppedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 644–665

```
646 Объявляет — const uint64 TimestampCycles = EventData.GetValue<uint64>("Timestamp");
647 Объявляет — const uint32 SequenceNumber = EventData.GetValue<uint32>("SequenceNumber");
648 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
649 Объявляет — const uint16 ConnectionId = EventData.GetValue<uint16>("ConnectionId");
650 Объявляет — const uint8 PacketType = EventData.GetValue<uint8>("PacketType");
653 Записывает в LastTimeStamp значение Context.EventTime.AsSeconds(TimestampCycles)
655 Объявляет — FNetTraceConnectionState* ConnectionState = GetActiveConnectionState(GameInstanceId, ConnectionId);
656 Если (!ConnectionState)
658   Завершает вызов без значения
661 Объявляет — FNetProfilerConnectionData& ConnectionData = NetProfilerProvider.EditConnectionData(ConnectionState->ConnectionIndex, ENetProfilerConnectionMode(PacketType));
664 Вызывает NetProfilerProvider.EditPacketDeliveryStatus(ConnectionState->ConnectionIndex, ENetProfilerConnectionMode(PacketType), SequenceNumber, ENetProfilerDeliveryStatus::Dropped)
```

<a id="sym-986037"></a>

## TraceServices::FNetTraceAnalyzer::HandleConnectionCreatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 667 · function

```
void TraceServices::FNetTraceAnalyzer::HandleConnectionCreatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 667–695

```
669 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
670 Объявляет — const uint16 ConnectionId = EventData.GetValue<uint16>("ConnectionId");
672 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
675 Если (!GameInstanceState->ActiveConnections.Contains(ConnectionId))
678   Объявляет — FNetProfilerConnectionInternal& Connection = NetProfilerProvider.CreateConnection(GameInstanceState->GameInstanceIndex);
679   Объявляет — TSharedRef<FNetTraceConnectionState> ConnectionState = MakeShared<FNetTraceConnectionState>();
680   Вызывает GameInstanceState->ActiveConnections.Add(ConnectionId, ConnectionState)
683   Записывает в Connection.Connection.ConnectionId значение ConnectionId
684   Записывает в Connection.Connection.LifeTime.Begin значение GetLastTimestamp()
685   Записывает в ConnectionState->ConnectionIndex значение Connection.Connection.ConnectionIndex
686   Записывает в ConnectionState->CurrentPacketStartIndex[ENetProfilerConnectionMode::Outgoing] значение 0U
687   Записывает в ConnectionState->CurrentPacketStartIndex[ENetProfilerConnectionMode::Incoming] значение 0U
689   Записывает в ConnectionState->CurrentPacketBitOffset[ENetProfilerConnectionMode::Outgoing] значение 0U
690   Записывает в ConnectionState->CurrentPacketBitOffset[ENetProfilerConnectionMode::Incoming] значение 0U
692   Записывает в ConnectionState->CurrentPacketStatsStartIndex[ENetProfilerConnectionMode::Outgoing] значение 0U
693   Записывает в ConnectionState->CurrentPacketStatsStartIndex[ENetProfilerConnectionMode::Incoming] значение 0U
```

<a id="sym-986038"></a>

## TraceServices::FNetTraceAnalyzer::GetOrCreateNetProfilerStatsCounterTypeIndex

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 697 · function

```
uint32 TraceServices::FNetTraceAnalyzer::GetOrCreateNetProfilerStatsCounterTypeIndex(FNetProfilerNameIndexType NameId,ENetProfilerStatsCounterType StatsType)
```

AST · строки 697–714

```
699 Если (const uint32* ExistingNetProfilerStatsCounterTypeIndex = TraceNetStatsCounterIdToNetProfilerStatsCounterTypeIndexMap.Find(NameId))
701   Возвращает *ExistingNetProfilerStatsCounterTypeIndex
703 Иначе
706   Объявляет — const FNetProfilerNameIndexType* NetProfilerNameIndex = TracedNameIdToNetProfilerNameIdMap.Find(NameId);
707   Объявляет — const FNetProfilerNameIndexType NameIndex = NetProfilerNameIndex ? *NetProfilerNameIndex : 0u;
709   Объявляет — uint32 NetProfilerStatsCounterTypeIndex = NetProfilerProvider.AddNetProfilerStatsCounterType(NameIndex, StatsType);
710   Вызывает TraceNetStatsCounterIdToNetProfilerStatsCounterTypeIndexMap.Add(NameId, NetProfilerStatsCounterTypeIndex)
712   Возвращает NetProfilerStatsCounterTypeIndex
```

<a id="sym-986039"></a>

## TraceServices::FNetTraceAnalyzer::HandlePacketStatsCounterEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 716 · function

```
void TraceServices::FNetTraceAnalyzer::HandlePacketStatsCounterEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 716–733

```
718 Объявляет — const uint32 StatsCounterValue = EventData.GetValue<uint32>("StatsValue");
719 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
720 Объявляет — const uint16 ConnectionId = EventData.GetValue<uint16>("ConnectionId");
721 Объявляет — const FNetProfilerNameIndexType NameId = EventData.GetValue<FNetProfilerNameIndexType>("NameId");
723 Объявляет — FNetProfilerStats Stats;
724 Записывает в Stats.StatsCounterTypeIndex значение GetOrCreateNetProfilerStatsCounterTypeIndex(NameId, ENetProfilerStatsCounterType::Packet)
725 Записывает в Stats.StatsValue значение StatsCounterValue
728 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
729 Если (TSharedRef<FNetTraceConnectionState>* ConnectionState = GameInstanceState->ActiveConnections.Find(ConnectionId))
731   Вызывает (*ConnectionState)->PacketStats.Emplace(Stats)
```

<a id="sym-986040"></a>

## TraceServices::FNetTraceAnalyzer::HandleFrameStatsCounterEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 735 · function

```
void TraceServices::FNetTraceAnalyzer::HandleFrameStatsCounterEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 735–758

```
737 Объявляет — const uint64 TimestampCycles = EventData.GetValue<uint64>("Timestamp");
738 Объявляет — const uint32 StatsCounterValue = EventData.GetValue<uint32>("StatsValue");
739 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
740 Объявляет — const FNetProfilerNameIndexType NameId = EventData.GetValue<FNetProfilerNameIndexType>("NameId");
743 Записывает в LastTimeStamp значение Context.EventTime.AsSeconds(TimestampCycles)
746 Объявляет — const uint32 NetProfilerFrameIndex = GetCurrentNetProfilerFrameIndexAndFlushFrameStatsCountersIfNeeded( GameInstanceId, FrameProvider.GetFrameNumberForTimestamp(ETraceFrameType::TraceFrameType_Game, LastTimeStamp) );
751 Объявляет — FNetProfilerStats Stats;
752 Записывает в Stats.StatsCounterTypeIndex значение GetOrCreateNetProfilerStatsCounterTypeIndex(NameId, ENetProfilerStatsCounterType::Frame)
753 Записывает в Stats.StatsValue значение StatsCounterValue
756 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
757 Вызывает GameInstanceState->FrameStatsCounters.Emplace(Stats)
```

<a id="sym-986041"></a>

## TraceServices::FNetTraceAnalyzer::HandleConnectionStateUpdatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 760 · function

```
void TraceServices::FNetTraceAnalyzer::HandleConnectionStateUpdatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 760–772

```
762 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
763 Объявляет — const uint16 ConnectionId = EventData.GetValue<uint16>("ConnectionId");
764 Объявляет — const uint8 ConnectionStateValue = EventData.GetValue<uint8>("ConnectionStateValue");
766 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
768 Если (TSharedRef<FNetTraceConnectionState>* ConnectionState = GameInstanceState->ActiveConnections.Find(ConnectionId))
770   Записывает в (*ConnectionState)->ConnectionState значение ENetProfilerConnectionState(ConnectionStateValue)
```

<a id="sym-986042"></a>

## TraceServices::FNetTraceAnalyzer::HandleConnectionUpdatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 774 · function

```
void TraceServices::FNetTraceAnalyzer::HandleConnectionUpdatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 774–799

```
776 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
777 Объявляет — const uint16 ConnectionId = EventData.GetValue<uint16>("ConnectionId");
778 Объявляет — FString Name;
779 Вызывает EventData.GetString("Name", Name)
780 Объявляет — FString AddressString;
781 Вызывает EventData.GetString("Address", AddressString)
783 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
785 Если (TSharedRef<FNetTraceConnectionState>* ConnectionState = GameInstanceState->ActiveConnections.Find(ConnectionId))
787   Если (FNetProfilerConnectionInternal* Connection = NetProfilerProvider.EditConnection((*ConnectionState)->ConnectionIndex))
789     Записывает в Connection->Connection.Name значение Session.StoreString(Name)
790     Записывает в Connection->Connection.AddressString значение Session.StoreString(AddressString)
793 Иначе
796   Вызывает UE_LOGF(LogNetTrace, Warning, "Connection %d is missing", ConnectionId)
```

<a id="sym-986043"></a>

## TraceServices::FNetTraceAnalyzer::HandleConnectionClosedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 801 · function

```
void TraceServices::FNetTraceAnalyzer::HandleConnectionClosedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 801–822

```
803 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
804 Объявляет — const uint16 ConnectionId = EventData.GetValue<uint16>("ConnectionId");
806 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
808 Если (TSharedRef<FNetTraceConnectionState>* ConnectionState = GameInstanceState->ActiveConnections.Find(ConnectionId))
810   Если (FNetProfilerConnectionInternal* Connection = NetProfilerProvider.EditConnection((*ConnectionState)->ConnectionIndex))
813     Записывает в Connection->Connection.LifeTime.End значение GetLastTimestamp()
815   Вызывает GameInstanceState->ActiveConnections.Remove(ConnectionId)
817 Иначе
820   Вызывает UE_LOGF(LogNetTrace, Warning, "Connection %d is missing", ConnectionId)
```

<a id="sym-986044"></a>

## TraceServices::FNetTraceAnalyzer::HandleObjectCreatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 824 · function

```
void TraceServices::FNetTraceAnalyzer::HandleObjectCreatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 824–871

```
826 Объявляет — const uint64 TypeId = EventData.GetValue<uint64>("TypeId");
827 Объявляет — const uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
829 Объявляет — const FNetProfilerNameIndexType NameId = EventData.GetValue<FNetProfilerNameIndexType>("NameId");
830 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
832 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
833 Объявляет — const FNetProfilerNameIndexType* NetProfilerNameIndex = TracedNameIdToNetProfilerNameIdMap.Find(NameId);
834 Объявляет — const FNetProfilerNameIndexType NameIndex = NetProfilerNameIndex ? *NetProfilerNameIndex : 0u;
836 Если (FNetTraceActiveObjectState* ActiveObjectInstance = GameInstanceState->ActiveObjects.Find(ObjectId))
838   Если (FNetProfilerObjectInstance* ExistingInstance = NetProfilerProvider.EditObject(GameInstanceState->GameInstanceIndex, ActiveObjectInstance->ObjectIndex))
840     Если (ExistingInstance->NameIndex == NameIndex || ExistingInstance->NameIndex == PendingNameIndex)
843       Записывает в ExistingInstance->LifeTime.Begin значение GetLastTimestamp()
844       Записывает в ExistingInstance->NetObjectId значение ObjectId
845       Записывает в ExistingInstance->TypeId значение TypeId
848       Записывает в ExistingInstance->NameIndex значение NameIndex
849       Записывает в ActiveObjectInstance->NameIndex значение NameIndex
851       Завершает вызов без значения
855     Записывает в ExistingInstance->LifeTime.End значение GetLastTimestamp()
856     Вызывает GameInstanceState->ActiveObjects.Remove(ObjectId)
861 Объявляет — FNetProfilerObjectInstance& ObjectInstance = NetProfilerProvider.CreateObject(GameInstanceState->GameInstanceIndex);
864 Записывает в ObjectInstance.LifeTime.Begin значение GetLastTimestamp()
865 Записывает в ObjectInstance.NameIndex значение NameIndex
866 Записывает в ObjectInstance.NetObjectId значение ObjectId
867 Записывает в ObjectInstance.TypeId значение TypeId
870 Вызывает GameInstanceState->ActiveObjects.Add(ObjectId, { ObjectInstance.ObjectIndex, ObjectInstance.NameIndex })
```

<a id="sym-986045"></a>

## TraceServices::FNetTraceAnalyzer::HandleObjectExistsEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 873 · function

```
void TraceServices::FNetTraceAnalyzer::HandleObjectExistsEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 873–919

```
875 Объявляет — const uint64 TypeId = EventData.GetValue<uint64>("TypeId");
876 Объявляет — const uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
877 Объявляет — const FNetProfilerNameIndexType NameId = EventData.GetValue<FNetProfilerNameIndexType>("NameId");
878 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
880 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
881 Объявляет — const FNetProfilerNameIndexType* NetProfilerNameIndex = TracedNameIdToNetProfilerNameIdMap.Find(NameId);
882 Объявляет — const FNetProfilerNameIndexType NameIndex = NetProfilerNameIndex ? *NetProfilerNameIndex : 0u;
884 Если (FNetTraceActiveObjectState* ActiveObjectInstance = GameInstanceState->ActiveObjects.Find(ObjectId))
886   Если (FNetProfilerObjectInstance* ExistingInstance = NetProfilerProvider.EditObject(GameInstanceState->GameInstanceIndex, ActiveObjectInstance->ObjectIndex))
888     Если (ExistingInstance->NameIndex == NameIndex || ExistingInstance->NameIndex == PendingNameIndex)
891       Записывает в ExistingInstance->LifeTime.Begin значение StartTimeStamp
892       Записывает в ExistingInstance->NetObjectId значение ObjectId
893       Записывает в ExistingInstance->TypeId значение TypeId
896       Записывает в ExistingInstance->NameIndex значение NameIndex
897       Записывает в ActiveObjectInstance->NameIndex значение NameIndex
899       Завершает вызов без значения
903     Записывает в ExistingInstance->LifeTime.End значение GetLastTimestamp()
904     Вызывает GameInstanceState->ActiveObjects.Remove(ObjectId)
909 Объявляет — FNetProfilerObjectInstance& ObjectInstance = NetProfilerProvider.CreateObject(GameInstanceState->GameInstanceIndex);
912 Записывает в ObjectInstance.LifeTime.Begin значение StartTimeStamp
913 Записывает в ObjectInstance.NameIndex значение NameIndex
914 Записывает в ObjectInstance.NetObjectId значение ObjectId
915 Записывает в ObjectInstance.TypeId значение TypeId
918 Вызывает GameInstanceState->ActiveObjects.Add(ObjectId, { ObjectInstance.ObjectIndex, ObjectInstance.NameIndex })
```

<a id="sym-986046"></a>

## TraceServices::FNetTraceAnalyzer::HandleObjectDestroyedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 921 · function

```
void TraceServices::FNetTraceAnalyzer::HandleObjectDestroyedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 921–938

```
924 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
925 Объявляет — const uint64 ObjectId = EventData.GetValue<uint64>("ObjectId");
927 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
929 Объявляет — FNetTraceActiveObjectState DestroyedObjectState;
930 Если (GameInstanceState->ActiveObjects.RemoveAndCopyValue(ObjectId, DestroyedObjectState))
932   Если (FNetProfilerObjectInstance* ObjectInstance = NetProfilerProvider.EditObject(GameInstanceState->GameInstanceIndex, DestroyedObjectState.ObjectIndex))
935     Записывает в ObjectInstance->LifeTime.End значение GetLastTimestamp()
```

<a id="sym-986047"></a>

## TraceServices::FNetTraceAnalyzer::GetOrCreateActiveGameInstanceState

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 940 · function

```
TSharedRef<FNetTraceAnalyzer::FNetTraceGameInstanceState> TraceServices::FNetTraceAnalyzer::GetOrCreateActiveGameInstanceState(uint32 GameInstanceId)
```

AST · строки 940–963

```
942 Если (TSharedRef<FNetTraceAnalyzer::FNetTraceGameInstanceState>* FoundState = ActiveGameInstances.Find(GameInstanceId))
944   Возвращает *FoundState
946 Иначе
949   Объявляет — FNetProfilerGameInstanceInternal& GameInstance = NetProfilerProvider.CreateGameInstance();
950   Записывает в GameInstance.Instance.GameInstanceId значение GameInstanceId
951   Записывает в GameInstance.Instance.LifeTime.Begin значение GetLastTimestamp()
954   Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = MakeShared<FNetTraceGameInstanceState>();
955   Вызывает ActiveGameInstances.Add(GameInstanceId, GameInstanceState)
956   Записывает в GameInstanceState->GameInstanceIndex значение GameInstance.Instance.GameInstanceIndex
958   Объявляет — const uint32 FrameCount = static_cast<uint32>(FrameProvider.GetFrameCount(TraceFrameType_Game));
959   Записывает в GameInstanceState->CurrentEngineFrameIndex значение (FrameCount > 0) ? FrameCount - 1 : 0
961   Возвращает GameInstanceState
```

<a id="sym-986048"></a>

## TraceServices::FNetTraceAnalyzer::DestroyActiveGameInstanceState

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 965 · function

```
void TraceServices::FNetTraceAnalyzer::DestroyActiveGameInstanceState(uint32 GameInstanceId)
```

AST · строки 965–977

```
967 Если (TSharedRef<FNetTraceAnalyzer::FNetTraceGameInstanceState>* FoundState = ActiveGameInstances.Find(GameInstanceId))
970   Если (FNetProfilerGameInstanceInternal* GameInstance = NetProfilerProvider.EditGameInstance((*FoundState)->GameInstanceIndex))
972     Записывает в GameInstance->Instance.LifeTime.End значение GetLastTimestamp()
973     Вызывает NetProfilerProvider.MarkGameInstancesDirty()
975   Вызывает ActiveGameInstances.Remove(GameInstanceId)
```

<a id="sym-986049"></a>

## TraceServices::FNetTraceAnalyzer::GetActiveConnectionState

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 979 · function

```
FNetTraceAnalyzer::FNetTraceConnectionState * TraceServices::FNetTraceAnalyzer::GetActiveConnectionState(uint32 GameInstanceId,uint32 ConnectionId)
```

AST · строки 979–990

```
981 Если (TSharedRef<FNetTraceAnalyzer::FNetTraceGameInstanceState>* FoundState = ActiveGameInstances.Find(GameInstanceId))
983   Если (TSharedRef<FNetTraceConnectionState>* ConnectionState = (*FoundState)->ActiveConnections.Find(ConnectionId))
985     Возвращает &(*ConnectionState).Get()
989 Возвращает nullptr
```

<a id="sym-986050"></a>

## TraceServices::FNetTraceAnalyzer::HandleGameInstanceUpdatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.cpp, строка 992 · function

```
void TraceServices::FNetTraceAnalyzer::HandleGameInstanceUpdatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

AST · строки 992–1007

```
994 Объявляет — const uint8 GameInstanceId = EventData.GetValue<uint8>("GameInstanceId");
995 Объявляет — const bool bIsServer = EventData.GetValue<bool>("bIsServer");
996 Объявляет — FString InstanceName;
997 Вызывает EventData.GetString("Name", InstanceName)
999 Объявляет — TSharedRef<FNetTraceGameInstanceState> GameInstanceState = GetOrCreateActiveGameInstanceState(GameInstanceId);
1001 Если (FNetProfilerGameInstanceInternal* InternalGameInstance = NetProfilerProvider.EditGameInstance(GameInstanceState->GameInstanceIndex))
1003   Записывает в InternalGameInstance->Instance.bIsServer значение bIsServer
1004   Записывает в InternalGameInstance->Instance.InstanceName значение Session.StoreString(InstanceName)
1005   Вызывает NetProfilerProvider.MarkGameInstancesDirty()
```

<a id="sym-986051"></a>

## TraceServices::FNetTraceAnalyzer::FNetTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 22 · prototype

```
TraceServices::FNetTraceAnalyzer::FNetTraceAnalyzer(IAnalysisSession & Session,FNetProfilerProvider & NetProfilerProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986024)

<a id="sym-986052"></a>

## TraceServices::FNetTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 23 · prototype

```
void TraceServices::FNetTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986025)

<a id="sym-986053"></a>

## TraceServices::FNetTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 24 · prototype

```
bool TraceServices::FNetTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986028)

<a id="sym-986054"></a>

## TraceServices::FNetTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 25 · prototype

```
void TraceServices::FNetTraceAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0987.md#sym-986026)

<a id="sym-986055"></a>

## TraceServices::FNetTraceAnalyzer::GetTracedEventTypeIndex

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 129 · prototype

```
uint32 TraceServices::FNetTraceAnalyzer::GetTracedEventTypeIndex(FNetProfilerNameIndexType NameIndex,uint8 Level)
```

[Разбор связанной реализации](symbols-0987.md#sym-986027)

<a id="sym-986056"></a>

## TraceServices::FNetTraceAnalyzer::GetOrCreateNetProfilerStatsCounterTypeIndex

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 130 · prototype

```
uint32 TraceServices::FNetTraceAnalyzer::GetOrCreateNetProfilerStatsCounterTypeIndex(FNetProfilerNameIndexType NameId,ENetProfilerStatsCounterType StatsType)
```

[Разбор связанной реализации](symbols-0987.md#sym-986038)

<a id="sym-986057"></a>

## TraceServices::FNetTraceAnalyzer::GetOrCreateActiveGameInstanceState

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 132 · prototype

```
TSharedRef<FNetTraceGameInstanceState> TraceServices::FNetTraceAnalyzer::GetOrCreateActiveGameInstanceState(uint32 GameInstanceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-986058"></a>

## TraceServices::FNetTraceAnalyzer::DestroyActiveGameInstanceState

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 133 · prototype

```
void TraceServices::FNetTraceAnalyzer::DestroyActiveGameInstanceState(uint32 GameInstanceId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986048)

<a id="sym-986059"></a>

## TraceServices::FNetTraceAnalyzer::GetActiveConnectionState

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 135 · prototype

```
FNetTraceConnectionState * TraceServices::FNetTraceAnalyzer::GetActiveConnectionState(uint32 GameInstanceId,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986049)

<a id="sym-986060"></a>

## TraceServices::FNetTraceAnalyzer::GetLastTimestamp

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 136 · function

```
FNetProfilerTimeStamp TraceServices::FNetTraceAnalyzer::GetLastTimestamp() const
```

AST · строки 136–136

```
136 Возвращает LastTimeStamp
```

<a id="sym-986061"></a>

## TraceServices::FNetTraceAnalyzer::FlushPacketEvents

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 138 · prototype

```
void TraceServices::FNetTraceAnalyzer::FlushPacketEvents(FNetTraceConnectionState & ConnectionState,FNetProfilerConnectionData & ConnectionData,const ENetProfilerConnectionMode ConnectionMode)
```

[Разбор связанной реализации](symbols-0987.md#sym-986032)

<a id="sym-986062"></a>

## TraceServices::FNetTraceAnalyzer::FlushFrameStatsCounters

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 140 · prototype

```
void TraceServices::FNetTraceAnalyzer::FlushFrameStatsCounters(FNetTraceGameInstanceState & GameInstanceState)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 637](symbols-0987.md#sym-986035)

<a id="sym-986063"></a>

## TraceServices::FNetTraceAnalyzer::GetCurrentNetProfilerFrameIndexAndFlushFrameStatsCountersIfNeeded

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 141 · prototype

```
uint32 TraceServices::FNetTraceAnalyzer::GetCurrentNetProfilerFrameIndexAndFlushFrameStatsCountersIfNeeded(uint32 GameInstanceId,uint32 EngineFrameIndex)
```

[Разбор связанной реализации](symbols-0987.md#sym-986035)

<a id="sym-986064"></a>

## TraceServices::FNetTraceAnalyzer::HandlePacketEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 143 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandlePacketEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986033)

<a id="sym-986065"></a>

## TraceServices::FNetTraceAnalyzer::HandlePacketContentEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 144 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandlePacketContentEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986029)

<a id="sym-986066"></a>

## TraceServices::FNetTraceAnalyzer::HandlePacketDroppedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 145 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandlePacketDroppedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986036)

<a id="sym-986067"></a>

## TraceServices::FNetTraceAnalyzer::HandleConnectionStateUpdatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 146 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandleConnectionStateUpdatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986041)

<a id="sym-986068"></a>

## TraceServices::FNetTraceAnalyzer::HandleConnectionCreatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 147 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandleConnectionCreatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986037)

<a id="sym-986069"></a>

## TraceServices::FNetTraceAnalyzer::HandleConnectionUpdatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 148 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandleConnectionUpdatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986042)

<a id="sym-986070"></a>

## TraceServices::FNetTraceAnalyzer::HandleConnectionClosedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 149 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandleConnectionClosedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986043)

<a id="sym-986071"></a>

## TraceServices::FNetTraceAnalyzer::HandleFrameStatsCounterEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 150 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandleFrameStatsCounterEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986040)

<a id="sym-986072"></a>

## TraceServices::FNetTraceAnalyzer::HandlePacketStatsCounterEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 151 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandlePacketStatsCounterEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986039)

<a id="sym-986073"></a>

## TraceServices::FNetTraceAnalyzer::HandleObjectCreatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 152 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandleObjectCreatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986044)

<a id="sym-986074"></a>

## TraceServices::FNetTraceAnalyzer::HandleObjectExistsEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 153 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandleObjectExistsEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986045)

<a id="sym-986075"></a>

## TraceServices::FNetTraceAnalyzer::HandleObjectDestroyedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 154 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandleObjectDestroyedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986046)

<a id="sym-986076"></a>

## TraceServices::FNetTraceAnalyzer::HandleGameInstanceUpdatedEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 156 · prototype

```
void TraceServices::FNetTraceAnalyzer::HandleGameInstanceUpdatedEvent(const FOnEventContext & Context,const FEventData & EventData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986050)

<a id="sym-986077"></a>

## TraceServices::FNetTraceAnalyzer::AddEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 158 · prototype

```
void TraceServices::FNetTraceAnalyzer::AddEvent(TPagedArray<FNetProfilerContentEvent> & Events,const FNetProfilerContentEvent & Event,uint32 Offset,uint32 LevelOffset)
```

[Разбор связанной реализации](symbols-0987.md#sym-986030)

<a id="sym-986078"></a>

## TraceServices::FNetTraceAnalyzer::AddEvent

Source/Developer/TraceServices/Private/Analyzers/NetTraceAnalyzer.h, строка 159 · prototype

```
void TraceServices::FNetTraceAnalyzer::AddEvent(TPagedArray<FNetProfilerContentEvent> & Events,uint32 StartPos,uint32 EndPos,uint32 Level,FNetProfilerNameIndexType NameIndex,FNetProfilerBunchInfo Info)
```

[Разбор связанной реализации](symbols-0987.md#sym-986031)

<a id="sym-986079"></a>

## TraceServices::FObjectAnalyzer::FObjectAnalyzer

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.cpp, строка 24 · function

```
TraceServices::FObjectAnalyzer::FObjectAnalyzer(IAnalysisSession & InSession,IEditableObjectProvider & InEditableObjectProvider)
```

AST · строки 24–28

```
25 Инициализирует — : Session(InSession) , EditableProvider(InEditableObjectProvider)
27 Пустое тело функции.
```

<a id="sym-986080"></a>

## TraceServices::FObjectAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.cpp, строка 30 · function

```
void TraceServices::FObjectAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 30–48

```
32 Объявляет — auto& Builder = Context.InterfaceBuilder;
34 Операция — #define ROUTE_EVENT(Event) Builder.RouteEvent(RouteId_##Event, "CoreUObject", #Event)
35 Вызывает ROUTE_EVENT(BeginSnapshot)
36 Вызывает ROUTE_EVENT(EndSnapshot)
37 Вызывает ROUTE_EVENT(ObjectSpec)
38 Вызывает ROUTE_EVENT(VerseExtraSpec)
39 Вызывает ROUTE_EVENT(ResourceSizeExtraSpec)
40 Вызывает ROUTE_EVENT(TotalResourceSizeExtraSpec)
41 Вызывает ROUTE_EVENT(FieldExtraSpec)
42 Вызывает ROUTE_EVENT(StructExtraSpec)
43 Вызывает ROUTE_EVENT(ClassExtraSpec)
44 Вызывает ROUTE_EVENT(FunctionExtraSpec)
45 Вызывает ROUTE_EVENT(PackageExtraSpec)
46 Вызывает ROUTE_EVENT(ObjectRef)
47 Операция — #undef ROUTE_EVENT
```

<a id="sym-986081"></a>

## TraceServices::FObjectAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.cpp, строка 50 · function

```
void TraceServices::FObjectAnalyzer::OnAnalysisEnd()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-986082"></a>

## TraceServices::FObjectAnalyzer::CheckValidSnapshotForEvent

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.cpp, строка 54 · function

```
bool TraceServices::FObjectAnalyzer::CheckValidSnapshotForEvent(const ANSICHAR * EventName)
```

AST · строки 54–65

```
56 Если (CurrentSnapshotId == InvalidSnapshotId)
58   Если (++NumWarnings < MaxWarningMessages)
60     Вызывает UE_LOGF(LogTraceServices, Warning, "[Obj] Ignoring %s event received outside a Begin-End Snapshot scope.", EventName)
62   Возвращает false
64 Возвращает true
```

<a id="sym-986083"></a>

## TraceServices::FObjectAnalyzer::LogErrorForEventWithInvalidObjectId

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.cpp, строка 67 · function

```
void TraceServices::FObjectAnalyzer::LogErrorForEventWithInvalidObjectId(const ANSICHAR * EventName,uint32 Id)
```

AST · строки 67–73

```
69 Если (++NumErrors < MaxErrorMessages)
71   Вызывает UE_LOGF(LogTraceServices, Error, "[Obj] %s: Failed to edit object with Id=%u", EventName, Id)
```

<a id="sym-986084"></a>

## TraceServices::ReadString

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.cpp, строка 75 · function

```
const TCHAR * TraceServices::ReadString(const UE::Trace::IAnalyzer::FEventData & EventData,const IDefinitionProvider * DefinitionProvider,const ANSICHAR * FieldName)
```

AST · строки 75–88

```
77 Объявляет — const int32 FieldIndex = EventData.GetTypeInfo().GetFieldIndex(FieldName);
78 Если (FieldIndex >= 0)
80   Объявляет — UE::Trace::FEventRef32 StringRef = EventData.GetReferenceValue<uint32>(FieldIndex);
81   Объявляет — const FStringDefinition* StringDef = DefinitionProvider->Get<FStringDefinition>(StringRef);
82   Если (StringDef)
84     Возвращает StringDef->Display
87 Возвращает nullptr
```

<a id="sym-986085"></a>

## TraceServices::FObjectAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.cpp, строка 90 · function

```
bool TraceServices::FObjectAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 90–590

```
92 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/ObjectAnalyzer"))
94 Объявляет — const auto& EventData = Context.EventData;
96 Выбор ветви — switch (RouteId)
99   Ветка RouteId_BeginSnapshot
101     Вызывает UE_OBJECT_ANALYZER_EVENT("BeginSnapshot")
103     Если (CurrentSnapshotId != InvalidSnapshotId)
105       Операция — ++NumWarnings
106       Вызывает UE_LOGF(LogTraceServices, Warning, "[Obj] Ignoring duplicate BeginSnapshot event.")
107       Выходит из ближайшего цикла или switch — break;
110     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
111     Объявляет — const double Time = Context.EventTime.AsSeconds(Cycle);
113     Вызывает UE_OBJECT_ANALYZER_LOG_API_L0("Time=%f", Time)
115     Если (Time < SnapshotLastTime)
117       Операция — ++NumWarnings
118       Вызывает UE_LOGF(LogTraceServices, Warning, "[Obj] Invalid timestamp for BeginSnapshot event (%f < %f; delta=%f)!", Time, SnapshotLastTime, SnapshotLastTime - Time)
120     Записывает в SnapshotLastTime значение Time
122     Объявляет — uint32 ObjectArrayNum = EventData.GetValue<uint32>("ObjectArrayNum");
123     Объявляет — uint32 ObjectArrayNumMinusAvailable = EventData.GetValue<uint32>("ObjectArrayNumMinusAvailable");
124     Объявляет — uint32 ObjectArrayNumPermanent = EventData.GetValue<uint32>("ObjectArrayNumPermanent");
126     Объявляет — FProviderEditScopeLock _(EditableProvider);
127     Объявляет — IObjectEditableSnapshot* Snapshot = EditableProvider.BeginSnapshot(Time);
128     Если (ensure(Snapshot))
130       Записывает в CurrentSnapshotId значение Snapshot->GetId()
131       Вызывает Snapshot->SetTracedObjectArrayNum(ObjectArrayNum)
132       Вызывает Snapshot->SetTracedObjectArrayNumMinusAvailable(ObjectArrayNumMinusAvailable)
133       Вызывает Snapshot->SetTracedObjectArrayNumPermanent(ObjectArrayNumPermanent)
137     Объявляет — const ANSICHAR* KnownClasses[] = { "UObject", "UField", "UStruct", "UClass", "UFunction", "UPackage", };
141     Объявляет — constexpr int32 NumKnownClasses = UE_ARRAY_COUNT(KnownClasses);
142     Цикл — for (int32 EventIndex = 0; EventIndex < NumKnownClasses; ++EventIndex)
144       Объявляет — ANSICHAR FieldName[32];
145       Вызывает FCStringAnsi::Strcpy(FieldName, "SizeOf")
146       Вызывает FCStringAnsi::Strcat(FieldName, KnownClasses[EventIndex])
147       Объявляет — const uint32 SizeOf = EventData.GetValue<uint32>(FieldName);
148       Вызывает UE_LOGF(LogTraceServices, Log, "[Obj] sizeof(%s)=%u", KnownClasses[EventIndex], SizeOf)
151     Выходит из ближайшего цикла или switch — break;
154   Ветка RouteId_EndSnapshot
156     Вызывает UE_OBJECT_ANALYZER_EVENT("EndSnapshot")
158     Если (CurrentSnapshotId == InvalidSnapshotId)
160       Операция — ++NumWarnings
161       Вызывает UE_LOGF(LogTraceServices, Warning, "[Obj] Ignoring EndSnapshot event received without a matching BeginSnapshot event.")
162       Выходит из ближайшего цикла или switch — break;
165     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
166     Объявляет — const double Time = Context.EventTime.AsSeconds(Cycle);
168     Вызывает UE_OBJECT_ANALYZER_LOG_API_L0("Time=%f (Duration=%f)", Time, Time - SnapshotLastTime)
170     Если (Time < SnapshotLastTime)
172       Операция — ++NumWarnings
173       Вызывает UE_LOGF(LogTraceServices, Warning, "[Obj] Invalid timestamp for EndSnapshot event (%f < %f; delta=%f)!", Time, SnapshotLastTime, SnapshotLastTime - Time)
175     Записывает в SnapshotLastTime значение Time
178     Объявляет — FProviderEditScopeLock _(EditableProvider);
179     Объявляет — IObjectEditableSnapshot* Snapshot = EditableProvider.EndSnapshot(Time);
180     Если (Snapshot)
182       Вызывает UE_LOGF(LogTraceServices, Log, "[Obj] Completed snapshot %u (%u / %u objects, %u refs).", Snapshot->GetId(), Snapshot->GetObjectCount(), Snapshot->GetObjectArrayNum(), Snapshot->GetNumReferences())
183       Вызывает check(Snapshot->GetId() == CurrentSnapshotId)
188     Иначе
190       Операция — ++NumWarnings
191       Вызывает UE_LOGF(LogTraceServices, Warning, "[Obj] Completed empty snapshot!")
194     Записывает в CurrentSnapshotId значение InvalidSnapshotId
195     Выходит из ближайшего цикла или switch — break;
198   Ветка RouteId_ObjectSpec
200     Вызывает UE_OBJECT_ANALYZER_EVENT("ObjectSpec")
201     Если (!CheckValidSnapshotForEvent(EventName))
203       Выходит из ближайшего цикла или switch — break;
206     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
207     Объявляет — uint32 ClassId = EventData.GetValue<uint32>("ClassId");
208     Объявляет — uint32 OuterId = EventData.GetValue<uint32>("OuterId");
209     Объявляет — uint32 Flags = EventData.GetValue<uint32>("Flags");
214     Объявляет — const TCHAR* PersistentName = nullptr;
215     Ветка препроцессора — #if 0
216       Объявляет — const TraceServices::IDefinitionProvider* DefinitionProvider = TraceServices::ReadDefinitionProvider(Session);
217       Если (DefinitionProvider)
219         Объявляет — TraceServices::FProviderReadScopeLock DefinitionProviderReadLock(*DefinitionProvider);
220         Записывает в PersistentName значение ReadString(EventData, DefinitionProvider, "Name")
223     Если (!PersistentName)
225       Объявляет — FAnsiStringView NameAnsi;
226       Если (EventData.GetString("NameAnsi", NameAnsi) && !NameAnsi.IsEmpty())
229         Объявляет — FAnalysisSessionEditScope _(Session);
230         Записывает в PersistentName значение Session.StoreString(FString(NameAnsi))
233     Если (!PersistentName)
235       Объявляет — FWideStringView NameWide;
236       Если (EventData.GetString("NameWide", NameWide) && !NameWide.IsEmpty())
239         Объявляет — FAnalysisSessionEditScope _(Session);
240         Записывает в PersistentName значение Session.StoreString(NameWide)
243     Если (!PersistentName)
245       Объявляет — FAnalysisSessionEditScope _(Session);
246       Записывает в PersistentName значение Session.StoreString(TEXTVIEW("<noname>"))
248     Вызывает check(PersistentName != nullptr)
250     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("Id=%u, ClassId=%u, OuterId=%u, Flags=%u, Name=\"%ls\"", Id, ClassId, OuterId, Flags, PersistentName)
255     Объявляет — uint32 PackageId = EventData.GetValue<uint32>("PackageId");
256     Объявляет — int32 StructureSize = EventData.GetValue<int32>("StructureSize");
257     Объявляет — uint64 SystemMemoryBytes = EventData.GetValue<uint64>("SystemMemoryBytes");
258     Объявляет — uint64 VideoMemoryBytes = EventData.GetValue<uint64>("VideoMemoryBytes");
260     Объявляет — const TCHAR* PersistentVersePath = nullptr;
262     Объявляет — FStringView VersePath;
263     Если (EventData.GetString("VersePath", VersePath) && !VersePath.IsEmpty())
266       Объявляет — FAnalysisSessionEditScope _(Session);
267       Записывает в PersistentVersePath значение Session.StoreString(VersePath)
273     Объявляет — FProviderEditScopeLock _(EditableProvider);
274     Объявляет — FObjectInfo* Object = EditableProvider.AddObject(Id, ClassId, OuterId, Flags, PersistentName);
275     Если (Object)
278       Записывает в Object->PackageId значение uint64(PackageId)
279       Записывает в Object->StructureSize значение StructureSize
280       Записывает в Object->SystemMemoryBytes значение SystemMemoryBytes
281       Записывает в Object->VideoMemoryBytes значение VideoMemoryBytes
282       Записывает в Object->VersePath значение PersistentVersePath ? PersistentVersePath : TEXT("")
284       Если (StructureSize != 0)
286         Обновляет Object->FlagsEx операцией |= с EObjectInfoFlags::IsStruct | EObjectInfoFlags::IsField
289     Иначе
291       Если (++NumErrors < MaxErrorMessages)
293         Вызывает UE_LOGF(LogTraceServices, Error, "[Obj] Failed to add object with Id=%u (Name=\"%ls\")!", Id, PersistentName)
296     Выходит из ближайшего цикла или switch — break;
299   Ветка RouteId_VerseExtraSpec
301     Вызывает UE_OBJECT_ANALYZER_EVENT("VerseExtraSpec")
302     Если (!CheckValidSnapshotForEvent(EventName))
304       Выходит из ближайшего цикла или switch — break;
307     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
309     Объявляет — const TCHAR* PersistentVersePath = nullptr;
311     Объявляет — FStringView VersePath;
312     Если (EventData.GetString("Path", VersePath) && !VersePath.IsEmpty())
314       Объявляет — FAnalysisSessionEditScope _(Session);
315       Записывает в PersistentVersePath значение Session.StoreString(VersePath)
319     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("Id=%u, Path=\"%ls\"", Id, PersistentVersePath ? PersistentVersePath : TEXT(""))
321     Объявляет — FProviderEditScopeLock _(EditableProvider);
322     Объявляет — FObjectInfo* Object = EditableProvider.GetEditableObject(Id);
323     Если (Object)
325       Записывает в Object->VersePath значение PersistentVersePath
327     Иначе
329       Вызывает LogErrorForEventWithInvalidObjectId(EventName, Id)
331     Выходит из ближайшего цикла или switch — break;
334   Ветка RouteId_ResourceSizeExtraSpec
336     Вызывает UE_OBJECT_ANALYZER_EVENT("ResourceSizeExtraSpec")
337     Если (!CheckValidSnapshotForEvent(EventName))
339       Выходит из ближайшего цикла или switch — break;
342     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
343     Объявляет — uint64 SystemMemoryBytes = EventData.GetValue<uint64>("SystemMemoryBytes");
344     Объявляет — uint64 VideoMemoryBytes = EventData.GetValue<uint64>("VideoMemoryBytes");
346     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("Id=%u, SystemMemoryBytes=%llu, VideoMemoryBytes=%llu", Id, SystemMemoryBytes, VideoMemoryBytes)
348     Объявляет — FProviderEditScopeLock _(EditableProvider);
349     Объявляет — FObjectInfo* Object = EditableProvider.GetEditableObject(Id);
350     Если (Object)
352       Записывает в Object->SystemMemoryBytes значение SystemMemoryBytes
353       Записывает в Object->VideoMemoryBytes значение VideoMemoryBytes
355     Иначе
357       Вызывает LogErrorForEventWithInvalidObjectId(EventName, Id)
359     Выходит из ближайшего цикла или switch — break;
362   Ветка RouteId_TotalResourceSizeExtraSpec
364     Вызывает UE_OBJECT_ANALYZER_EVENT("TotalResourceSizeExtraSpec")
365     Если (!CheckValidSnapshotForEvent(EventName))
367       Выходит из ближайшего цикла или switch — break;
370     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
371     Объявляет — uint64 SystemMemoryBytes = EventData.GetValue<uint64>("SystemMemoryBytes");
372     Объявляет — uint64 VideoMemoryBytes = EventData.GetValue<uint64>("VideoMemoryBytes");
374     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("Id=%u, SystemMemoryBytes=%llu, VideoMemoryBytes=%llu", Id, SystemMemoryBytes, VideoMemoryBytes)
376     Если (SystemMemoryBytes > 0 || VideoMemoryBytes > 0)
378       Объявляет — FProviderEditScopeLock _(EditableProvider);
379       Объявляет — FObjectInfo* Object = EditableProvider.GetEditableObject(Id);
380       Если (Object)
382         Объявляет — IObjectEditableSnapshot* Snapshot = EditableProvider.GetCurrentSnapshot();
383         Если (ensure(Snapshot))
385           Вызывает Snapshot->EnableTotalMemorySizes()
388         Записывает в Object->TotalSystemMemoryBytes значение SystemMemoryBytes
389         Записывает в Object->TotalVideoMemoryBytes значение VideoMemoryBytes
391       Иначе
393         Вызывает LogErrorForEventWithInvalidObjectId(EventName, Id)
396     Выходит из ближайшего цикла или switch — break;
399   Ветка RouteId_FieldExtraSpec
401     Вызывает UE_OBJECT_ANALYZER_EVENT("FieldExtraSpec")
402     Если (!CheckValidSnapshotForEvent(EventName))
404       Выходит из ближайшего цикла или switch — break;
407     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
409     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("Id=%u", Id)
411     Объявляет — FProviderEditScopeLock _(EditableProvider);
412     Объявляет — FObjectInfo* Object = EditableProvider.GetEditableObject(Id);
413     Если (Object)
415       Обновляет Object->FlagsEx операцией |= с EObjectInfoFlags::IsField
417     Иначе
419       Вызывает LogErrorForEventWithInvalidObjectId(EventName, Id)
421     Выходит из ближайшего цикла или switch — break;
424   Ветка RouteId_StructExtraSpec
426     Вызывает UE_OBJECT_ANALYZER_EVENT("StructExtraSpec")
427     Если (!CheckValidSnapshotForEvent(EventName))
429       Выходит из ближайшего цикла или switch — break;
432     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
433     Объявляет — uint32 SuperId = EventData.GetValue<uint32>("SuperId");
434     Объявляет — uint32 InheritanceSuperId = EventData.GetValue<uint32>("InheritanceSuperId");
435     Объявляет — int32 StructureSize = EventData.GetValue<int32>("StructureSize");
437     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("Id=%u, SuperId=%u, InheritanceSuperId=%u, StructureSize=%d", Id, SuperId, InheritanceSuperId, StructureSize)
439     Объявляет — FProviderEditScopeLock _(EditableProvider);
440     Объявляет — FObjectInfo* Object = EditableProvider.GetEditableObject(Id);
441     Если (Object)
443       Обновляет Object->FlagsEx операцией |= с EObjectInfoFlags::IsStruct
444       Записывает в Object->SuperId значение SuperId
445       Записывает в Object->InheritanceSuperId значение InheritanceSuperId
446       Записывает в Object->StructureSize значение StructureSize
448     Иначе
450       Вызывает LogErrorForEventWithInvalidObjectId(EventName, Id)
452     Выходит из ближайшего цикла или switch — break;
455   Ветка RouteId_ClassExtraSpec
457     Вызывает UE_OBJECT_ANALYZER_EVENT("ClassExtraSpec")
458     Если (!CheckValidSnapshotForEvent(EventName))
460       Выходит из ближайшего цикла или switch — break;
463     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
465     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("Id=%u", Id)
467     Объявляет — FProviderEditScopeLock _(EditableProvider);
468     Объявляет — FObjectInfo* Object = EditableProvider.GetEditableObject(Id);
469     Если (Object)
471       Обновляет Object->FlagsEx операцией |= с EObjectInfoFlags::IsClass
473     Иначе
475       Вызывает LogErrorForEventWithInvalidObjectId(EventName, Id)
477     Выходит из ближайшего цикла или switch — break;
480   Ветка RouteId_FunctionExtraSpec
482     Вызывает UE_OBJECT_ANALYZER_EVENT("FunctionExtraSpec")
483     Если (!CheckValidSnapshotForEvent(EventName))
485       Выходит из ближайшего цикла или switch — break;
488     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
489     Объявляет — uint32 FunctionFlags = EventData.GetValue<uint32>("Flags");
490     Объявляет — uint8 FunctionNumParms = EventData.GetValue<uint8>("NumParms");
491     Объявляет — uint16 FunctionParmsSize = EventData.GetValue<uint16>("ParmsSize");
493     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("Id=%u, NumParms=%u, ParmsSize=%u, Flags=%s", Id, uint32(FunctionNumParms), uint32(FunctionParmsSize), *FunctionFlagsToUtf8String(FunctionFlags))
496     Объявляет — FProviderEditScopeLock _(EditableProvider);
497     Объявляет — FObjectInfo* Object = EditableProvider.GetEditableObject(Id);
498     Если (Object)
500       Обновляет Object->FlagsEx операцией |= с EObjectInfoFlags::IsFunction
501       Записывает в Object->FunctionFlags значение FunctionFlags
502       Записывает в Object->FunctionNumParms значение FunctionNumParms
503       Записывает в Object->FunctionParmsSize значение FunctionParmsSize
505     Иначе
507       Вызывает LogErrorForEventWithInvalidObjectId(EventName, Id)
509     Выходит из ближайшего цикла или switch — break;
512   Ветка RouteId_PackageExtraSpec
514     Вызывает UE_OBJECT_ANALYZER_EVENT("PackageExtraSpec")
515     Если (!CheckValidSnapshotForEvent(EventName))
517       Выходит из ближайшего цикла или switch — break;
520     Объявляет — uint32 Id = EventData.GetValue<uint32>("Id");
521     Объявляет — uint64 PackageId = EventData.GetValue<uint64>("PackageId");
523     Объявляет — const TCHAR* PersistentPath = nullptr;
525     Объявляет — FStringView Path;
526     Если (EventData.GetString("LocalFullPath", Path) && !Path.IsEmpty())
528       Объявляет — FAnalysisSessionEditScope _(Session);
529       Записывает в PersistentPath значение Session.StoreString(Path)
533     Объявляет — const TCHAR* PersistentSourcePackageName = nullptr;
535     Объявляет — FStringView SourceName;
536     Если (EventData.GetString("SourcePackageName", SourceName) && !SourceName.IsEmpty())
538       Объявляет — FAnalysisSessionEditScope _(Session);
539       Записывает в PersistentSourcePackageName значение Session.StoreString(SourceName)
543     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("Id=%u, PackageId=%llu, LocalFullPath=\"%ls\", SourcePackageName=\"%ls\"", Id, PackageId, PersistentPath ? PersistentPath : TEXT(""), PersistentSourcePackageName ? PersistentSourcePackageName : TEXT(""))
546     Объявляет — FProviderEditScopeLock _(EditableProvider);
547     Объявляет — FObjectInfo* Object = EditableProvider.GetEditableObject(Id);
548     Если (Object)
550       Обновляет Object->FlagsEx операцией |= с EObjectInfoFlags::IsPackage
551       Записывает в Object->PackageId значение PackageId
552       Записывает в Object->PackagePath значение PersistentPath
553       Записывает в Object->SourcePackageName значение PersistentSourcePackageName
555     Иначе
557       Вызывает LogErrorForEventWithInvalidObjectId(EventName, Id)
559     Выходит из ближайшего цикла или switch — break;
562   Ветка RouteId_ObjectRef
564     Вызывает UE_OBJECT_ANALYZER_EVENT("ObjectRef")
565     Если (!CheckValidSnapshotForEvent(EventName))
567       Выходит из ближайшего цикла или switch — break;
570     Объявляет — uint32 ReferencerId = EventData.GetValue<uint32>("ReferencerId");
571     Объявляет — uint32 ObjectId = EventData.GetValue<uint32>("ObjectId");
573     Вызывает UE_OBJECT_ANALYZER_LOG_API_L1("ReferencerId=%u, ObjectId=%u", ReferencerId, ObjectId)
575     Объявляет — FProviderEditScopeLock _(EditableProvider);
576     Объявляет — FObjectReferenceInfo* Reference = EditableProvider.AddObjectReference(ReferencerId, ObjectId);
577     Если (!Reference)
579       Если (++NumErrors < MaxErrorMessages)
581         Вызывает UE_LOGF(LogTraceServices, Error, "[Obj] Failed to add reference (ReferencerId=%u, ObjectId=%u)!", ReferencerId, ObjectId)
584     Выходит из ближайшего цикла или switch — break;
589 Возвращает true
```

<a id="sym-986086"></a>

## TraceServices::FObjectAnalyzer::FObjectAnalyzer

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.h, строка 36 · prototype

```
TraceServices::FObjectAnalyzer::FObjectAnalyzer(IAnalysisSession & Session,IEditableObjectProvider & InEditableObjectProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986079)

<a id="sym-986087"></a>

## TraceServices::FObjectAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.h, строка 37 · prototype

```
void TraceServices::FObjectAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986080)

<a id="sym-986088"></a>

## TraceServices::FObjectAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.h, строка 38 · prototype

```
void TraceServices::FObjectAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0987.md#sym-986081)

<a id="sym-986089"></a>

## TraceServices::FObjectAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.h, строка 39 · prototype

```
bool TraceServices::FObjectAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986085)

<a id="sym-986090"></a>

## TraceServices::FObjectAnalyzer::CheckValidSnapshotForEvent

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.h, строка 42 · prototype

```
bool TraceServices::FObjectAnalyzer::CheckValidSnapshotForEvent(const ANSICHAR * EventName)
```

[Разбор связанной реализации](symbols-0987.md#sym-986082)

<a id="sym-986091"></a>

## TraceServices::FObjectAnalyzer::LogErrorForEventWithInvalidObjectId

Source/Developer/TraceServices/Private/Analyzers/ObjectTraceAnalysis.h, строка 43 · prototype

```
void TraceServices::FObjectAnalyzer::LogErrorForEventWithInvalidObjectId(const ANSICHAR * EventName,uint32 Id)
```

[Разбор связанной реализации](symbols-0987.md#sym-986083)

<a id="sym-986092"></a>

## TraceServices::FOldGpuProfilerAnalyzer::FOldGpuProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.cpp, строка 23 · function

```
TraceServices::FOldGpuProfilerAnalyzer::FOldGpuProfilerAnalyzer(FAnalysisSession & InSession,FTimingProfilerProvider & InTimingProfilerProvider)
```

AST · строки 23–27

```
24 Инициализирует — : Session(InSession) , TimingProfilerProvider(InTimingProfilerProvider)
26 Пустое тело функции.
```

<a id="sym-986093"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.cpp, строка 31 · function

```
void TraceServices::FOldGpuProfilerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 31–40

```
33 Объявляет — auto& Builder = Context.InterfaceBuilder;
37 Вызывает Builder.RouteEvent(RouteId_EventSpec, "GpuProfiler", "EventSpec")
38 Вызывает Builder.RouteEvent(RouteId_Frame, "GpuProfiler", "Frame")
39 Вызывает Builder.RouteEvent(RouteId_Frame2, "GpuProfiler", "Frame2")
```

<a id="sym-986094"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.cpp, строка 44 · function

```
void TraceServices::FOldGpuProfilerAnalyzer::OnAnalysisEnd()
```

AST · строки 44–55

```
46 Если (NumFramesWithErrors > 0)
48   Вызывает UE_LOGF(LogTraceServices, Error, "[GpuProfiler] Frames with errors: %u", NumFramesWithErrors)
51 Если (NumFrames > 0 || EventTypeMap.Num() > 0)
53   Вызывает UE_LOGF(LogTraceServices, Log, "[GpuProfiler] Analysis completed (%u frames, %d timers).", NumFrames, EventTypeMap.Num())
```

<a id="sym-986095"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.cpp, строка 59 · function

```
bool TraceServices::FOldGpuProfilerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 59–77

```
61 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FOldGpuProfilerAnalyzer"))
63 Выбор ветви — switch (RouteId)
65   Ветка RouteId_EventSpec
66     Вызывает OnEventSpec(Context)
67     Выходит из ближайшего цикла или switch — break;
68   Ветка RouteId_Frame
69     Вызывает OnFrame(Context, 0)
70     Выходит из ближайшего цикла или switch — break;
71   Ветка RouteId_Frame2
72     Вызывает OnFrame(Context, 1)
73     Выходит из ближайшего цикла или switch — break;
76 Возвращает true
```

<a id="sym-986096"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnEventSpec

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.cpp, строка 81 · function

```
void TraceServices::FOldGpuProfilerAnalyzer::OnEventSpec(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST с фрагментами · строки 81–114

```
83 Объявляет — const auto& EventData = Context.EventData;
85 Объявляет — uint32 EventType = EventData.GetValue<uint32>("EventType");
86 Объявляет — const auto& Name = EventData.GetArray<UTF16CHAR>("Name");
88 Объявляет — auto NameTChar = StringCast<TCHAR>(Name.GetData(), Name.Num());
89 Объявляет — uint32* TimerIndexPtr = EventTypeMap.Find(EventType);
90 Если (!TimerIndexPtr)
92   Объявляет — uint32 TimerId;
93   Ветка препроцессора — #if UE_INSIGHTS_MERGE_UNACCOUNTED_TIMERS
94     Объявляет — FStringView Unaccounted = TEXTVIEW("Unaccounted -");
95     Если (NameTChar.Length() > Unaccounted.Len() && FCString::Strncmp(Unaccounted.GetData(), NameTChar.Get(), Unaccounted.Len()) == 0)
98       Объявляет — FAnalysisSessionEditScope _(Session);
99       Записывает в TimerId значение TimingProfilerProvider.AddGpuTimer(TEXTVIEW("Unaccounted"))
101     Фрагмент с неоднозначным синтаксисом — else
104   Объявляет — FAnalysisSessionEditScope _(Session);
105   Записывает в TimerId значение TimingProfilerProvider.AddGpuTimer(FStringView(NameTChar.Get(), NameTChar.Length()))
107   Вызывает EventTypeMap.Add(EventType, TimerId)
109 Иначе
111   Объявляет — FAnalysisSessionEditScope _(Session);
112   Вызывает TimingProfilerProvider.SetTimerName(*TimerIndexPtr, FStringView(NameTChar.Get(), NameTChar.Length()))
```

<a id="sym-986097"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnFrame

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.cpp, строка 118 · function

```
void TraceServices::FOldGpuProfilerAnalyzer::OnFrame(const UE::Trace::IAnalyzer::FOnEventContext & Context,uint32 GpuIndex)
```

AST · строки 118–212

```
120 Объявляет — const auto& EventData = Context.EventData;
122 Объявляет — FAnalysisSessionEditScope _(Session);
124 Объявляет — TraceServices::FTimingProfilerProvider::TimelineInternal& ThisTimeline = (GpuIndex == 0) ? TimingProfilerProvider.EditGpuTimeline() : TimingProfilerProvider.EditGpu2Timeline();
127 Объявляет — double& ThisMinTime = (GpuIndex == 0) ? MinTime : MinTime2;
129 Объявляет — const auto& Data = EventData.GetArray<uint8>("Data");
130 Объявляет — const uint8* BufferPtr = Data.GetData();
131 Объявляет — const uint8* BufferEnd = BufferPtr + Data.Num();
133 Объявляет — uint64 CalibrationBias = EventData.GetValue<uint64>("CalibrationBias");
134 Объявляет — uint64 LastTimestamp = EventData.GetValue<uint64>("TimestampBase");
135 Объявляет — uint32 RenderingFrameNumber = EventData.GetValue<uint32>("RenderingFrameNumber");
137 Операция — ++NumFrames
139 Объявляет — double LastTime = 0.0;
140 Объявляет — uint32 CurrentDepth = 0;
141 Объявляет — bool bHasErrors = false;
143 Цикл с условием — while (BufferPtr < BufferEnd)
145   Объявляет — uint64 DecodedTimestamp = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
146   Объявляет — uint64 ActualTimestamp = (DecodedTimestamp >> 1) + LastTimestamp;
147   Записывает в LastTimestamp значение ActualTimestamp
148   Записывает в LastTime значение double(ActualTimestamp + CalibrationBias) * 0.000001
149   Обновляет LastTime операцией += с Context.EventTime.AsSeconds(0)
151   Если (LastTime < 0.0)
153     Если (DecodedTimestamp & 1ull)
155       Обновляет BufferPtr операцией += с sizeof(uint32)
157     Записывает в bHasErrors значение true
158     Переходит к следующей итерации — continue;
162   Если (LastTime > ThisMinTime + 3600.0 && ThisMinTime != DBL_MIN)
164     Записывает в LastTime значение ThisMinTime
165     Записывает в bHasErrors значение true
171   Если (ThisMinTime > LastTime)
173     Записывает в LastTime значение ThisMinTime
175   Записывает в ThisMinTime значение LastTime
177   Если (DecodedTimestamp & 1ull)
179     Объявляет — uint32 EventType = *reinterpret_cast<const uint32*>(BufferPtr);
180     Обновляет BufferPtr операцией += с sizeof(uint32)
181     Если (EventTypeMap.Contains(EventType))
183       Объявляет — FTimingProfilerEvent Event;
184       Записывает в Event.TimerIndex значение EventTypeMap[EventType]
185       Вызывает ThisTimeline.AppendBeginEvent(LastTime, Event)
187     Иначе
189       Объявляет — FTimingProfilerEvent Event;
190       Записывает в Event.TimerIndex значение TimingProfilerProvider.AddGpuTimer(TEXTVIEW("<unknown>"))
191       Вызывает EventTypeMap.Add(EventType, Event.TimerIndex)
192       Вызывает ThisTimeline.AppendBeginEvent(LastTime, Event)
194     Операция — ++CurrentDepth
196   Иначе
198     Если (CurrentDepth > 0)
200       Операция — --CurrentDepth
202     Вызывает ThisTimeline.AppendEndEvent(LastTime)
205 Вызывает check(BufferPtr == BufferEnd)
206 Вызывает check(CurrentDepth == 0)
207 Если (bHasErrors && ++NumFramesWithErrors <= 100)
209   Вызывает UE_LOGF(LogTraceServices, Error, "[GpuProfiler] The rendering frame %u has invalid timestamps!", RenderingFrameNumber)
211 Вызывает Session.UpdateDurationSeconds(LastTime)
```

<a id="sym-986098"></a>

## TraceServices::FOldGpuProfilerAnalyzer::FOldGpuProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.h, строка 28 · prototype

```
TraceServices::FOldGpuProfilerAnalyzer::FOldGpuProfilerAnalyzer(FAnalysisSession & Session,FTimingProfilerProvider & TimingProfilerProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986092)

<a id="sym-986099"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.h, строка 29 · prototype

```
void TraceServices::FOldGpuProfilerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986093)

<a id="sym-986100"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.h, строка 30 · prototype

```
void TraceServices::FOldGpuProfilerAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0987.md#sym-986094)

<a id="sym-986101"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.h, строка 31 · prototype

```
bool TraceServices::FOldGpuProfilerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986095)

<a id="sym-986102"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnEventSpec

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.h, строка 34 · prototype

```
void TraceServices::FOldGpuProfilerAnalyzer::OnEventSpec(const FOnEventContext & Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-0987.md#sym-986095)

<a id="sym-986103"></a>

## TraceServices::FOldGpuProfilerAnalyzer::OnFrame

Source/Developer/TraceServices/Private/Analyzers/OldGpuProfilerTraceAnalysis.h, строка 35 · prototype

```
void TraceServices::FOldGpuProfilerAnalyzer::OnFrame(const FOnEventContext & Context,uint32 GpuIndex=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 69](symbols-0987.md#sym-986095)

<a id="sym-986104"></a>

## TraceServices::FPlatformEventTraceAnalyzer::FPlatformEventTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.cpp, строка 13 · function

```
TraceServices::FPlatformEventTraceAnalyzer::FPlatformEventTraceAnalyzer(IAnalysisSession & InSession,FContextSwitchesProvider & InContextSwitchesProvider,FStackSamplesProvider & InStackSamplesProvider)
```

AST · строки 13–20

```
16 Инициализирует — : Session(InSession) , ContextSwitchesProvider(InContextSwitchesProvider) , StackSamplesProvider(InStackSamplesProvider)
19 Пустое тело функции.
```

<a id="sym-986105"></a>

## TraceServices::FPlatformEventTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.cpp, строка 22 · function

```
void TraceServices::FPlatformEventTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 22–30

```
24 Объявляет — auto& Builder = Context.InterfaceBuilder;
26 Вызывает Builder.RouteEvent(RouteId_Settings, "PlatformEvent", "Settings")
27 Вызывает Builder.RouteEvent(RouteId_ContextSwitch, "PlatformEvent", "ContextSwitch")
28 Вызывает Builder.RouteEvent(RouteId_StackSample, "PlatformEvent", "StackSample")
29 Вызывает Builder.RouteEvent(RouteId_ThreadName, "PlatformEvent", "ThreadName")
```

<a id="sym-986106"></a>

## TraceServices::FPlatformEventTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.cpp, строка 32 · function

```
void TraceServices::FPlatformEventTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 32–55

```
34 Объявляет — double MaxEndTime = 0.0;
36 Объявляет — TraceServices::FProviderEditScopeLock ScopedLock(StackSamplesProvider);
37 Записывает в MaxEndTime значение StackSamplesProvider.OnAnalysisEnd()
39 Если (MaxEndTime > 0.0)
41   Объявляет — FAnalysisSessionEditScope _(Session);
42   Вызывает Session.UpdateDurationSeconds(MaxEndTime)
45 Объявляет — int32 TryCount = 10;
46 Цикл с условием — while (TryCount > 0)
48   Если (!StackSamplesProvider.UpdatePendingTimers())
50     Выходит из ближайшего цикла или switch — break;
52   Вызывает FPlatformProcess::Sleep(1.0f)
53   Операция — --TryCount
```

<a id="sym-986107"></a>

## TraceServices::FPlatformEventTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.cpp, строка 57 · function

```
bool TraceServices::FPlatformEventTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 57–134

```
59 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FPlatformEventTraceAnalyzer"))
61 Выбор ветви — switch (RouteId)
64   Ветка RouteId_Settings
66     Объявляет — const auto& EventData = Context.EventData;
67     Объявляет — uint32 SamplingIntervalUsec = EventData.GetValue<uint32>("SamplingInterval");
69     Объявляет — TraceServices::FProviderEditScopeLock ScopedLock(StackSamplesProvider);
70     Вызывает StackSamplesProvider.SetSamplingInterval(SamplingIntervalUsec)
72     Выходит из ближайшего цикла или switch — break;
75   Ветка RouteId_ContextSwitch
77     Объявляет — const auto& EventData = Context.EventData;
78     Объявляет — double Start = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("StartTime"));
79     Объявляет — double End = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("EndTime"));
80     Объявляет — uint32 ThreadId = EventData.GetValue<uint32>("ThreadId");
81     Объявляет — uint32 CoreNumber = EventData.GetValue<uint8>("CoreNumber");
83     Объявляет — TraceServices::FProviderEditScopeLock ScopedLock(ContextSwitchesProvider);
84     Вызывает ContextSwitchesProvider.AddTimingEvent(ThreadId, Start, End, CoreNumber)
87     Объявляет — FAnalysisSessionEditScope _(Session);
88     Вызывает Session.UpdateDurationSeconds(End)
90     Выходит из ближайшего цикла или switch — break;
93   Ветка RouteId_StackSample
95     Объявляет — const auto& EventData = Context.EventData;
96     Объявляет — double Time = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Time"));
97     Объявляет — uint32 ThreadId = EventData.GetValue<uint32>("ThreadId");
98     Объявляет — const TArrayReader<uint64>& Addresses = EventData.GetArray<uint64>("Addresses");
100     Объявляет — TraceServices::FProviderEditScopeLock ScopedLock(StackSamplesProvider);
101     Вызывает StackSamplesProvider.AddStackSample(ThreadId, Time, Addresses.Num(), Addresses.GetData())
103     Вызывает StackSamplesProvider.UpdatePendingTimers()
105     Объявляет — FAnalysisSessionEditScope _(Session);
106     Вызывает Session.UpdateDurationSeconds(Time)
108     Выходит из ближайшего цикла или switch — break;
111   Ветка RouteId_ThreadName
113     Объявляет — const auto& EventData = Context.EventData;
114     Объявляет — uint32 ThreadId = EventData.GetValue<uint32>("ThreadId");
115     Объявляет — uint32 ProcessId = EventData.GetValue<uint32>("ProcessId");
116     Объявляет — FStringView Name;
117     Если (EventData.GetString("Name", Name))
120       Объявляет — TraceServices::FProviderEditScopeLock ScopedLock(ContextSwitchesProvider);
121       Вызывает ContextSwitchesProvider.AddThreadName(ThreadId, ProcessId, Name)
124       Объявляет — TraceServices::FProviderEditScopeLock ScopedLock(StackSamplesProvider);
125       Вызывает StackSamplesProvider.AddThreadName(ThreadId, ProcessId, Name)
128     Выходит из ближайшего цикла или switch — break;
133 Возвращает true
```

<a id="sym-986108"></a>

## TraceServices::FPlatformEventTraceAnalyzer::OnThreadInfo

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.cpp, строка 136 · function

```
void TraceServices::FPlatformEventTraceAnalyzer::OnThreadInfo(const FThreadInfo & ThreadInfo)
```

AST · строки 136–148

```
138 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FPlatformEventTraceAnalyzer"))
141 Объявляет — TraceServices::FProviderEditScopeLock ScopedLock(ContextSwitchesProvider);
142 Вызывает ContextSwitchesProvider.AddThreadInfo(ThreadInfo.GetId(), ThreadInfo.GetSystemId())
```

<a id="sym-986109"></a>

## TraceServices::FPlatformEventTraceAnalyzer::FPlatformEventTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.h, строка 19 · prototype

```
TraceServices::FPlatformEventTraceAnalyzer::FPlatformEventTraceAnalyzer(IAnalysisSession & Session,FContextSwitchesProvider & ContextSwitchesProvider,FStackSamplesProvider & StackSamplesProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986104)

<a id="sym-986110"></a>

## TraceServices::FPlatformEventTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.h, строка 22 · prototype

```
void TraceServices::FPlatformEventTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986105)

<a id="sym-986111"></a>

## TraceServices::FPlatformEventTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.h, строка 23 · prototype

```
void TraceServices::FPlatformEventTraceAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0987.md#sym-986106)

<a id="sym-986112"></a>

## TraceServices::FPlatformEventTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.h, строка 24 · prototype

```
bool TraceServices::FPlatformEventTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986107)

<a id="sym-986113"></a>

## TraceServices::FPlatformEventTraceAnalyzer::OnThreadInfo

Source/Developer/TraceServices/Private/Analyzers/PlatformEventTraceAnalysis.h, строка 25 · prototype

```
void TraceServices::FPlatformEventTraceAnalyzer::OnThreadInfo(const FThreadInfo & ThreadInfo)
```

[Разбор связанной реализации](symbols-0987.md#sym-986108)

<a id="sym-986114"></a>

## TraceServices::FPlatformFileTraceAnalyzer::FPlatformFileTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/PlatformFileTraceAnalysis.cpp, строка 22 · function

```
TraceServices::FPlatformFileTraceAnalyzer::FPlatformFileTraceAnalyzer(IAnalysisSession & InSession,FFileActivityProvider & InFileActivityProvider)
```

AST · строки 22–27

```
23 Инициализирует — : Session(InSession) , FileActivityProvider(InFileActivityProvider)
25 Пустое тело функции.
```

<a id="sym-986115"></a>

## TraceServices::FPlatformFileTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/PlatformFileTraceAnalysis.cpp, строка 29 · function

```
void TraceServices::FPlatformFileTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 29–43

```
31 Объявляет — auto& Builder = Context.InterfaceBuilder;
33 Вызывает Builder.RouteEvent(RouteId_BeginOpen, "PlatformFile", "BeginOpen")
34 Вызывает Builder.RouteEvent(RouteId_EndOpen, "PlatformFile", "EndOpen")
35 Вызывает Builder.RouteEvent(RouteId_BeginReOpen, "PlatformFile", "BeginReOpen")
36 Вызывает Builder.RouteEvent(RouteId_EndReOpen, "PlatformFile", "EndReOpen")
37 Вызывает Builder.RouteEvent(RouteId_BeginClose, "PlatformFile", "BeginClose")
38 Вызывает Builder.RouteEvent(RouteId_EndClose, "PlatformFile", "EndClose")
39 Вызывает Builder.RouteEvent(RouteId_BeginRead, "PlatformFile", "BeginRead")
40 Вызывает Builder.RouteEvent(RouteId_EndRead, "PlatformFile", "EndRead")
41 Вызывает Builder.RouteEvent(RouteId_BeginWrite, "PlatformFile", "BeginWrite")
42 Вызывает Builder.RouteEvent(RouteId_EndWrite, "PlatformFile", "EndWrite")
```

<a id="sym-986116"></a>

## TraceServices::FPlatformFileTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/PlatformFileTraceAnalysis.cpp, строка 45 · function

```
bool TraceServices::FPlatformFileTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 45–334

```
47 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FPlatformFileTraceAnalyzer"))
49 Объявляет — FAnalysisSessionEditScope _(Session);
51 Объявляет — const auto& EventData = Context.EventData;
52 Выбор ветви — switch (RouteId)
54   Ветка RouteId_BeginOpen
56     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
57     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
58     Вызывает Session.UpdateDurationSeconds(Time)
59     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
60     Ветка препроцессора — #if DEBUG_PLATFORMFILETRACE
61       Если (PendingOpenMap.Contains(ThreadId))
63         Вызывает PLATFORMFILETRACE_WARNING("BeginOpen: Duplicated event!?")
66     Объявляет — const FString FileName = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Path", Context);
67     Объявляет — uint32 FileIndex = FileActivityProvider.GetFileIndex(*FileName);
68     Объявляет — FPendingActivity& Open = PendingOpenMap.Add(ThreadId);
69     Записывает в Open.ActivityIndex значение FileActivityProvider.BeginActivity(FileIndex, FileActivityType_Open, ThreadId, 0, 0, Time)
70     Записывает в Open.FileIndex значение FileIndex
71     Выходит из ближайшего цикла или switch — break;
73   Ветка RouteId_EndOpen
75     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
76     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
77     Вызывает Session.UpdateDurationSeconds(Time)
78     Объявляет — uint64 FileHandle = EventData.GetValue<uint64>("FileHandle");
79     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
80     Объявляет — const FPendingActivity* FindOpen = PendingOpenMap.Find(ThreadId);
81     Если (FindOpen)
83       Если (FileHandle == uint64(-1))
85         Вызывает FileActivityProvider.EndActivity(FindOpen->FileIndex, FindOpen->ActivityIndex, 0, Time, true)
87       Иначе
89         Ветка препроцессора — #if DEBUG_PLATFORMFILETRACE
90           Если (OpenFilesMap.Contains(FileHandle))
92             Вызывает PLATFORMFILETRACE_WARNING("EndOpen: File already open!?")
95         Вызывает OpenFilesMap.Add(FileHandle, FindOpen->FileIndex)
96         Вызывает FileActivityProvider.EndActivity(FindOpen->FileIndex, FindOpen->ActivityIndex, 0, Time, false)
98       Вызывает FileActivityProvider.SetActivityFileHandle(FindOpen->FileIndex, FindOpen->ActivityIndex, FileHandle)
99       Вызывает PendingOpenMap.Remove(ThreadId)
101     Иначе
103       Вызывает PLATFORMFILETRACE_WARNING("EndOpen: BeginOpen event not traced!?")
105     Выходит из ближайшего цикла или switch — break;
107   Ветка RouteId_BeginReOpen
109     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
110     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
111     Вызывает Session.UpdateDurationSeconds(Time)
112     Объявляет — uint64 FileHandle = EventData.GetValue<uint64>("OldFileHandle");
113     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
114     Ветка препроцессора — #if DEBUG_PLATFORMFILETRACE
115       Если (PendingReOpenMap.Contains(ThreadId))
117         Вызывает PLATFORMFILETRACE_WARNING("BeginReOpen: Duplicated event!?")
120     Объявляет — const uint32* FindFileIndex = OpenFilesMap.Find(FileHandle);
121     Если (!FindFileIndex)
123       Вызывает PLATFORMFILETRACE_WARNING("BeginReOpen: File is not open!?")
125     Иначе
127       Объявляет — uint32 FileIndex = *FindFileIndex;
128       Объявляет — FPendingActivity& Open = PendingReOpenMap.Add(ThreadId);
129       Записывает в Open.ActivityIndex значение FileActivityProvider.BeginActivity(FileIndex, FileActivityType_ReOpen, ThreadId, 0, 0, Time)
130       Записывает в Open.FileIndex значение FileIndex
132     Выходит из ближайшего цикла или switch — break;
134   Ветка RouteId_EndReOpen
136     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
137     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
138     Вызывает Session.UpdateDurationSeconds(Time)
139     Объявляет — uint64 NewFileHandle = EventData.GetValue<uint64>("NewFileHandle");
140     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
141     Объявляет — const FPendingActivity* FindOpen = PendingReOpenMap.Find(ThreadId);
142     Если (FindOpen)
144       Если (NewFileHandle == uint64(-1))
146         Вызывает FileActivityProvider.EndActivity(FindOpen->FileIndex, FindOpen->ActivityIndex, 0, Time, true)
148       Иначе
150         Ветка препроцессора — #if DEBUG_PLATFORMFILETRACE
151           Если (OpenFilesMap.Contains(NewFileHandle))
153             Вызывает PLATFORMFILETRACE_WARNING("EndReOpen: File already open!?")
156         Вызывает OpenFilesMap.Add(NewFileHandle, FindOpen->FileIndex)
157         Вызывает FileActivityProvider.EndActivity(FindOpen->FileIndex, FindOpen->ActivityIndex, 0, Time, false)
159       Вызывает FileActivityProvider.SetActivityFileHandle(FindOpen->FileIndex, FindOpen->ActivityIndex, NewFileHandle)
160       Вызывает PendingReOpenMap.Remove(ThreadId)
162     Иначе
164       Вызывает PLATFORMFILETRACE_WARNING("EndReOpen: BeginReOpen event not traced!?")
166     Выходит из ближайшего цикла или switch — break;
168   Ветка RouteId_BeginClose
170     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
171     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
172     Вызывает Session.UpdateDurationSeconds(Time)
173     Объявляет — uint64 FileHandle = EventData.GetValue<uint64>("FileHandle");
174     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
175     Ветка препроцессора — #if DEBUG_PLATFORMFILETRACE
176       Если (PendingCloseMap.Contains(ThreadId))
178         Вызывает PLATFORMFILETRACE_WARNING("BeginClose: Duplicated event!?")
181     Объявляет — const uint32* FindFileIndex = OpenFilesMap.Find(FileHandle);
182     Объявляет — uint32 FileIndex;
183     Если (FindFileIndex)
185       Записывает в FileIndex значение *FindFileIndex
186       Вызывает OpenFilesMap.Remove(FileHandle)
188     Иначе
190       Вызывает PLATFORMFILETRACE_WARNING("BeginClose: File is not open!?")
191       Записывает в FileIndex значение FileActivityProvider.GetUnknownFileIndex()
193     Объявляет — FPendingActivity& Close = PendingCloseMap.Add(ThreadId);
194     Записывает в Close.ActivityIndex значение FileActivityProvider.BeginActivity(FileIndex, FileActivityType_Close, ThreadId, 0, 0, Time)
195     Вызывает FileActivityProvider.SetActivityFileHandle(FileIndex, Close.ActivityIndex, FileHandle)
196     Записывает в Close.FileIndex значение FileIndex
197     Выходит из ближайшего цикла или switch — break;
199   Ветка RouteId_EndClose
201     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
202     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
203     Вызывает Session.UpdateDurationSeconds(Time)
204     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
205     Объявляет — const FPendingActivity* FindClose = PendingCloseMap.Find(ThreadId);
206     Если (FindClose)
208       Вызывает FileActivityProvider.EndActivity(FindClose->FileIndex, FindClose->ActivityIndex, 0, Time, false)
209       Вызывает PendingCloseMap.Remove(ThreadId)
211     Иначе
213       Вызывает PLATFORMFILETRACE_WARNING("EndClose: BeginClose event not traced!?")
215     Выходит из ближайшего цикла или switch — break;
217   Ветка RouteId_BeginRead
219     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
220     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
221     Вызывает Session.UpdateDurationSeconds(Time)
222     Объявляет — uint64 ReadHandle = EventData.GetValue<uint64>("ReadHandle");
223     Объявляет — uint64 FileHandle = EventData.GetValue<uint64>("FileHandle");
224     Объявляет — uint64 Offset = EventData.GetValue<uint64>("Offset");
225     Объявляет — uint64 Size = EventData.GetValue<uint64>("Size");
226     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
227     Объявляет — const uint32* FindFileIndex = OpenFilesMap.Find(FileHandle);
228     Объявляет — uint32 FileIndex;
229     Если (FindFileIndex)
231       Записывает в FileIndex значение *FindFileIndex
233     Иначе
235       Вызывает PLATFORMFILETRACE_WARNING("BeginRead: File is not open!?")
236       Записывает в FileIndex значение FileActivityProvider.GetUnknownFileIndex()
237       Вызывает OpenFilesMap.Add(FileHandle, FileIndex)
239     Объявляет — uint64 ReadIndex = FileActivityProvider.BeginActivity(FileIndex, FileActivityType_Read, ThreadId, Offset, Size, Time);
240     Вызывает FileActivityProvider.SetActivityFileHandle(FileIndex, ReadIndex, FileHandle)
241     Вызывает FileActivityProvider.SetActivityReadWriteHandle(FileIndex, ReadIndex, ReadHandle)
242     Ветка препроцессора — #if DEBUG_PLATFORMFILETRACE
243       Если (ActiveReadsMap.Contains(ReadHandle))
245         Вызывает PLATFORMFILETRACE_WARNING("BeginRead: Duplicated ReadHandle!?")
248     Объявляет — FPendingActivity& Read = ActiveReadsMap.Add(ReadHandle);
249     Записывает в Read.FileIndex значение FileIndex
250     Записывает в Read.ActivityIndex значение ReadIndex
251     Выходит из ближайшего цикла или switch — break;
253   Ветка RouteId_EndRead
255     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
256     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
257     Вызывает Session.UpdateDurationSeconds(Time)
258     Объявляет — uint64 ReadHandle = EventData.GetValue<uint64>("ReadHandle");
259     Объявляет — uint64 SizeRead = EventData.GetValue<uint64>("SizeRead");
260     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
261     Объявляет — const FPendingActivity* FindRead = ActiveReadsMap.Find(ReadHandle);
262     Если (FindRead)
264       Вызывает FileActivityProvider.EndActivity(FindRead->FileIndex, FindRead->ActivityIndex, SizeRead, Time, false)
265       Вызывает FileActivityProvider.CheckActivityReadWriteHandle(FindRead->FileIndex, FindRead->ActivityIndex, ReadHandle)
266       Вызывает ActiveReadsMap.Remove(ReadHandle)
268     Иначе
270       Вызывает PLATFORMFILETRACE_WARNING("EndRead: BeginRead event not traced!?")
272     Выходит из ближайшего цикла или switch — break;
274   Ветка RouteId_BeginWrite
276     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
277     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
278     Вызывает Session.UpdateDurationSeconds(Time)
279     Объявляет — uint64 WriteHandle = EventData.GetValue<uint64>("WriteHandle");
280     Объявляет — uint64 FileHandle = EventData.GetValue<uint64>("FileHandle");
281     Объявляет — uint64 Offset = EventData.GetValue<uint64>("Offset");
282     Объявляет — uint64 Size = EventData.GetValue<uint64>("Size");
283     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
284     Объявляет — const uint32* FindFileIndex = OpenFilesMap.Find(FileHandle);
285     Объявляет — uint32 FileIndex;
286     Если (FindFileIndex)
288       Записывает в FileIndex значение *FindFileIndex
290     Иначе
292       Вызывает PLATFORMFILETRACE_WARNING("BeginWrite: File is not open!?")
293       Записывает в FileIndex значение FileActivityProvider.GetUnknownFileIndex()
294       Вызывает OpenFilesMap.Add(FileHandle, FileIndex)
296     Объявляет — uint64 WriteIndex = FileActivityProvider.BeginActivity(FileIndex, FileActivityType_Write, ThreadId, Offset, Size, Time);
297     Вызывает FileActivityProvider.SetActivityFileHandle(FileIndex, WriteIndex, FileHandle)
298     Вызывает FileActivityProvider.SetActivityReadWriteHandle(FileIndex, WriteIndex, WriteHandle)
299     Ветка препроцессора — #if DEBUG_PLATFORMFILETRACE
300       Если (ActiveWritesMap.Contains(WriteHandle))
302         Вызывает PLATFORMFILETRACE_WARNING("BeginWrite: Duplicated WriteHandle!?")
305     Объявляет — FPendingActivity& Write = ActiveWritesMap.Add(WriteHandle);
306     Записывает в Write.FileIndex значение FileIndex
307     Записывает в Write.ActivityIndex значение WriteIndex
308     Выходит из ближайшего цикла или switch — break;
310   Ветка RouteId_EndWrite
312     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
313     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
314     Вызывает Session.UpdateDurationSeconds(Time)
315     Объявляет — uint64 WriteHandle = EventData.GetValue<uint64>("WriteHandle");
316     Объявляет — uint64 SizeWritten = EventData.GetValue<uint64>("SizeWritten");
317     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
318     Объявляет — const FPendingActivity* FindWrite = ActiveWritesMap.Find(WriteHandle);
319     Если (FindWrite)
321       Вызывает FileActivityProvider.EndActivity(FindWrite->FileIndex, FindWrite->ActivityIndex, SizeWritten, Time, false)
322       Вызывает FileActivityProvider.CheckActivityReadWriteHandle(FindWrite->FileIndex, FindWrite->ActivityIndex, WriteHandle)
323       Вызывает ActiveWritesMap.Remove(WriteHandle)
325     Иначе
327       Вызывает PLATFORMFILETRACE_WARNING("EndWrite: BeginWrite event not traced!?")
329     Выходит из ближайшего цикла или switch — break;
333 Возвращает true
```

<a id="sym-986117"></a>

## TraceServices::FPlatformFileTraceAnalyzer::FPlatformFileTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/PlatformFileTraceAnalysis.h, строка 19 · prototype

```
TraceServices::FPlatformFileTraceAnalyzer::FPlatformFileTraceAnalyzer(IAnalysisSession & Session,FFileActivityProvider & FileActivityProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986114)

<a id="sym-986118"></a>

## TraceServices::FPlatformFileTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/PlatformFileTraceAnalysis.h, строка 20 · prototype

```
void TraceServices::FPlatformFileTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986115)

<a id="sym-986119"></a>

## TraceServices::FPlatformFileTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/PlatformFileTraceAnalysis.h, строка 21 · prototype

```
bool TraceServices::FPlatformFileTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986116)

<a id="sym-986120"></a>

## TraceServices::FStatsAnalyzer::FStatsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.cpp, строка 18 · function

```
TraceServices::FStatsAnalyzer::FStatsAnalyzer(IAnalysisSession & InSession,IEditableCounterProvider & InEditableCounterProvider)
```

AST · строки 18–22

```
19 Инициализирует — : Session(InSession) , EditableCounterProvider(InEditableCounterProvider)
21 Пустое тело функции.
```

<a id="sym-986121"></a>

## TraceServices::FStatsAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.cpp, строка 24 · function

```
void TraceServices::FStatsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 24–33

```
26 Объявляет — auto& Builder = Context.InterfaceBuilder;
28 Вызывает Builder.RouteEvent(RouteId_Spec, "Stats", "Spec")
29 Вызывает Builder.RouteEvent(RouteId_EventBatch, "Stats", "EventBatch")
30 Вызывает Builder.RouteEvent(RouteId_EventBatch2, "Stats", "EventBatch2")
31 Вызывает Builder.RouteEvent(RouteId_BeginFrame, "Misc", "BeginFrame")
```

<a id="sym-986122"></a>

## TraceServices::FStatsAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.cpp, строка 35 · function

```
void TraceServices::FStatsAnalyzer::OnAnalysisEnd()
```

Передаёт управление CreateFrameCounters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает CreateFrameCounters()
```

<a id="sym-986123"></a>

## TraceServices::FStatsAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.cpp, строка 40 · function

```
bool TraceServices::FStatsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 40–304

```
42 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FStatsAnalyzer"))
44 Объявляет — FAnalysisSessionEditScope _(Session);
46 Объявляет — const auto& EventData = Context.EventData;
47 Выбор ветви — switch (RouteId)
49   Ветка RouteId_Spec
51     Объявляет — bool bIsAlreadyDeclared = false;
52     Объявляет — uint32 StatId = EventData.GetValue<uint32>("Id");
53     Объявляет — IEditableCounter* EditableCounter = EditableCountersMap.FindRef(StatId);
54     Если (!EditableCounter)
56       Записывает в EditableCounter значение EditableCounterProvider.CreateEditableCounter()
57       Вызывает EditableCountersMap.Add(StatId, EditableCounter)
59     Иначе
61       Записывает в bIsAlreadyDeclared значение true
62       Вызывает UE_LOGF(LogTraceServices, Warning, "Stats counter %u already declared.", StatId)
65     Объявляет — const ICounter* Counter = EditableCounterProvider.GetCounter(EditableCounter);
67     Объявляет — FString Name;
68     Объявляет — FString Description;
69     Объявляет — FString Group;
70     Если (EventData.GetString("Name", Name))
72       Вызывает EventData.GetString("Description", Description)
73       Вызывает EventData.GetString("Group", Group)
75     Иначе
77       Записывает в Name значение reinterpret_cast<const ANSICHAR*>(EventData.GetAttachment())
78       Записывает в Description значение reinterpret_cast<const TCHAR*>(EventData.GetAttachment() + Name.Len() + 1)
81     Если (Name.IsEmpty())
83       Вызывает UE_LOGF(LogTraceServices, Warning, "Invalid counter name for Stats counter %u.", StatId)
84       Записывает в Name значение FString::Printf(TEXT("<noname stats counter %u>"), StatId)
88     Если (!bIsAlreadyDeclared)
90       Вызывает EditableCounter->SetName(Session.StoreString(*Name))
92     Иначе
92       Если (Counter && FCString::Strcmp(*Name, Counter->GetName()) != 0)
94         Вызывает UE_LOGF(LogTraceServices, Error, "Stats counter %u redeclared with different name.", StatId)
98     Если (!Group.IsEmpty())
100       Если (!bIsAlreadyDeclared)
102         Вызывает EditableCounter->SetGroup(Session.StoreString(*Group))
104       Иначе
104         Если (Counter && FCString::Strcmp(*Group, Counter->GetGroup()) != 0)
106           Вызывает UE_LOGF(LogTraceServices, Error, "Stats counter %u redeclared with different group name.", StatId)
110     Если (!Description.IsEmpty())
112       Если (!bIsAlreadyDeclared)
114         Вызывает EditableCounter->SetDescription(Session.StoreString(*Description))
116       Иначе
116         Если (Counter && FCString::Strcmp(*Description, Counter->GetDescription()) != 0)
118           Вызывает UE_LOGF(LogTraceServices, Error, "Stats counter %u redeclared with different description.", StatId)
122     Объявляет — bool bIsFloatingPoint = EventData.GetValue<bool>("IsFloatingPoint");
123     Если (!bIsAlreadyDeclared)
125       Вызывает EditableCounter->SetIsFloatingPoint(bIsFloatingPoint)
127     Иначе
127       Если (Counter && bIsFloatingPoint != Counter->IsFloatingPoint())
129         Вызывает UE_LOGF(LogTraceServices, Error, "Stats counter %u redeclared with different IsFloatingPoint flag.", StatId)
132     Объявляет — bool bIsResetEveryFrame = EventData.GetValue<bool>("ShouldClearEveryFrame");
133     Если (!bIsAlreadyDeclared)
135       Вызывает EditableCounter->SetIsResetEveryFrame(bIsResetEveryFrame)
136       Если (bIsResetEveryFrame)
138         Если (bIsFloatingPoint)
140           Объявляет — IEditableCounter* ResetEveryFrameEditableCounter = FloatResetEveryFrameCountersMap.FindRef(StatId);
141           Если (!ResetEveryFrameEditableCounter)
143             Вызывает FloatResetEveryFrameCountersMap.Add(StatId, EditableCounter)
146         Иначе
148           Объявляет — IEditableCounter* ResetEveryFrameEditableCounter = Int64ResetEveryFrameCountersMap.FindRef(StatId);
149           Если (!ResetEveryFrameEditableCounter)
151             Вызывает Int64ResetEveryFrameCountersMap.Add(StatId, EditableCounter)
156     Иначе
156       Если (Counter && bIsResetEveryFrame != Counter->IsResetEveryFrame())
158         Вызывает UE_LOGF(LogTraceServices, Error, "Stats counter %u redeclared with different IsResetEveryFrame flag.", StatId)
161     Объявляет — ECounterDisplayHint DisplayHint = CounterDisplayHint_None;
162     Если (EventData.GetValue<bool>("IsMemory"))
164       Записывает в DisplayHint значение CounterDisplayHint_Memory
166     Если (!bIsAlreadyDeclared)
168       Вызывает EditableCounter->SetDisplayHint(DisplayHint)
170     Иначе
170       Если (Counter && DisplayHint != Counter->GetDisplayHint())
172         Вызывает UE_LOGF(LogTraceServices, Error, "Stats counter %u redeclared with different display hint.", StatId)
174     Выходит из ближайшего цикла или switch — break;
177   Ветка RouteId_EventBatch
178   Ветка RouteId_EventBatch2
180     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
181     Объявляет — TSharedRef<FThreadState> ThreadState = GetThreadState(ThreadId);
183     Объявляет — const uint64 BaseTimestamp = Context.EventTime.AsCycle64() - Context.EventTime.GetTimestamp();
185     Объявляет — TArrayView<const uint8> DataView = FTraceAnalyzerUtils::LegacyAttachmentArray("Data", Context);
186     Объявляет — uint64 BufferSize = DataView.Num();
187     Объявляет — const uint8* BufferPtr = DataView.GetData();
188     Объявляет — const uint8* BufferEnd = BufferPtr + BufferSize;
189     Цикл с условием — while (BufferPtr < BufferEnd)
191       Операция — enum EOpType { Increment = 0, Decrement = 1, AddInteger = 2, SetInteger = 3, AddFloat = 4, SetFloat = 5, }
201       Объявляет — uint64 DecodedIdAndOp = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
202       Объявляет — uint32 StatId = static_cast<uint32>(DecodedIdAndOp >> 3);
203       Объявляет — IEditableCounter* EditableCounter = EditableCountersMap.FindRef(StatId);
204       Если (!EditableCounter)
206         Записывает в EditableCounter значение EditableCounterProvider.CreateEditableCounter()
207         Объявляет — FString Name = FString::Printf(TEXT("<unknown stats counter %u>"), StatId);
208         Вызывает EditableCounter->SetName(Session.StoreString(*Name))
209         Вызывает EditableCountersMap.Add(StatId, EditableCounter)
212       Объявляет — uint8 Op = DecodedIdAndOp & 0x7;
213       Объявляет — uint64 CycleDiff = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
215       Если (RouteId == RouteId_EventBatch2)
217         Если (CycleDiff >= BaseTimestamp)
219           Записывает в ThreadState->LastCycle значение 0
223       Объявляет — uint64 Cycle = ThreadState->LastCycle + CycleDiff;
224       Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
225       Записывает в ThreadState->LastCycle значение Cycle
227       Выбор ветви — switch (Op)
229         Ветка Increment
231           Вызывает EditableCounter->AddValue(Time, int64(1))
232           Вызывает STATS_ANALYZER_DEBUG_LOG(StatId, TEXT("%f INC() %u"), Time, ThreadId)
233           Выходит из ближайшего цикла или switch — break;
235         Ветка Decrement
237           Вызывает EditableCounter->AddValue(Time, int64(-1))
238           Вызывает STATS_ANALYZER_DEBUG_LOG(StatId, TEXT("%f DEC() %u"), Time, ThreadId)
239           Выходит из ближайшего цикла или switch — break;
241         Ветка AddInteger
243           Объявляет — int64 Amount = FTraceAnalyzerUtils::DecodeZigZag(BufferPtr);
244           Вызывает EditableCounter->AddValue(Time, Amount)
245           Вызывает STATS_ANALYZER_DEBUG_LOG(StatId, TEXT("%f ADD(%lli) %u"), Time, Amount, ThreadId)
246           Выходит из ближайшего цикла или switch — break;
248         Ветка SetInteger
250           Объявляет — int64 Value = FTraceAnalyzerUtils::DecodeZigZag(BufferPtr);
251           Вызывает EditableCounter->SetValue(Time, Value)
252           Вызывает STATS_ANALYZER_DEBUG_LOG(StatId, TEXT("%f SET(%lli) %u"), Time, Value, ThreadId)
253           Выходит из ближайшего цикла или switch — break;
255         Ветка AddFloat
257           Объявляет — double Amount;
258           Вызывает memcpy(&Amount, BufferPtr, sizeof(double))
259           Обновляет BufferPtr операцией += с sizeof(double)
260           Вызывает EditableCounter->AddValue(Time, Amount)
261           Вызывает STATS_ANALYZER_DEBUG_LOG(StatId, TEXT("%f ADD(%f) %u"), Time, Amount, ThreadId)
262           Выходит из ближайшего цикла или switch — break;
264         Ветка SetFloat
266           Объявляет — double Value;
267           Вызывает memcpy(&Value, BufferPtr, sizeof(double))
268           Обновляет BufferPtr операцией += с sizeof(double)
269           Вызывает EditableCounter->SetValue(Time, Value)
270           Вызывает STATS_ANALYZER_DEBUG_LOG(StatId, TEXT("%f SET(%f) %u"), Time, Value, ThreadId)
271           Выходит из ближайшего цикла или switch — break;
275     Вызывает check(BufferPtr == BufferEnd)
276     Выходит из ближайшего цикла или switch — break;
279   Ветка RouteId_BeginFrame
282     Объявляет — uint8 FrameType = EventData.GetValue<uint8>("FrameType");
283     Вызывает check(FrameType < TraceFrameType_Count)
284     Если (ETraceFrameType(FrameType) == ETraceFrameType::TraceFrameType_Game)
286       Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
287       Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
288       Перебор — for (auto& KV : FloatResetEveryFrameCountersMap)
290         Вызывает STATS_ANALYZER_DEBUG_LOG(KV.Key, TEXT("%f RESET"), Time)
291         Вызывает KV.Value->SetValue(Time, 0.0)
293       Перебор — for (auto& KV : Int64ResetEveryFrameCountersMap)
295         Вызывает STATS_ANALYZER_DEBUG_LOG(KV.Key, TEXT("%f RESET"), Time)
296         Вызывает KV.Value->SetValue(Time, 0ll)
299     Выходит из ближайшего цикла или switch — break;
303 Возвращает true
```

<a id="sym-986124"></a>

## TraceServices::FStatsAnalyzer::GetThreadState

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.cpp, строка 306 · function

```
TSharedRef<FStatsAnalyzer::FThreadState> TraceServices::FStatsAnalyzer::GetThreadState(uint32 ThreadId)
```

AST · строки 306–319

```
308 Если (!ThreadStatesMap.Contains(ThreadId))
310   Объявляет — TSharedRef<FThreadState> ThreadState = MakeShared<FThreadState>();
311   Записывает в ThreadState->LastCycle значение 0
312   Вызывает ThreadStatesMap.Add(ThreadId, ThreadState)
313   Возвращает ThreadState
315 Иначе
317   Возвращает ThreadStatesMap[ThreadId]
```

<a id="sym-986125"></a>

## TraceServices::FStatsAnalyzer::CreateFrameCounters

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.cpp, строка 321 · function

```
void TraceServices::FStatsAnalyzer::CreateFrameCounters()
```

AST · строки 321–412

```
323 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FStatsAnalyzer"))
325 Объявляет — FAnalysisSessionEditScope _(Session);
327 Объявляет — auto CreateFrameCounter = [this](IEditableCounter* EditableCounter, const ICounter*& Counter, IEditableCounter*& FrameCounter) { Counter = EditableCounterProvider.GetCounter(EditableCounter); if (!Counter) { return; } FrameCounter = EditableCounterProvider.CreateEditableCounter(); FString FrameCounterName = FString(Counter->GetName()) + TEXT(" (1/frame)"); FrameCounter->SetName(Session.StoreString(*FrameCounterName)); if (Counter->GetGroup()) { FrameCounter->SetGroup(Counter->GetGroup()); } if (Counter->GetDescription()) { FrameCounter->SetDescription(Counter->GetDescription()); } FrameCounter->SetIsFloatingPoint(Counter->IsFloatingPoint()); FrameCounter->SetIsResetEveryFrame(false); FrameCounter->SetDisplayHint(Counter->GetDisplayHint()); };
353 Объявляет — constexpr double InfiniteTime = std::numeric_limits<double>::infinity();
355 Перебор — for (auto& KV : FloatResetEveryFrameCountersMap)
357   Объявляет — const ICounter* Counter = nullptr;
358   Объявляет — IEditableCounter* FrameCounter = nullptr;
359   Вызывает CreateFrameCounter(KV.Value, Counter, FrameCounter)
360   Если (!FrameCounter)
362     Переходит к следующей итерации — continue;
365   Объявляет — bool bFirst = true;
366   Объявляет — double FrameTime = 0.0;
367   Объявляет — double FrameValue = 0.0;
368   Вызывает Counter->EnumerateFloatValues(-InfiniteTime, InfiniteTime, false, [FrameCounter, &bFirst, &FrameTime, &FrameValue](double Time, double Value) { if (bFirst && Value != 0.0) { bFirst = false; FrameCounter->SetValue(Time, 0.0); } if (Value == 0.0 && FrameValue != 0.0) { FrameCounter->SetValue(FrameTime, FrameValue); } FrameTime = Time; FrameValue = Value; })
384 Перебор — for (auto& KV : Int64ResetEveryFrameCountersMap)
386   Объявляет — const ICounter* Counter = nullptr;
387   Объявляет — IEditableCounter* FrameCounter = nullptr;
388   Вызывает CreateFrameCounter(KV.Value, Counter, FrameCounter)
389   Если (!FrameCounter)
391     Переходит к следующей итерации — continue;
394   Объявляет — bool bFirst = true;
395   Объявляет — double FrameTime = 0.0;
396   Объявляет — int64 FrameValue = 0;
397   Вызывает Counter->EnumerateValues(-InfiniteTime, InfiniteTime, false, [FrameCounter, &bFirst, &FrameTime, &FrameValue](double Time, int64 Value) { if (bFirst && Value != 0) { bFirst = false; FrameCounter->SetValue(Time, (int64)0); } if (Value == 0 && FrameValue != 0) { FrameCounter->SetValue(FrameTime, FrameValue); } FrameTime = Time; FrameValue = Value; })
```

<a id="sym-986126"></a>

## TraceServices::FStatsAnalyzer::CreateFrameCounters::__anona9a0db410102

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.cpp, строка 328 · function

```
TraceServices::FStatsAnalyzer::CreateFrameCounters::__anona9a0db410102(IEditableCounter* EditableCounter, const ICounter*& Counter, IEditableCounter*& FrameCounter)
```

Лямбда AST · строки 328–351

```
327 Захват лямбды — [this]
329 Записывает в Counter значение EditableCounterProvider.GetCounter(EditableCounter)
330 Если (!Counter)
332   Завершает вызов без значения
335 Записывает в FrameCounter значение EditableCounterProvider.CreateEditableCounter()
337 Объявляет — FString FrameCounterName = FString(Counter->GetName()) + TEXT(" (1/frame)");
338 Вызывает FrameCounter->SetName(Session.StoreString(*FrameCounterName))
339 Если (Counter->GetGroup())
341   Вызывает FrameCounter->SetGroup(Counter->GetGroup())
343 Если (Counter->GetDescription())
345   Вызывает FrameCounter->SetDescription(Counter->GetDescription())
348 Вызывает FrameCounter->SetIsFloatingPoint(Counter->IsFloatingPoint())
349 Вызывает FrameCounter->SetIsResetEveryFrame(false)
350 Вызывает FrameCounter->SetDisplayHint(Counter->GetDisplayHint())
```

<a id="sym-986127"></a>

## TraceServices::FStatsAnalyzer::CreateFrameCounters::__anona9a0db410202

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.cpp, строка 369 · function

```
TraceServices::FStatsAnalyzer::CreateFrameCounters::__anona9a0db410202(double Time, double Value)
```

Лямбда AST · строки 369–381

```
368 Захват лямбды — [FrameCounter, &bFirst, &FrameTime, &FrameValue]
370 Если (bFirst && Value != 0.0)
372   Записывает в bFirst значение false
373   Вызывает FrameCounter->SetValue(Time, 0.0)
375 Если (Value == 0.0 && FrameValue != 0.0)
377   Вызывает FrameCounter->SetValue(FrameTime, FrameValue)
379 Записывает в FrameTime значение Time
380 Записывает в FrameValue значение Value
```

<a id="sym-986128"></a>

## TraceServices::FStatsAnalyzer::CreateFrameCounters::__anona9a0db410302

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.cpp, строка 398 · function

```
TraceServices::FStatsAnalyzer::CreateFrameCounters::__anona9a0db410302(double Time, int64 Value)
```

Лямбда AST · строки 398–410

```
397 Захват лямбды — [FrameCounter, &bFirst, &FrameTime, &FrameValue]
399 Если (bFirst && Value != 0)
401   Записывает в bFirst значение false
402   Вызывает FrameCounter->SetValue(Time, (int64)0)
404 Если (Value == 0 && FrameValue != 0)
406   Вызывает FrameCounter->SetValue(FrameTime, FrameValue)
408 Записывает в FrameTime значение Time
409 Записывает в FrameValue значение Value
```

<a id="sym-986129"></a>

## TraceServices::FStatsAnalyzer::FStatsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.h, строка 21 · prototype

```
TraceServices::FStatsAnalyzer::FStatsAnalyzer(IAnalysisSession & Session,IEditableCounterProvider & InEditableCounterProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986120)

<a id="sym-986130"></a>

## TraceServices::FStatsAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.h, строка 22 · prototype

```
void TraceServices::FStatsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986121)

<a id="sym-986131"></a>

## TraceServices::FStatsAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.h, строка 23 · prototype

```
void TraceServices::FStatsAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0987.md#sym-986122)

<a id="sym-986132"></a>

## TraceServices::FStatsAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.h, строка 24 · prototype

```
bool TraceServices::FStatsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986123)

<a id="sym-986133"></a>

## TraceServices::FStatsAnalyzer::CreateFrameCounters

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.h, строка 27 · prototype

```
void TraceServices::FStatsAnalyzer::CreateFrameCounters()
```

[Разбор связанной реализации](symbols-0987.md#sym-986125)

<a id="sym-986134"></a>

## TraceServices::FStatsAnalyzer::GetThreadState

Source/Developer/TraceServices/Private/Analyzers/StatsTraceAnalysis.h, строка 44 · prototype

```
TSharedRef<FThreadState> TraceServices::FStatsAnalyzer::GetThreadState(uint32 ThreadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-986135"></a>

## TraceServices::FStringsAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/StringsAnalyzer.cpp, строка 14 · function

```
void TraceServices::FStringsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 14–18

```
16 Вызывает Context.InterfaceBuilder.RouteEvent(RouteId_StaticString, "Strings", "StaticString")
17 Вызывает Context.InterfaceBuilder.RouteEvent(RouteId_FName, "Strings", "FName")
```

<a id="sym-986136"></a>

## TraceServices::FStringsAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/StringsAnalyzer.cpp, строка 22 · function

```
bool TraceServices::FStringsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 22–71

```
24 Выбор ветви — switch (RouteId)
27   Ветка RouteId_StaticString
28   Ветка RouteId_FName
30     Объявляет — const FEventData& EventData = Context.EventData;
31     Объявляет — IDefinitionProvider* DefinitionProvider = EditDefinitionProvider(Session);
32     Вызывает check(DefinitionProvider != nullptr)
34     Объявляет — FWideStringView DisplayWide;
35     Объявляет — FAnsiStringView DisplayAnsi;
36     Объявляет — const TCHAR* Display = nullptr;
37     Если (EventData.GetString("DisplayWide", DisplayWide) && DisplayWide.Len() > 0)
39       Записывает в Display значение Session.StoreString(DisplayWide)
41     Иначе
41       Если (EventData.GetString("DisplayAnsi", DisplayAnsi) && DisplayAnsi.Len() > 0)
43         Объявляет — const FString Str(DisplayAnsi);
44         Записывает в Display значение Session.StoreString(Str)
46       Иначе
48         Вызывает UE_LOGF(LogTraceServices, Warning, "Empty string definition detected.")
49         Возвращает true
52     Объявляет — FProviderEditScopeLock Lock(*DefinitionProvider);
53     Объявляет — FStringDefinition* Instance = DefinitionProvider->Create<FStringDefinition>();
54     Записывает в Instance->Display значение Display
56     Если (RouteId == RouteId_FName)
58       Объявляет — auto Id = EventData.GetDefinitionId<uint32>();
59       Вызывает DefinitionProvider->Register<FStringDefinition>(Instance, Id)
61     Иначе
63       Объявляет — auto Id = EventData.GetDefinitionId<uint64>();
64       Вызывает DefinitionProvider->Register<FStringDefinition>(Instance, Id)
67     Выходит из ближайшего цикла или switch — break;
68   Ветка default
68     Операция — ;
70 Возвращает true
```

<a id="sym-986137"></a>

## TraceServices::FStringsAnalyzer::FStringsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/StringsAnalyzer.h, строка 12 · function

```
TraceServices::FStringsAnalyzer::FStringsAnalyzer(IAnalysisSession & InSession)
```

AST · строки 12–15

```
13 Инициализирует — : Session(InSession)
14 Пустое тело функции.
```

<a id="sym-986138"></a>

## TraceServices::FStringsAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/StringsAnalyzer.h, строка 23 · prototype

```
void TraceServices::FStringsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986135)

<a id="sym-986139"></a>

## TraceServices::FStringsAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/StringsAnalyzer.h, строка 24 · prototype

```
bool TraceServices::FStringsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986136)

<a id="sym-986140"></a>

## TraceServices::FTasksAnalyzer::FTasksAnalyzer

Source/Developer/TraceServices/Private/Analyzers/TasksAnalysis.cpp, строка 14 · function

```
TraceServices::FTasksAnalyzer::FTasksAnalyzer(IAnalysisSession & InSession,FTasksProvider & InTasksProvider)
```

AST · строки 14–18

```
15 Инициализирует — : Session(InSession) , TasksProvider(InTasksProvider)
17 Пустое тело функции.
```

<a id="sym-986141"></a>

## TraceServices::FTasksAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/TasksAnalysis.cpp, строка 20 · function

```
void TraceServices::FTasksAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 20–37

```
22 Объявляет — auto& Builder = Context.InterfaceBuilder;
24 Вызывает Builder.RouteEvent(RouteId_Init, "TaskTrace", "Init")
25 Вызывает Builder.RouteEvent(RouteId_Created, "TaskTrace", "Created")
26 Вызывает Builder.RouteEvent(RouteId_Launched, "TaskTrace", "Launched")
27 Вызывает Builder.RouteEvent(RouteId_Scheduled, "TaskTrace", "Scheduled")
28 Вызывает Builder.RouteEvent(RouteId_SubsequentAdded, "TaskTrace", "SubsequentAdded")
29 Вызывает Builder.RouteEvent(RouteId_Started, "TaskTrace", "Started")
30 Вызывает Builder.RouteEvent(RouteId_NestedAdded, "TaskTrace", "NestedAdded")
31 Вызывает Builder.RouteEvent(RouteId_Finished, "TaskTrace", "Finished")
32 Вызывает Builder.RouteEvent(RouteId_Completed, "TaskTrace", "Completed")
33 Вызывает Builder.RouteEvent(RouteId_Destroyed, "TaskTrace", "Destroyed")
35 Вызывает Builder.RouteEvent(RouteId_WaitingStarted, "TaskTrace", "WaitingStarted")
36 Вызывает Builder.RouteEvent(RouteId_WaitingFinished, "TaskTrace", "WaitingFinished")
```

<a id="sym-986142"></a>

## TraceServices::FTasksAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/TasksAnalysis.cpp, строка 39 · function

```
bool TraceServices::FTasksAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 39–154

```
41 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FTasksAnalyzer"))
43 Объявляет — FAnalysisSessionEditScope _(Session);
47 Объявляет — const auto& EventData = Context.EventData;
48 Объявляет — uint32 ThreadId = Context.ThreadInfo.GetId();
49 Выбор ветви — switch (RouteId)
51   Ветка RouteId_Init
53     Объявляет — uint32 Version = EventData.GetValue<uint32>("Version");
54     Вызывает TasksProvider.Init(Version)
55     Выходит из ближайшего цикла или switch — break;
57   Ветка RouteId_Created
59     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
60     Объявляет — TaskTrace::FId TaskId = EventData.GetValue<TaskTrace::FId>("TaskId");
61     Объявляет — uint64 TaskSize = EventData.GetValue<uint64>("TaskSize");
62     Вызывает TasksProvider.TaskCreated(TaskId, Timestamp, ThreadId, TaskSize)
63     Выходит из ближайшего цикла или switch — break;
65   Ветка RouteId_Launched
67     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
68     Объявляет — TaskTrace::FId TaskId = EventData.GetValue<TaskTrace::FId>("TaskId");
70     Объявляет — FString DebugNameStr;
71     Объявляет — const TCHAR* DebugName = nullptr;
72     Если (EventData.GetString("DebugName", DebugNameStr) && DebugNameStr.Len() != 0)
74       Записывает в DebugName значение Session.StoreString(*DebugNameStr)
77     Объявляет — bool bTracked = EventData.GetValue<bool>("Tracked");
78     Объявляет — int32 ThreadToExecuteOn = EventData.GetValue<int32>("ThreadToExecuteOn");
79     Объявляет — uint64 TaskSize = EventData.GetValue<uint64>("TaskSize");
81     Вызывает TasksProvider.TaskLaunched(TaskId, DebugName, bTracked, ThreadToExecuteOn, Timestamp, ThreadId, TaskSize)
83     Выходит из ближайшего цикла или switch — break;
85   Ветка RouteId_Scheduled
87     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
88     Объявляет — uint64 TaskId = EventData.GetValue<TaskTrace::FId>("TaskId");
89     Вызывает TasksProvider.TaskScheduled(TaskId, Timestamp, ThreadId)
90     Выходит из ближайшего цикла или switch — break;
92   Ветка RouteId_SubsequentAdded
94     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
95     Объявляет — TaskTrace::FId TaskId = EventData.GetValue<TaskTrace::FId>("TaskId");
96     Объявляет — TaskTrace::FId SubsequentId = EventData.GetValue<TaskTrace::FId>("SubsequentId");
97     Вызывает TasksProvider.SubsequentAdded(TaskId, SubsequentId, Timestamp, ThreadId)
98     Выходит из ближайшего цикла или switch — break;
100   Ветка RouteId_Started
102     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
103     Объявляет — TaskTrace::FId TaskId = EventData.GetValue<TaskTrace::FId>("TaskId");
104     Вызывает TasksProvider.TaskStarted(TaskId, Timestamp, ThreadId)
105     Выходит из ближайшего цикла или switch — break;
107   Ветка RouteId_NestedAdded
109     Объявляет — static bool bLogged = false;
110     Если (!bLogged)
112       Вызывает UE_LOGF(LogTraceServices, Log, "An old TaskTrace format detected. Nested tasks will be ignored")
113       Записывает в bLogged значение true
115     Выходит из ближайшего цикла или switch — break;
117   Ветка RouteId_Finished
119     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
120     Объявляет — TaskTrace::FId TaskId = EventData.GetValue<TaskTrace::FId>("TaskId");
121     Вызывает TasksProvider.TaskFinished(TaskId, Timestamp)
122     Выходит из ближайшего цикла или switch — break;
124   Ветка RouteId_Completed
126     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
127     Объявляет — TaskTrace::FId TaskId = EventData.GetValue<TaskTrace::FId>("TaskId");
128     Вызывает TasksProvider.TaskCompleted(TaskId, Timestamp, ThreadId)
129     Выходит из ближайшего цикла или switch — break;
131   Ветка RouteId_Destroyed
133     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
134     Объявляет — TaskTrace::FId TaskId = EventData.GetValue<TaskTrace::FId>("TaskId");
135     Вызывает TasksProvider.TaskDestroyed(TaskId, Timestamp, ThreadId)
136     Выходит из ближайшего цикла или switch — break;
138   Ветка RouteId_WaitingStarted
140     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
141     Объявляет — const TArrayReader<TaskTrace::FId>& Tasks = EventData.GetArray<TaskTrace::FId>("Tasks");
142     Вызывает TasksProvider.WaitingStarted({ Tasks.GetData(), static_cast<int32>(Tasks.Num()) }, Timestamp, ThreadId)
143     Выходит из ближайшего цикла или switch — break;
145   Ветка RouteId_WaitingFinished
147     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
148     Вызывает TasksProvider.WaitingFinished(Timestamp, ThreadId)
149     Выходит из ближайшего цикла или switch — break;
153 Возвращает true
```

<a id="sym-986143"></a>

## TraceServices::FTasksAnalyzer::FTasksAnalyzer

Source/Developer/TraceServices/Private/Analyzers/TasksAnalysis.h, строка 16 · prototype

```
TraceServices::FTasksAnalyzer::FTasksAnalyzer(IAnalysisSession & Session,FTasksProvider & TasksProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986140)

<a id="sym-986144"></a>

## TraceServices::FTasksAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/TasksAnalysis.h, строка 17 · prototype

```
void TraceServices::FTasksAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986141)

<a id="sym-986145"></a>

## TraceServices::FTasksAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/TasksAnalysis.h, строка 18 · prototype

```
bool TraceServices::FTasksAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986142)

<a id="sym-986146"></a>

## TraceServices::FTrimAnalyzer::FTrimAnalyzer

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 50 · function

```
TraceServices::FTrimAnalyzer::FTrimAnalyzer(FTrimParameters & InParameters,UE::Trace::FTraceWriter & InTraceWriter)
```

AST · строки 50–77

```
51 Инициализирует — : Parameters(InParameters) , TraceWriter(InTraceWriter)
54 Ветка препроцессора — #if TRIMMER_USE_THREAD_TABLE
55   Вызывает ThreadTable.AddDefaulted(ThreadTableInitialSize)
58 Вызывает KnownEvents.SetOnUpdateThreadTime( [this] (uint32 ThreadId, const FOnEventContext& Context, uint64 Cycle) { FThreadInfo& Thread = GetOrAddThread(ThreadId); UpdateThreadTime(Thread, Context, Cycle); })
67 Если (!Parameters.Include.IsEmpty() && !Parameters.Include.Equals("*.*"))
70   Вызывает InitNameFilter(Parameters.Include, IncludeFilter)
73 Если (!Parameters.Exclude.IsEmpty())
75   Вызывает InitNameFilter(Parameters.Exclude, ExcludeFilter)
```

<a id="sym-986147"></a>

## TraceServices::FTrimAnalyzer::FTrimAnalyzer::__anon65daec410102

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 61 · function

```
TraceServices::FTrimAnalyzer::FTrimAnalyzer::__anon65daec410102(uint32 ThreadId, const FOnEventContext& Context, uint64 Cycle)
```

Лямбда AST · строки 61–64

```
59 Захват лямбды — [this]
62 Объявляет — FThreadInfo& Thread = GetOrAddThread(ThreadId);
63 Вызывает UpdateThreadTime(Thread, Context, Cycle)
```

<a id="sym-986148"></a>

## TraceServices::FTrimAnalyzer::~FTrimAnalyzer

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 81 · function

```
TraceServices::FTrimAnalyzer::~FTrimAnalyzer()
```

AST · строки 81–87

```
83 Перебор — for (FThreadInfo* Thread : SortedThreads)
85   Операция — delete Thread
```

<a id="sym-986149"></a>

## TraceServices::FTrimAnalyzer::InitNameFilter

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 91 · function

```
void TraceServices::FTrimAnalyzer::InitNameFilter(const FAnsiString & InFilter,FNameFilter & OutNameFilter)
```

AST · строки 91–110

```
93 Объявляет — TArray<FAnsiString> FilterPatterns;
94 Вызывает InFilter.ParseIntoArray(FilterPatterns, ",", true)
96 Перебор — for (FAnsiString& Pattern : FilterPatterns)
98   Объявляет — TArray<FAnsiString> Names;
99   Вызывает Pattern.ParseIntoArray(Names, ".", true)
101   Если (Names.Num() == 2)
103     Вызывает OutNameFilter.Patterns.Add({ Names[0], Names[1] })
105   Иначе
107     Вызывает LogTraceTrimmerWarning("Ignoring malformed event name pattern (%s) in filter (%s)!", *Pattern, *InFilter)
```

<a id="sym-986150"></a>

## TraceServices::FTrimAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 114 · function

```
void TraceServices::FTrimAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 114–128

```
116 Вызывает LogTraceTrimmerMessage("Trimming...")
118 Записывает в AnalysisBeginTimestamp значение FPlatformTime::Cycles64()
119 Записывает в LastProgressMessageTimestamp значение AnalysisBeginTimestamp
120 Записывает в ProgressMessageInterval значение FPlatformTime::SecondsToCycles64(10.0)
122 Вызывает Context.InterfaceBuilder.RouteAllEvents(0, false)
123 Вызывает Context.InterfaceBuilder.RouteAllEvents(1, true)
125 Вызывает KnownEvents.OnAnalysisBegin(Context)
127 Вызывает TraceWriter.Begin(UE::Trace::ETraceWriterBeginOptions::DeclareDefaultEvents)
```

<a id="sym-986151"></a>

## TraceServices::FormatEventCount

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 132 · function

```
FAnsiString TraceServices::FormatEventCount(uint64 Count)
```

AST · строки 132–147

```
134 Если (Count < 1000ull)
136   Возвращает FAnsiString::Printf("%llu", Count)
138 Если (Count < 1000000ull)
140   Возвращает FAnsiString::Printf("%lluK", Count / 1000ull)
142 Если (Count < 1000000000ull)
144   Возвращает FAnsiString::Printf("%lluM", Count / 1000000ull)
146 Возвращает FAnsiString::Printf("%lluG", Count / 1000000000ull)
```

<a id="sym-986152"></a>

## TraceServices::FormatDuration

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 151 · function

```
FAnsiString TraceServices::FormatDuration(double Duration)
```

AST · строки 151–200

```
153 Если (Duration < 1.0)
155   Возвращает FAnsiString::Printf("%.06f seconds", Duration)
158 Если (Duration < 60.0)
160   Возвращает FAnsiString::Printf("%.02f seconds", Duration)
163 Объявляет — TAnsiStringBuilder<256> Str;
165 Вызывает Str.Appendf("%.02fs (", Duration)
167 Объявляет — bool bIsFirst = true;
168 Объявляет — int64 Seconds = (int64)Duration;
170 Объявляет — auto AppendDuration = [&Str, &bIsFirst, &Seconds] (int64 UnitDuration, const ANSICHAR * Unit) { if (Seconds >= UnitDuration) { if (!bIsFirst) { Str.Append(" "); } bIsFirst = false; int64 Units = Seconds / UnitDuration; Seconds = Seconds % UnitDuration; Str.Appendf("%lli %s", Units, Unit); if (Units != 1) { Str.Append("s"); } } };
192 Вызывает AppendDuration(24 * 60 * 60, "day")
193 Вызывает AppendDuration(60 * 60, "hour")
194 Вызывает AppendDuration(60, "minute")
195 Вызывает AppendDuration(1, "second")
197 Вызывает Str.Append(")")
199 Возвращает FAnsiString(Str.ToView())
```

<a id="sym-986153"></a>

## TraceServices::FormatDuration::__anon65daec410202

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 173 · function

```
TraceServices::FormatDuration::__anon65daec410202(int64 UnitDuration, const ANSICHAR * Unit)
```

Лямбда AST · строки 173–190

```
171 Захват лямбды — [&Str, &bIsFirst, &Seconds]
174 Если (Seconds >= UnitDuration)
176   Если (!bIsFirst)
178     Вызывает Str.Append(" ")
180   Записывает в bIsFirst значение false
182   Объявляет — int64 Units = Seconds / UnitDuration;
183   Записывает в Seconds значение Seconds % UnitDuration
184   Вызывает Str.Appendf("%lli %s", Units, Unit)
185   Если (Units != 1)
187     Вызывает Str.Append("s")
```

<a id="sym-986154"></a>

## TraceServices::FTrimAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 204 · function

```
void TraceServices::FTrimAnalyzer::OnAnalysisEnd()
```

AST · строки 204–223

```
206 Вызывает KnownEvents.OnAnalysisEnd()
208 Если (bIsTraceNewTraceEventDetected)
210   Вызывает TraceWriter.End()
212 Иначе
214   Вызывает LogTraceTrimmerError("Invalid trace ($Trace.NewTrace not detected)!")
217 Вызывает LogTraceTrimmerMessage("Read %llu events. Written %llu events.", ReadEvents, WrittenEvents)
218 Вызывает LogTraceTrimmerMessage("Analyzed Trace Session Duration: %s", *FormatDuration(SessionCurrentTime))
220 Объявляет — const uint64 AnalysisDuration = FPlatformTime::Cycles64() - AnalysisBeginTimestamp;
221 Объявляет — const double Duration = double(AnalysisDuration) * FPlatformTime::GetSecondsPerCycle();
222 Вызывает LogTraceTrimmerMessage("Trimming completed in %s.", *FormatDuration(Duration))
```

<a id="sym-986155"></a>

## TraceServices::FTrimAnalyzer::OnVersion

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 227 · function

```
void TraceServices::FTrimAnalyzer::OnVersion(uint32 InTransportVersion,uint32 InProtocolVersion)
```

AST · строки 227–231

```
229 Записывает в TransportVersion значение InTransportVersion
230 Записывает в ProtocolVersion значение InProtocolVersion
```

<a id="sym-986156"></a>

## TraceServices::FTrimAnalyzer::FilterByEventName

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 235 · function

```
bool TraceServices::FTrimAnalyzer::FilterByEventName(const ANSICHAR * LoggerName,const ANSICHAR * EventName)
```

AST · строки 235–286

```
238 Если (!IncludeFilter.IsEmpty())
240   Объявляет — bool bIsIncluded = false;
242   Объявляет — FAnsiString LoggerNameStr(LoggerName);
243   Объявляет — FAnsiString EventNameStr(EventName);
245   Перебор — for (const FNameFilterPattern& FilterPattern : IncludeFilter.Patterns)
247     Если (LoggerNameStr.MatchesWildcard(FilterPattern.LoggerName) && EventNameStr.MatchesWildcard(FilterPattern.EventName))
250       Записывает в bIsIncluded значение true
251       Выходит из ближайшего цикла или switch — break;
255   Если (!bIsIncluded)
257     Возвращает false
262 Если (!ExcludeFilter.IsEmpty())
264   Объявляет — bool bIsExcluded = false;
266   Объявляет — FAnsiString LoggerNameStr(LoggerName);
267   Объявляет — FAnsiString EventNameStr(EventName);
269   Перебор — for (const FNameFilterPattern& FilterPattern : ExcludeFilter.Patterns)
271     Если (LoggerNameStr.MatchesWildcard(FilterPattern.LoggerName) && EventNameStr.MatchesWildcard(FilterPattern.EventName))
274       Записывает в bIsExcluded значение true
275       Выходит из ближайшего цикла или switch — break;
279   Если (bIsExcluded)
281     Возвращает false
285 Возвращает true
```

<a id="sym-986157"></a>

## TraceServices::FTrimAnalyzer::OnNewEvent

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 290 · function

```
bool TraceServices::FTrimAnalyzer::OnNewEvent(uint16 RouteId,const FEventTypeInfo & TypeInfo)
```

AST · строки 290–426

```
292 Объявляет — const uint32 EventId = TypeInfo.GetId();
294 Объявляет — const ANSICHAR* LoggerName = TypeInfo.GetLoggerName();
295 Вызывает check(LoggerName != nullptr)
297 Объявляет — const ANSICHAR* EventName = TypeInfo.GetName();
298 Вызывает check(EventName != nullptr)
302 Объявляет — FEventInfo* EventInfo = EventInfos.Find(EventId);
305 Если (EventInfo)
307   Если (EventInfo->TypeInfo->GetId() != EventId)
309     Вызывает LogTraceTrimmerWarning("Event (%s.%s) with id %u is already declared with id %u!", LoggerName, EventName, EventId, EventInfo->TypeInfo->GetId())
312     Записывает в EventInfo значение nullptr
314   Иначе
316     Вызывает LogTraceTrimmerWarning("Event (%s.%s) is already declared!", LoggerName, EventName)
317     Возвращает true
322 Вызывает check(!EventInfo)
323 Записывает в EventInfo значение &EventInfos.Add(EventId, { &TypeInfo, InvalidWriterEventId, false })
325 Объявляет — const UE::Trace::FTraceWriterEventInfo* WriterEventInfo = TraceWriter.FindEvent(LoggerName, EventName);
326 Если (WriterEventInfo)
329   Записывает в EventInfo->WriterEventId значение WriterEventInfo->GetId()
333 Вызывает check(EventInfo)
334 Записывает в EventInfo->bIsFilteredOut значение !FilterByEventName(LoggerName, EventName)
338 Вызывает KnownEvents.OnNewEvent(TypeInfo)
343 Объявляет — static constexpr FAnsiStringView TraceLoggerName = "$Trace";
344 Объявляет — static constexpr FAnsiStringView TraceNewTraceEventName = "NewTrace";
345 Объявляет — static constexpr FAnsiStringView TraceThreadInfoEventName = "ThreadInfo";
348 Если (TraceLoggerName.Equals(LoggerName))
350   Если (TraceNewTraceEventName.Equals(EventName))
353     Записывает в TraceNewTraceEventId значение EventId
355   Иначе
355     Если (TraceThreadInfoEventName.Equals(EventName))
358       Записывает в TraceThreadInfoEventId значение EventId
362   Если (!WriterEventInfo)
364     Вызывает LogTraceTrimmerWarning("Unknown default event (%s.%s)!", LoggerName, EventName)
371 Если (EventInfo->bIsFilteredOut)
374   Возвращает true
380 Если (WriterEventInfo)
382   Вызывает LogTraceTrimmerMessage("Event %u (%s.%s) was already declared (writer id %u).", EventId, LoggerName, EventName, WriterEventInfo->GetId())
385 Иначе
387   Объявляет — const UE::Trace::ETraceWriterEventFlags WriterEventFlags = UE::Trace::FTraceWriter::ConvertEventFlags(TypeInfo.GetFlags());
388   Объявляет — auto& Builder = TraceWriter.DeclareEvent(LoggerName, EventName, WriterEventFlags);
389   Цикл — for (int FieldIndex = 0, FieldCount = TypeInfo.GetFieldCount(); FieldIndex < FieldCount; ++FieldIndex)
391     Объявляет — const FEventFieldInfo& FieldInfo = *(TypeInfo.GetFieldInfo(FieldIndex));
392     Объявляет — UE::Trace::ETraceWriterFieldType WriterFieldType = UE::Trace::FTraceWriter::ConvertFieldType(FieldInfo);
393     Если (!EnumHasAnyFlags(WriterFieldType, UE::Trace::ETraceWriterFieldType::ReferenceFlag | UE::Trace::ETraceWriterFieldType::DefinitionIdFlag))
396       Вызывает Builder.Field(FieldInfo.GetName(), WriterFieldType)
398     Иначе
398       Если (EnumHasAnyFlags(WriterFieldType, UE::Trace::ETraceWriterFieldType::ReferenceFlag))
401         Объявляет — const uint32 RefUid = FieldInfo.GetRefUid();
402         Объявляет — FEventInfo* RefEventInfo = EventInfos.Find(RefUid);
403         Объявляет — uint16 WriterRefUid;
404         Если (RefEventInfo && RefEventInfo->WriterEventId != InvalidEventId)
406           Записывает в WriterRefUid значение uint16(RefEventInfo->WriterEventId)
408         Иначе
410           Записывает в WriterRefUid значение 0
411           Вызывает LogTraceTrimmerWarning("Invalid RefUid (%u) for event (%s.%s) field \"%s\"!", RefUid, LoggerName, EventName, FieldInfo.GetName())
414         Вызывает Builder.ReferenceField(FieldInfo.GetName(), WriterFieldType, WriterRefUid)
416       Иначе
419         Вызывает Builder.DefinitionIdField(WriterFieldType)
422   Записывает в EventInfo->WriterEventId значение Builder.End()
425 Возвращает true
```

<a id="sym-986158"></a>

## TraceServices::FTrimAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 430 · function

```
bool TraceServices::FTrimAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 430–679

```
432 Объявляет — const FEventData& EventData = Context.EventData;
434 Объявляет — const uint32 CurrentThreadId = Context.ThreadInfo.GetId();
435 Объявляет — FTrimAnalyzer::FThreadInfo& CurrentThread = GetOrAddThread(CurrentThreadId);
437 Объявляет — const FEventTypeInfo& TypeInfo = EventData.GetTypeInfo();
439 Объявляет — const uint32 EventId = TypeInfo.GetId();
440 Вызывает check(EventId != InvalidEventId)
442 Объявляет — const ANSICHAR* LoggerName = TypeInfo.GetLoggerName();
443 Вызывает check(LoggerName != nullptr)
445 Объявляет — const ANSICHAR* EventName = TypeInfo.GetName();
446 Вызывает check(EventName != nullptr)
448 Операция — ++ReadEvents
452 Объявляет — bool bShouldWriteEvent = true;
454 Объявляет — FEventInfo* EventInfo = EventInfos.Find(EventId);
455 Если (!EventInfo)
457   Если (LoggerName[0] == 0)
459     Записывает в EventInfo значение &EmptyEventInfo
461   Иначе
463     Вызывает LogTraceTrimmerWarning("Event %u (%s.%s) is not registered!", EventId, LoggerName, EventName)
464     Объявляет — const bool bIsFilteredOut = !FilterByEventName(LoggerName, EventName);
465     Записывает в EventInfo значение &EventInfos.Add(EventId, { &TypeInfo, InvalidWriterEventId, bIsFilteredOut })
466     Записывает в bShouldWriteEvent значение false
469 Вызывает check(EventInfo)
473 Вызывает KnownEvents.OnEvent(EventId, Context)
479 Если (EventId == TraceNewTraceEventId)
482   Вызывает check(bIsTraceNewTraceEventDetected == false)
483   Записывает в bIsTraceNewTraceEventDetected значение true
485   Записывает в SessionCycleFrequency значение Context.EventData.GetValue<uint64>("CycleFrequency")
486   Записывает в SessionStartCycle значение Context.EventData.GetValue<uint64>("StartCycle")
487   Записывает в SessionStartTimeSinceEpoch значение Context.EventData.GetValue<double>("StartDateTime")
489   Записывает в SessionCurrentCycle значение SessionStartCycle
490   Записывает в SessionCurrentTime значение 0.0
492   Объявляет — auto TimeGetter = [this]() { return SessionCurrentCycle; };
493   Вызывает TraceWriter.SetCustomClock(SessionCycleFrequency, TimeGetter, SessionStartCycle, SessionStartTimeSinceEpoch)
494   Вызывает TraceWriter.WriteNewTraceEvent()
495   Записывает в bShouldWriteEvent значение false
497 Иначе
500   Вызывает check(bIsTraceNewTraceEventDetected == true)
504 Если (EventId == TraceThreadInfoEventId)
506   Объявляет — uint32 ThreadId = Context.EventData.GetValue<uint32>("ThreadId");
507   Объявляет — uint32 SystemId = Context.EventData.GetValue<uint32>("SystemId");
508   Объявляет — int32 SortHint = Context.EventData.GetValue<int32>("SortHint");
509   Объявляет — FAnsiStringView ThreadName;
510   Вызывает Context.EventData.GetString("Name", ThreadName)
512   Объявляет — const UE::Trace::FTraceWriterThreadInfo* ThreadInfo = TraceWriter.GetThreadInfo(ThreadId);
513   Если (ThreadInfo != nullptr)
515     Если (!ThreadName.Equals(ThreadInfo->GetName(), ESearchCase::CaseSensitive) || SystemId != ThreadInfo->GetSystemId() || SortHint != ThreadInfo->GetSortHint())
519       Вызывает LogTraceTrimmerWarning("Thread %u is already registered with different properties (previous Name=\"%s\", SystemId=%u, SortHint=%d; new Name=\"%s\", SystemId=%u, SortHint=%d)!", ThreadId, *ThreadInfo->GetName(), ThreadInfo->GetSystemId(), ThreadInfo->GetSortHint(), *FAnsiString(ThreadName), SystemId, SortHint)
524     Иначе
526       Вызывает LogTraceTrimmerMessage("Thread %u is already registered (Name=\"%s\", SystemId=%u, SortHint=%d).", ThreadId, *FAnsiString(ThreadName), SystemId, SortHint)
532   Иначе
534     Вызывает LogTraceTrimmerMessage("Registering thread %u (Name=\"%s\", SystemId=%u, SortHint=%d).", ThreadId, *FAnsiString(ThreadName), SystemId, SortHint)
538     Объявляет — constexpr bool bShouldWriteThreadInfo = false;
539     Вызывает TraceWriter.RegisterCustomThread(ThreadId, ThreadName, SystemId, SortHint, bShouldWriteThreadInfo)
548 Если (EventInfo->bIsFilteredOut)
551   Записывает в bShouldWriteEvent значение false
554 Если (bShouldWriteEvent && CurrentThreadId != 1 && (CurrentThread.CurrentTime < Parameters.StartTime || CurrentThread.CurrentTime > Parameters.EndTime))
560   Записывает в bShouldWriteEvent значение false
563 Если (bShouldWriteEvent)
565   Если (EventInfo->WriterEventId == InvalidWriterEventId)
567     Вызывает LogTraceTrimmerWarning("Event %u (%s.%s) is not declared!", EventId, LoggerName, EventName)
568     Записывает в bShouldWriteEvent значение false
574 Если (RouteId == 0)
576   Если (Style != EStyle::Normal)
578     Вызывает LogTraceTrimmerWarning("Event (%s.%s) is dispatched as normal event, but with Style=%u!", LoggerName, EventName, (uint32)Style)
581 Иначе
581   Если (RouteId == 1)
583     Если (Style == EStyle::EnterScope)
585       Если (bShouldWriteEvent)
587         Вызывает SetCurrentThread(CurrentThreadId)
589         Объявляет — uint64 Timestamp = Context.EventTime.GetTimestamp();
590         Если (Timestamp != 0)
592           Вызывает TraceWriter.WriteStampedEnterScopeEvent(SessionStartCycle + Timestamp)
594         Иначе
596           Вызывает TraceWriter.WriteEnterScopeEvent()
600     Иначе
600       Если (Style == EStyle::LeaveScope)
602         Если (bShouldWriteEvent)
604           Вызывает SetCurrentThread(CurrentThreadId)
606           Объявляет — uint64 Timestamp = Context.EventTime.GetTimestamp();
607           Если (Timestamp != 0)
609             Вызывает TraceWriter.WriteStampedLeaveScopeEvent(SessionStartCycle + Timestamp)
611           Иначе
613             Вызывает TraceWriter.WriteLeaveScopeEvent()
616           Записывает в bShouldWriteEvent значение false
619       Иначе
621         Вызывает LogTraceTrimmerWarning("Event (%s.%s) is dispatched as scoped event, but with Style=%u!", LoggerName, EventName, (uint32)Style)
624   Иначе
626     Вызывает LogTraceTrimmerWarning("Event (%s.%s) is dispatched on unknown route %u!", LoggerName, EventName, (uint32)RouteId)
632 Если (bShouldWriteEvent)
634   Вызывает SetCurrentThread(CurrentThreadId)
636   Вызывает check(EventInfo)
637   Вызывает check(EventInfo->WriterEventId != InvalidWriterEventId)
638   Объявляет — UE::Trace::FTraceWriterEventBuilder& EventBuilder = TraceWriter.WriteEvent(EventInfo->WriterEventId);
640   Объявляет — const uint32 FieldCount = TypeInfo.GetFieldCount();
641   Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
643     Объявляет — const FEventFieldInfo& FieldInfo = *(TypeInfo.GetFieldInfo(FieldIndex));
644     Если (FieldInfo.IsArray())
646       Вызывает WriteArrayField(FieldIndex, FieldInfo, EventData, EventBuilder)
648     Иначе
650       Вызывает WriteScalarField(FieldIndex, FieldInfo, EventData, EventBuilder)
654   Вызывает EventBuilder.End()
655   Операция — ++WrittenEvents
660 Объявляет — bool bShouldStopAnalysis = false;
662 Если (TypeInfo.IsSync())
664   Записывает в bShouldStopAnalysis значение UpdateThreadsOnSyncEvent(CurrentThread)
669 Объявляет — const uint64 CurrentTimestamp = FPlatformTime::Cycles64();
670 Если (CurrentTimestamp - LastProgressMessageTimestamp > ProgressMessageInterval)
672   Записывает в LastProgressMessageTimestamp значение CurrentTimestamp
673   Объявляет — const double TT = double(LastProgressMessageTimestamp - AnalysisBeginTimestamp) * FPlatformTime::GetSecondsPerCycle();
674   Вызывает LogTraceTrimmerMessage("Trimming...   R: %-6s W: %-6s S: %.0fs   T: %.0fs", *FormatEventCount(ReadEvents), *FormatEventCount(WrittenEvents), SessionCurrentTime, TT)
678 Возвращает !bShouldStopAnalysis
```

<a id="sym-986159"></a>

## TraceServices::FTrimAnalyzer::OnEvent::__anon65daec410302

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 492 · function

```
TraceServices::FTrimAnalyzer::OnEvent::__anon65daec410302()
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — [this]
492 Возвращает SessionCurrentCycle
```

<a id="sym-986160"></a>

## TraceServices::FTrimAnalyzer::WriteArrayField

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 683 · function

```
void TraceServices::FTrimAnalyzer::WriteArrayField(uint32 FieldIndex,const UE::Trace::IAnalyzer::FEventFieldInfo & FieldInfo,const UE::Trace::IAnalyzer::FEventData & EventData,UE::Trace::FTraceWriterEventBuilder & EventBuilder)
```

AST · строки 683–813

```
689 Выбор ветви — switch (FieldInfo.GetType())
691   Ветка FEventFieldInfo::EType::Integer
693     Если (FieldInfo.IsSigned())
695       Выбор ветви — switch (FieldInfo.GetTypeSize())
697         Ветка 1
699           Объявляет — const TArrayReader<int8>& Reader = EventData.GetArray<int8>(FieldInfo.GetName());
700           Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<int8>(Reader.GetData(), Reader.Num()))
701           Выходит из ближайшего цикла или switch — break;
703         Ветка 2
705           Объявляет — const TArrayReader<int16>& Reader = EventData.GetArray<int16>(FieldInfo.GetName());
706           Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<int16>(Reader.GetData(), Reader.Num()))
707           Выходит из ближайшего цикла или switch — break;
709         Ветка 4
711           Объявляет — const TArrayReader<int32>& Reader = EventData.GetArray<int32>(FieldInfo.GetName());
712           Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<int32>(Reader.GetData(), Reader.Num()))
713           Выходит из ближайшего цикла или switch — break;
715         Ветка 8
717           Объявляет — const TArrayReader<int64>& Reader = EventData.GetArray<int64>(FieldInfo.GetName());
718           Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<int64>(Reader.GetData(), Reader.Num()))
719           Выходит из ближайшего цикла или switch — break;
721         Ветка default
724           Вызывает LogTraceTrimmerWarning("Invalid array field type: unsupported signed integer size (%u)!", uint32(FieldInfo.GetTypeSize()))
728     Иначе
730       Выбор ветви — switch (FieldInfo.GetTypeSize())
732         Ветка 1
734           Объявляет — const TArrayReader<uint8>& Reader = EventData.GetArray<uint8>(FieldInfo.GetName());
735           Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<uint8>(Reader.GetData(), Reader.Num()))
736           Выходит из ближайшего цикла или switch — break;
738         Ветка 2
740           Объявляет — const TArrayReader<uint16>& Reader = EventData.GetArray<uint16>(FieldInfo.GetName());
741           Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<uint16>(Reader.GetData(), Reader.Num()))
742           Выходит из ближайшего цикла или switch — break;
744         Ветка 4
746           Объявляет — const TArrayReader<uint32>& Reader = EventData.GetArray<uint32>(FieldInfo.GetName());
747           Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<uint32>(Reader.GetData(), Reader.Num()))
748           Выходит из ближайшего цикла или switch — break;
750         Ветка 8
752           Объявляет — const TArrayReader<uint64>& Reader = EventData.GetArray<uint64>(FieldInfo.GetName());
753           Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<uint64>(Reader.GetData(), Reader.Num()))
754           Выходит из ближайшего цикла или switch — break;
756         Ветка default
759           Вызывает LogTraceTrimmerWarning("Invalid array field type: unsupported unsigned integer size (%u)!", uint32(FieldInfo.GetTypeSize()))
763     Выходит из ближайшего цикла или switch — break;
766   Ветка FEventFieldInfo::EType::Float
768     Выбор ветви — switch (FieldInfo.GetTypeSize())
770       Ветка 4
772         Объявляет — const TArrayReader<float>& Reader = EventData.GetArray<float>(FieldInfo.GetName());
773         Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<float>(Reader.GetData(), Reader.Num()))
774         Выходит из ближайшего цикла или switch — break;
776       Ветка 8
778         Объявляет — const TArrayReader<double>& Reader = EventData.GetArray<double>(FieldInfo.GetName());
779         Вызывает EventBuilder.Field(FieldIndex, TConstArrayView<double>(Reader.GetData(), Reader.Num()))
780         Выходит из ближайшего цикла или switch — break;
782       Ветка default
785         Вызывает LogTraceTrimmerWarning("Invalid array field type: unsupported float size (%u)!", uint32(FieldInfo.GetTypeSize()))
788     Выходит из ближайшего цикла или switch — break;
791   Ветка FEventFieldInfo::EType::AnsiString
793     Объявляет — FAnsiStringView Value;
794     Вызывает EventData.GetString(FieldInfo.GetName(), Value)
795     Вызывает EventBuilder.Field(FieldIndex, Value)
796     Выходит из ближайшего цикла или switch — break;
799   Ветка FEventFieldInfo::EType::WideString
801     Объявляет — FWideStringView Value;
802     Вызывает EventData.GetString(FieldInfo.GetName(), Value)
803     Вызывает EventBuilder.Field(FieldIndex, Value)
804     Выходит из ближайшего цикла или switch — break;
807   Ветка default
810     Вызывает LogTraceTrimmerWarning("Invalid array field type (%u)!", uint32(FieldInfo.GetType()))
```

<a id="sym-986161"></a>

## TraceServices::FTrimAnalyzer::WriteScalarField

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 817 · function

```
void TraceServices::FTrimAnalyzer::WriteScalarField(uint32 FieldIndex,const UE::Trace::IAnalyzer::FEventFieldInfo & FieldInfo,const UE::Trace::IAnalyzer::FEventData & EventData,UE::Trace::FTraceWriterEventBuilder & EventBuilder)
```

AST · строки 817–963

```
823 Выбор ветви — switch (FieldInfo.GetType())
825   Ветка FEventFieldInfo::EType::Integer
827     Если (FieldInfo.IsSigned())
829       Выбор ветви — switch (FieldInfo.GetTypeSize())
831         Ветка 1
833           Объявляет — const int8 Value = EventData.GetValue<int8>(FieldInfo.GetName());
834           Вызывает EventBuilder.Field(FieldIndex, Value)
835           Выходит из ближайшего цикла или switch — break;
837         Ветка 2
839           Объявляет — const int16 Value = EventData.GetValue<int16>(FieldInfo.GetName());
840           Вызывает EventBuilder.Field(FieldIndex, Value)
841           Выходит из ближайшего цикла или switch — break;
843         Ветка 4
845           Объявляет — const int32 Value = EventData.GetValue<int32>(FieldInfo.GetName());
846           Вызывает EventBuilder.Field(FieldIndex, Value)
847           Выходит из ближайшего цикла или switch — break;
849         Ветка 8
851           Объявляет — const int64 Value = EventData.GetValue<int64>(FieldInfo.GetName());
852           Вызывает EventBuilder.Field(FieldIndex, Value)
853           Выходит из ближайшего цикла или switch — break;
855         Ветка default
858           Вызывает LogTraceTrimmerWarning("Invalid scalar field type: unsupported signed integer size (%u)!", uint32(FieldInfo.GetTypeSize()))
862     Иначе
864       Выбор ветви — switch (FieldInfo.GetTypeSize())
866         Ветка 1
868           Объявляет — const uint8 Value = EventData.GetValue<uint8>(FieldInfo.GetName());
869           Вызывает EventBuilder.Field(FieldIndex, Value)
870           Выходит из ближайшего цикла или switch — break;
872         Ветка 2
874           Объявляет — const uint16 Value = EventData.GetValue<uint16>(FieldInfo.GetName());
875           Вызывает EventBuilder.Field(FieldIndex, Value)
876           Выходит из ближайшего цикла или switch — break;
878         Ветка 4
880           Объявляет — const uint32 Value = EventData.GetValue<uint32>(FieldInfo.GetName());
881           Вызывает EventBuilder.Field(FieldIndex, Value)
882           Выходит из ближайшего цикла или switch — break;
884         Ветка 8
886           Объявляет — const uint64 Value = EventData.GetValue<uint64>(FieldInfo.GetName());
887           Вызывает EventBuilder.Field(FieldIndex, Value)
888           Выходит из ближайшего цикла или switch — break;
890         Ветка default
893           Вызывает LogTraceTrimmerWarning("Invalid scalar field type: unsupported unsigned integer size (%u)!", uint32(FieldInfo.GetTypeSize()))
897     Выходит из ближайшего цикла или switch — break;
900   Ветка FEventFieldInfo::EType::Float
902     Выбор ветви — switch (FieldInfo.GetTypeSize())
904       Ветка 4
906         Объявляет — const float Value = EventData.GetValue<float>(FieldInfo.GetName());
907         Вызывает EventBuilder.Field(FieldIndex, Value)
908         Выходит из ближайшего цикла или switch — break;
910       Ветка 8
912         Объявляет — const double Value = EventData.GetValue<double>(FieldInfo.GetName());
913         Вызывает EventBuilder.Field(FieldIndex, Value)
914         Выходит из ближайшего цикла или switch — break;
916       Ветка default
919         Вызывает LogTraceTrimmerWarning("Invalid scalar field type: unsupported float size (%u)!", uint32(FieldInfo.GetTypeSize()))
922     Выходит из ближайшего цикла или switch — break;
925   Ветка FEventFieldInfo::EType::Reference8
927     Вызывает check(FieldInfo.GetSize() == 1)
928     Объявляет — UE::Trace::FEventRef8 RefValue = EventData.GetReferenceValue<uint8>(FieldIndex);
929     Вызывает EventBuilder.Field(FieldIndex, RefValue)
930     Выходит из ближайшего цикла или switch — break;
933   Ветка FEventFieldInfo::EType::Reference16
935     Вызывает check(FieldInfo.GetSize() == 2)
936     Объявляет — UE::Trace::FEventRef16 RefValue = EventData.GetReferenceValue<uint16>(FieldIndex);
937     Вызывает EventBuilder.Field(FieldIndex, RefValue)
938     Выходит из ближайшего цикла или switch — break;
941   Ветка FEventFieldInfo::EType::Reference32
943     Вызывает check(FieldInfo.GetSize() == 4)
944     Объявляет — UE::Trace::FEventRef32 RefValue = EventData.GetReferenceValue<uint32>(FieldIndex);
945     Вызывает EventBuilder.Field(FieldIndex, RefValue)
946     Выходит из ближайшего цикла или switch — break;
949   Ветка FEventFieldInfo::EType::Reference64
951     Вызывает check(FieldInfo.GetSize() == 8)
952     Объявляет — UE::Trace::FEventRef64 RefValue = EventData.GetReferenceValue<uint64>(FieldIndex);
953     Вызывает EventBuilder.Field(FieldIndex, RefValue)
954     Выходит из ближайшего цикла или switch — break;
957   Ветка default
960     Вызывает LogTraceTrimmerWarning("Invalid scalar field type (%u)!", uint32(FieldInfo.GetType()))
```

<a id="sym-986162"></a>

## TraceServices::FTrimAnalyzer::SetCurrentThread

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 967 · function

```
void TraceServices::FTrimAnalyzer::SetCurrentThread(uint32 ThreadId)
```

AST · строки 967–977

```
969 Объявляет — const UE::Trace::FTraceWriterThreadInfo* ThreadInfo = TraceWriter.GetThreadInfo(ThreadId);
970 Если (!ThreadInfo)
972   Вызывает LogTraceTrimmerMessage("Registering thread %u (unknown).", ThreadId)
973   Объявляет — constexpr bool bShouldWriteThreadInfo = false;
974   Вызывает TraceWriter.RegisterCustomThread(ThreadId, FAnsiStringView("Unknown"), 0, 0, bShouldWriteThreadInfo)
976 Вызывает TraceWriter.SetCurrentThread(ThreadId)
```

<a id="sym-986163"></a>

## TraceServices::FTrimAnalyzer::GetOrAddThread

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 981 · function

```
FTrimAnalyzer::FThreadInfo & TraceServices::FTrimAnalyzer::GetOrAddThread(uint32 ThreadId)
```

Границы Ctags · строки 981–1027

```
983 Ветка препроцессора — #if TRIMMER_USE_THREAD_TABLE
985   Если (ThreadId < uint32(ThreadTable.Num()))
987     Объявляет — FThreadInfo* Thread = ThreadTable[ThreadId];
988     Если (Thread)
990       Возвращает *Thread
996 Объявляет — FThreadInfo** FoundThread = ThreadMap.Find(ThreadId);
997 Если (FoundThread)
999   Возвращает **FoundThread
1003 Объявляет — FThreadInfo* Thread = new FThreadInfo();
1004 Записывает в Thread->Id значение ThreadId
1007 Вызывает ThreadMap.Add(ThreadId, Thread)
1009 Ветка препроцессора — #if TRIMMER_USE_THREAD_TABLE
1011   Если (ThreadId < ThreadTableMaxSize)
1013     Если (ThreadId >= uint32(ThreadTable.Num()))
1015       Вызывает ThreadTable.AddDefaulted(int32(ThreadId) - ThreadTable.Num() + 1)
1017     Записывает в ThreadTable[ThreadId] значение Thread
1022 Записывает в Thread->SortIndex значение SortedThreads.Num()
1023 Вызывает SortedThreads.Add(Thread)
1024 Вызывает SortThreads(Thread->SortIndex)
1026 Возвращает *Thread
```

<a id="sym-986164"></a>

## TraceServices::FTrimAnalyzer::SortThreads

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1031 · function

```
void TraceServices::FTrimAnalyzer::SortThreads(int32 ThreadIndex)
```

AST · строки 1031–1056

```
1033 Объявляет — const uint64 Cycle = SortedThreads[ThreadIndex]->CurrentCycle;
1035 Объявляет — int32 NextIndex = ThreadIndex + 1;
1036 Цикл с условием — while (NextIndex < SortedThreads.Num() && Cycle > SortedThreads[NextIndex]->CurrentCycle)
1039   Объявляет — FThreadInfo* T = SortedThreads[ThreadIndex];
1040   Записывает в SortedThreads[ThreadIndex] значение SortedThreads[NextIndex]
1041   Записывает в SortedThreads[NextIndex] значение T
1042   Записывает в T->SortIndex значение NextIndex++
1043   Записывает в SortedThreads[ThreadIndex]->SortIndex значение ThreadIndex++
1046 Объявляет — int32 PrevIndex = ThreadIndex - 1;
1047 Цикл с условием — while (PrevIndex >= 0 && Cycle < SortedThreads[PrevIndex]->CurrentCycle)
1050   Объявляет — FThreadInfo* T = SortedThreads[ThreadIndex];
1051   Записывает в SortedThreads[ThreadIndex] значение SortedThreads[PrevIndex]
1052   Записывает в SortedThreads[PrevIndex] значение T
1053   Записывает в T->SortIndex значение PrevIndex--
1054   Записывает в SortedThreads[ThreadIndex]->SortIndex значение ThreadIndex--
```

<a id="sym-986165"></a>

## TraceServices::FTrimAnalyzer::UpdateThreadsOnSyncEvent

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1060 · function

```
bool TraceServices::FTrimAnalyzer::UpdateThreadsOnSyncEvent(FThreadInfo & CurrentThread)
```

AST · строки 1060–1082

```
1064 Вызывает check(SortedThreads.Num() > 0)
1067 Перебор — for (auto Thread : SortedThreads)
1069   Если (Thread->CurrentCycle < CurrentThread.CurrentCycle)
1071     Записывает в Thread->CurrentCycle значение CurrentThread.CurrentCycle
1072     Записывает в Thread->CurrentTime значение CurrentThread.CurrentTime
1074   Иначе
1076     Выходит из ближайшего цикла или switch — break;
1081 Возвращает (SortedThreads[0]->CurrentTime > Parameters.EndTime)
```

<a id="sym-986166"></a>

## TraceServices::FTrimAnalyzer::UpdateThreadTime

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1086 · function

```
void TraceServices::FTrimAnalyzer::UpdateThreadTime(FThreadInfo & Thread,const FOnEventContext & Context,uint64 Cycle)
```

AST · строки 1086–1103

```
1088 Если (Cycle > Thread.CurrentCycle)
1090   Объявляет — const double Time = Context.EventTime.AsSeconds(Cycle);
1092   Записывает в Thread.CurrentCycle значение Cycle
1093   Записывает в Thread.CurrentTime значение Time
1095   Вызывает SortThreads(Thread.SortIndex)
1097   Если (Cycle > SessionCurrentCycle)
1099     Записывает в SessionCurrentCycle значение Cycle
1100     Записывает в SessionCurrentTime значение Time
```

<a id="sym-986167"></a>

## TraceServices::TrimAsync

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1109 · function

```
TUniquePtr<ITrimAnalysisProcessor> TraceServices::TrimAsync(FTrimParameters & Parameters,UE::Trace::IInDataStream & InputDataStream,UE::Trace::IOutDataStream & OutputDataStream)
```

AST · строки 1109–1139

```
1111 Операция — class FTrimAnalysisProcessor final : public ITrimAnalysisProcessor { public: FTrimAnalysisProcessor(FTrimParameters& Parameters, UE::Trace::IInDataStream& InputDataStream, UE::Trace::IOutDataStream& OutputDataStream) : TraceWriter(OutputDataStream) , TrimAnalyzer(Parameters, TraceWriter) { Context.AddAnalyzer(TrimAnalyzer); Processor = Context.Process(InputDataStream); } virtual ~FTrimAnalysisProcessor() { } virtual bool IsActive() const override { return Processor.IsActive(); } virtual void Stop() override { Processor.Stop(); } virtual void Wait() override { Processor.Wait(); } virtual void Pause(bool bState) override { Processor.Pause(bState); } private: UE::Trace::FTraceWriter TraceWriter; FTrimAnalyzer TrimAnalyzer; UE::Trace::FAnalysisContext Context; UE::Trace::FAnalysisProcessor Processor; }
1138 Возвращает MakeUnique<FTrimAnalysisProcessor>(Parameters, InputDataStream, OutputDataStream)
```

<a id="sym-986168"></a>

## TraceServices::TrimAsync::FTrimAnalysisProcessor::FTrimAnalysisProcessor

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1114 · function

```
TraceServices::TrimAsync::FTrimAnalysisProcessor::FTrimAnalysisProcessor(FTrimParameters & Parameters,UE::Trace::IInDataStream & InputDataStream,UE::Trace::IOutDataStream & OutputDataStream)
```

AST · строки 1114–1120

```
1115 Инициализирует — : TraceWriter(OutputDataStream) , TrimAnalyzer(Parameters, TraceWriter)
1118 Вызывает Context.AddAnalyzer(TrimAnalyzer)
1119 Записывает в Processor значение Context.Process(InputDataStream)
```

<a id="sym-986169"></a>

## TraceServices::TrimAsync::FTrimAnalysisProcessor::~FTrimAnalysisProcessor

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1122 · function

```
TraceServices::TrimAsync::FTrimAnalysisProcessor::~FTrimAnalysisProcessor()
```

AST · строки 1122–1124

```
1123 Пустое тело функции.
```

<a id="sym-986170"></a>

## TraceServices::TrimAsync::FTrimAnalysisProcessor::IsActive

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1126 · function

```
bool TraceServices::TrimAsync::FTrimAnalysisProcessor::IsActive() const
```

Возвращает результат Processor.IsActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1126

```
1126 Возвращает Processor.IsActive()
```

<a id="sym-986171"></a>

## TraceServices::TrimAsync::FTrimAnalysisProcessor::Stop

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1127 · function

```
void TraceServices::TrimAsync::FTrimAnalysisProcessor::Stop()
```

Передаёт управление Processor.Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1127–1127

```
1127 Вызывает Processor.Stop()
```

<a id="sym-986172"></a>

## TraceServices::TrimAsync::FTrimAnalysisProcessor::Wait

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1128 · function

```
void TraceServices::TrimAsync::FTrimAnalysisProcessor::Wait()
```

Передаёт управление Processor.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1128–1128

```
1128 Вызывает Processor.Wait()
```

<a id="sym-986173"></a>

## TraceServices::TrimAsync::FTrimAnalysisProcessor::Pause

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1129 · function

```
void TraceServices::TrimAsync::FTrimAnalysisProcessor::Pause(bool bState)
```

Передаёт управление Processor.Pause с аргументами bState. Сам вызов записан как отдельная инструкция.

AST · строки 1129–1129

```
1129 Вызывает Processor.Pause(bState)
```

<a id="sym-986174"></a>

## TraceServices::Trim

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.cpp, строка 1145 · function

```
int32 TraceServices::Trim(FTrimParameters & Parameters,UE::Trace::IInDataStream & InputDataStream,UE::Trace::IOutDataStream & OutputDataStream)
```

AST · строки 1145–1153

```
1147 Объявляет — UE::Trace::FTraceWriter TraceWriter(OutputDataStream);
1148 Объявляет — FTrimAnalyzer TrimAnalyzer(Parameters, TraceWriter);
1149 Объявляет — UE::Trace::FAnalysisContext Context;
1150 Вызывает Context.AddAnalyzer(TrimAnalyzer)
1151 Вызывает Context.Process(InputDataStream).Wait()
1152 Возвращает (int32)TrimAnalyzer.GetNumErrors()
```

<a id="sym-986175"></a>

## TraceServices::FTrimAnalyzer::FNameFilter::IsEmpty

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 47 · function

```
bool TraceServices::FTrimAnalyzer::FNameFilter::IsEmpty() const
```

Возвращает результат Patterns.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает Patterns.IsEmpty()
```

<a id="sym-986176"></a>

## TraceServices::FTrimAnalyzer::FTrimAnalyzer

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 61 · prototype

```
TraceServices::FTrimAnalyzer::FTrimAnalyzer(FTrimParameters & InParameters,UE::Trace::FTraceWriter & InTraceWriter)
```

[Разбор связанной реализации](symbols-0987.md#sym-986146)

<a id="sym-986177"></a>

## TraceServices::FTrimAnalyzer::~FTrimAnalyzer

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 62 · prototype

```
TraceServices::FTrimAnalyzer::~FTrimAnalyzer()
```

[Разбор связанной реализации](symbols-0987.md#sym-986148)

<a id="sym-986178"></a>

## TraceServices::FTrimAnalyzer::GetNumErrors

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 64 · function

```
uint32 TraceServices::FTrimAnalyzer::GetNumErrors() const
```

AST · строки 64–64

```
64 Возвращает NumErrors
```

<a id="sym-986179"></a>

## TraceServices::FTrimAnalyzer::GetNumWarnings

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 65 · function

```
uint32 TraceServices::FTrimAnalyzer::GetNumWarnings() const
```

AST · строки 65–65

```
65 Возвращает NumWarnings
```

<a id="sym-986180"></a>

## TraceServices::FTrimAnalyzer::InitNameFilter

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 68 · prototype

```
void TraceServices::FTrimAnalyzer::InitNameFilter(const FAnsiString & InFilter,FNameFilter & OutNameFilter)
```

[Разбор связанной реализации](symbols-0987.md#sym-986149)

<a id="sym-986181"></a>

## TraceServices::FTrimAnalyzer::FilterByEventName

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 69 · prototype

```
bool TraceServices::FTrimAnalyzer::FilterByEventName(const ANSICHAR * LoggerName,const ANSICHAR * EventName)
```

[Разбор связанной реализации](symbols-0987.md#sym-986156)

<a id="sym-986182"></a>

## TraceServices::FTrimAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 71 · prototype

```
void TraceServices::FTrimAnalyzer::OnAnalysisBegin(const UE::Trace::IAnalyzer::FOnAnalysisContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-986183"></a>

## TraceServices::FTrimAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 72 · prototype

```
void TraceServices::FTrimAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0987.md#sym-986154)

<a id="sym-986184"></a>

## TraceServices::FTrimAnalyzer::OnVersion

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 73 · prototype

```
void TraceServices::FTrimAnalyzer::OnVersion(uint32 InTransportVersion,uint32 InProtocolVersion)
```

[Разбор связанной реализации](symbols-0987.md#sym-986155)

<a id="sym-986185"></a>

## TraceServices::FTrimAnalyzer::OnNewEvent

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 74 · prototype

```
bool TraceServices::FTrimAnalyzer::OnNewEvent(uint16 RouteId,const FEventTypeInfo & TypeInfo)
```

[Разбор связанной реализации](symbols-0987.md#sym-986157)

<a id="sym-986186"></a>

## TraceServices::FTrimAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 75 · prototype

```
bool TraceServices::FTrimAnalyzer::OnEvent(uint16 RouteId,EStyle,const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-986187"></a>

## TraceServices::FTrimAnalyzer::WriteArrayField

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 77 · prototype

```
void TraceServices::FTrimAnalyzer::WriteArrayField(uint32 FieldIndex,const UE::Trace::IAnalyzer::FEventFieldInfo & FieldInfo,const UE::Trace::IAnalyzer::FEventData & EventData,UE::Trace::FTraceWriterEventBuilder & EventBuilder)
```

[Разбор связанной реализации](symbols-0987.md#sym-986160)

<a id="sym-986188"></a>

## TraceServices::FTrimAnalyzer::WriteScalarField

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 78 · prototype

```
void TraceServices::FTrimAnalyzer::WriteScalarField(uint32 FieldIndex,const UE::Trace::IAnalyzer::FEventFieldInfo & FieldInfo,const UE::Trace::IAnalyzer::FEventData & EventData,UE::Trace::FTraceWriterEventBuilder & EventBuilder)
```

[Разбор связанной реализации](symbols-0987.md#sym-986161)

<a id="sym-986189"></a>

## TraceServices::FTrimAnalyzer::GetOrAddThread

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 80 · prototype

```
FThreadInfo & TraceServices::FTrimAnalyzer::GetOrAddThread(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986163)

<a id="sym-986190"></a>

## TraceServices::FTrimAnalyzer::SortThreads

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 81 · prototype

```
void TraceServices::FTrimAnalyzer::SortThreads(int32 ThreadIndex)
```

[Разбор связанной реализации](symbols-0987.md#sym-986164)

<a id="sym-986191"></a>

## TraceServices::FTrimAnalyzer::UpdateThreadsOnSyncEvent

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 82 · prototype

```
bool TraceServices::FTrimAnalyzer::UpdateThreadsOnSyncEvent(FThreadInfo & CurrentThread)
```

[Разбор связанной реализации](symbols-0987.md#sym-986165)

<a id="sym-986192"></a>

## TraceServices::FTrimAnalyzer::SetCurrentThread

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 83 · prototype

```
void TraceServices::FTrimAnalyzer::SetCurrentThread(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986162)

<a id="sym-986193"></a>

## TraceServices::FTrimAnalyzer::UpdateThreadTime

Source/Developer/TraceServices/Private/Analyzers/TrimAnalyzer.h, строка 84 · prototype

```
void TraceServices::FTrimAnalyzer::UpdateThreadTime(FThreadInfo & Thread,const UE::Trace::IAnalyzer::FOnEventContext & Context,uint64 Cycle)
```

Реализация для этой записи пока не установлена.

<a id="sym-986194"></a>

## TraceServices::FVerseAnalyzer::FVerseAnalyzer

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.cpp, строка 18 · function

```
TraceServices::FVerseAnalyzer::FVerseAnalyzer(IAnalysisSession & InSession,FTimingProfilerProvider & InTimingProfilerProvider)
```

AST · строки 18–22

```
19 Инициализирует — : Session(InSession) , TimingProfilerProvider(InTimingProfilerProvider)
21 Пустое тело функции.
```

<a id="sym-986195"></a>

## TraceServices::FVerseAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.cpp, строка 24 · function

```
void TraceServices::FVerseAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 24–36

```
26 Объявляет — auto& Builder = Context.InterfaceBuilder;
29 Вызывает Builder.RouteEvent(RouteId_DeclareString, "VerseVMSampler", "StringEvent")
30 Вызывает Builder.RouteEvent(RouteId_BytecodeSample, "VerseVMSampler", "SampleEvent")
31 Вызывает Builder.RouteEvent(RouteId_NativeSample, "VerseVMSampler", "NativeSampleEvent")
33 Вызывает Builder.RouteEvent(RouteId_DeclareString, "Verse", "DeclareString")
34 Вызывает Builder.RouteEvent(RouteId_BytecodeSample, "Verse", "BytecodeSample")
35 Вызывает Builder.RouteEvent(RouteId_NativeSample, "Verse", "NativeSample")
```

<a id="sym-986196"></a>

## TraceServices::FVerseAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.cpp, строка 38 · function

```
void TraceServices::FVerseAnalyzer::OnAnalysisEnd()
```

AST · строки 38–61

```
40 Если (NumSamples > 0)
42   Объявляет — FAnalysisSessionEditScope _(Session);
43   Объявляет — IEditableTimeline<FTimingProfilerEvent>* Timeline = TimingProfilerProvider.GetVerseEditableTimeline();
44   Объявляет — const double EndTime = LastSampleTime + MaxSampleDuration / 2.0;
45   Если (Timeline)
47     Объявляет — const int32 LastSampleStackSize = LastSampleStack.Num();
48     Цикл — for (int32 StackIndex = 0; StackIndex < LastSampleStackSize; ++StackIndex)
50       Вызывает Timeline->AppendEndEvent(EndTime)
53     Вызывает Timeline->AppendEndEvent(EndTime)
55   Вызывает Session.UpdateDurationSeconds(EndTime)
56   Вызывает LastSampleStack.Reset()
58 Вызывает Timers.Reset()
60 Вызывает UE_LOGF(LogTraceServices, Log, "[Verse] Analysis completed (%u timers, %u samples; max stack size = %d).", NumVerseTimers, NumSamples, MaxStackSize)
```

<a id="sym-986197"></a>

## TraceServices::FVerseAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.cpp, строка 63 · function

```
bool TraceServices::FVerseAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 63–243

```
65 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FVerseAnalyzer"))
67 Выбор ветви — switch (RouteId)
69   Ветка RouteId_DeclareString
71     Объявляет — const auto& EventData = Context.EventData;
72     Объявляет — const uint32 Id = EventData.GetValue<uint32>("Id");
73     Объявляет — FString Name;
74     Вызывает EventData.GetString("Name", Name)
76     Вызывает UE_LOGF(LogTraceServices, VeryVerbose, "[Verse] DeclareString Id=0x%X Name=\"%ls\"", Id, *Name)
78     Объявляет — uint32 TimerId = 0;
79     Объявляет — uint32* FoundTimerId = Timers.Find(Id);
80     Если (FoundTimerId)
82       Записывает в TimerId значение *FoundTimerId
83       Вызывает UE_LOGF(LogTraceServices, Warning, "[Verse] Duplicated timer Id=0x%X Name=\"%ls\" --> TimerId=%u", Id, *Name, TimerId)
85     Иначе
88       Объявляет — FAnalysisSessionEditScope _(Session);
89       Записывает в TimerId значение TimingProfilerProvider.AddTimer(ETimingProfilerTimerType::VerseSampling, Name)
90       Операция — ++NumVerseTimers
92       Вызывает Timers.Add(Id, TimerId)
94     Выходит из ближайшего цикла или switch — break;
96   Ветка RouteId_BytecodeSample
97   Ветка RouteId_NativeSample
99     Объявляет — const auto& EventData = Context.EventData;
100     Объявляет — uint64 Cycles = EventData.GetValue<uint64>("Cycles");
101     Объявляет — double Time = Cycles != 0 ? Context.EventTime.AsSeconds(Cycles) : LastSampleTime + MaxSampleDuration / 2;
102     Объявляет — TArrayView<const uint32> CallstackData = EventData.GetArrayView<uint32>("Callstack");
104     Объявляет — TArray<uint32> Callstack;
105     Вызывает Callstack.Reserve(CallstackData.Num())
106     Цикл — for (int32 StackIndex = CallstackData.Num() - 1; StackIndex >= 0; --StackIndex)
108       Вызывает Callstack.Add(CallstackData[StackIndex])
112     Объявляет — const int32 Offset = EventData.GetValue<int32>("BytecodeOffset", 0);
113     Объявляет — const int32 Line = EventData.GetValue<int32>("Line", 0);
115     Объявляет — const int32 LastSampleStackSize = LastSampleStack.Num();
116     Объявляет — const int32 NewSampleStackSize = Callstack.Num();
118     Если (NewSampleStackSize > MaxStackSize)
120       Записывает в MaxStackSize значение NewSampleStackSize
122     Объявляет — const bool bStackSizeWarning = (NewSampleStackSize >= 256);
124     Если (RouteId == RouteId_BytecodeSample)
126       Если (bStackSizeWarning)
128         Вызывает UE_LOGF(LogTraceServices, Warning, "[Verse] BytecodeSample Time=%f [%d callstack frames] BytecodeOffset=%d Line=%d", Time, NewSampleStackSize, Offset, Line)
130       Иначе
132         Вызывает UE_LOGF(LogTraceServices, VeryVerbose, "[Verse] BytecodeSample Time=%f [%d callstack frames] BytecodeOffset=%d Line=%d", Time, NewSampleStackSize, Offset, Line)
135     Иначе
137       Если (bStackSizeWarning)
139         Вызывает UE_LOGF(LogTraceServices, Warning, "[Verse] NativeSample Time=%f [%d callstack frames]", Time, NewSampleStackSize)
141       Иначе
143         Вызывает UE_LOGF(LogTraceServices, VeryVerbose, "[Verse] NativeSample Time=%f [%d callstack frames]", Time, NewSampleStackSize)
148     Если (!ensure(Time >= LastSampleTime))
150       Вызывает UE_LOGF(LogTraceServices, Warning, "[Verse] Time should increase monotonically (Time=%f < %f)!", Time, LastSampleTime)
151       Записывает в Time значение LastSampleTime
154     Объявляет — const double LastSampleEndTime = LastSampleTime + MaxSampleDuration / 2;
155     Объявляет — const double CurrentSampleStartTime = FMath::Max(0.0, Time - MaxSampleDuration / 2);
157     Объявляет — constexpr double Tolerance = 0.5;
159     Объявляет — int32 StartNewStackIndex = 0;
160     Если (CurrentSampleStartTime - MaxSampleDuration * Tolerance <= LastSampleEndTime)
162       Цикл — for (int32 StackIndex = 0; StackIndex < LastSampleStackSize; ++StackIndex)
164         Если ((StackIndex >= NewSampleStackSize) || (Callstack[StackIndex] != LastSampleStack[StackIndex]))
167           Выходит из ближайшего цикла или switch — break;
169         Записывает в StartNewStackIndex значение StackIndex + 1
174     Объявляет — FAnalysisSessionEditScope _(Session);
175     Объявляет — IEditableTimeline<FTimingProfilerEvent>* Timeline = TimingProfilerProvider.GetVerseEditableTimeline();
176     Если (Timeline)
178       Объявляет — const double MidTime = (LastSampleTime + Time) / 2.0;
179       Объявляет — const double EndTime = FMath::Min(LastSampleEndTime, MidTime);
180       Объявляет — const double StartTime = FMath::Max(CurrentSampleStartTime, MidTime);
182       Цикл — for (int32 StackIndex = StartNewStackIndex; StackIndex < LastSampleStackSize; ++StackIndex)
184         Вызывает Timeline->AppendEndEvent(EndTime)
186       Если (NumSamples > 0)
189         Вызывает Timeline->AppendEndEvent(EndTime)
191       Цикл — for (int32 StackIndex = StartNewStackIndex; StackIndex < NewSampleStackSize; ++StackIndex)
193         Объявляет — FTimingProfilerEvent Event;
194         Объявляет — const uint32* FoundTimerId = Timers.Find(Callstack[StackIndex]);
195         Записывает в Event.TimerIndex значение FoundTimerId ? *FoundTimerId : GetUnknownVerseTimerId()
196         Вызывает Timeline->AppendBeginEvent(StartTime, Event)
198       Если (RouteId == RouteId_BytecodeSample)
200         Объявляет — TArray<uint8> CborData;
202         Вызывает CborData.Reserve(32)
203         Объявляет — FMemoryWriter MemoryWriter(CborData, false, true);
204         Объявляет — FCborWriter CborWriter(&MemoryWriter, ECborEndianness::StandardCompliant);
205         Вызывает CborWriter.WriteContainerStart(ECborCode::Map, 2)
206         Вызывает CborWriter.WriteValue("Offset", 6)
207         Вызывает CborWriter.WriteValue((int64)Offset)
208         Вызывает CborWriter.WriteValue("Line", 4)
209         Вызывает CborWriter.WriteValue((int64)Line)
212         Объявляет — FTimingProfilerEvent Event;
213         Записывает в Event.TimerIndex значение TimingProfilerProvider.AddMetadata(GetVerseBytecodeTimerId(), MoveTemp(CborData))
214         Вызывает Timeline->AppendBeginEvent(StartTime, Event)
216       Иначе
218         Объявляет — FTimingProfilerEvent Event;
219         Записывает в Event.TimerIndex значение GetVerseNativeTimerId()
220         Вызывает Timeline->AppendBeginEvent(StartTime, Event)
223     Вызывает Session.UpdateDurationSeconds(Time)
227     Если (StartNewStackIndex < LastSampleStackSize)
229       Вызывает LastSampleStack.RemoveAt(StartNewStackIndex, LastSampleStackSize - StartNewStackIndex, EAllowShrinking::No)
231     Цикл — for (int32 StackIndex = StartNewStackIndex; StackIndex < NewSampleStackSize; ++StackIndex)
233       Вызывает LastSampleStack.Push(Callstack[StackIndex])
236     Записывает в LastSampleTime значение Time
237     Операция — NumSamples++
238     Выходит из ближайшего цикла или switch — break;
242 Возвращает true
```

<a id="sym-986198"></a>

## TraceServices::FVerseAnalyzer::GetUnknownVerseTimerId

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.cpp, строка 245 · function

```
uint32 TraceServices::FVerseAnalyzer::GetUnknownVerseTimerId()
```

AST · строки 245–254

```
247 Если (!UnknownTimerId)
249   Объявляет — FAnalysisSessionEditScope _(Session);
250   Записывает в UnknownTimerId значение TimingProfilerProvider.AddTimer(TraceServices::ETimingProfilerTimerType::VerseSampling, TEXTVIEW("<unknown>"))
251   Операция — ++NumVerseTimers
253 Возвращает UnknownTimerId
```

<a id="sym-986199"></a>

## TraceServices::FVerseAnalyzer::GetVerseBytecodeTimerId

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.cpp, строка 256 · function

```
uint32 TraceServices::FVerseAnalyzer::GetVerseBytecodeTimerId()
```

AST · строки 256–265

```
258 Если (!BytecodeTimerId)
260   Объявляет — FAnalysisSessionEditScope _(Session);
261   Записывает в BytecodeTimerId значение TimingProfilerProvider.AddTimer(TraceServices::ETimingProfilerTimerType::VerseSampling, TEXTVIEW(">bytecode"))
262   Операция — ++NumVerseTimers
264 Возвращает BytecodeTimerId
```

<a id="sym-986200"></a>

## TraceServices::FVerseAnalyzer::GetVerseNativeTimerId

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.cpp, строка 267 · function

```
uint32 TraceServices::FVerseAnalyzer::GetVerseNativeTimerId()
```

AST · строки 267–276

```
269 Если (!NativeTimerId)
271   Объявляет — FAnalysisSessionEditScope _(Session);
272   Записывает в NativeTimerId значение TimingProfilerProvider.AddTimer(TraceServices::ETimingProfilerTimerType::VerseSampling, TEXTVIEW(">native"))
273   Операция — ++NumVerseTimers
275 Возвращает NativeTimerId
```

<a id="sym-986201"></a>

## TraceServices::FVerseAnalyzer::FVerseAnalyzer

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.h, строка 29 · prototype

```
TraceServices::FVerseAnalyzer::FVerseAnalyzer(IAnalysisSession & Session,FTimingProfilerProvider & InTimingProfilerProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986194)

<a id="sym-986202"></a>

## TraceServices::FVerseAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.h, строка 30 · prototype

```
void TraceServices::FVerseAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986195)

<a id="sym-986203"></a>

## TraceServices::FVerseAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.h, строка 31 · prototype

```
void TraceServices::FVerseAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0987.md#sym-986196)

<a id="sym-986204"></a>

## TraceServices::FVerseAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.h, строка 32 · prototype

```
bool TraceServices::FVerseAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986197)

<a id="sym-986205"></a>

## TraceServices::FVerseAnalyzer::GetUnknownVerseTimerId

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.h, строка 35 · prototype

```
uint32 TraceServices::FVerseAnalyzer::GetUnknownVerseTimerId()
```

[Разбор связанной реализации](symbols-0987.md#sym-986198)

<a id="sym-986206"></a>

## TraceServices::FVerseAnalyzer::GetVerseBytecodeTimerId

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.h, строка 36 · prototype

```
uint32 TraceServices::FVerseAnalyzer::GetVerseBytecodeTimerId()
```

[Разбор связанной реализации](symbols-0987.md#sym-986199)

<a id="sym-986207"></a>

## TraceServices::FVerseAnalyzer::GetVerseNativeTimerId

Source/Developer/TraceServices/Private/Analyzers/VerseTraceAnalysis.h, строка 37 · prototype

```
uint32 TraceServices::FVerseAnalyzer::GetVerseNativeTimerId()
```

[Разбор связанной реализации](symbols-0987.md#sym-986200)

<a id="sym-986208"></a>

## TraceServices::FFormatArgsHelper::ExtractNextFormatArg

Source/Developer/TraceServices/Private/Common/FormatArgs.cpp, строка 10 · function

```
const TCHAR * TraceServices::FFormatArgsHelper::ExtractNextFormatArg(const TCHAR * FormatString,FFormatArgSpec & Spec)
```

AST · строки 10–161

```
12 Записывает в Spec.PassthroughLength значение 0
13 Записывает в Spec.AdditionalIntegerArgumentCount значение 0
14 Записывает в Spec.Valid значение false
15 Записывает в Spec.NothingPrinted значение false
17 Операция — enum EState { None, Flags, Width, PrecisionStart, Precision, Length, Specifier }
27 Объявляет — EState CurrentState = None;
28 Объявляет — const TCHAR* Src = FormatString;
29 Объявляет — const TCHAR* FormatSpecifierStart = nullptr;
30 Цикл с условием — while (*Src != 0)
32   Выбор ветви — switch (CurrentState)
34     Ветка None
35       Если (*Src == '%')
37         Записывает в FormatSpecifierStart значение Src
38         Записывает в CurrentState значение Flags
40       Операция — ++Src
41       Выходит из ближайшего цикла или switch — break;
42     Ветка Flags
43       Если (*Src == '%')
45         Операция — ++Src
46         Записывает в CurrentState значение None
47         Выходит из ближайшего цикла или switch — break;
49       Если (*Src == '-' || *Src == '+' || *Src == ' ' || *Src == '#' || *Src == '0')
55         Операция — ++Src
56         Выходит из ближайшего цикла или switch — break;
58       Записывает в CurrentState значение Width
59       Выходит из ближайшего цикла или switch — break;
60     Ветка Width
61       Если (*Src == '*')
63         Операция — ++Spec.AdditionalIntegerArgumentCount
64         Операция — ++Src
65         Записывает в CurrentState значение PrecisionStart
66         Выходит из ближайшего цикла или switch — break;
68       Иначе
68         Если ('0' <= *Src && *Src <= '9')
70           Операция — ++Src
71           Выходит из ближайшего цикла или switch — break;
73       Записывает в CurrentState значение PrecisionStart
74       Выходит из ближайшего цикла или switch — break;
75     Ветка PrecisionStart
76       Если (*Src == '.')
78         Операция — ++Src
79         Записывает в CurrentState значение Precision
80         Выходит из ближайшего цикла или switch — break;
82       Записывает в CurrentState значение Length
83       Выходит из ближайшего цикла или switch — break;
84     Ветка Precision
85       Если (*Src == '*')
87         Операция — ++Spec.AdditionalIntegerArgumentCount
88         Операция — ++Src
89         Записывает в CurrentState значение Length
90         Выходит из ближайшего цикла или switch — break;
92       Иначе
92         Если ('0' <= *Src && *Src <= '9')
94           Операция — ++Src
95           Выходит из ближайшего цикла или switch — break;
97       Записывает в CurrentState значение Length
98       Выходит из ближайшего цикла или switch — break;
99     Ветка Length
100       Если (*Src == 'h' || *Src == 'l' || *Src == 'j' || *Src == 'z' || *Src == 't' || *Src == 'L')
107         Операция — ++Src
108         Выходит из ближайшего цикла или switch — break;
110       Записывает в CurrentState значение Specifier
111       Выходит из ближайшего цикла или switch — break;
112     Ветка Specifier
113       Если (*Src == 'd' || *Src == 'i' || *Src == 'u' || *Src == 'o' || *Src == 'x' || *Src == 'X' || *Src == 'c' || *Src == 'p')
122         Записывает в Spec.ExpectedTypeCategory значение FFormatArgsTrace::FormatArgTypeCode_CategoryInteger
124       Иначе
124         Если (*Src == 'f' || *Src == 'F' || *Src == 'e' || *Src == 'E' || *Src == 'g' || *Src == 'G' || *Src == 'a' || *Src == 'A')
133           Записывает в Spec.ExpectedTypeCategory значение FFormatArgsTrace::FormatArgTypeCode_CategoryFloatingPoint
135         Иначе
135           Если (*Src == 's' || *Src == 'S')
137             Записывает в Spec.ExpectedTypeCategory значение FFormatArgsTrace::FormatArgTypeCode_CategoryString
139           Иначе
139             Если (*Src == 'n')
141               Записывает в Spec.ExpectedTypeCategory значение FFormatArgsTrace::FormatArgTypeCode_CategoryInteger
142               Записывает в Spec.NothingPrinted значение true
144             Иначе
146               Записывает в CurrentState значение None
147               Выходит из ближайшего цикла или switch — break;
150       Операция — ++Src
151       Объявляет — int32 FormatSpecifierLength = static_cast<int32>(Src + 1 - FormatSpecifierStart);
152       Вызывает check(FormatSpecifierLength < 255)
153       Вызывает FCString::Strncpy(Spec.FormatString, FormatSpecifierStart, FormatSpecifierLength)
154       Записывает в Spec.Valid значение true
155       Записывает в Spec.PassthroughLength значение static_cast<int32>(FormatSpecifierStart - FormatString)
156       Возвращает Src
159 Записывает в Spec.PassthroughLength значение static_cast<int32>(Src - FormatString)
160 Возвращает Src
```

<a id="sym-986209"></a>

## TraceServices::FFormatArgsHelper::InitArgumentStream

Source/Developer/TraceServices/Private/Common/FormatArgs.cpp, строка 163 · function

```
void TraceServices::FFormatArgsHelper::InitArgumentStream(FFormatArgsStreamContext & Context,const uint8 * ArgumentsData)
```

AST · строки 163–185

```
165 Если (ArgumentsData == nullptr)
167   Записывает в Context.ArgumentTypeCategory значение 0
168   Записывает в Context.ArgumentTypeSize значение 0
169   Завершает вызов без значения
172 Записывает в Context.ArgumentCount значение *ArgumentsData++
173 Записывает в Context.DescriptorPtr значение ArgumentsData
174 Записывает в Context.PayloadPtr значение ArgumentsData + Context.ArgumentCount
175 Если (Context.ArgumentCount)
177   Записывает в Context.ArgumentTypeCategory значение *Context.DescriptorPtr & FFormatArgsTrace::FormatArgTypeCode_CategoryBitMask
178   Записывает в Context.ArgumentTypeSize значение *Context.DescriptorPtr & FFormatArgsTrace::FormatArgTypeCode_SizeBitMask
180 Иначе
182   Записывает в Context.ArgumentTypeCategory значение 0
183   Записывает в Context.ArgumentTypeSize значение 0
```

<a id="sym-986210"></a>

## TraceServices::FFormatArgsHelper::AdvanceArgumentStream

Source/Developer/TraceServices/Private/Common/FormatArgs.cpp, строка 187 · function

```
bool TraceServices::FFormatArgsHelper::AdvanceArgumentStream(FFormatArgsStreamContext & Context)
```

AST · строки 187–227

```
189 Если (Context.ArgumentTypeCategory == 0)
191   Возвращает false
193 Если (Context.ArgumentTypeCategory == FFormatArgsTrace::FormatArgTypeCode_CategoryString)
195   Если (Context.ArgumentTypeSize == 1)
197     Объявляет — const uint8* StringPtr = reinterpret_cast<const uint8*>(Context.PayloadPtr);
198     Цикл с условием — while (*StringPtr++)
198       Операция — ;
199     Записывает в Context.PayloadPtr значение StringPtr
201   Иначе
201     Если (Context.ArgumentTypeSize == 2)
203       Объявляет — const uint16* StringPtr = reinterpret_cast<const uint16*>(Context.PayloadPtr);
204       Цикл с условием — while (*StringPtr++)
204         Операция — ;
205       Записывает в Context.PayloadPtr значение reinterpret_cast<const uint8*>(StringPtr)
207     Иначе
207       Если (Context.ArgumentTypeSize == 4)
209         Объявляет — const uint32* StringPtr = reinterpret_cast<const uint32*>(Context.PayloadPtr);
210         Цикл с условием — while (*StringPtr++)
210           Операция — ;
211         Записывает в Context.PayloadPtr значение reinterpret_cast<const uint8*>(StringPtr)
213       Иначе
215         Вызывает check(false)
218 Иначе
220   Обновляет Context.PayloadPtr операцией += с Context.ArgumentTypeSize
222 Операция — ++Context.DescriptorPtr
223 Записывает в Context.ArgumentTypeCategory значение *Context.DescriptorPtr & FFormatArgsTrace::FormatArgTypeCode_CategoryBitMask
224 Записывает в Context.ArgumentTypeSize значение *Context.DescriptorPtr & FFormatArgsTrace::FormatArgTypeCode_SizeBitMask
225 Операция — --Context.ArgumentCount
226 Возвращает true
```

<a id="sym-986211"></a>

## TraceServices::FFormatArgsHelper::ExtractIntegerArgument

Source/Developer/TraceServices/Private/Common/FormatArgs.cpp, строка 229 · function

```
uint64 TraceServices::FFormatArgsHelper::ExtractIntegerArgument(FFormatArgsStreamContext & ArgStream)
```

AST · строки 229–238

```
231 Объявляет — uint64 Result = 0;
232 Если (ArgStream.ArgumentTypeCategory == FFormatArgsTrace::FormatArgTypeCode_CategoryInteger)
234   Вызывает memcpy(&Result, ArgStream.PayloadPtr, ArgStream.ArgumentTypeSize)
236 Вызывает AdvanceArgumentStream(ArgStream)
237 Возвращает Result
```

<a id="sym-986212"></a>

## TraceServices::FFormatArgsHelper::ExtractFloatingPointArgument

Source/Developer/TraceServices/Private/Common/FormatArgs.cpp, строка 240 · function

```
double TraceServices::FFormatArgsHelper::ExtractFloatingPointArgument(FFormatArgsStreamContext & ArgStream)
```

AST с фрагментами · строки 240–257

```
242 Объявляет — double Result = 0.0;
243 Если (ArgStream.ArgumentTypeCategory == FFormatArgsTrace::FormatArgTypeCode_CategoryFloatingPoint)
245   Если (ArgStream.ArgumentTypeSize == 4)
247     Записывает в Result значение *reinterpret_cast<const float*>(ArgStream.PayloadPtr)
249   Иначе
251     Обновляет check(ArgStream.ArgumentTypeSize == 8) операцией Result = с *reinterpret_cast<const double*>(ArgStream.PayloadPtr)
255 Вызывает AdvanceArgumentStream(ArgStream)
256 Возвращает Result
```

<a id="sym-986213"></a>

## TraceServices::FFormatArgsHelper::ExtractStringArgument

Source/Developer/TraceServices/Private/Common/FormatArgs.cpp, строка 259 · function

```
const TCHAR * TraceServices::FFormatArgsHelper::ExtractStringArgument(FFormatArgsStreamContext & ArgStream,TCHAR * Temp,int32 MaxTemp)
```

AST · строки 259–284

```
261 Объявляет — static TCHAR Empty[] = TEXT("");
262 Объявляет — const TCHAR* Result = Empty;
263 Если (ArgStream.ArgumentTypeCategory == FFormatArgsTrace::FormatArgTypeCode_CategoryString)
265   Если (ArgStream.ArgumentTypeSize == sizeof(TCHAR))
267     Записывает в Result значение reinterpret_cast<const TCHAR*>(ArgStream.PayloadPtr)
269   Иначе
269     Если (ArgStream.ArgumentTypeSize == sizeof(ANSICHAR))
271       Объявляет — const ANSICHAR* AnsiString = reinterpret_cast<const ANSICHAR*>(ArgStream.PayloadPtr);
272       Объявляет — int32 SourceLength = TCString<ANSICHAR>::Strlen(AnsiString) + 1;
273       Объявляет — TStringConvert<ANSICHAR, TCHAR> StringConvert;
274       Объявляет — int32 ConvertedLength = StringConvert.ConvertedLength(AnsiString, SourceLength);
275       Если (ConvertedLength < MaxTemp)
277         Вызывает StringConvert.Convert(Temp, MaxTemp, AnsiString, SourceLength)
278         Записывает в Result значение Temp
282 Вызывает AdvanceArgumentStream(ArgStream)
283 Возвращает Result
```

<a id="sym-986214"></a>

## TraceServices::FFormatArgsHelper::FormatArgument

Source/Developer/TraceServices/Private/Common/FormatArgs.cpp, строка 286 · function

```
int32 TraceServices::FFormatArgsHelper::FormatArgument(TCHAR * Out,int32 MaxOut,TCHAR * Temp,int32 MaxTemp,const FFormatArgSpec & ArgSpec,FFormatArgsStreamContext & ArgStream)
```

AST · строки 286–345

```
288 Вызывает check(ArgSpec.AdditionalIntegerArgumentCount <= 2)
289 Выбор ветви — switch (ArgSpec.ExpectedTypeCategory)
291   Ветка FFormatArgsTrace::FormatArgTypeCode_CategoryInteger
292     Если (ArgSpec.NothingPrinted)
294       Цикл — for (uint8 IntegerArgIndex = 0; IntegerArgIndex < ArgSpec.AdditionalIntegerArgumentCount + 1; ++IntegerArgIndex)
296         Вызывает ExtractIntegerArgument(ArgStream)
298       Возвращает 0
300     Иначе
302       Если (ArgSpec.AdditionalIntegerArgumentCount == 2)
304         Возвращает FCString::Snprintf(Out, MaxOut, ArgSpec.FormatString, ExtractIntegerArgument(ArgStream), ExtractIntegerArgument(ArgStream), ExtractIntegerArgument(ArgStream))
306       Иначе
306         Если (ArgSpec.AdditionalIntegerArgumentCount == 1)
308           Возвращает FCString::Snprintf(Out, MaxOut, ArgSpec.FormatString, ExtractIntegerArgument(ArgStream), ExtractIntegerArgument(ArgStream))
310         Иначе
312           Возвращает FCString::Snprintf(Out, MaxOut, ArgSpec.FormatString, ExtractIntegerArgument(ArgStream))
315   Ветка FFormatArgsTrace::FormatArgTypeCode_CategoryFloatingPoint
316     Если (ArgSpec.AdditionalIntegerArgumentCount == 2)
318       Возвращает FCString::Snprintf(Out, MaxOut, ArgSpec.FormatString, ExtractIntegerArgument(ArgStream), ExtractIntegerArgument(ArgStream), ExtractFloatingPointArgument(ArgStream))
320     Иначе
320       Если (ArgSpec.AdditionalIntegerArgumentCount == 1)
322         Возвращает FCString::Snprintf(Out, MaxOut, ArgSpec.FormatString, ExtractIntegerArgument(ArgStream), ExtractFloatingPointArgument(ArgStream))
324       Иначе
326         Возвращает FCString::Snprintf(Out, MaxOut, ArgSpec.FormatString, ExtractFloatingPointArgument(ArgStream))
328   Ветка FFormatArgsTrace::FormatArgTypeCode_CategoryString
329     Если (ArgSpec.AdditionalIntegerArgumentCount == 2)
331       Возвращает FCString::Snprintf(Out, MaxOut, ArgSpec.FormatString, ExtractIntegerArgument(ArgStream), ExtractIntegerArgument(ArgStream), ExtractStringArgument(ArgStream, Temp, MaxTemp))
333     Иначе
333       Если (ArgSpec.AdditionalIntegerArgumentCount == 1)
335         Возвращает FCString::Snprintf(Out, MaxOut, ArgSpec.FormatString, ExtractIntegerArgument(ArgStream), ExtractStringArgument(ArgStream, Temp, MaxTemp))
337       Иначе
339         Возвращает FCString::Snprintf(Out, MaxOut, ArgSpec.FormatString, ExtractStringArgument(ArgStream, Temp, MaxTemp))
341   Ветка default
342     Вызывает check(false)
343     Возвращает 0
```

<a id="sym-986215"></a>

## TraceServices::FFormatArgsHelper::Format

Source/Developer/TraceServices/Private/Common/FormatArgs.cpp, строка 347 · function

```
void TraceServices::FFormatArgsHelper::Format(TCHAR * Out,uint64 MaxOut,TCHAR * Temp,uint64 MaxTemp,const TCHAR * FormatString,const uint8 * FormatArgs)
```

AST · строки 347–381

```
349 Объявляет — FFormatArgsStreamContext ArgumentStream;
350 Вызывает InitArgumentStream(ArgumentStream, FormatArgs)
351 Если (ArgumentStream.ArgumentCount == 0)
353   Вызывает FCString::Strncpy(Out, FormatString, MaxOut)
354   Завершает вызов без значения
357 Объявляет — const TCHAR* Src = FormatString;
358 Объявляет — TCHAR* Dst = Out;
359 Объявляет — TCHAR* DstEnd = Out + MaxOut;
360 Цикл с условием — while (*Src != 0 && Dst != DstEnd)
362   Объявляет — FFormatArgSpec Spec;
363   Объявляет — const TCHAR* NextSrc = ExtractNextFormatArg(Src, Spec);
364   Объявляет — int32 PassthroughCopyLength = FMath::Min(Spec.PassthroughLength, static_cast<int32>(DstEnd - Dst));
365   Если (PassthroughCopyLength)
367     Вызывает FCString::Strncpy(Dst, Src, PassthroughCopyLength + 1)
368     Обновляет Dst операцией += с PassthroughCopyLength
370   Если (Spec.Valid)
372     Объявляет — int32 Length = FormatArgument(Dst, static_cast<int32>(DstEnd - Dst), Temp, static_cast<int32>(MaxTemp), Spec, ArgumentStream);
373     Если (Length < 0)
375       Выходит из ближайшего цикла или switch — break;
377     Обновляет Dst операцией += с Length
379   Записывает в Src значение NextSrc
```

<a id="sym-986216"></a>

## TraceServices::FFormatArgsHelper::Format

Source/Developer/TraceServices/Private/Common/FormatArgs.h, строка 12 · prototype

```
void TraceServices::FFormatArgsHelper::Format(TCHAR * Out,uint64 MaxOut,TCHAR * Temp,uint64 MaxTemp,const TCHAR * FormatString,const uint8 * FormatArgs)
```

[Разбор связанной реализации](symbols-0987.md#sym-986215)

<a id="sym-986217"></a>

## TraceServices::FFormatArgsHelper::ExtractNextFormatArg

Source/Developer/TraceServices/Private/Common/FormatArgs.h, строка 34 · prototype

```
const TCHAR * TraceServices::FFormatArgsHelper::ExtractNextFormatArg(const TCHAR * FormatString,FFormatArgSpec & Spec)
```

[Разбор связанной реализации](symbols-0987.md#sym-986208)

<a id="sym-986218"></a>

## TraceServices::FFormatArgsHelper::InitArgumentStream

Source/Developer/TraceServices/Private/Common/FormatArgs.h, строка 35 · prototype

```
void TraceServices::FFormatArgsHelper::InitArgumentStream(FFormatArgsStreamContext & Context,const uint8 * ArgumentsData)
```

[Разбор связанной реализации](symbols-0987.md#sym-986209)

<a id="sym-986219"></a>

## TraceServices::FFormatArgsHelper::AdvanceArgumentStream

Source/Developer/TraceServices/Private/Common/FormatArgs.h, строка 36 · prototype

```
bool TraceServices::FFormatArgsHelper::AdvanceArgumentStream(FFormatArgsStreamContext & Context)
```

[Разбор связанной реализации](symbols-0987.md#sym-986210)

<a id="sym-986220"></a>

## TraceServices::FFormatArgsHelper::ExtractIntegerArgument

Source/Developer/TraceServices/Private/Common/FormatArgs.h, строка 37 · prototype

```
uint64 TraceServices::FFormatArgsHelper::ExtractIntegerArgument(FFormatArgsStreamContext & ArgStream)
```

[Разбор связанной реализации](symbols-0987.md#sym-986211)

<a id="sym-986221"></a>

## TraceServices::FFormatArgsHelper::ExtractFloatingPointArgument

Source/Developer/TraceServices/Private/Common/FormatArgs.h, строка 38 · prototype

```
double TraceServices::FFormatArgsHelper::ExtractFloatingPointArgument(FFormatArgsStreamContext & ArgStream)
```

[Разбор связанной реализации](symbols-0987.md#sym-986212)

<a id="sym-986222"></a>

## TraceServices::FFormatArgsHelper::ExtractStringArgument

Source/Developer/TraceServices/Private/Common/FormatArgs.h, строка 39 · prototype

```
const TCHAR * TraceServices::FFormatArgsHelper::ExtractStringArgument(FFormatArgsStreamContext & ArgStream,TCHAR * Temp,int32 MaxTemp)
```

[Разбор связанной реализации](symbols-0987.md#sym-986213)

<a id="sym-986223"></a>

## TraceServices::FFormatArgsHelper::FormatArgument

Source/Developer/TraceServices/Private/Common/FormatArgs.h, строка 40 · prototype

```
int32 TraceServices::FFormatArgsHelper::FormatArgument(TCHAR * Out,int32 MaxOut,TCHAR * Temp,int32 MaxTemp,const FFormatArgSpec & ArgSpec,FFormatArgsStreamContext & ArgStream)
```

[Разбор связанной реализации](symbols-0987.md#sym-986214)

<a id="sym-986224"></a>

## TraceServices::FProviderLock::ReadAccessCheck

Source/Developer/TraceServices/Private/Common/ProviderLock.cpp, строка 8 · function

```
void TraceServices::FProviderLock::ReadAccessCheck(FProviderLock::FThreadLocalState & State) const
```

AST · строки 8–12

```
10 Вызывает checkf(State.Lock == this && (State.ReadLockCount > 0 || State.WriteLockCount > 0), TEXT("Trying to READ from provider outside of a READ scope"))
```

<a id="sym-986225"></a>

## TraceServices::FProviderLock::WriteAccessCheck

Source/Developer/TraceServices/Private/Common/ProviderLock.cpp, строка 14 · function

```
void TraceServices::FProviderLock::WriteAccessCheck(FProviderLock::FThreadLocalState & State) const
```

AST · строки 14–18

```
16 Вызывает checkf(State.Lock == this && (State.WriteLockCount > 0), TEXT("Trying to WRITE to provider outside of an EDIT/WRITE scope"))
```

<a id="sym-986226"></a>

## TraceServices::FProviderLock::BeginRead

Source/Developer/TraceServices/Private/Common/ProviderLock.cpp, строка 20 · function

```
void TraceServices::FProviderLock::BeginRead(FProviderLock::FThreadLocalState & State)
```

AST · строки 20–29

```
22 Вызывает check(!State.Lock || State.Lock == this)
23 Вызывает checkf(State.WriteLockCount == 0, TEXT("Trying to lock provider for READ while holding EDIT/WRITE access"))
24 Если (State.ReadLockCount++ == 0)
26   Записывает в State.Lock значение this
27   Вызывает RWLock.ReadLock()
```

<a id="sym-986227"></a>

## TraceServices::FProviderLock::EndRead

Source/Developer/TraceServices/Private/Common/ProviderLock.cpp, строка 31 · function

```
void TraceServices::FProviderLock::EndRead(FProviderLock::FThreadLocalState & State)
```

AST · строки 31–40

```
33 Вызывает check(State.Lock == this)
34 Вызывает check(State.ReadLockCount > 0)
35 Если (--State.ReadLockCount == 0)
37   Вызывает RWLock.ReadUnlock()
38   Записывает в State.Lock значение nullptr
```

<a id="sym-986228"></a>

## TraceServices::FProviderLock::BeginWrite

Source/Developer/TraceServices/Private/Common/ProviderLock.cpp, строка 42 · function

```
void TraceServices::FProviderLock::BeginWrite(FProviderLock::FThreadLocalState & State)
```

AST · строки 42–51

```
44 Вызывает check(!State.Lock || State.Lock == this)
45 Вызывает checkf(State.ReadLockCount == 0, TEXT("Trying to lock provider for EDIT/WRITE while holding READ access"))
46 Если (State.WriteLockCount++ == 0)
48   Записывает в State.Lock значение this
49   Вызывает RWLock.WriteLock()
```

<a id="sym-986229"></a>

## TraceServices::FProviderLock::EndWrite

Source/Developer/TraceServices/Private/Common/ProviderLock.cpp, строка 53 · function

```
void TraceServices::FProviderLock::EndWrite(FProviderLock::FThreadLocalState & State)
```

AST · строки 53–62

```
55 Вызывает check(State.Lock == this)
56 Вызывает check(State.WriteLockCount > 0)
57 Если (--State.WriteLockCount == 0)
59   Вызывает RWLock.WriteUnlock()
60   Записывает в State.Lock значение nullptr
```

<a id="sym-986230"></a>

## TraceServices::FStringStore::FStringStore

Source/Developer/TraceServices/Private/Common/StringStore.cpp, строка 9 · function

```
TraceServices::FStringStore::FStringStore(FSlabAllocator & InAllocator)
```

AST · строки 9–12

```
10 Инициализирует — : Allocator(InAllocator)
11 Пустое тело функции.
```

<a id="sym-986231"></a>

## TraceServices::FStringStore::~FStringStore

Source/Developer/TraceServices/Private/Common/StringStore.cpp, строка 14 · function

```
TraceServices::FStringStore::~FStringStore()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-986232"></a>

## TraceServices::FStringStore::Find

Source/Developer/TraceServices/Private/Common/StringStore.cpp, строка 18 · function

```
const TCHAR * TraceServices::FStringStore::Find(const TCHAR * String) const
```

AST · строки 18–21

```
20 Возвращает Find(FStringView(String))
```

<a id="sym-986233"></a>

## TraceServices::FStringStore::Find

Source/Developer/TraceServices/Private/Common/StringStore.cpp, строка 23 · function

```
const TCHAR * TraceServices::FStringStore::Find(const FStringView & String) const
```

AST · строки 23–40

```
25 Объявляет — FScopeLock _(&Cs);
27 Объявляет — uint32 Hash = GetTypeHash(String);
29 Вызывает FindStoredStrings.Reset()
30 Вызывает StoredStrings.MultiFind(Hash, FindStoredStrings)
31 Перебор — for (const TCHAR* FoundStoredString : FindStoredStrings)
33   Если (!String.Compare(FStringView(FoundStoredString)))
35     Возвращает FoundStoredString
39 Возвращает nullptr
```

<a id="sym-986234"></a>

## TraceServices::FStringStore::Store

Source/Developer/TraceServices/Private/Common/StringStore.cpp, строка 42 · function

```
const TCHAR * TraceServices::FStringStore::Store(const TCHAR * String)
```

AST · строки 42–45

```
44 Возвращает Store(FStringView(String))
```

<a id="sym-986235"></a>

## TraceServices::FStringStore::Store

Source/Developer/TraceServices/Private/Common/StringStore.cpp, строка 47 · function

```
const TCHAR * TraceServices::FStringStore::Store(const FStringView & String)
```

AST · строки 47–79

```
49 Объявляет — FScopeLock _(&Cs);
51 Объявляет — uint32 Hash = GetTypeHash(String);
53 Вызывает FindStoredStrings.Reset()
54 Вызывает StoredStrings.MultiFind(Hash, FindStoredStrings)
55 Перебор — for (const TCHAR* FoundStoredString : FindStoredStrings)
57   Если (!String.Compare(FStringView(FoundStoredString)))
59     Возвращает FoundStoredString
63 Объявляет — int32 StringLength = String.Len() + 1;
64 Если (BufferLeft < StringLength)
66   Записывает в BufferPtr значение reinterpret_cast<TCHAR*>(Allocator.Allocate(BlockSize * sizeof(TCHAR)))
67   Операция — ++BlockCount
68   Записывает в BufferLeft значение BlockSize
70 Объявляет — const TCHAR* Stored = BufferPtr;
71 Вызывает memcpy(BufferPtr, String.GetData(), (StringLength - 1) * sizeof(TCHAR))
72 Записывает в BufferPtr[StringLength - 1] значение TEXT('\0')
73 Обновляет BufferLeft операцией -= с StringLength
74 Обновляет BufferPtr операцией += с StringLength
76 Вызывает StoredStrings.Add(Hash, Stored)
78 Возвращает Stored
```

<a id="sym-986236"></a>

## TraceServices::FStringStore::FStringStore

Source/Developer/TraceServices/Private/Common/StringStore.h, строка 19 · prototype

```
TraceServices::FStringStore::FStringStore(FSlabAllocator & Allocator)
```

[Разбор связанной реализации](symbols-0987.md#sym-986230)

<a id="sym-986237"></a>

## TraceServices::FStringStore::~FStringStore

Source/Developer/TraceServices/Private/Common/StringStore.h, строка 20 · prototype

```
TraceServices::FStringStore::~FStringStore()
```

[Разбор связанной реализации](symbols-0987.md#sym-986231)

<a id="sym-986238"></a>

## TraceServices::FStringStore::Find

Source/Developer/TraceServices/Private/Common/StringStore.h, строка 22 · prototype

```
const TCHAR * TraceServices::FStringStore::Find(const TCHAR * String) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986232)

<a id="sym-986239"></a>

## TraceServices::FStringStore::Find

Source/Developer/TraceServices/Private/Common/StringStore.h, строка 23 · prototype

```
const TCHAR * TraceServices::FStringStore::Find(const FStringView & String) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986233)

<a id="sym-986240"></a>

## TraceServices::FStringStore::Store

Source/Developer/TraceServices/Private/Common/StringStore.h, строка 25 · prototype

```
const TCHAR * TraceServices::FStringStore::Store(const TCHAR * String)
```

[Разбор связанной реализации](symbols-0987.md#sym-986234)

<a id="sym-986241"></a>

## TraceServices::FStringStore::Store

Source/Developer/TraceServices/Private/Common/StringStore.h, строка 26 · prototype

```
const TCHAR * TraceServices::FStringStore::Store(const FStringView & String)
```

[Разбор связанной реализации](symbols-0987.md#sym-986235)

<a id="sym-986242"></a>

## TraceServices::FSymbolHelper::GetSymbolSearchPaths

Source/Developer/TraceServices/Private/Common/SymbolHelper.cpp, строка 14 · function

```
void TraceServices::FSymbolHelper::GetSymbolSearchPaths(const FLogCategoryAlias & LogCategory,TArray<FString> & OutSearchPaths)
```

AST · строки 14–18

```
16 Вызывает GetPathsFromEnvVars(LogCategory, OutSearchPaths)
17 Вызывает GetPathsFromSettings(LogCategory, OutSearchPaths)
```

<a id="sym-986243"></a>

## TraceServices::FSymbolHelper::GetPathsFromEnvVars

Source/Developer/TraceServices/Private/Common/SymbolHelper.cpp, строка 22 · function

```
void TraceServices::FSymbolHelper::GetPathsFromEnvVars(const FLogCategoryAlias & LogCategory,TArray<FString> & OutSearchPaths)
```

AST · строки 22–51

```
24 Объявляет — auto SplitEnvPaths = [](FStringView EnvVariable, TArray<FString>& OutList) { FString SymbolPathPart, SymbolPathRemainder(EnvVariable); while (SymbolPathRemainder.Split(TEXT(";"), &SymbolPathPart, &SymbolPathRemainder)) { SymbolPathPart.TrimQuotesInline(); if (!SymbolPathPart.IsEmpty()) { OutList.Emplace(SymbolPathPart); } } SymbolPathRemainder.TrimQuotesInline(); if (!SymbolPathRemainder.IsEmpty()) { OutList.Emplace(SymbolPathRemainder); } };
42 Объявляет — const FString InsightsSymbolPath = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_INSIGHTS_SYMBOL_PATH"));
43 Вызывает UE_LOG_REF(LogCategory, Log, TEXT("UE_INSIGHTS_SYMBOL_PATH: %s"), InsightsSymbolPath.IsEmpty() ? TEXT("not set") : *InsightsSymbolPath)
44 Вызывает SplitEnvPaths(InsightsSymbolPath, OutSearchPaths)
46 Ветка препроцессора — #if PLATFORM_WINDOWS
47   Объявляет — const FString NTSymbolPath = FPlatformMisc::GetEnvironmentVariable(TEXT("_NT_SYMBOL_PATH"));
48   Вызывает UE_LOG_REF(LogCategory, Log, TEXT("_NT_SYMBOL_PATH: %s"), NTSymbolPath.IsEmpty() ? TEXT("not set") : *NTSymbolPath)
49   Вызывает SplitEnvPaths(NTSymbolPath, OutSearchPaths)
```

<a id="sym-986244"></a>

## TraceServices::FSymbolHelper::GetPathsFromEnvVars::__anon0342f1e50102

Source/Developer/TraceServices/Private/Common/SymbolHelper.cpp, строка 25 · function

```
TraceServices::FSymbolHelper::GetPathsFromEnvVars::__anon0342f1e50102(FStringView EnvVariable, TArray<FString>& OutList)
```

Лямбда AST · строки 25–40

```
24 Захват лямбды — []
26 Объявляет — FString SymbolPathPart, SymbolPathRemainder(EnvVariable);
27 Цикл с условием — while (SymbolPathRemainder.Split(TEXT(";"), &SymbolPathPart, &SymbolPathRemainder))
29   Вызывает SymbolPathPart.TrimQuotesInline()
30   Если (!SymbolPathPart.IsEmpty())
32     Вызывает OutList.Emplace(SymbolPathPart)
35 Вызывает SymbolPathRemainder.TrimQuotesInline()
36 Если (!SymbolPathRemainder.IsEmpty())
38   Вызывает OutList.Emplace(SymbolPathRemainder)
```

<a id="sym-986245"></a>

## TraceServices::FSymbolHelper::GetPathsFromSettings

Source/Developer/TraceServices/Private/Common/SymbolHelper.cpp, строка 55 · function

```
void TraceServices::FSymbolHelper::GetPathsFromSettings(const FLogCategoryAlias & LogCategory,TArray<FString> & OutSearchPaths)
```

AST · строки 55–80

```
57 Объявляет — FString SettingsIni;
58 Объявляет — TArray<FString> SymbolSearchPaths;
60 Если (FConfigContext::ReadIntoGConfig().Load(TEXT("UnrealInsightsSettings"), SettingsIni))
62   Вызывает GConfig->GetArray(TEXT("Insights"), TEXT("SymbolSearchPaths"), SymbolSearchPaths, SettingsIni)
65 Ветка препроцессора — #if !NO_LOGGING
66   Если (SymbolSearchPaths.IsEmpty())
68     Вызывает UE_LOG_REF(LogCategory, Log, TEXT("SymbolSearchPaths not set in the UnrealInsightsSettings.ini file."))
70   Иначе
72     Перебор — for (const FString& Path : SymbolSearchPaths)
74       Вызывает UE_LOG_REF(LogCategory, Log, TEXT("+SymbolSearchPaths=%s"), *Path)
79 Обновляет OutSearchPaths операцией += с SymbolSearchPaths
```

<a id="sym-986246"></a>

## TraceServices::FSymbolHelper::GetSymbolSearchPaths

Source/Developer/TraceServices/Private/Common/SymbolHelper.h, строка 28 · prototype

```
void TraceServices::FSymbolHelper::GetSymbolSearchPaths(const FLogCategoryAlias & LogCategory,TArray<FString> & OutSearchPaths)
```

[Разбор связанной реализации](symbols-0987.md#sym-986242)

Комментарий исходника

```
Gets the list of symbol search paths declared by environment variables and
the symbol search paths declared in the UnrealInsightsSettings.ini configuration file.
@param LogCategory The log category the messages should be emitted to.
@param OutSearchPaths An array where the found paths area added.
```

<a id="sym-986247"></a>

## TraceServices::FSymbolHelper::GetPathsFromEnvVars

Source/Developer/TraceServices/Private/Common/SymbolHelper.h, строка 36 · prototype

```
void TraceServices::FSymbolHelper::GetPathsFromEnvVars(const FLogCategoryAlias & LogCategory,TArray<FString> & OutSearchPaths)
```

[Разбор связанной реализации](symbols-0987.md#sym-986243)

Комментарий исходника

```
Gets the list of symbol search paths declared by environment variables.
@param LogCategory The log category the messages should be emitted to.
@param OutSearchPaths An array where the found paths area added.
```

<a id="sym-986248"></a>

## TraceServices::FSymbolHelper::GetPathsFromSettings

Source/Developer/TraceServices/Private/Common/SymbolHelper.h, строка 43 · prototype

```
void TraceServices::FSymbolHelper::GetPathsFromSettings(const FLogCategoryAlias & LogCategory,TArray<FString> & OutSearchPaths)
```

[Разбор связанной реализации](symbols-0987.md#sym-986245)

Комментарий исходника

```
Gets the list of symbol search paths declared in the UnrealInsightsSettings.ini configuration file.
@param LogCategory The log category the messages should be emitted to.
@param OutSearchPaths An array where the found paths area added.
```

<a id="sym-986249"></a>

## TraceServices::FSymbolStringAllocator::Store

Source/Developer/TraceServices/Private/Common/SymbolStringAllocator.cpp, строка 12 · function

```
const TCHAR * TraceServices::FSymbolStringAllocator::Store(const FStringView InString)
```

AST · строки 12–47

```
14 Объявляет — const uint32 StringSize = InString.Len() + 1;
15 Обновляет TotalUsedSize операцией += с StringSize * sizeof(TCHAR)
16 Если (StringSize <= BlockSize)
18   Если (StringSize > BlockRemaining)
20     Операция — ++NumAllocatedBlocks
21     Объявляет — const uint32 AllocSize = BlockSize * sizeof(TCHAR);
22     Обновляет TotalAllocatedSize операцией += с AllocSize
24     Записывает в Block значение (TCHAR*)Allocator.Allocate(AllocSize)
25     Записывает в BlockRemaining значение BlockSize
27   Объявляет — const uint32 CopiedSize = InString.CopyString(Block, BlockRemaining - 1, 0);
28   Вызывает check(StringSize == CopiedSize + 1)
29   Записывает в Block[StringSize - 1] значение TEXT('\0')
30   Обновляет BlockRemaining операцией -= с StringSize
31   Объявляет — const TCHAR* OutString = Block;
32   Обновляет Block операцией += с StringSize
33   Возвращает OutString
35 Иначе
37   Операция — ++NumAllocatedBlocks
38   Объявляет — const uint32 AllocSize = StringSize * sizeof(TCHAR);
39   Обновляет TotalAllocatedSize операцией += с AllocSize
41   Объявляет — TCHAR* OutString = (TCHAR*)Allocator.Allocate(AllocSize);
42   Объявляет — const uint32 CopiedSize = InString.CopyString(OutString, StringSize - 1, 0);
43   Вызывает check(StringSize == CopiedSize + 1)
44   Записывает в OutString[StringSize - 1] значение TEXT('\0')
45   Возвращает OutString
```

<a id="sym-986250"></a>

## TraceServices::FSymbolStringAllocator::FSymbolStringAllocator

Source/Developer/TraceServices/Private/Common/SymbolStringAllocator.h, строка 20 · function

```
TraceServices::FSymbolStringAllocator::FSymbolStringAllocator(ILinearAllocator & InAllocator,uint32 InBlockSize)
```

AST · строки 20–24

```
21 Инициализирует — : Allocator(InAllocator) , BlockSize(InBlockSize)
23 Пустое тело функции.
```

<a id="sym-986251"></a>

## TraceServices::FSymbolStringAllocator::Store

Source/Developer/TraceServices/Private/Common/SymbolStringAllocator.h, строка 26 · function

```
const TCHAR * TraceServices::FSymbolStringAllocator::Store(const TCHAR * InString)
```

AST · строки 26–29

```
28 Возвращает Store(FStringView(InString))
```

<a id="sym-986252"></a>

## TraceServices::FSymbolStringAllocator::Store

Source/Developer/TraceServices/Private/Common/SymbolStringAllocator.h, строка 31 · prototype

```
const TCHAR * TraceServices::FSymbolStringAllocator::Store(const FStringView InString)
```

[Разбор связанной реализации](symbols-0987.md#sym-986249)

<a id="sym-986253"></a>

## TraceServices::FSymbolStringAllocator::GetUsedSize

Source/Developer/TraceServices/Private/Common/SymbolStringAllocator.h, строка 33 · function

```
uint64 TraceServices::FSymbolStringAllocator::GetUsedSize() const
```

AST · строки 33–36

```
35 Возвращает TotalUsedSize
```

<a id="sym-986254"></a>

## TraceServices::FSymbolStringAllocator::GetAllocatedSize

Source/Developer/TraceServices/Private/Common/SymbolStringAllocator.h, строка 38 · function

```
uint64 TraceServices::FSymbolStringAllocator::GetAllocatedSize() const
```

AST · строки 38–41

```
40 Возвращает TotalAllocatedSize
```

<a id="sym-986255"></a>

## TraceServices::FSymbolStringAllocator::GetNumAllocatedBlocks

Source/Developer/TraceServices/Private/Common/SymbolStringAllocator.h, строка 43 · function

```
uint32 TraceServices::FSymbolStringAllocator::GetNumAllocatedBlocks() const
```

AST · строки 43–46

```
45 Возвращает NumAllocatedBlocks
```

<a id="sym-986256"></a>

## TraceServices::FInternalHistogram::FInternalHistogram

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 18 · function

```
TraceServices::FInternalHistogram::FInternalHistogram()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-986257"></a>

## TraceServices::FInternalHistogram::GetBucketSize

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 22 · function

```
double TraceServices::FInternalHistogram::GetBucketSize() const
```

AST · строки 22–25

```
24 Возвращает BucketSize
```

<a id="sym-986258"></a>

## TraceServices::FInternalHistogram::GetTotalCount

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 27 · function

```
uint64 TraceServices::FInternalHistogram::GetTotalCount() const
```

AST · строки 27–30

```
29 Возвращает TotalCount
```

<a id="sym-986259"></a>

## TraceServices::FInternalHistogram::Init

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 32 · prototype

```
void TraceServices::FInternalHistogram::Init(double MinTime,double MaxTime)
```

[Разбор связанной реализации](symbols-0987.md#sym-986262)

<a id="sym-986260"></a>

## TraceServices::FInternalHistogram::AddValue

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 33 · prototype

```
void TraceServices::FInternalHistogram::AddValue(double RelativeTime)
```

[Разбор связанной реализации](symbols-0987.md#sym-986263)

<a id="sym-986261"></a>

## TraceServices::FInternalHistogram::ComputeMedian

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 34 · prototype

```
double TraceServices::FInternalHistogram::ComputeMedian() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986264)

<a id="sym-986262"></a>

## TraceServices::FInternalHistogram::Init

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 44 · function

```
void TraceServices::FInternalHistogram::Init(double MinTime,double MaxTime)
```

AST · строки 44–62

```
46 Вызывает FMemory::Memzero(Histogram, sizeof(int32) * HistogramLen)
51 Если (MaxTime == MinTime)
53   Записывает в BucketSize значение 1.0
55 Иначе
57   Объявляет — constexpr double InvHistogramLen = 1.0 / double(HistogramLen - 1);
58   Записывает в BucketSize значение (MaxTime - MinTime) * InvHistogramLen
61 Записывает в TotalCount значение 0
```

<a id="sym-986263"></a>

## TraceServices::FInternalHistogram::AddValue

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 66 · function

```
void TraceServices::FInternalHistogram::AddValue(double RelativeTime)
```

AST · строки 66–81

```
68 Объявляет — int32 Index = static_cast<int32>((RelativeTime + BucketSize / 2) / BucketSize);
69 Вызывает ensure(Index >= 0)
70 Если (Index < 0)
72   Записывает в Index значение 0
74 Вызывает ensure(Index < HistogramLen)
75 Если (Index >= HistogramLen)
77   Записывает в Index значение HistogramLen - 1
79 Операция — Histogram[Index]++
80 Операция — TotalCount++
```

<a id="sym-986264"></a>

## TraceServices::FInternalHistogram::ComputeMedian

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 85 · function

```
double TraceServices::FInternalHistogram::ComputeMedian() const
```

AST · строки 85–106

```
87 Объявляет — const uint64 HalfCount = TotalCount / 2;
88 Объявляет — uint64 Count = 0;
89 Цикл — for (int32 HistogramIndex = 0; HistogramIndex < HistogramLen; HistogramIndex++)
91   Обновляет Count операцией += с Histogram[HistogramIndex]
92   Если (Count > HalfCount)
94     Объявляет — double Median = HistogramIndex * BucketSize;
95     Если (HistogramIndex > 0 && TotalCount % 2 == 0 && Count - Histogram[HistogramIndex] == HalfCount)
99       Объявляет — const double PrevMedian = (HistogramIndex - 1) * BucketSize;
100       Записывает в Median значение (Median + PrevMedian) / 2
102     Возвращает Median
105 Возвращает 0.0
```

<a id="sym-986265"></a>

## TraceServices::FTimelineStatistics::FInternalAggregationEntry::~FInternalAggregationEntry

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 112 · function

```
TraceServices::FTimelineStatistics::FInternalAggregationEntry::~FInternalAggregationEntry()
```

Границы Ctags · строки 112–124

```
114 Если (InclHistogram)
116   Вызывает InclHistogram->~FInternalHistogram()
117   Записывает в InclHistogram значение nullptr
119 Если (ExclHistogram)
121   Вызывает ExclHistogram->~FInternalHistogram()
122   Записывает в ExclHistogram значение nullptr
```

<a id="sym-986266"></a>

## TraceServices::FTimelineStatistics::UpdateTotalMinMaxTimerAggregationStats

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 130 · function

```
void TraceServices::FTimelineStatistics::UpdateTotalMinMaxTimerAggregationStats(FTimelineStatistics::FInternalAggregationEntry & AggregationEntry,double InclTime,double ExclTime)
```

Передаёт управление UpdateTotalMinMaxTimerStats с аргументами AggregationEntry.Stats, InclTime, ExclTime. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает UpdateTotalMinMaxTimerStats(AggregationEntry.Stats, InclTime, ExclTime)
```

<a id="sym-986267"></a>

## TraceServices::FTimelineStatistics::UpdateTotalMinMaxTimerStats

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 137 · function

```
void TraceServices::FTimelineStatistics::UpdateTotalMinMaxTimerStats(FAggregatedTimingStats & Stats,double InclTime,double ExclTime)
```

AST · строки 137–160

```
139 Обновляет Stats.TotalInclusiveTime операцией += с InclTime
140 Если (InclTime < Stats.MinInclusiveTime)
142   Записывает в Stats.MinInclusiveTime значение InclTime
144 Если (InclTime > Stats.MaxInclusiveTime)
146   Записывает в Stats.MaxInclusiveTime значение InclTime
149 Обновляет Stats.TotalExclusiveTime операцией += с ExclTime
150 Если (ExclTime < Stats.MinExclusiveTime)
152   Записывает в Stats.MinExclusiveTime значение ExclTime
154 Если (ExclTime > Stats.MaxExclusiveTime)
156   Записывает в Stats.MaxExclusiveTime значение ExclTime
159 Операция — Stats.InstanceCount++
```

<a id="sym-986268"></a>

## TraceServices::FTimelineStatistics::InitHistogram

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 164 · function

```
void TraceServices::FTimelineStatistics::InitHistogram(FTimelineStatistics::FInternalAggregationEntry & AggregationEntry,ILinearAllocator & Allocator)
```

AST · строки 164–177

```
166 Объявляет — const FAggregatedTimingStats& Stats = AggregationEntry.Stats;
168 Вызывает check(AggregationEntry.InclHistogram == nullptr)
169 Записывает в AggregationEntry.InclHistogram значение (FInternalHistogram*)Allocator.Allocate(sizeof(FInternalHistogram))
170 Операция — new (AggregationEntry.InclHistogram) FInternalHistogram()
171 Вызывает AggregationEntry.InclHistogram->Init(Stats.MinInclusiveTime, Stats.MaxInclusiveTime)
173 Вызывает check(AggregationEntry.ExclHistogram == nullptr)
174 Записывает в AggregationEntry.ExclHistogram значение (FInternalHistogram*)Allocator.Allocate(sizeof(FInternalHistogram))
175 Операция — new (AggregationEntry.ExclHistogram) FInternalHistogram()
176 Вызывает AggregationEntry.ExclHistogram->Init(Stats.MinExclusiveTime, Stats.MaxExclusiveTime)
```

<a id="sym-986269"></a>

## TraceServices::FTimelineStatistics::UpdateHistogram

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 181 · function

```
void TraceServices::FTimelineStatistics::UpdateHistogram(FTimelineStatistics::FInternalAggregationEntry & AggregationEntry,double InclTime,double ExclTime)
```

AST · строки 181–190

```
183 Объявляет — const FAggregatedTimingStats& Stats = AggregationEntry.Stats;
185 Вызывает check(AggregationEntry.InclHistogram != nullptr)
186 Вызывает AggregationEntry.InclHistogram->AddValue(InclTime - Stats.MinInclusiveTime)
188 Вызывает check(AggregationEntry.ExclHistogram != nullptr)
189 Вызывает AggregationEntry.ExclHistogram->AddValue(ExclTime - Stats.MinExclusiveTime)
```

<a id="sym-986270"></a>

## TraceServices::FTimelineStatistics::ComputeMedianFromHistogram

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 194 · function

```
void TraceServices::FTimelineStatistics::ComputeMedianFromHistogram(FTimelineStatistics::FInternalAggregationEntry & AggregationEntry)
```

AST · строки 194–203

```
196 Объявляет — FAggregatedTimingStats& Stats = AggregationEntry.Stats;
198 Вызывает check(AggregationEntry.InclHistogram != nullptr)
199 Записывает в Stats.MedianInclusiveTime значение Stats.MinInclusiveTime + AggregationEntry.InclHistogram->ComputeMedian()
201 Вызывает check(AggregationEntry.ExclHistogram != nullptr)
202 Записывает в Stats.MedianExclusiveTime значение Stats.MinExclusiveTime + AggregationEntry.ExclHistogram->ComputeMedian()
```

<a id="sym-986271"></a>

## TraceServices::FTimelineStatistics::PostProcessTimerStats

Source/Developer/TraceServices/Private/Common/TimelineStatistics.cpp, строка 207 · function

```
void TraceServices::FTimelineStatistics::PostProcessTimerStats(FTimelineStatistics::FInternalAggregationEntry & AggregationEntry,bool bComputeMedian)
```

AST · строки 207–224

```
209 Объявляет — FAggregatedTimingStats& Stats = AggregationEntry.Stats;
212 Вызывает ensure(Stats.InstanceCount > 0)
213 Объявляет — double InvCount = 1.0f / static_cast<double>(Stats.InstanceCount);
214 Записывает в Stats.AverageInclusiveTime значение Stats.TotalInclusiveTime * InvCount
215 Записывает в Stats.AverageExclusiveTime значение Stats.TotalExclusiveTime * InvCount
216 Записывает в Stats.AverageInstanceCount значение static_cast<double>(Stats.InstanceCount)
218 Если (bComputeMedian)
220   Вызывает ComputeMedianFromHistogram(AggregationEntry)
221   Вызывает check(AggregationEntry.InclHistogram->GetTotalCount() == Stats.InstanceCount)
222   Вызывает check(AggregationEntry.ExclHistogram->GetTotalCount() == Stats.InstanceCount)
```

<a id="sym-986272"></a>

## TraceServices::FTimelineStatistics::TAggregationResult::TAggregationResult

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 56 · function

```
TraceServices::FTimelineStatistics::TAggregationResult::TAggregationResult()
```

AST · строки 56–59

```
57 Инициализирует — : Allocator(AllocatorSlabSize)
58 Пустое тело функции.
```

<a id="sym-986273"></a>

## TraceServices::FTimelineStatistics::TAggregationResult::TAggregationResult

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 61 · function

```
TraceServices::FTimelineStatistics::TAggregationResult::TAggregationResult(TSparseMap<KeyType,ValueType> & InMap)
```

AST · строки 61–65

```
62 Инициализирует — : Allocator(AllocatorSlabSize) , Map(InMap)
64 Пустое тело функции.
```

<a id="sym-986274"></a>

## TraceServices::FTimelineStatistics::TAggregationResult::TAggregationResult

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 68 · prototype

```
TraceServices::FTimelineStatistics::TAggregationResult::TAggregationResult(const TAggregationResult &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-986275"></a>

## TraceServices::FTimelineStatistics::TAggregationResult::operator =

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 69 · prototype

```
TAggregationResult & TraceServices::FTimelineStatistics::TAggregationResult::operator =(const TAggregationResult &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-986276"></a>

## TraceServices::FTimelineStatistics::TAggregationResult::~TAggregationResult

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 71 · function

```
TraceServices::FTimelineStatistics::TAggregationResult::~TAggregationResult()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-986277"></a>

## TraceServices::FTimelineStatistics::TAggregationResult::GetAllocator

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 75 · function

```
ILinearAllocator & TraceServices::FTimelineStatistics::TAggregationResult::GetAllocator()
```

Границы Ctags · строки 75–78

```
77 Возвращает Allocator
```

<a id="sym-986278"></a>

## TraceServices::FTimelineStatistics::TAggregationResult::GetMap

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 80 · function

```
TSparseMap<KeyType,ValueType> & TraceServices::FTimelineStatistics::TAggregationResult::GetMap()
```

Границы Ctags · строки 80–83

```
82 Возвращает Map
```

<a id="sym-986279"></a>

## TraceServices::FTimelineStatistics::TAggregationResult::GetMap

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 85 · function

```
const TSparseMap<KeyType,ValueType> & TraceServices::FTimelineStatistics::TAggregationResult::GetMap() const
```

Границы Ctags · строки 85–88

```
87 Возвращает Map
```

<a id="sym-986280"></a>

## TraceServices::FTimelineStatistics::CreateAggregation

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 101 · function

```
void TraceServices::FTimelineStatistics::CreateAggregation(const TArray<const TimelineType * > & Timelines,BucketMappingFunc BucketMapper,double IntervalStart,double IntervalEnd,TSharedPtr<FCancellationToken> CancellationToken,TAggregationResult<BucketKeyType,FAggregatedTimingStats> & Result)
```

AST · строки 101–148

```
109 Объявляет — TAggregationResult<BucketKeyType, FInternalAggregationEntry> InternalResult;
112 Перебор — for (const TimelineType* Timeline : Timelines)
114   Если (CancellationToken.IsValid() && CancellationToken->ShouldCancel())
116     Завершает вызов без значения
118   Вызывает ProcessTimeline(Timeline, BucketMapper, UpdateTotalMinMaxTimerAggregationStats, IntervalStart, IntervalEnd, InternalResult)
122 Объявляет — const bool bComputeMedian = true;
123 Если (bComputeMedian)
126   Перебор — for (auto& KV : InternalResult.GetMap())
128     Вызывает InitHistogram(KV.Value, InternalResult.GetAllocator())
132   Перебор — for (const TimelineType* Timeline : Timelines)
134     Если (CancellationToken.IsValid() && CancellationToken->ShouldCancel())
136       Завершает вызов без значения
138     Вызывает ProcessTimeline(Timeline, BucketMapper, UpdateHistogram, IntervalStart, IntervalEnd, InternalResult)
143 Перебор — for (auto& KV : InternalResult.GetMap())
145   Вызывает PostProcessTimerStats(KV.Value, bComputeMedian)
146   Вызывает Result.GetMap().Add(KV.Key, KV.Value.Stats)
```

<a id="sym-986281"></a>

## TraceServices::FTimelineStatistics::CreateFrameStatsAggregation

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 155 · function

```
void TraceServices::FTimelineStatistics::CreateFrameStatsAggregation(const TArray<const TimelineType * > & Timelines,BucketMappingFunc BucketMapper,const TArray<FFrameData> & Frames,TSharedPtr<FCancellationToken> CancellationToken,TAggregationResult<BucketKeyType,FAggregatedTimingStats> & Result,double RatioOfThreadsToUse)
```

AST · строки 155–361

```
163 Объявляет — int32 FramesNum = Frames.Num();
164 Если (FramesNum == 0)
166   Завершает вызов без значения
169 Объявляет — TAggregationResult<BucketKeyType, FInternalFrameAggregationEntry> GlobalResult;
170 Объявляет — TAggregationResult<BucketKeyType, FAggregatedTimingStats> InitialTimerMap;
172 Объявляет — double StartTime = Frames[0].StartTime;
173 Объявляет — double EndTime = Frames[FramesNum - 1].EndTime;
177 Перебор — for (const TimelineType* Timeline : Timelines)
179   Вызывает GatherKeysFromTimeline(Timeline, BucketMapper, StartTime, EndTime, InitialTimerMap)
183 Объявляет — constexpr int64 MaxSize = 5 * 100 * 1000 * 1000;
184 Объявляет — bool bComputeMedian = InitialTimerMap.GetMap().Num() * (int64)FramesNum < MaxSize;
186 Перебор — for (auto& KV : InitialTimerMap.GetMap())
188   Объявляет — FInternalFrameAggregationEntry Entry;
189   Если (bComputeMedian)
191     Вызывает Entry.FrameInclusiveTimes.AddUninitialized(Frames.Num())
192     Вызывает Entry.FrameExclusiveTimes.AddUninitialized(Frames.Num())
194   Записывает в Entry.Inner.Stats значение KV.Value
195   Вызывает GlobalResult.GetMap().Add(KV.Key, MoveTemp(Entry))
198 Объявляет — TQueue<TSharedPtr<TAggregationResult<BucketKeyType, FAggregatedTimingStats>>, EQueueMode::Mpsc> FrameResultsQueue;
200 Объявляет — int32 NumTasks = FMath::Max(1, (int32)((float)GThreadPool->GetNumThreads() * RatioOfThreadsToUse));
201 Записывает в NumTasks значение FMath::Min((int32)NumTasks, Frames.Num())
202 Объявляет — int32 FramesPerTask = Frames.Num() / NumTasks;
203 Объявляет — int32 ExtraFrameTasks = Frames.Num() - NumTasks * FramesPerTask;
205 Объявляет — int32 StartIndex = 0;
206 Объявляет — int32 EndIndex = FramesPerTask + (ExtraFrameTasks > 0 ? 1 : 0);
207 Операция — --ExtraFrameTasks
209 Объявляет — TArray<UE::Tasks::TTask<void>> AsyncTasks;
210 Цикл — for (int32 Index = 0; Index < NumTasks; ++Index)
212   Вызывает AsyncTasks.Add(UE::Tasks::Launch(UE_SOURCE_LOCATION, [StartIndex, EndIndex, &Timelines, bComputeMedian, BucketMapper, &Frames, &FrameResultsQueue, &InitialTimerMap, &GlobalResult, CancellationToken]() { if (CancellationToken.IsValid() && CancellationToken->ShouldCancel()) { return; } TSharedPtr<TAggregationResult<BucketKeyType, FAggregatedTimingStats>> TaskResult = MakeShared<TAggregationResult<BucketKeyType, FAggregatedTimingStats>>(InitialTimerMap.GetMap()); TAggregationResult<BucketKeyType, FAggregatedTimingStats> FrameResult(InitialTimerMap.GetMap()); for (int FrameIndex = StartIndex; FrameIndex < EndIndex; ++FrameIndex) { if (CancellationToken.IsValid() && CancellationToken->ShouldCancel()) { return; } // Compute instance count and total/min/max inclusive/exclusive times for each timer. for (const TimelineType* Timeline : Timelines) { ProcessTimelineForFrameStats(Timeline, BucketMapper, UpdateTotalMinMaxTimerStats, Frames[FrameIndex].StartTime, Frames[FrameIndex].EndTime, FrameResult); } typename TSparseMap<BucketKeyType, FAggregatedTimingStats>::TIterator FrameResultIterator(FrameResult.GetMap()); typename TSparseMap<BucketKeyType, FAggregatedTimingStats>::TIterator TaskResultIterator(TaskResult->GetMap()); typename TSparseMap<BucketKeyType, FInternalFrameAggregationEntry>::TIterator GlobalResultIterator(GlobalResult.GetMap()); while (FrameResultIterator) { check(FrameResultIterator->Key == TaskResultIterator->Key); check(GlobalResultIterator->Key == TaskResultIterator->Key); FAggregatedTimingStats& FrameStats = FrameResultIterator->Value; FAggregatedTimingStats& TaskResultStats = TaskResultIterator->Value; TaskResultStats.InstanceCount += FrameStats.InstanceCount; TaskResultStats.TotalInclusiveTime += FrameStats.TotalInclusiveTime; TaskResultStats.MinInclusiveTime = FMath::Min(TaskResultStats.MinInclusiveTime, FrameStats.TotalInclusiveTime); TaskResultStats.MaxInclusiveTime = FMath::Max(TaskResultStats.MaxInclusiveTime, FrameStats.TotalInclusiveTime); TaskResultStats.TotalExclusiveTime += FrameStats.TotalExclusiveTime; TaskResultStats.MinExclusiveTime = FMath::Min(TaskResultStats.MinExclusiveTime, FrameStats.TotalExclusiveTime); TaskResultStats.MaxExclusiveTime = FMath::Max(TaskResultStats.MaxExclusiveTime, FrameStats.TotalExclusiveTime); if (bComputeMedian) { FInternalFrameAggregationEntry& GlobalResultValue = GlobalResultIterator->Value; GlobalResultValue.FrameInclusiveTimes[FrameIndex] = FrameStats.TotalInclusiveTime; GlobalResultValue.FrameExclusiveTimes[FrameIndex] = FrameStats.TotalExclusiveTime; } // Reset the per frame stats. FrameStats = FAggregatedTimingStats(); ++FrameResultIterator; ++TaskResultIterator; ++GlobalResultIterator; } } FrameResultsQueue.Enqueue(MoveTemp(TaskResult)); }))
276   Записывает в StartIndex значение EndIndex
277   Записывает в EndIndex значение StartIndex + FramesPerTask + (ExtraFrameTasks > 0 ? 1 : 0)
278   Операция — --ExtraFrameTasks
281 Вызывает check(StartIndex == Frames.Num())
283 Объявляет — int ProcessedResults = 0;
284 Цикл с условием — while (ProcessedResults < NumTasks)
286   Если (CancellationToken.IsValid() && CancellationToken->ShouldCancel())
288     Вызывает UE::Tasks::Wait(AsyncTasks)
289     Завершает вызов без значения
292   Если (FrameResultsQueue.IsEmpty())
294     Вызывает FPlatformProcess::SleepNoStats(0.1f)
295     Переходит к следующей итерации — continue;
298   Объявляет — TSharedPtr<TAggregationResult<BucketKeyType, FAggregatedTimingStats>> TaskResult;
299   Вызывает ensure(FrameResultsQueue.Dequeue(TaskResult))
300   Операция — ++ProcessedResults
302   Объявляет — typename TSparseMap<BucketKeyType, FAggregatedTimingStats>::TIterator TaskResultIterator(TaskResult->GetMap());
303   Объявляет — typename TSparseMap<BucketKeyType, FInternalFrameAggregationEntry>::TIterator ResultIterator(GlobalResult.GetMap());
304   Цикл с условием — while (ResultIterator)
306     Вызывает check(ResultIterator->Key == TaskResultIterator->Key)
308     Объявляет — FAggregatedTimingStats& TaskStats = TaskResultIterator->Value;
309     Объявляет — FAggregatedTimingStats& ResultStats = ResultIterator->Value.Inner.Stats;
311     Обновляет ResultStats.InstanceCount операцией += с TaskStats.InstanceCount
313     Обновляет ResultStats.TotalInclusiveTime операцией += с TaskStats.TotalInclusiveTime
314     Записывает в ResultStats.MinInclusiveTime значение FMath::Min(ResultStats.MinInclusiveTime, TaskStats.MinInclusiveTime)
315     Записывает в ResultStats.MaxInclusiveTime значение FMath::Max(ResultStats.MaxInclusiveTime, TaskStats.MaxInclusiveTime)
317     Обновляет ResultStats.TotalExclusiveTime операцией += с TaskStats.TotalExclusiveTime
318     Записывает в ResultStats.MinExclusiveTime значение FMath::Min(ResultStats.MinExclusiveTime, TaskStats.MinExclusiveTime)
319     Записывает в ResultStats.MaxExclusiveTime значение FMath::Max(ResultStats.MaxExclusiveTime, TaskStats.MaxExclusiveTime)
321     Операция — ++TaskResultIterator
322     Операция — ++ResultIterator
326 Если (bComputeMedian)
329   Перебор — for (auto& KV : GlobalResult.GetMap())
331     Объявляет — FInternalFrameAggregationEntry& FrameEntry = KV.Value;
332     Объявляет — FInternalAggregationEntry& AggregationEntry = FrameEntry.Inner;
334     Если (AggregationEntry.Stats.InstanceCount == 0)
337       Переходит к следующей итерации — continue;
340     Вызывает InitHistogram(AggregationEntry, GlobalResult.GetAllocator())
342     Цикл — for (int32 Index = 0; Index < FramesNum; ++Index)
344       Вызывает UpdateHistogram(AggregationEntry, FrameEntry.FrameInclusiveTimes[Index], FrameEntry.FrameExclusiveTimes[Index])
347     Вызывает ComputeMedianFromHistogram(AggregationEntry)
351 Перебор — for (auto& KV : GlobalResult.GetMap())
353   Объявляет — FAggregatedTimingStats& Stats = KV.Value.Inner.Stats;
355   Записывает в Stats.AverageInclusiveTime значение Stats.TotalInclusiveTime / FramesNum
356   Записывает в Stats.AverageExclusiveTime значение Stats.TotalExclusiveTime / FramesNum
357   Записывает в Stats.AverageInstanceCount значение static_cast<double>(Stats.InstanceCount) / FramesNum
359   Вызывает Result.GetMap().Add(KV.Key, Stats)
```

<a id="sym-986282"></a>

## TraceServices::FTimelineStatistics::CreateFrameStatsAggregation::__anon93ffffb60102

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 214 · function

```
TraceServices::FTimelineStatistics::CreateFrameStatsAggregation::__anon93ffffb60102()
```

Лямбда AST · строки 214–274

```
213 Захват лямбды — [StartIndex, EndIndex, &Timelines, bComputeMedian, BucketMapper, &Frames, &FrameResultsQueue, &InitialTimerMap, &GlobalResult, CancellationToken]
215 Если (CancellationToken.IsValid() && CancellationToken->ShouldCancel())
217   Завершает вызов без значения
220 Объявляет — TSharedPtr<TAggregationResult<BucketKeyType, FAggregatedTimingStats>> TaskResult = MakeShared<TAggregationResult<BucketKeyType, FAggregatedTimingStats>>(InitialTimerMap.GetMap());
221 Объявляет — TAggregationResult<BucketKeyType, FAggregatedTimingStats> FrameResult(InitialTimerMap.GetMap());
223 Цикл — for (int FrameIndex = StartIndex; FrameIndex < EndIndex; ++FrameIndex)
225   Если (CancellationToken.IsValid() && CancellationToken->ShouldCancel())
227     Завершает вызов без значения
231   Перебор — for (const TimelineType* Timeline : Timelines)
233     Вызывает ProcessTimelineForFrameStats(Timeline, BucketMapper, UpdateTotalMinMaxTimerStats, Frames[FrameIndex].StartTime, Frames[FrameIndex].EndTime, FrameResult)
236   Объявляет — typename TSparseMap<BucketKeyType, FAggregatedTimingStats>::TIterator FrameResultIterator(FrameResult.GetMap());
237   Объявляет — typename TSparseMap<BucketKeyType, FAggregatedTimingStats>::TIterator TaskResultIterator(TaskResult->GetMap());
238   Объявляет — typename TSparseMap<BucketKeyType, FInternalFrameAggregationEntry>::TIterator GlobalResultIterator(GlobalResult.GetMap());
239   Цикл с условием — while (FrameResultIterator)
241     Вызывает check(FrameResultIterator->Key == TaskResultIterator->Key)
242     Вызывает check(GlobalResultIterator->Key == TaskResultIterator->Key)
244     Объявляет — FAggregatedTimingStats& FrameStats = FrameResultIterator->Value;
245     Объявляет — FAggregatedTimingStats& TaskResultStats = TaskResultIterator->Value;
247     Обновляет TaskResultStats.InstanceCount операцией += с FrameStats.InstanceCount
249     Обновляет TaskResultStats.TotalInclusiveTime операцией += с FrameStats.TotalInclusiveTime
250     Записывает в TaskResultStats.MinInclusiveTime значение FMath::Min(TaskResultStats.MinInclusiveTime, FrameStats.TotalInclusiveTime)
251     Записывает в TaskResultStats.MaxInclusiveTime значение FMath::Max(TaskResultStats.MaxInclusiveTime, FrameStats.TotalInclusiveTime)
253     Обновляет TaskResultStats.TotalExclusiveTime операцией += с FrameStats.TotalExclusiveTime
254     Записывает в TaskResultStats.MinExclusiveTime значение FMath::Min(TaskResultStats.MinExclusiveTime, FrameStats.TotalExclusiveTime)
255     Записывает в TaskResultStats.MaxExclusiveTime значение FMath::Max(TaskResultStats.MaxExclusiveTime, FrameStats.TotalExclusiveTime)
257     Если (bComputeMedian)
259       Объявляет — FInternalFrameAggregationEntry& GlobalResultValue = GlobalResultIterator->Value;
260       Записывает в GlobalResultValue.FrameInclusiveTimes[FrameIndex] значение FrameStats.TotalInclusiveTime
261       Записывает в GlobalResultValue.FrameExclusiveTimes[FrameIndex] значение FrameStats.TotalExclusiveTime
265     Записывает в FrameStats значение FAggregatedTimingStats()
267     Операция — ++FrameResultIterator
268     Операция — ++TaskResultIterator
269     Операция — ++GlobalResultIterator
273 Вызывает FrameResultsQueue.Enqueue(MoveTemp(TaskResult))
```

<a id="sym-986283"></a>

## TraceServices::FTimelineStatistics::FInternalAggregationEntry::FInternalAggregationEntry

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 366 · prototype

```
TraceServices::FTimelineStatistics::FInternalAggregationEntry::FInternalAggregationEntry()
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-986284"></a>

## TraceServices::FTimelineStatistics::FInternalAggregationEntry::~FInternalAggregationEntry

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 367 · prototype

```
TraceServices::FTimelineStatistics::FInternalAggregationEntry::~FInternalAggregationEntry()
```

[Разбор связанной реализации](symbols-0987.md#sym-986265)

<a id="sym-986285"></a>

## TraceServices::FTimelineStatistics::ProcessTimeline

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 392 · function

```
void TraceServices::FTimelineStatistics::ProcessTimeline(const TimelineType * Timeline,BucketMappingFunc BucketMapper,CallbackType Callback,double IntervalStart,double IntervalEnd,TAggregationResult<BucketKeyType,FInternalAggregationEntry> & InternalResult)
```

AST · строки 392–451

```
400 Операция — struct FStackEntry { double StartTime; double ExclusiveTime; BucketKeyType BucketKey; }
407 Объявляет — TArray<FStackEntry> Stack;
408 Вызывает Stack.Reserve(1024)
409 Объявляет — double LastTime = 0.0;
410 Вызывает Timeline->EnumerateEvents(IntervalStart, IntervalEnd, [BucketMapper, Callback, IntervalStart, IntervalEnd, &Stack, &LastTime, &InternalResult] (bool IsEnter, double Time, const typename TimelineType::EventType& Event) { Time = FMath::Clamp(Time, IntervalStart, IntervalEnd); BucketKeyType BucketKey = BucketMapper(Event); if (Stack.Num()) { FStackEntry& StackEntry = Stack.Top(); StackEntry.ExclusiveTime += Time - LastTime; } LastTime = Time; if (IsEnter) { FStackEntry& StackEntry = Stack.AddDefaulted_GetRef(); StackEntry.StartTime = Time; StackEntry.ExclusiveTime = 0.0; StackEntry.BucketKey = BucketKey; InternalResult.GetMap().FindOrAdd(BucketKey); } else { check(Stack.Num() > 0); FStackEntry& StackEntry = Stack.Last(); double EventInclusiveTime = Time - StackEntry.StartTime; check(EventInclusiveTime >= 0.0); double EventExclusiveTime = StackEntry.ExclusiveTime; check(EventExclusiveTime >= 0.0 && EventExclusiveTime <= EventInclusiveTime); Stack.Pop(EAllowShrinking::No); double EventNonRecursiveInclusiveTime = EventInclusiveTime; for (const FStackEntry& AncestorStackEntry : Stack) { if (AncestorStackEntry.BucketKey == BucketKey) { EventNonRecursiveInclusiveTime = 0.0; } } Callback(InternalResult.GetMap()[BucketKey], EventNonRecursiveInclusiveTime, EventExclusiveTime); } return EEventEnumerate::Continue; })
```

<a id="sym-986286"></a>

## TraceServices::FTimelineStatistics::ProcessTimeline::__anon93ffffb60202

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 413 · function

```
TraceServices::FTimelineStatistics::ProcessTimeline::__anon93ffffb60202(bool IsEnter, double Time, const typename TimelineType::EventType& Event)
```

Лямбда AST · строки 413–450

```
411 Захват лямбды — [BucketMapper, Callback, IntervalStart, IntervalEnd, &Stack, &LastTime, &InternalResult]
414 Записывает в Time значение FMath::Clamp(Time, IntervalStart, IntervalEnd)
415 Объявляет — BucketKeyType BucketKey = BucketMapper(Event);
416 Если (Stack.Num())
418   Объявляет — FStackEntry& StackEntry = Stack.Top();
419   Обновляет StackEntry.ExclusiveTime операцией += с Time - LastTime
421 Записывает в LastTime значение Time
422 Если (IsEnter)
424   Объявляет — FStackEntry& StackEntry = Stack.AddDefaulted_GetRef();
425   Записывает в StackEntry.StartTime значение Time
426   Записывает в StackEntry.ExclusiveTime значение 0.0
427   Записывает в StackEntry.BucketKey значение BucketKey
428   Вызывает InternalResult.GetMap().FindOrAdd(BucketKey)
430 Иначе
432   Вызывает check(Stack.Num() > 0)
433   Объявляет — FStackEntry& StackEntry = Stack.Last();
434   Объявляет — double EventInclusiveTime = Time - StackEntry.StartTime;
435   Вызывает check(EventInclusiveTime >= 0.0)
436   Объявляет — double EventExclusiveTime = StackEntry.ExclusiveTime;
437   Вызывает check(EventExclusiveTime >= 0.0 && EventExclusiveTime <= EventInclusiveTime)
438   Вызывает Stack.Pop(EAllowShrinking::No)
439   Объявляет — double EventNonRecursiveInclusiveTime = EventInclusiveTime;
440   Перебор — for (const FStackEntry& AncestorStackEntry : Stack)
442     Если (AncestorStackEntry.BucketKey == BucketKey)
444       Записывает в EventNonRecursiveInclusiveTime значение 0.0
447   Вызывает Callback(InternalResult.GetMap()[BucketKey], EventNonRecursiveInclusiveTime, EventExclusiveTime)
449 Возвращает EEventEnumerate::Continue
```

<a id="sym-986287"></a>

## TraceServices::FTimelineStatistics::ProcessTimelineForFrameStats

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 459 · function

```
void TraceServices::FTimelineStatistics::ProcessTimelineForFrameStats(const TimelineType * Timeline,BucketMappingFunc BucketMapper,CallbackType Callback,double IntervalStart,double IntervalEnd,TAggregationResult<BucketKeyType,FAggregatedTimingStats> & InternalResult)
```

AST · строки 459–517

```
467 Операция — struct FStackEntry { double StartTime; double ExclusiveTime; BucketKeyType BucketKey; }
474 Объявляет — TArray<FStackEntry> Stack;
475 Вызывает Stack.Reserve(1024)
476 Объявляет — double LastTime = 0.0;
477 Вызывает Timeline->EnumerateEvents(IntervalStart, IntervalEnd, [BucketMapper, Callback, IntervalStart, IntervalEnd, &Stack, &LastTime, &InternalResult] (bool IsEnter, double Time, const typename TimelineType::EventType& Event) { Time = FMath::Clamp(Time, IntervalStart, IntervalEnd); BucketKeyType BucketKey = BucketMapper(Event); if (Stack.Num()) { FStackEntry& StackEntry = Stack.Top(); StackEntry.ExclusiveTime += Time - LastTime; } LastTime = Time; if (IsEnter) { FStackEntry& StackEntry = Stack.AddDefaulted_GetRef(); StackEntry.StartTime = Time; StackEntry.ExclusiveTime = 0.0; StackEntry.BucketKey = BucketKey; } else { check(Stack.Num() > 0); FStackEntry& StackEntry = Stack.Last(); double EventInclusiveTime = Time - StackEntry.StartTime; check(EventInclusiveTime >= 0.0); double EventExclusiveTime = StackEntry.ExclusiveTime; check(EventExclusiveTime >= 0.0 && EventExclusiveTime <= EventInclusiveTime); Stack.Pop(EAllowShrinking::No); double EventNonRecursiveInclusiveTime = EventInclusiveTime; for (const FStackEntry& AncestorStackEntry : Stack) { if (AncestorStackEntry.BucketKey == BucketKey) { EventNonRecursiveInclusiveTime = 0.0; } } Callback(InternalResult.GetMap()[BucketKey], EventNonRecursiveInclusiveTime, EventExclusiveTime); } return EEventEnumerate::Continue; })
```

<a id="sym-986288"></a>

## TraceServices::FTimelineStatistics::ProcessTimelineForFrameStats::__anon93ffffb60302

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 480 · function

```
TraceServices::FTimelineStatistics::ProcessTimelineForFrameStats::__anon93ffffb60302(bool IsEnter, double Time, const typename TimelineType::EventType& Event)
```

Лямбда AST · строки 480–516

```
478 Захват лямбды — [BucketMapper, Callback, IntervalStart, IntervalEnd, &Stack, &LastTime, &InternalResult]
481 Записывает в Time значение FMath::Clamp(Time, IntervalStart, IntervalEnd)
482 Объявляет — BucketKeyType BucketKey = BucketMapper(Event);
483 Если (Stack.Num())
485   Объявляет — FStackEntry& StackEntry = Stack.Top();
486   Обновляет StackEntry.ExclusiveTime операцией += с Time - LastTime
488 Записывает в LastTime значение Time
489 Если (IsEnter)
491   Объявляет — FStackEntry& StackEntry = Stack.AddDefaulted_GetRef();
492   Записывает в StackEntry.StartTime значение Time
493   Записывает в StackEntry.ExclusiveTime значение 0.0
494   Записывает в StackEntry.BucketKey значение BucketKey
496 Иначе
498   Вызывает check(Stack.Num() > 0)
499   Объявляет — FStackEntry& StackEntry = Stack.Last();
500   Объявляет — double EventInclusiveTime = Time - StackEntry.StartTime;
501   Вызывает check(EventInclusiveTime >= 0.0)
502   Объявляет — double EventExclusiveTime = StackEntry.ExclusiveTime;
503   Вызывает check(EventExclusiveTime >= 0.0 && EventExclusiveTime <= EventInclusiveTime)
504   Вызывает Stack.Pop(EAllowShrinking::No)
505   Объявляет — double EventNonRecursiveInclusiveTime = EventInclusiveTime;
506   Перебор — for (const FStackEntry& AncestorStackEntry : Stack)
508     Если (AncestorStackEntry.BucketKey == BucketKey)
510       Записывает в EventNonRecursiveInclusiveTime значение 0.0
513   Вызывает Callback(InternalResult.GetMap()[BucketKey], EventNonRecursiveInclusiveTime, EventExclusiveTime)
515 Возвращает EEventEnumerate::Continue
```

<a id="sym-986289"></a>

## TraceServices::FTimelineStatistics::GatherKeysFromTimeline

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 524 · function

```
void TraceServices::FTimelineStatistics::GatherKeysFromTimeline(const TimelineType * Timeline,BucketMappingFunc BucketMapper,double IntervalStart,double IntervalEnd,TAggregationResult<BucketKeyType,FAggregatedTimingStats> & InternalResult)
```

AST · строки 524–544

```
531 Вызывает Timeline->EnumerateEvents(IntervalStart, IntervalEnd, [BucketMapper, IntervalStart, IntervalEnd, &InternalResult] (bool IsEnter, double Time, const typename TimelineType::EventType& Event) { BucketKeyType BucketKey = BucketMapper(Event); if (IsEnter) { InternalResult.GetMap().FindOrAdd(BucketKey); } return EEventEnumerate::Continue; })
```

<a id="sym-986290"></a>

## TraceServices::FTimelineStatistics::GatherKeysFromTimeline::__anon93ffffb60402

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 534 · function

```
TraceServices::FTimelineStatistics::GatherKeysFromTimeline::__anon93ffffb60402(bool IsEnter, double Time, const typename TimelineType::EventType& Event)
```

Лямбда AST · строки 534–543

```
532 Захват лямбды — [BucketMapper, IntervalStart, IntervalEnd, &InternalResult]
535 Объявляет — BucketKeyType BucketKey = BucketMapper(Event);
537 Если (IsEnter)
539   Вызывает InternalResult.GetMap().FindOrAdd(BucketKey)
542 Возвращает EEventEnumerate::Continue
```

<a id="sym-986291"></a>

## TraceServices::FTimelineStatistics::UpdateTotalMinMaxTimerAggregationStats

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 546 · prototype

```
void TraceServices::FTimelineStatistics::UpdateTotalMinMaxTimerAggregationStats(FInternalAggregationEntry & AggregationEntry,double InclTime,double ExclTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-986292"></a>

## TraceServices::FTimelineStatistics::UpdateTotalMinMaxTimerStats

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 547 · prototype

```
void TraceServices::FTimelineStatistics::UpdateTotalMinMaxTimerStats(FAggregatedTimingStats & Stats,double InclTime,double ExclTime)
```

[Разбор связанной реализации](symbols-0987.md#sym-986267)

<a id="sym-986293"></a>

## TraceServices::FTimelineStatistics::InitHistogram

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 548 · prototype

```
void TraceServices::FTimelineStatistics::InitHistogram(FInternalAggregationEntry & AggregationEntry,ILinearAllocator & Allocator)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 128](symbols-0987.md#sym-986280) · [строка 340](symbols-0987.md#sym-986281)

<a id="sym-986294"></a>

## TraceServices::FTimelineStatistics::UpdateHistogram

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 549 · prototype

```
void TraceServices::FTimelineStatistics::UpdateHistogram(FInternalAggregationEntry & AggregationEntry,double InclTime,double ExclTime)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 344](symbols-0987.md#sym-986281)

<a id="sym-986295"></a>

## TraceServices::FTimelineStatistics::ComputeMedianFromHistogram

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 550 · prototype

```
void TraceServices::FTimelineStatistics::ComputeMedianFromHistogram(FInternalAggregationEntry & AggregationEntry)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 220](symbols-0987.md#sym-986271) · [строка 347](symbols-0987.md#sym-986281)

<a id="sym-986296"></a>

## TraceServices::FTimelineStatistics::PostProcessTimerStats

Source/Developer/TraceServices/Private/Common/TimelineStatistics.h, строка 551 · prototype

```
void TraceServices::FTimelineStatistics::PostProcessTimerStats(FInternalAggregationEntry & AggregationEntry,bool bComputeMedian)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 145](symbols-0987.md#sym-986280)

<a id="sym-986297"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceServices/Private/Common/Utils.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogTraceServices)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-986298"></a>

## TraceServices::Table2Csv

Source/Developer/TraceServices/Private/Common/Utils.cpp, строка 18 · function

```
bool TraceServices::Table2Csv(const IUntypedTable & Table,const TCHAR * Filename)
```

AST · строки 18–84

```
20 Объявляет — TUniquePtr<FArchive> OutputFile(IFileManager::Get().CreateFileWriter(Filename));
21 Если (!OutputFile.IsValid())
23   Возвращает false
26 Объявляет — FString Header;
27 Объявляет — const ITableLayout& Layout = Table.GetLayout();
28 Объявляет — const uint64 ColumnCount = Layout.GetColumnCount();
29 Цикл — for (uint64 ColumnIndex = 0; ColumnIndex < ColumnCount; ++ColumnIndex)
31   Обновляет Header операцией += с Layout.GetColumnName(ColumnIndex)
32   Если (ColumnIndex < ColumnCount - 1)
34     Обновляет Header операцией += с TEXT(",")
36   Иначе
38     Обновляет Header операцией += с TEXT("\n")
41 Объявляет — auto AnsiHeader = StringCast<ANSICHAR>(*Header);
42 Вызывает OutputFile->Serialize((void*)AnsiHeader.Get(), AnsiHeader.Length())
43 Объявляет — TUniquePtr<IUntypedTableReader> TableReader(Table.CreateReader());
44 Цикл — for (; TableReader->IsValid(); TableReader->NextRow())
46   Объявляет — FString Line;
47   Цикл — for (uint64 ColumnIndex = 0; ColumnIndex < ColumnCount; ++ColumnIndex)
49     Выбор ветви — switch (Layout.GetColumnType(ColumnIndex))
51       Ветка TableColumnType_Bool
52         Обновляет Line операцией += с TableReader->GetValueBool(ColumnIndex) ? "true" : "false"
53         Выходит из ближайшего цикла или switch — break;
54       Ветка TableColumnType_Int
55         Обновляет Line операцией += с FString::Printf(TEXT("%lld"), TableReader->GetValueInt(ColumnIndex))
56         Выходит из ближайшего цикла или switch — break;
57       Ветка TableColumnType_Float
58         Обновляет Line операцией += с FString::Printf(TEXT("%f"), TableReader->GetValueFloat(ColumnIndex))
59         Выходит из ближайшего цикла или switch — break;
60       Ветка TableColumnType_Double
61         Обновляет Line операцией += с FString::Printf(TEXT("%f"), TableReader->GetValueDouble(ColumnIndex))
62         Выходит из ближайшего цикла или switch — break;
63       Ветка TableColumnType_CString
64         Объявляет — FString ValueString = TableReader->GetValueCString(ColumnIndex);
65         Вызывает ValueString.ReplaceInline(TEXT(","), TEXT(" "))
66         Обновляет Line операцией += с ValueString
67         Выходит из ближайшего цикла или switch — break;
69     Если (ColumnIndex < ColumnCount - 1)
71       Обновляет Line операцией += с TEXT(",")
73     Иначе
75       Обновляет Line операцией += с TEXT("\n")
78   Объявляет — auto AnsiLine = StringCast<ANSICHAR>(*Line);
79   Вызывает OutputFile->Serialize((void*)AnsiLine.Get(), AnsiLine.Length())
81 Вызывает OutputFile->Close()
83 Возвращает true
```

<a id="sym-986299"></a>

## TraceServices::StringFormat

Source/Developer/TraceServices/Private/Common/Utils.cpp, строка 86 · function

```
void TraceServices::StringFormat(TCHAR * Out,uint64 MaxOut,TCHAR * Temp,uint64 MaxTemp,const TCHAR * FormatString,const uint8 * FormatArgs)
```

Передаёт управление FFormatArgsHelper::Format с аргументами Out, MaxOut, Temp, MaxTemp, FormatString, FormatArgs. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает FFormatArgsHelper::Format(Out, MaxOut, Temp, MaxTemp, FormatString, FormatArgs)
```

<a id="sym-986300"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceServices/Private/Common/Utils.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTraceServices,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-986301"></a>

## TraceServices::FTraceAnalyzerUtils::Decode7bit

Source/Developer/TraceServices/Private/Common/Utils.h, строка 15 · function

```
uint64 TraceServices::FTraceAnalyzerUtils::Decode7bit(const uint8 * & BufferPtr)
```

AST · строки 15–28

```
17 Объявляет — uint64 Value = 0;
18 Объявляет — uint64 ByteIndex = 0;
19 Объявляет — bool HasMoreBytes;
20 Тело цикла — do
22   Объявляет — uint8 ByteValue = *BufferPtr++;
23   Записывает в HasMoreBytes значение ByteValue & 0x80
24   Обновляет Value операцией |= с uint64(ByteValue & 0x7f) << (ByteIndex * 7)
25   Операция — ++ByteIndex
20 Условие продолжения — (HasMoreBytes)
27 Возвращает Value
```

<a id="sym-986302"></a>

## TraceServices::FTraceAnalyzerUtils::DecodeZigZag

Source/Developer/TraceServices/Private/Common/Utils.h, строка 30 · function

```
int64 TraceServices::FTraceAnalyzerUtils::DecodeZigZag(const uint8 * & BufferPtr)
```

AST · строки 30–34

```
32 Объявляет — uint64 Z = Decode7bit(BufferPtr);
33 Возвращает (Z & 1) ? (Z >> 1) ^ -1 : (Z >> 1)
```

<a id="sym-986303"></a>

## TraceServices::FTraceAnalyzerUtils::GetThreadIdField

Source/Developer/TraceServices/Private/Common/Utils.h, строка 36 · function

```
uint32 TraceServices::FTraceAnalyzerUtils::GetThreadIdField(const UE::Trace::IAnalyzer::FOnEventContext & Context,const ANSICHAR * FieldName="ThreadId")
```

AST · строки 36–47

```
43 Объявляет — static const uint32 Bias = 0x70000000;
44 Объявляет — uint32 ThreadId = Context.EventData.GetValue<uint32>(FieldName, 0);
45 Обновляет ThreadId операцией |= с ThreadId ? Bias : Context.ThreadInfo.GetId()
46 Возвращает ThreadId
```

<a id="sym-986304"></a>

## TraceServices::FAllocMap::FAllocMap

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 17 · function

```
TraceServices::FAllocMap::FAllocMap()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-986305"></a>

## TraceServices::FAllocMap::~FAllocMap

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 21 · function

```
TraceServices::FAllocMap::~FAllocMap()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Empty()
```

<a id="sym-986306"></a>

## TraceServices::FAllocMap::Empty

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 26 · function

```
void TraceServices::FAllocMap::Empty(SizeType ExpectedNumElements=0)
```

AST · строки 26–30

```
28 Вызывает DestructAllocs()
29 Вызывает AllocsMap.Empty(ExpectedNumElements)
```

<a id="sym-986307"></a>

## TraceServices::FAllocMap::Reset

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 32 · function

```
void TraceServices::FAllocMap::Reset()
```

AST · строки 32–36

```
34 Вызывает DestructAllocs()
35 Вызывает AllocsMap.Reset()
```

<a id="sym-986308"></a>

## TraceServices::FAllocMap::Num

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 38 · function

```
SizeType TraceServices::FAllocMap::Num() const
```

Возвращает результат AllocsMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает AllocsMap.Num()
```

<a id="sym-986309"></a>

## TraceServices::FAllocMap::FindRef

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 45 · function

```
FAllocationItem * TraceServices::FAllocMap::FindRef(uint64 Address) const
```

Возвращает результат AllocsMap.FindRef с аргументами Address. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает AllocsMap.FindRef(Address)
```

<a id="sym-986310"></a>

## TraceServices::FAllocMap::FindRange

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 52 · function

```
FAllocationItem * TraceServices::FAllocMap::FindRange(uint64 Address) const
```

AST · строки 52–62

```
54 Перебор — for (const auto& Alloc : AllocsMap)
56   Если (Alloc.Value->IsContained(Address))
58     Возвращает Alloc.Value
61 Возвращает nullptr
```

<a id="sym-986311"></a>

## TraceServices::FAllocMap::Enumerate

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 64 · function

```
void TraceServices::FAllocMap::Enumerate(TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

AST · строки 64–70

```
66 Перебор — for (const auto& KV : AllocsMap)
68   Вызывает Callback(*KV.Value)
```

<a id="sym-986312"></a>

## TraceServices::FAllocMap::Enumerate

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 72 · function

```
void TraceServices::FAllocMap::Enumerate(uint64 StartAddress,uint64 EndAddress,TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

AST · строки 72–82

```
74 Перебор — for (const auto& KV : AllocsMap)
76   Объявляет — const FAllocationItem& Allocation = *KV.Value;
77   Если (Allocation.Address >= StartAddress && Allocation.Address < EndAddress)
79     Вызывает Callback(Allocation)
```

<a id="sym-986313"></a>

## TraceServices::FAllocMap::Add

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 85 · function

```
void TraceServices::FAllocMap::Add(FAllocationItem * Alloc)
```

Передаёт управление AllocsMap.Add с аргументами Alloc->Address, Alloc. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает AllocsMap.Add(Alloc->Address, Alloc)
```

<a id="sym-986314"></a>

## TraceServices::FAllocMap::Remove

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 91 · function

```
FAllocationItem * TraceServices::FAllocMap::Remove(uint64 Address)
```

Границы Ctags · строки 91–99

```
93 Объявляет — FAllocationItem* RemovedLongLivingAlloc;
94 Если (AllocsMap.RemoveAndCopyValue(Address, RemovedLongLivingAlloc))
96   Возвращает RemovedLongLivingAlloc
98 Возвращает nullptr
```

<a id="sym-986315"></a>

## TraceServices::FAllocMap::DestructAllocs

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 102 · function

```
void TraceServices::FAllocMap::DestructAllocs()
```

AST · строки 102–109

```
104 Перебор — for (const auto& KV : AllocsMap)
106   Объявляет — const FAllocationItem* Allocation = KV.Value;
107   Операция — delete Allocation
```

<a id="sym-986316"></a>

## TraceServices::FAllocMap::TAddressKeyFuncs::GetSetKey

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 118 · function

```
uint64 TraceServices::FAllocMap::TAddressKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 118–121

```
120 Возвращает Element.Key
```

<a id="sym-986317"></a>

## TraceServices::FAllocMap::TAddressKeyFuncs::Matches

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 123 · function

```
bool TraceServices::FAllocMap::TAddressKeyFuncs::Matches(uint64 A,uint64 B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 123–126

```
125 Возвращает A == B
```

<a id="sym-986318"></a>

## TraceServices::FAllocMap::TAddressKeyFuncs::GetKeyHash

Source/Developer/TraceServices/Private/Model/AllocMap.h, строка 128 · function

```
uint32 TraceServices::FAllocMap::TAddressKeyFuncs::GetKeyHash(uint64 Key)
```

Возвращает результат uint32 с аргументами Key >> 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает uint32(Key >> 6)
```

<a id="sym-986319"></a>

## TraceServices::FAllocationItem::IsContained

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 20 · function

```
bool TraceServices::FAllocationItem::IsContained(uint64 InAddress) const
```

AST · строки 20–23

```
22 Возвращает InAddress >= Address && InAddress < Address + GetSize()
```

<a id="sym-986320"></a>

## TraceServices::FAllocationItem::GetEndAddress

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 25 · function

```
uint64 TraceServices::FAllocationItem::GetEndAddress() const
```

AST · строки 25–28

```
27 Возвращает Address + GetSize()
```

<a id="sym-986321"></a>

## TraceServices::FAllocationItem::GetSize

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 30 · function

```
uint64 TraceServices::FAllocationItem::GetSize() const
```

AST · строки 30–33

```
32 Возвращает Size
```

<a id="sym-986322"></a>

## TraceServices::FAllocationItem::SetSize

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 35 · function

```
void TraceServices::FAllocationItem::SetSize(uint64 InSize)
```

AST · строки 35–39

```
37 Вызывает check((InSize & ~MaxSize) == 0)
38 Записывает в Size значение InSize
```

<a id="sym-986323"></a>

## TraceServices::FAllocationItem::GetAlignment

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 41 · function

```
uint32 TraceServices::FAllocationItem::GetAlignment() const
```

AST · строки 41–44

```
43 Возвращает AlignmentPow2 ? 1u << (AlignmentPow2 - 1) : 0u
```

<a id="sym-986324"></a>

## TraceServices::FAllocationItem::SetAlignment

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 46 · function

```
void TraceServices::FAllocationItem::SetAlignment(uint32 InAlignment)
```

AST · строки 46–50

```
48 Вызывает check(InAlignment == 0 || FMath::IsPowerOfTwo(InAlignment))
49 Записывает в AlignmentPow2 значение 32 - FMath::CountLeadingZeros(InAlignment)
```

<a id="sym-986325"></a>

## TraceServices::FAllocationItem::GetEventDistance

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 52 · function

```
uint32 TraceServices::FAllocationItem::GetEventDistance() const
```

AST · строки 52–55

```
54 Возвращает EndEventIndex - StartEventIndex
```

<a id="sym-986326"></a>

## TraceServices::FAllocationItem::SetStartEventIndex

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 57 · function

```
void TraceServices::FAllocationItem::SetStartEventIndex(uint32 EventIndex)
```

Выполняет присваивание StartEventIndex из EventIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в StartEventIndex значение EventIndex
```

<a id="sym-986327"></a>

## TraceServices::FAllocationItem::SetEndEventIndex

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 62 · function

```
void TraceServices::FAllocationItem::SetEndEventIndex(uint32 EventIndex)
```

AST · строки 62–66

```
64 Вызывает check(EventIndex > StartEventIndex)
65 Записывает в EndEventIndex значение EventIndex
```

<a id="sym-986328"></a>

## TraceServices::FAllocationItem::SetEndTime

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 68 · function

```
void TraceServices::FAllocationItem::SetEndTime(double Time)
```

AST · строки 68–72

```
70 Вызывает check(Time >= StartTime)
71 Записывает в EndTime значение Time
```

<a id="sym-986329"></a>

## TraceServices::FAllocationItem::SetAllocThreadId

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 74 · function

```
void TraceServices::FAllocationItem::SetAllocThreadId(uint32 ThreadId)
```

AST · строки 74–78

```
76 Вызывает check((ThreadId & ~MaxThreadId) == 0)
77 Записывает в AllocThreadId значение static_cast<uint16>(ThreadId)
```

<a id="sym-986330"></a>

## TraceServices::FAllocationItem::SetFreeThreadId

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 80 · function

```
void TraceServices::FAllocationItem::SetFreeThreadId(uint32 ThreadId)
```

AST · строки 80–84

```
82 Вызывает check((ThreadId & ~MaxThreadId) == 0)
83 Записывает в FreeThreadId значение static_cast<uint16>(ThreadId)
```

<a id="sym-986331"></a>

## TraceServices::FAllocationItem::GetHeapId

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 86 · function

```
HeapId TraceServices::FAllocationItem::GetHeapId() const
```

Возвращает результат HeapId с аргументами Heap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает HeapId(Heap)
```

<a id="sym-986332"></a>

## TraceServices::FAllocationItem::SetHeapId

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 91 · function

```
void TraceServices::FAllocationItem::SetHeapId(HeapId InHeapId)
```

AST · строки 91–95

```
93 Вызывает check((uint32(InHeapId) & ~MaxHeapId) == 0)
94 Записывает в Heap значение InHeapId
```

<a id="sym-986333"></a>

## TraceServices::FAllocationItem::GetFlags

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 97 · function

```
EMemoryTraceHeapAllocationFlags TraceServices::FAllocationItem::GetFlags() const
```

Возвращает результат EMemoryTraceHeapAllocationFlags с аргументами Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает EMemoryTraceHeapAllocationFlags(Flags)
```

<a id="sym-986334"></a>

## TraceServices::FAllocationItem::HasAnyFlags

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 102 · function

```
bool TraceServices::FAllocationItem::HasAnyFlags(EMemoryTraceHeapAllocationFlags Contains) const
```

AST · строки 102–105

```
104 Возвращает EnumHasAnyFlags(EMemoryTraceHeapAllocationFlags(Flags), Contains)
```

<a id="sym-986335"></a>

## TraceServices::FAllocationItem::IsHeap

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 107 · function

```
bool TraceServices::FAllocationItem::IsHeap() const
```

AST · строки 107–110

```
109 Возвращает (Flags & uint32(EMemoryTraceHeapAllocationFlags::Heap)) != 0
```

<a id="sym-986336"></a>

## TraceServices::FAllocationItem::IsSwap

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 112 · function

```
bool TraceServices::FAllocationItem::IsSwap() const
```

AST · строки 112–115

```
114 Возвращает (Flags & uint32(EMemoryTraceHeapAllocationFlags::Swap)) != 0
```

<a id="sym-986337"></a>

## TraceServices::FAllocationItem::SetFlags

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 117 · function

```
void TraceServices::FAllocationItem::SetFlags(EMemoryTraceHeapAllocationFlags InFlags)
```

AST · строки 117–121

```
119 Вызывает check((uint32(InFlags) & ~MaxFlagsValue) == 0)
120 Записывает в Flags значение uint32(InFlags)
```

<a id="sym-986338"></a>

## TraceServices::FAllocationItem::AddHeapFlag

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 123 · function

```
void TraceServices::FAllocationItem::AddHeapFlag()
```

AST · строки 123–126

```
125 Обновляет Flags операцией |= с uint32(EMemoryTraceHeapAllocationFlags::Heap)
```

<a id="sym-986339"></a>

## TraceServices::FAllocationItem::RemoveHeapFlag

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 128 · function

```
void TraceServices::FAllocationItem::RemoveHeapFlag()
```

AST · строки 128–131

```
130 Обновляет Flags операцией &= с ~uint32(EMemoryTraceHeapAllocationFlags::Heap)
```

<a id="sym-986340"></a>

## TraceServices::FAllocationItem::AddSwapFlag

Source/Developer/TraceServices/Private/Model/AllocationItem.h, строка 133 · function

```
void TraceServices::FAllocationItem::AddSwapFlag()
```

AST · строки 133–136

```
135 Обновляет Flags операцией |= с uint32(EMemoryTraceHeapAllocationFlags::Swap)
```

<a id="sym-986341"></a>

## TraceServices::FAllocationsProvider::ShouldIgnoreEvent

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 71 · function

```
bool TraceServices::FAllocationsProvider::ShouldIgnoreEvent(uint32 ThreadId,double Time,uint64 Address,HeapId RootHeapId,uint32 CallstackId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–92

```
91 Возвращает false
```

<a id="sym-986342"></a>

## TraceServices::IsAddressWatched

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 169 · function

```
bool TraceServices::IsAddressWatched(uint64 InAddress)
```

AST · строки 169–179

```
171 Цикл — for (int32 AddrIndex = 0; AddrIndex < UE_ARRAY_COUNT(GWatchAddresses); ++AddrIndex)
173   Если (GWatchAddresses[AddrIndex] == InAddress)
175     Возвращает true
178 Возвращает false
```

<a id="sym-986343"></a>

## TraceServices::FTagTracker::FTagTracker

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 190 · function

```
TraceServices::FTagTracker::FTagTracker(IAnalysisSession & InSession)
```

AST · строки 190–193

```
191 Инициализирует — : Session(InSession)
192 Пустое тело функции.
```

<a id="sym-986344"></a>

## TraceServices::FTagTracker::AddTagSpec

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 197 · function

```
void TraceServices::FTagTracker::AddTagSpec(TagIdType InTag,TagIdType InParentTag,const TCHAR * InDisplay)
```

AST · строки 197–315

```
199 Если (InTag == InvalidTagId)
201   Операция — ++NumErrors
202   Если (NumErrors <= MaxLogMessagesPerErrorType)
204     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Cannot add Tag spec ('%ls') with invalid id!", InDisplay)
206   Завершает вызов без значения
209 Если (!InDisplay || *InDisplay == TEXT('\0'))
211   Операция — ++NumErrors
212   Если (NumErrors <= MaxLogMessagesPerErrorType)
214     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Tag with id %u has invalid display name (ParentTag=%u)!", InTag, InParentTag)
216   Записывает в InDisplay значение TEXT("Unknown")
220 Если (FCString::Strcmp(InDisplay, TEXT("CustomName")) == 0)
222   Записывает в CustomNameTag значение InTag
225 Если (CustomNameTag != InvalidTagId && InParentTag == CustomNameTag)
227   Записывает в InParentTag значение InvalidTagId
230 Объявляет — const FTagEntry* TagEntry = TagMap.Find(InTag);
231 Если (!TagEntry)
233   Объявляет — const TCHAR* TagDisplayName;
234   Объявляет — const TCHAR* TagFullPath;
236   Объявляет — FStringView DisplayName(InDisplay);
237   Объявляет — int32 OutIndex;
238   Если (DisplayName.FindLastChar(TEXT('/'), OutIndex))
240     Вызывает DisplayName.RightChopInline(OutIndex + 1)
241     Записывает в TagDisplayName значение Session.StoreString(DisplayName)
242     Записывает в TagFullPath значение Session.StoreString(InDisplay)
246     Если (InParentTag == InvalidTagId)
248       Объявляет — const FStringView Parent = FPathViews::GetPathLeaf(FPathViews::GetPath(InDisplay));
249       Перебор — for (const auto& EntryPair : TagMap)
251         Объявляет — const uint32 Id = EntryPair.Get<0>();
252         Объявляет — const FTagEntry Entry = EntryPair.Get<1>();
253         Если (Parent.Equals(Entry.Display))
255           Записывает в InParentTag значение Id
256           Выходит из ближайшего цикла или switch — break;
260       Если (InParentTag == InvalidTagId)
262         Вызывает PendingTags.Emplace(InTag, Parent)
266   Иначе
268     Записывает в TagDisplayName значение Session.StoreString(DisplayName)
269     Объявляет — TStringBuilder<128> FullNameBuilder;
270     Вызывает BuildTagPath(FullNameBuilder, DisplayName, InParentTag)
271     Записывает в TagFullPath значение Session.StoreString(FullNameBuilder)
274   Объявляет — const FTagEntry& Entry = TagMap.Emplace(InTag, FTagEntry{ TagDisplayName, TagFullPath, InParentTag });
277   Перебор — for (const TTuple<TagIdType,FString>& Pending : PendingTags)
279     Объявляет — const TagIdType ReferencingId = Pending.Get<0>();
280     Объявляет — const FString& Name = Pending.Get<1>();
281     Если (DisplayName.Equals(Name))
283       Записывает в TagMap[ReferencingId].ParentTag значение InTag
287   Вызывает UE_LOGF(LogTraceServices, Verbose, "[MemAlloc] Added Tag '%ls' ('%ls') with id %u (ParentTag=%u).", Entry.Display, Entry.FullPath, InTag, InParentTag)
289 Иначе
291   Объявляет — FStringView DisplayName(InDisplay);
292   Объявляет — int32 OutIndex;
293   Если (DisplayName.FindLastChar(TEXT('/'), OutIndex))
295     Вызывает DisplayName.RightChopInline(OutIndex + 1)
298   Если (InParentTag == TagEntry->ParentTag && DisplayName.Equals(TagEntry->Display))
300     Операция — ++NumWarnings
301     Если (NumWarnings <= MaxLogMessagesPerWarningType)
303       Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Tag with id %u (ParentTag=%u, Display='%ls') was already added!", InTag, InParentTag, InDisplay)
306   Иначе
308     Операция — ++NumErrors
309     Если (NumErrors <= MaxLogMessagesPerErrorType)
311       Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Tag with id %u (ParentTag=%u, Display='%ls') was already added (ParentTag=%u, Display='%ls')!", InTag, InParentTag, InDisplay, TagEntry->ParentTag, TagEntry->Display)
```

<a id="sym-986345"></a>

## TraceServices::FTagTracker::BuildTagPath

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 319 · function

```
void TraceServices::FTagTracker::BuildTagPath(FStringBuilderBase & OutString,FStringView Name,TagIdType ParentTagId)
```

AST · строки 319–327

```
321 Если (const FTagEntry* ParentEntry = TagMap.Find(ParentTagId))
323   Вызывает BuildTagPath(OutString, ParentEntry->Display, ParentEntry->ParentTag)
324   Операция — OutString << TEXT("/")
326 Операция — OutString << Name
```

<a id="sym-986346"></a>

## TraceServices::FTagTracker::PushTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 331 · function

```
void TraceServices::FTagTracker::PushTag(uint32 InThreadId,uint8 InTracker,TagIdType InTag)
```

AST · строки 331–344

```
333 Объявляет — const uint32 TrackerThreadId = GetTrackerThreadId(InThreadId, InTracker);
334 Объявляет — FThreadState& State = TrackerThreadStates.FindOrAdd(TrackerThreadId);
335 Если (InTag == InvalidTagId)
337   Операция — ++NumErrors
338   Если (NumErrors <= MaxLogMessagesPerErrorType)
340     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Invalid Tag on Thread %u (Tracker=%u)!", InThreadId, uint32(InTracker))
343 Вызывает State.TagStack.Push({ InTag, ETagStackFlags::None })
```

<a id="sym-986347"></a>

## TraceServices::FTagTracker::PopTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 348 · function

```
void TraceServices::FTagTracker::PopTag(uint32 InThreadId,uint8 InTracker)
```

AST · строки 348–365

```
350 Объявляет — const uint32 TrackerThreadId = GetTrackerThreadId(InThreadId, InTracker);
351 Объявляет — FThreadState* State = TrackerThreadStates.Find(TrackerThreadId);
352 Если (State && !State->TagStack.IsEmpty())
354   Вызывает INSIGHTS_SLOW_CHECK(!State->TagStack.Top().IsPtrScope())
355   Вызывает State->TagStack.Pop()
357 Иначе
359   Операция — ++NumErrors
360   Если (NumErrors <= MaxLogMessagesPerErrorType)
362     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Tag stack on Thread %u (Tracker=%u) is already empty!", InThreadId, uint32(InTracker))
```

<a id="sym-986348"></a>

## TraceServices::FTagTracker::GetCurrentTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 369 · function

```
TagIdType TraceServices::FTagTracker::GetCurrentTag(uint32 InThreadId,uint8 InTracker) const
```

AST · строки 369–378

```
371 Объявляет — const uint32 TrackerThreadId = GetTrackerThreadId(InThreadId, InTracker);
372 Объявляет — const FThreadState* State = TrackerThreadStates.Find(TrackerThreadId);
373 Если (!State || State->TagStack.IsEmpty())
375   Возвращает 0
377 Возвращает State->TagStack.Top().Tag
```

<a id="sym-986349"></a>

## TraceServices::FTagTracker::GetTagString

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 382 · function

```
const TCHAR * TraceServices::FTagTracker::GetTagString(TagIdType InTag) const
```

AST · строки 382–386

```
384 Объявляет — const FTagEntry* Entry = TagMap.Find(InTag);
385 Возвращает Entry ? Entry->Display : TEXT("Unknown")
```

<a id="sym-986350"></a>

## TraceServices::FTagTracker::GetTagFullPath

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 390 · function

```
const TCHAR * TraceServices::FTagTracker::GetTagFullPath(TagIdType InTag) const
```

AST · строки 390–394

```
392 Объявляет — const FTagEntry* Entry = TagMap.Find(InTag);
393 Возвращает Entry ? Entry->FullPath : TEXT("Unknown")
```

<a id="sym-986351"></a>

## TraceServices::FTagTracker::EnumerateTags

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 398 · function

```
void TraceServices::FTagTracker::EnumerateTags(TFunctionRef<void (const TCHAR *,const TCHAR *,TagIdType,TagIdType)> Callback) const
```

AST · строки 398–406

```
400 Перебор — for (const auto& EntryPair : TagMap)
402   Объявляет — const TagIdType Id = EntryPair.Get<0>();
403   Объявляет — const FTagEntry& Entry = EntryPair.Get<1>();
404   Вызывает Callback(Entry.Display, Entry.FullPath, Id, Entry.ParentTag)
```

<a id="sym-986352"></a>

## TraceServices::FTagTracker::PushTagFromPtr

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 410 · function

```
void TraceServices::FTagTracker::PushTagFromPtr(uint32 InThreadId,uint8 InTracker,TagIdType InTag)
```

AST · строки 410–415

```
412 Объявляет — const uint32 TrackerThreadId = GetTrackerThreadId(InThreadId, InTracker);
413 Объявляет — FThreadState& State = TrackerThreadStates.FindOrAdd(TrackerThreadId);
414 Вызывает State.TagStack.Push({ InTag, ETagStackFlags::PtrScope })
```

<a id="sym-986353"></a>

## TraceServices::FTagTracker::PopTagFromPtr

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 419 · function

```
void TraceServices::FTagTracker::PopTagFromPtr(uint32 InThreadId,uint8 InTracker)
```

AST · строки 419–436

```
421 Объявляет — const uint32 TrackerThreadId = GetTrackerThreadId(InThreadId, InTracker);
422 Объявляет — FThreadState* State = TrackerThreadStates.Find(TrackerThreadId);
423 Если (State && !State->TagStack.IsEmpty())
425   Вызывает INSIGHTS_SLOW_CHECK(State->TagStack.Top().IsPtrScope())
426   Вызывает State->TagStack.Pop()
428 Иначе
430   Операция — ++NumErrors
431   Если (NumErrors <= MaxLogMessagesPerErrorType)
433     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Tag stack on Thread %u (Tracker=%u) is already empty!", InThreadId, uint32(InTracker))
```

<a id="sym-986354"></a>

## TraceServices::FTagTracker::HasTagFromPtrScope

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 440 · function

```
bool TraceServices::FTagTracker::HasTagFromPtrScope(uint32 InThreadId,uint8 InTracker) const
```

AST · строки 440–445

```
442 Объявляет — const uint32 TrackerThreadId = GetTrackerThreadId(InThreadId, InTracker);
443 Объявляет — const FThreadState* State = TrackerThreadStates.Find(TrackerThreadId);
444 Возвращает State && (State->TagStack.Num() > 0) && State->TagStack.Top().IsPtrScope()
```

<a id="sym-986355"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetStartEventIndex

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 451 · function

```
uint32 TraceServices::IAllocationsProvider::FAllocation::GetStartEventIndex() const
```

Границы Ctags · строки 451–455

```
453 Объявляет — const auto* Inner = (const FAllocationItem*)this;
454 Возвращает Inner->StartEventIndex
```

<a id="sym-986356"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetEndEventIndex

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 459 · function

```
uint32 TraceServices::IAllocationsProvider::FAllocation::GetEndEventIndex() const
```

Границы Ctags · строки 459–463

```
461 Объявляет — const auto* Inner = (const FAllocationItem*)this;
462 Возвращает Inner->EndEventIndex
```

<a id="sym-986357"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetStartTime

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 467 · function

```
double TraceServices::IAllocationsProvider::FAllocation::GetStartTime() const
```

Границы Ctags · строки 467–471

```
469 Объявляет — const auto* Inner = (const FAllocationItem*)this;
470 Возвращает Inner->StartTime
```

<a id="sym-986358"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetEndTime

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 475 · function

```
double TraceServices::IAllocationsProvider::FAllocation::GetEndTime() const
```

Границы Ctags · строки 475–479

```
477 Объявляет — const auto* Inner = (const FAllocationItem*)this;
478 Возвращает Inner->EndTime
```

<a id="sym-986359"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetAddress

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 483 · function

```
uint64 TraceServices::IAllocationsProvider::FAllocation::GetAddress() const
```

Границы Ctags · строки 483–487

```
485 Объявляет — const auto* Inner = (const FAllocationItem*)this;
486 Возвращает Inner->Address
```

<a id="sym-986360"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetSize

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 491 · function

```
uint64 TraceServices::IAllocationsProvider::FAllocation::GetSize() const
```

Границы Ctags · строки 491–495

```
493 Объявляет — const auto* Inner = (const FAllocationItem*)this;
494 Возвращает Inner->GetSize()
```

<a id="sym-986361"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetAlignment

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 499 · function

```
uint32 TraceServices::IAllocationsProvider::FAllocation::GetAlignment() const
```

Границы Ctags · строки 499–503

```
501 Объявляет — const auto* Inner = (const FAllocationItem*)this;
502 Возвращает Inner->GetAlignment()
```

<a id="sym-986362"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetAllocThreadId

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 507 · function

```
uint32 TraceServices::IAllocationsProvider::FAllocation::GetAllocThreadId() const
```

Границы Ctags · строки 507–511

```
509 Объявляет — const auto* Inner = (const FAllocationItem*)this;
510 Возвращает Inner->AllocThreadId
```

<a id="sym-986363"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetFreeThreadId

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 515 · function

```
uint32 TraceServices::IAllocationsProvider::FAllocation::GetFreeThreadId() const
```

Границы Ctags · строки 515–519

```
517 Объявляет — const auto* Inner = (const FAllocationItem*)this;
518 Возвращает Inner->FreeThreadId
```

<a id="sym-986364"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetAllocCallstackId

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 523 · function

```
uint32 TraceServices::IAllocationsProvider::FAllocation::GetAllocCallstackId() const
```

Границы Ctags · строки 523–527

```
525 Объявляет — const auto* Inner = (const FAllocationItem*)this;
526 Возвращает Inner->AllocCallstackId
```

<a id="sym-986365"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetFreeCallstackId

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 531 · function

```
uint32 TraceServices::IAllocationsProvider::FAllocation::GetFreeCallstackId() const
```

Границы Ctags · строки 531–535

```
533 Объявляет — const auto* Inner = (const FAllocationItem*)this;
534 Возвращает Inner->FreeCallstackId
```

<a id="sym-986366"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetMetadataId

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 538 · function

```
uint32 TraceServices::IAllocationsProvider::FAllocation::GetMetadataId() const
```

Границы Ctags · строки 538–542

```
540 Объявляет — const auto* Inner = (const FAllocationItem*)this;
541 Возвращает Inner->MetadataId
```

<a id="sym-986367"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 546 · function

```
TagIdType TraceServices::IAllocationsProvider::FAllocation::GetTag() const
```

Границы Ctags · строки 546–550

```
548 Объявляет — const auto* Inner = (const FAllocationItem*)this;
549 Возвращает Inner->Tag
```

<a id="sym-986368"></a>

## TraceServices::IAllocationsProvider::FAllocation::GetRootHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 554 · function

```
HeapId TraceServices::IAllocationsProvider::FAllocation::GetRootHeap() const
```

Границы Ctags · строки 554–558

```
556 Объявляет — const auto* Inner = (const FAllocationItem*)this;
557 Возвращает Inner->Heap
```

<a id="sym-986369"></a>

## TraceServices::IAllocationsProvider::FAllocation::IsHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 562 · function

```
bool TraceServices::IAllocationsProvider::FAllocation::IsHeap() const
```

Границы Ctags · строки 562–566

```
564 Объявляет — const auto* Inner = (const FAllocationItem*)this;
565 Возвращает Inner->IsHeap()
```

<a id="sym-986370"></a>

## TraceServices::IAllocationsProvider::FAllocation::IsSwap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 570 · function

```
bool TraceServices::IAllocationsProvider::FAllocation::IsSwap() const
```

Границы Ctags · строки 570–574

```
572 Объявляет — const auto* Inner = (const FAllocationItem*)this;
573 Возвращает Inner->IsSwap()
```

<a id="sym-986371"></a>

## TraceServices::IAllocationsProvider::FAllocations::operator delete

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 580 · function

```
void TraceServices::IAllocationsProvider::FAllocations::operator delete(void * Address)
```

Границы Ctags · строки 580–584

```
582 Объявляет — auto* Inner = (const FAllocationsImpl*)Address;
583 Операция — delete Inner
```

<a id="sym-986372"></a>

## TraceServices::IAllocationsProvider::FAllocations::Num

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 588 · function

```
uint32 TraceServices::IAllocationsProvider::FAllocations::Num() const
```

Границы Ctags · строки 588–592

```
590 Объявляет — auto* Inner = (const FAllocationsImpl*)this;
591 Возвращает (uint32)(Inner->Items.Num())
```

<a id="sym-986373"></a>

## TraceServices::IAllocationsProvider::FAllocations::Get

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 596 · function

```
const IAllocationsProvider::FAllocation * TraceServices::IAllocationsProvider::FAllocations::Get(uint32 Index) const
```

Границы Ctags · строки 596–602

```
598 Вызывает checkSlow(Index < Num())
600 Объявляет — auto* Inner = (const FAllocationsImpl*)this;
601 Возвращает (const FAllocation*)(Inner->Items[Index])
```

<a id="sym-986374"></a>

## TraceServices::IAllocationsProvider::FQueryStatus::NextResult

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 608 · function

```
IAllocationsProvider::FQueryResult TraceServices::IAllocationsProvider::FQueryStatus::NextResult() const
```

Границы Ctags · строки 608–620

```
610 Объявляет — auto* Inner = (FAllocationsImpl*)Handle;
611 Если (Inner == nullptr)
613   Возвращает nullptr
616 Записывает в Handle значение UPTRINT(Inner->Next)
618 Объявляет — auto* Ret = (FAllocations*)Inner;
619 Возвращает FQueryResult(Ret)
```

<a id="sym-986375"></a>

## TraceServices::FShortLivingAllocs::FShortLivingAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 626 · function

```
TraceServices::FShortLivingAllocs::FShortLivingAllocs()
```

AST · строки 626–641

```
628 Ветка препроцессора — #if INSIGHTS_SLA_USE_ADDRESS_MAP
629   Вызывает AddressMap.Reserve(MaxAllocCount)
632 Записывает в AllNodes значение new FNode[MaxAllocCount]
635 Записывает в FirstUnusedNode значение AllNodes
636 Цикл — for (int32 Index = 0; Index < MaxAllocCount - 1; ++Index)
638   Записывает в AllNodes[Index].Next значение &AllNodes[Index + 1]
640 Записывает в AllNodes[MaxAllocCount - 1].Next значение nullptr
```

<a id="sym-986376"></a>

## TraceServices::FShortLivingAllocs::~FShortLivingAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 645 · function

```
TraceServices::FShortLivingAllocs::~FShortLivingAllocs()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 645–648

```
647 Вызывает Reset()
```

<a id="sym-986377"></a>

## TraceServices::FShortLivingAllocs::Reset

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 652 · function

```
void TraceServices::FShortLivingAllocs::Reset()
```

AST · строки 652–672

```
654 Ветка препроцессора — #if INSIGHTS_SLA_USE_ADDRESS_MAP
655   Вызывает AddressMap.Reset()
658 Объявляет — FNode* Node = LastAddedAllocNode;
659 Цикл с условием — while (Node != nullptr)
661   Операция — delete Node->Alloc
662   Записывает в Node значение Node->Prev
665 Операция — delete[] AllNodes
666 Записывает в AllNodes значение nullptr
668 Записывает в LastAddedAllocNode значение nullptr
669 Записывает в OldestAllocNode значение nullptr
670 Записывает в FirstUnusedNode значение nullptr
671 Записывает в AllocCount значение 0
```

<a id="sym-986378"></a>

## TraceServices::FShortLivingAllocs::FindRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 676 · function

```
FAllocationItem * TraceServices::FShortLivingAllocs::FindRef(uint64 Address) const
```

AST · строки 676–696

```
678 Ветка препроцессора — #if INSIGHTS_SLA_USE_ADDRESS_MAP
679   Объявляет — FNode** NodePtr = AddressMap.Find(Address);
680   Возвращает NodePtr ? (*NodePtr)->Alloc : nullptr
681   Ветка препроцессора — #else
685     Объявляет — FNode* Node = LastAddedAllocNode;
686     Цикл с условием — while (Node != nullptr)
688       Если (Node->Alloc->Address == Address)
690         Возвращает Node->Alloc
692       Записывает в Node значение Node->Prev
694     Возвращает nullptr
```

<a id="sym-986379"></a>

## TraceServices::FShortLivingAllocs::FindRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 700 · function

```
FAllocationItem * TraceServices::FShortLivingAllocs::FindRange(const uint64 Address) const
```

AST · строки 700–713

```
703 Объявляет — FNode* Node = LastAddedAllocNode;
704 Цикл с условием — while (Node != nullptr)
706   Если (Node->Alloc->IsContained(Address))
708     Возвращает Node->Alloc
710   Записывает в Node значение Node->Prev
712 Возвращает nullptr
```

<a id="sym-986380"></a>

## TraceServices::FShortLivingAllocs::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 717 · function

```
void TraceServices::FShortLivingAllocs::Enumerate(TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

AST · строки 717–725

```
719 Объявляет — FNode* Node = LastAddedAllocNode;
720 Цикл с условием — while (Node != nullptr)
722   Вызывает Callback(*Node->Alloc)
723   Записывает в Node значение Node->Prev
```

<a id="sym-986381"></a>

## TraceServices::FShortLivingAllocs::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 729 · function

```
void TraceServices::FShortLivingAllocs::Enumerate(uint64 StartAddress,uint64 EndAddress,TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

AST · строки 729–741

```
731 Объявляет — FNode* Node = LastAddedAllocNode;
732 Цикл с условием — while (Node != nullptr)
734   Объявляет — const FAllocationItem& Alloc = *Node->Alloc;
735   Если (Alloc.Address >= StartAddress && Alloc.Address < EndAddress)
737     Вызывает Callback(Alloc)
739   Записывает в Node значение Node->Prev
```

<a id="sym-986382"></a>

## TraceServices::FShortLivingAllocs::AddAndRemoveOldest

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 745 · function

```
FAllocationItem * TraceServices::FShortLivingAllocs::AddAndRemoveOldest(FAllocationItem * Alloc)
```

AST · строки 745–805

```
747 Если (FirstUnusedNode == nullptr)
750   Вызывает INSIGHTS_SLOW_CHECK(AllocCount == MaxAllocCount)
751   Вызывает INSIGHTS_SLOW_CHECK(OldestAllocNode != nullptr)
752   Вызывает INSIGHTS_SLOW_CHECK(LastAddedAllocNode != nullptr)
755   Объявляет — FNode* NewNode = OldestAllocNode;
758   Объявляет — FAllocationItem* RemovedAlloc = OldestAllocNode->Alloc;
759   Ветка препроцессора — #if INSIGHTS_SLA_USE_ADDRESS_MAP
760     Вызывает AddressMap.Remove(RemovedAlloc->Address)
762   Записывает в OldestAllocNode значение OldestAllocNode->Next
763   Вызывает INSIGHTS_SLOW_CHECK(OldestAllocNode != nullptr)
764   Записывает в OldestAllocNode->Prev значение nullptr
767   Ветка препроцессора — #if INSIGHTS_SLA_USE_ADDRESS_MAP
768     Вызывает AddressMap.Add(Alloc->Address, NewNode)
770   Записывает в NewNode->Alloc значение Alloc
771   Записывает в NewNode->Next значение nullptr
772   Записывает в NewNode->Prev значение LastAddedAllocNode
773   Записывает в LastAddedAllocNode->Next значение NewNode
774   Записывает в LastAddedAllocNode значение NewNode
776   Возвращает RemovedAlloc
778 Иначе
780   Вызывает INSIGHTS_SLOW_CHECK(AllocCount < MaxAllocCount)
781   Операция — ++AllocCount
783   Объявляет — FNode* NewNode = FirstUnusedNode;
784   Записывает в FirstUnusedNode значение FirstUnusedNode->Next
787   Ветка препроцессора — #if INSIGHTS_SLA_USE_ADDRESS_MAP
788     Вызывает AddressMap.Add(Alloc->Address, NewNode)
790   Записывает в NewNode->Alloc значение Alloc
791   Записывает в NewNode->Next значение nullptr
792   Записывает в NewNode->Prev значение LastAddedAllocNode
793   Если (LastAddedAllocNode)
795     Записывает в LastAddedAllocNode->Next значение NewNode
797   Иначе
799     Записывает в OldestAllocNode значение NewNode
801   Записывает в LastAddedAllocNode значение NewNode
803   Возвращает nullptr
```

<a id="sym-986383"></a>

## TraceServices::FShortLivingAllocs::Remove

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 809 · function

```
FAllocationItem * TraceServices::FShortLivingAllocs::Remove(uint64 Address)
```

AST с фрагментами · строки 809–865

```
811 Ветка препроцессора — #if INSIGHTS_SLA_USE_ADDRESS_MAP
812   Объявляет — FNode* Node = nullptr;
813   Если (!AddressMap.RemoveAndCopyValue(Address, Node))
815     Возвращает nullptr
817   Вызывает INSIGHTS_SLOW_CHECK(Node && Node->Alloc && Node->Alloc->Address == Address)
818   Ветка препроцессора — #else
822     Объявляет — FNode* Node = LastAddedAllocNode;
823     Цикл с условием — while (Node != nullptr)
825       Если (Node->Alloc->Address == Address)
827         Выходит из ближайшего цикла или switch — break;
829       Записывает в Node значение Node->Prev
831     Если (!Node)
833       Возвращает nullptr
837 Вызывает INSIGHTS_SLOW_CHECK(AllocCount > 0)
838 Операция — --AllocCount
841 Если (Node->Prev)
843   Записывает в Node->Prev->Next значение Node->Next
845 Иначе
847   Вызывает INSIGHTS_SLOW_CHECK(Node == OldestAllocNode)
848   Записывает в OldestAllocNode значение Node->Next
850 Если (Node->Next)
852   Записывает в Node->Next->Prev значение Node->Prev
854 Иначе
856   Вызывает INSIGHTS_SLOW_CHECK(Node == LastAddedAllocNode)
857   Записывает в LastAddedAllocNode значение Node->Prev
861 Записывает в Node->Next значение FirstUnusedNode
862 Записывает в FirstUnusedNode значение Node
864 Возвращает Node->Alloc
```

<a id="sym-986384"></a>

## TraceServices::FHeapAllocs::FHeapAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 871 · function

```
TraceServices::FHeapAllocs::FHeapAllocs()
```

AST · строки 871–873

```
872 Пустое тело функции.
```

<a id="sym-986385"></a>

## TraceServices::FHeapAllocs::~FHeapAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 877 · function

```
TraceServices::FHeapAllocs::~FHeapAllocs()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 877–880

```
879 Вызывает Reset()
```

<a id="sym-986386"></a>

## TraceServices::FHeapAllocs::Reset

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 884 · function

```
void TraceServices::FHeapAllocs::Reset()
```

AST · строки 884–902

```
886 Перебор — for (auto& KV : AddressMap)
888   Объявляет — FList& List = KV.Value;
889   Объявляет — const FNode* Node = List.First;
890   Цикл с условием — while (Node != nullptr)
892     Объявляет — FNode* NextNode = Node->Next;
893     Операция — delete Node->Alloc
894     Операция — delete Node
895     Записывает в Node значение NextNode
897   Записывает в List.First значение nullptr
898   Записывает в List.Last значение nullptr
900 Вызывает AddressMap.Reset()
901 Записывает в AllocCount значение 0
```

<a id="sym-986387"></a>

## TraceServices::FHeapAllocs::FindRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 906 · function

```
FAllocationItem * TraceServices::FHeapAllocs::FindRef(uint64 Address) const
```

AST · строки 906–921

```
908 Объявляет — const FList* ListPtr = AddressMap.Find(Address);
909 Если (ListPtr)
912   Цикл — for (const FNode* Node = ListPtr->Last; Node != nullptr; Node = Node->Prev)
914     Если (Address == Node->Alloc->Address)
916       Возвращает Node->Alloc
920 Возвращает nullptr
```

<a id="sym-986388"></a>

## TraceServices::FHeapAllocs::FindRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 925 · function

```
FAllocationItem * TraceServices::FHeapAllocs::FindRange(uint64 Address) const
```

AST · строки 925–939

```
927 Перебор — for (const auto& KV : AddressMap)
930   Цикл — for (const FNode* Node = KV.Value.Last; Node != nullptr; Node = Node->Prev)
932     Если (Node->Alloc->IsContained(Address))
934       Возвращает Node->Alloc
938 Возвращает nullptr
```

<a id="sym-986389"></a>

## TraceServices::FHeapAllocs::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 943 · function

```
void TraceServices::FHeapAllocs::Enumerate(TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

AST · строки 943–953

```
945 Перебор — for (const auto& KV : AddressMap)
948   Цикл — for (const FNode* Node = KV.Value.First; Node != nullptr; Node = Node->Next)
950     Вызывает Callback(*Node->Alloc)
```

<a id="sym-986390"></a>

## TraceServices::FHeapAllocs::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 957 · function

```
void TraceServices::FHeapAllocs::Enumerate(uint64 StartAddress,uint64 EndAddress,TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

AST · строки 957–971

```
959 Перебор — for (const auto& KV : AddressMap)
961   Если (KV.Key >= StartAddress && KV.Key < EndAddress)
964     Цикл — for (const FNode* Node = KV.Value.First; Node != nullptr; Node = Node->Next)
967       Вызывает Callback(*Node->Alloc)
```

<a id="sym-986391"></a>

## TraceServices::FHeapAllocs::Add

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 975 · function

```
void TraceServices::FHeapAllocs::Add(FAllocationItem * Alloc)
```

AST · строки 975–994

```
977 Объявляет — FNode* Node = new FNode();
978 Записывает в Node->Alloc значение Alloc
979 Записывает в Node->Next значение nullptr
981 Объявляет — FList& List = AddressMap.FindOrAdd(Alloc->Address);
982 Если (List.Last == nullptr)
984   Записывает в List.First значение Node
986 Иначе
988   Записывает в List.Last->Next значение Node
990 Записывает в Node->Prev значение List.Last
991 Записывает в List.Last значение Node
993 Операция — ++AllocCount
```

<a id="sym-986392"></a>

## TraceServices::FHeapAllocs::Remove

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 998 · function

```
FAllocationItem * TraceServices::FHeapAllocs::Remove(uint64 Address)
```

AST · строки 998–1026

```
1000 Объявляет — FList* ListPtr = AddressMap.Find(Address);
1001 Если (ListPtr)
1004   Вызывает check(ListPtr->Last != nullptr)
1005   Объявляет — FAllocationItem* Alloc = ListPtr->Last->Alloc;
1007   Если (ListPtr->First == ListPtr->Last)
1010     Операция — delete ListPtr->Last
1011     Вызывает AddressMap.FindAndRemoveChecked(Address)
1013   Иначе
1016     Объявляет — FNode* LastNode = ListPtr->Last;
1017     Записывает в ListPtr->Last значение LastNode->Prev
1018     Записывает в ListPtr->Last->Next значение nullptr
1019     Операция — delete LastNode
1022   Операция — --AllocCount
1023   Возвращает Alloc
1025 Возвращает nullptr
```

<a id="sym-986393"></a>

## TraceServices::FLiveAllocCollection::FLiveAllocCollection

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1032 · function

```
TraceServices::FLiveAllocCollection::FLiveAllocCollection()
```

AST · строки 1032–1037

```
1034 Ветка препроцессора — #if INSIGHTS_LLA_RESERVE
1035   Вызывает LongLivingAllocs.Reserve(INSIGHTS_LLA_RESERVE)
```

<a id="sym-986394"></a>

## TraceServices::FLiveAllocCollection::~FLiveAllocCollection

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1041 · function

```
TraceServices::FLiveAllocCollection::~FLiveAllocCollection()
```

AST · строки 1041–1055

```
1043 Вызывает HeapAllocs.Reset()
1044 Вызывает SwapAllocs.Reset()
1045 Вызывает LongLivingAllocs.Reset()
1046 Вызывает ShortLivingAllocs.Reset()
1048 Ветка препроцессора — #if INSIGHTS_USE_LAST_ALLOC
1049   Если (LastAlloc)
1051     Операция — delete LastAlloc
1052     Записывает в LastAlloc значение nullptr
```

<a id="sym-986395"></a>

## TraceServices::FLiveAllocCollection::FindRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1059 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindRef(uint64 Address) const
```

AST · строки 1059–1085

```
1061 Ветка препроцессора — #if INSIGHTS_USE_LAST_ALLOC
1062   Если (LastAlloc && LastAlloc->Address == Address)
1064     Возвращает LastAlloc
1068 Ветка препроцессора — #if INSIGHTS_USE_SHORT_LIVING_ALLOCS
1069   Объявляет — FAllocationItem* FoundShortLivingAlloc = ShortLivingAllocs.FindRef(Address);
1070   Если (FoundShortLivingAlloc)
1072     Вызывает INSIGHTS_SLOW_CHECK(FoundShortLivingAlloc->Address == Address)
1073     Возвращает FoundShortLivingAlloc
1077 Объявляет — FAllocationItem* FoundLongLivingAlloc = LongLivingAllocs.FindRef(Address);
1078 Если (FoundLongLivingAlloc)
1080   Вызывает INSIGHTS_SLOW_CHECK(FoundLongLivingAlloc->Address == Address)
1081   Возвращает FoundLongLivingAlloc
1084 Возвращает nullptr
```

<a id="sym-986396"></a>

## TraceServices::FLiveAllocCollection::FindHeapRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1089 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindHeapRef(uint64 Address) const
```

AST · строки 1089–1099

```
1091 Объявляет — FAllocationItem* FoundHeapAlloc = HeapAllocs.FindRef(Address);
1092 Если (FoundHeapAlloc)
1094   Вызывает INSIGHTS_SLOW_CHECK(FoundHeapAlloc->Address == Address)
1095   Возвращает FoundHeapAlloc
1098 Возвращает nullptr
```

<a id="sym-986397"></a>

## TraceServices::FLiveAllocCollection::FindSwapRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1103 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindSwapRef(uint64 Address) const
```

AST · строки 1103–1113

```
1105 Объявляет — FAllocationItem* FoundSwapAlloc = SwapAllocs.FindRef(Address);
1106 Если (FoundSwapAlloc)
1108   Вызывает INSIGHTS_SLOW_CHECK(FoundSwapAlloc->Address == Address)
1109   Возвращает FoundSwapAlloc
1112 Возвращает nullptr
```

<a id="sym-986398"></a>

## TraceServices::FLiveAllocCollection::FindByAddressRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1117 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindByAddressRange(uint64 Address) const
```

AST · строки 1117–1143

```
1119 Ветка препроцессора — #if INSIGHTS_USE_LAST_ALLOC
1120   Если (LastAlloc && LastAlloc->IsContained(Address))
1122     Возвращает LastAlloc
1126 Ветка препроцессора — #if INSIGHTS_USE_SHORT_LIVING_ALLOCS
1127   Объявляет — FAllocationItem* FoundShortLivingAlloc = ShortLivingAllocs.FindRange(Address);
1128   Если (FoundShortLivingAlloc)
1130     Вызывает INSIGHTS_SLOW_CHECK(FoundShortLivingAlloc->IsContained(Address))
1131     Возвращает FoundShortLivingAlloc
1135 Объявляет — FAllocationItem* FoundLongLivingAlloc = LongLivingAllocs.FindRange(Address);
1136 Если (FoundLongLivingAlloc)
1138   Вызывает INSIGHTS_SLOW_CHECK(FoundLongLivingAlloc->IsContained(Address))
1139   Возвращает FoundLongLivingAlloc
1142 Возвращает nullptr
```

<a id="sym-986399"></a>

## TraceServices::FLiveAllocCollection::FindHeapByAddressRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1147 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindHeapByAddressRange(uint64 Address) const
```

AST · строки 1147–1157

```
1149 Объявляет — FAllocationItem* FoundHeapAlloc = HeapAllocs.FindRange(Address);
1150 Если (FoundHeapAlloc)
1152   Вызывает INSIGHTS_SLOW_CHECK(FoundHeapAlloc->IsContained(Address))
1153   Возвращает FoundHeapAlloc
1156 Возвращает nullptr
```

<a id="sym-986400"></a>

## TraceServices::FLiveAllocCollection::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1161 · function

```
void TraceServices::FLiveAllocCollection::Enumerate(TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

AST · строки 1161–1178

```
1163 Вызывает HeapAllocs.Enumerate(Callback)
1164 Вызывает SwapAllocs.Enumerate(Callback)
1166 Ветка препроцессора — #if INSIGHTS_USE_LAST_ALLOC
1167   Если (LastAlloc)
1169     Вызывает Callback(*LastAlloc)
1173 Ветка препроцессора — #if INSIGHTS_USE_SHORT_LIVING_ALLOCS
1174   Вызывает ShortLivingAllocs.Enumerate(Callback)
1177 Вызывает LongLivingAllocs.Enumerate(Callback)
```

<a id="sym-986401"></a>

## TraceServices::FLiveAllocCollection::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1182 · function

```
void TraceServices::FLiveAllocCollection::Enumerate(uint64 StartAddress,uint64 EndAddress,TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

AST · строки 1182–1199

```
1184 Вызывает HeapAllocs.Enumerate(StartAddress, EndAddress, Callback)
1185 Вызывает SwapAllocs.Enumerate(StartAddress, EndAddress, Callback)
1187 Ветка препроцессора — #if INSIGHTS_USE_LAST_ALLOC
1188   Если (LastAlloc && LastAlloc->Address >= StartAddress && LastAlloc->Address < EndAddress)
1190     Вызывает Callback(*LastAlloc)
1194 Ветка препроцессора — #if INSIGHTS_USE_SHORT_LIVING_ALLOCS
1195   Вызывает ShortLivingAllocs.Enumerate(StartAddress, EndAddress, Callback)
1198 Вызывает LongLivingAllocs.Enumerate(StartAddress, EndAddress, Callback)
```

<a id="sym-986402"></a>

## TraceServices::FLiveAllocCollection::AddNew

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1203 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::AddNew(uint64 Address)
```

AST · строки 1203–1210

```
1205 Объявляет — FAllocationItem* Alloc = new FAllocationItem();
1206 Записывает в Alloc->Address значение Address
1208 Вызывает Add(Alloc)
1209 Возвращает Alloc
```

<a id="sym-986403"></a>

## TraceServices::FLiveAllocCollection::Add

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1214 · function

```
void TraceServices::FLiveAllocCollection::Add(FAllocationItem * Alloc)
```

AST · строки 1214–1249

```
1216 Вызывает check(!Alloc->IsHeap())
1218 Операция — ++TotalAllocCount
1219 Если (TotalAllocCount > MaxAllocCount)
1221   Записывает в MaxAllocCount значение TotalAllocCount
1224 Ветка препроцессора — #if INSIGHTS_USE_LAST_ALLOC
1225   Если (LastAlloc)
1229     Объявляет — FAllocationItem* PrevLastAlloc = LastAlloc;
1230     Записывает в LastAlloc значение Alloc
1231     Записывает в Alloc значение PrevLastAlloc
1233   Иначе
1235     Записывает в LastAlloc значение Alloc
1236     Завершает вызов без значения
1240 Ветка препроцессора — #if INSIGHTS_USE_SHORT_LIVING_ALLOCS
1241   Записывает в Alloc значение ShortLivingAllocs.AddAndRemoveOldest(Alloc)
1242   Если (Alloc == nullptr)
1244     Завершает вызов без значения
1248 Вызывает LongLivingAllocs.Add(Alloc)
```

<a id="sym-986404"></a>

## TraceServices::FLiveAllocCollection::AddNewHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1253 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::AddNewHeap(uint64 Address)
```

AST · строки 1253–1261

```
1255 Объявляет — FAllocationItem* NewAlloc = new FAllocationItem();
1256 Записывает в NewAlloc->Address значение Address
1257 Вызывает NewAlloc->AddHeapFlag()
1259 Вызывает AddHeap(NewAlloc)
1260 Возвращает NewAlloc
```

<a id="sym-986405"></a>

## TraceServices::FLiveAllocCollection::AddHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1265 · function

```
void TraceServices::FLiveAllocCollection::AddHeap(FAllocationItem * HeapAlloc)
```

AST · строки 1265–1276

```
1267 Вызывает check(HeapAlloc->IsHeap())
1269 Операция — ++TotalAllocCount
1270 Если (TotalAllocCount > MaxAllocCount)
1272   Записывает в MaxAllocCount значение TotalAllocCount
1275 Вызывает HeapAllocs.Add(HeapAlloc)
```

<a id="sym-986406"></a>

## TraceServices::FLiveAllocCollection::Remove

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1280 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::Remove(uint64 Address)
```

AST · строки 1280–1314

```
1282 Ветка препроцессора — #if INSIGHTS_USE_LAST_ALLOC
1283   Если (LastAlloc && LastAlloc->Address == Address)
1285     Объявляет — FAllocationItem* RemovedAlloc = LastAlloc;
1286     Записывает в LastAlloc значение nullptr
1287     Вызывает INSIGHTS_SLOW_CHECK(TotalAllocCount > 0)
1288     Операция — --TotalAllocCount
1289     Возвращает RemovedAlloc
1293 Ветка препроцессора — #if INSIGHTS_USE_SHORT_LIVING_ALLOCS
1294   Объявляет — FAllocationItem* RemovedShortLivingAlloc = ShortLivingAllocs.Remove(Address);
1295   Если (RemovedShortLivingAlloc)
1297     Вызывает INSIGHTS_SLOW_CHECK(RemovedShortLivingAlloc->Address == Address)
1298     Вызывает INSIGHTS_SLOW_CHECK(TotalAllocCount > 0)
1299     Операция — --TotalAllocCount
1300     Возвращает RemovedShortLivingAlloc
1304 Объявляет — FAllocationItem* RemovedLongLivingAlloc = LongLivingAllocs.Remove(Address);
1305 Если (RemovedLongLivingAlloc)
1307   Вызывает INSIGHTS_SLOW_CHECK(RemovedLongLivingAlloc->Address == Address)
1308   Вызывает INSIGHTS_SLOW_CHECK(TotalAllocCount > 0)
1309   Операция — --TotalAllocCount
1310   Возвращает RemovedLongLivingAlloc
1313 Возвращает nullptr
```

<a id="sym-986407"></a>

## TraceServices::FLiveAllocCollection::RemoveHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1318 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::RemoveHeap(uint64 Address)
```

AST · строки 1318–1330

```
1320 Объявляет — FAllocationItem* RemovedHeapAlloc = HeapAllocs.Remove(Address);
1321 Если (RemovedHeapAlloc)
1323   Вызывает INSIGHTS_SLOW_CHECK(RemovedHeapAlloc->Address == Address)
1324   Вызывает INSIGHTS_SLOW_CHECK(TotalAllocCount > 0)
1325   Операция — --TotalAllocCount
1326   Возвращает RemovedHeapAlloc
1329 Возвращает nullptr
```

<a id="sym-986408"></a>

## TraceServices::FLiveAllocCollection::AddNewSwap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1334 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::AddNewSwap(uint64 Address)
```

AST · строки 1334–1342

```
1336 Объявляет — FAllocationItem* NewAlloc = new FAllocationItem();
1337 Записывает в NewAlloc->Address значение Address
1338 Вызывает NewAlloc->AddSwapFlag()
1340 Вызывает AddSwap(NewAlloc)
1341 Возвращает NewAlloc
```

<a id="sym-986409"></a>

## TraceServices::FLiveAllocCollection::AddSwap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1346 · function

```
void TraceServices::FLiveAllocCollection::AddSwap(FAllocationItem * SwapAlloc)
```

AST · строки 1346–1357

```
1348 Вызывает check(SwapAlloc->IsSwap())
1350 Операция — ++TotalAllocCount
1351 Если (TotalAllocCount > MaxAllocCount)
1353   Записывает в MaxAllocCount значение TotalAllocCount
1356 Вызывает SwapAllocs.Add(SwapAlloc)
```

<a id="sym-986410"></a>

## TraceServices::FLiveAllocCollection::RemoveSwap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1361 · function

```
FAllocationItem * TraceServices::FLiveAllocCollection::RemoveSwap(uint64 Address)
```

AST · строки 1361–1373

```
1363 Объявляет — FAllocationItem* RemovedSwapAlloc = SwapAllocs.Remove(Address);
1364 Если (RemovedSwapAlloc)
1366   Вызывает INSIGHTS_SLOW_CHECK(RemovedSwapAlloc->Address == Address)
1367   Вызывает INSIGHTS_SLOW_CHECK(TotalAllocCount > 0)
1368   Операция — --TotalAllocCount
1369   Возвращает RemovedSwapAlloc
1372 Возвращает nullptr
```

<a id="sym-986411"></a>

## TraceServices::FAllocationsProvider::FAllocationsProvider

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1379 · function

```
TraceServices::FAllocationsProvider::FAllocationsProvider(IAnalysisSession & InSession,FMetadataProvider & InMetadataProvider)
```

AST · строки 1379–1399

```
1380 Инициализирует — : Session(InSession) , MetadataProvider(InMetadataProvider) , TagTracker(InSession) , Timeline(Session.GetLinearAllocator(), 1024)
1386 Цикл — for (int32 TimelineIndex = 0; TimelineIndex < NumTimelinesU64; ++TimelineIndex)
1388   Записывает в ValueTimelinesU64[TimelineIndex] значение new TPagedArray<uint64>(Session.GetLinearAllocator(), 1024)
1389   Записывает в SampleValuesU64[TimelineIndex] значение 0
1391 Цикл — for (int32 TimelineIndex = 0; TimelineIndex < NumTimelinesU32; ++TimelineIndex)
1393   Записывает в ValueTimelinesU32[TimelineIndex] значение new TPagedArray<uint32>(Session.GetLinearAllocator(), 1024)
1394   Записывает в SampleValuesU32[TimelineIndex] значение 0
1398 Вызывает HeapSpecs.AddDefaulted(FMath::Max(1024u, MaxRootHeaps))
```

<a id="sym-986412"></a>

## TraceServices::FAllocationsProvider::~FAllocationsProvider

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1403 · function

```
TraceServices::FAllocationsProvider::~FAllocationsProvider()
```

AST · строки 1403–1456

```
1406 Цикл — for (uint32 RootHeapIdx = 0; RootHeapIdx < MaxRootHeaps; ++RootHeapIdx)
1408   Объявляет — FRootHeap* RootHeap = RootHeaps[RootHeapIdx];
1409   Если (RootHeap)
1411     Записывает в RootHeap->HeapSpec значение nullptr
1413     Если (RootHeap->SbTree)
1415       Операция — delete RootHeap->SbTree
1416       Записывает в RootHeap->SbTree значение nullptr
1418     Если (RootHeap->LiveAllocs)
1420       Операция — delete RootHeap->LiveAllocs
1421       Записывает в RootHeap->LiveAllocs значение nullptr
1424     Операция — delete RootHeap
1425     Записывает в RootHeaps[RootHeapIdx] значение nullptr
1430 Перебор — for (FHeapSpec* HeapSpec : HeapSpecs)
1432   Если (HeapSpec)
1434     Операция — delete HeapSpec
1437 Вызывает HeapSpecs.Reset()
1440 Цикл — for (int32 TimelineIndex = 0; TimelineIndex < NumTimelinesU64; ++TimelineIndex)
1442   Если (ValueTimelinesU64[TimelineIndex])
1444     Операция — delete ValueTimelinesU64[TimelineIndex]
1445     Записывает в ValueTimelinesU64[TimelineIndex] значение nullptr
1448 Цикл — for (int32 TimelineIndex = 0; TimelineIndex < NumTimelinesU32; ++TimelineIndex)
1450   Если (ValueTimelinesU32[TimelineIndex])
1452     Операция — delete ValueTimelinesU32[TimelineIndex]
1453     Записывает в ValueTimelinesU32[TimelineIndex] значение nullptr
```

<a id="sym-986413"></a>

## TraceServices::FAllocationsProvider::EditInit

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1460 · function

```
void TraceServices::FAllocationsProvider::EditInit(double InTime,uint8 InMinAlignment,uint64 InPlatformPageSize)
```

AST · строки 1460–1482

```
1462 Вызывает EditAccessCheck()
1464 Если (bInitialized)
1467   Завершает вызов без значения
1470 Вызывает INSIGHTS_API_LOGF(0u, InTime, 0ull, "Init : MinAlignment=%u)", uint32(InMinAlignment))
1472 Записывает в InitTime значение InTime
1473 Записывает в PlatformPageSize значение InPlatformPageSize
1474 Записывает в MinAlignment значение InMinAlignment
1477 Вызывает AddHeapSpec(EMemoryTraceRootHeap::SystemMemory, 0, TEXT("System memory"), EMemoryTraceHeapFlags::Root)
1479 Записывает в bInitialized значение true
1481 Вызывает AdvanceTimelines(InTime)
```

<a id="sym-986414"></a>

## TraceServices::FAllocationsProvider::EditAlloc

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1486 · function

```
void TraceServices::FAllocationsProvider::EditAlloc(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,uint64 Size,uint32 Alignment,HeapId RootHeapId)
```

AST · строки 1486–1497

```
1488 Вызывает EditAccessCheck()
1490 Если (!bInitialized)
1492   Завершает вызов без значения
1495 Операция — ++AllocEvents
1496 Вызывает AllocInternal(ThreadId, Time, CallstackId, Address, Size, Alignment, RootHeapId)
```

<a id="sym-986415"></a>

## TraceServices::FAllocationsProvider::AllocInternal

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1501 · function

```
void TraceServices::FAllocationsProvider::AllocInternal(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,uint64 Size,uint32 Alignment,HeapId RootHeapId)
```

AST · строки 1501–1632

```
1503 Вызывает INSIGHTS_WATCH_API_LOGF(ThreadId, Time, Address, "Alloc 0x%llX : Size=%llu Alignment=%u RootHeap=%u CallstackId=%u", Address, Size, Alignment, RootHeapId, CallstackId)
1504 Вызывает INSIGHTS_FILTER_EVENT(ThreadId, Time, Address, RootHeapId, CallstackId)
1506 Если (Address == 0 && RootHeapId == EMemoryTraceRootHeap::SystemMemory)
1508   Ветка препроцессора — #if !INSIGHTS_WARNINGS_FOR_NULLPTR_ALLOCS
1509     Если (Size == 0)
1511       Завершает вызов без значения
1514   Операция — ++AllocWarnings
1515   Если (AllocWarnings <= MaxLogMessagesPerWarningType)
1517     Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Alloc at address 0 : Size=%llu, RootHeap=%u, Time=%f, CallstackId=%u", Size, RootHeapId, Time, CallstackId)
1519   Завершает вызов без значения
1522 Если (!IsValidRootHeap(RootHeapId))
1524   Операция — ++AllocWarnings
1525   Если (AllocWarnings <= MaxLogMessagesPerWarningType)
1527     Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Alloc with invalid root heap id (%u).", RootHeapId)
1529   Завершает вызов без значения
1532 Объявляет — FRootHeap& RootHeap = *RootHeaps[RootHeapId];
1534 Вызывает RootHeap.SbTree->SetTimeForEvent(RootHeap.EventIndex, Time)
1536 Вызывает AdvanceTimelines(Time)
1538 Объявляет — const uint8 Tracker = 0;
1539 Объявляет — const TagIdType Tag = TagTracker.GetCurrentTag(ThreadId, Tracker);
1541 Ветка препроцессора — #if INSIGHTS_VALIDATE_ALLOC_EVENTS
1542   Объявляет — FAllocationItem* ExistingAllocationPtr = RootHeap.LiveAllocs->FindRef(Address);
1543   Если (ExistingAllocationPtr)
1545     Ветка препроцессора — #if INSIGHTS_DOUBLE_ALLOC_FREE_PREVIOUS
1547       Операция — ++AllocErrors
1548       Если (AllocErrors <= MaxLogMessagesPerErrorType)
1550         Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Invalid ALLOC event (Address=0x%llX, Size=%llu, Tag=%u, RootHeap=%u, Time=%f, CallstackId=%u)! The previous alloc will be freed.", Address, Size, Tag, RootHeapId, Time, CallstackId)
1554       Вызывает INSIGHTS_WATCH_INDIRECT_API_LOGF("Free", ThreadId, Time, Address)
1555       Объявляет — constexpr uint32 FreeCallstackId = 0;
1556       Вызывает FreeInternal(ThreadId, Time, FreeCallstackId, Address, RootHeapId)
1557       Вызывает RootHeap.SbTree->SetTimeForEvent(RootHeap.EventIndex, Time)
1559       Ветка препроцессора — #else // INSIGHTS_DOUBLE_ALLOC_FREE_PREVIOUS
1561         Операция — ++AllocErrors
1562         Если (AllocErrors <= MaxLogMessagesPerErrorType)
1564           Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Invalid ALLOC event (Address=0x%llX, Size=%llu, Tag=%u, RootHeap=%u, Time=%f, CallstackId=%u)!", Address, Size, Tag, RootHeapId, Time, CallstackId)
1571 Объявляет — FAllocationItem* Alloc = RootHeap.LiveAllocs->AddNew(Address);
1572 Объявляет — FAllocationItem& Allocation = *Alloc;
1574 Объявляет — uint32 MetadataId = MetadataProvider.InvalidMetadataId;
1576 Объявляет — FProviderEditScopeLock _(MetadataProvider);
1577 Записывает в MetadataId значение MetadataProvider.PinAndGetId(ThreadId)
1578 Ветка препроцессора — #if INSIGHTS_DEBUG_METADATA
1579   Если (MetadataId != FMetadataProvider::InvalidMetadataId && !TagTracker.HasTagFromPtrScope(ThreadId, Tracker))
1582     Объявляет — const uint32 MetadataStackSize = MetadataProvider.GetMetadataStackSize(ThreadId, MetadataId);
1583     Вызывает check(MetadataStackSize > 0)
1584     Объявляет — uint16 MetaType;
1585     Объявляет — const void* MetaData;
1586     Объявляет — uint32 MetaDataSize;
1587     Вызывает MetadataProvider.GetMetadata(ThreadId, MetadataId, MetadataStackSize - 1, MetaType, MetaData, MetaDataSize)
1588     Если (MetaType == 0)
1590       Объявляет — TagIdType MetaMemTag = *(TagIdType*)MetaData;
1591       Вызывает ensure(MetaMemTag == Tag)
1597 Вызывает INSIGHTS_SLOW_CHECK(Allocation.Address == Address)
1598 Вызывает Allocation.SetSize(Size)
1599 Вызывает Allocation.SetAlignment(Alignment)
1600 Записывает в Allocation.StartEventIndex значение RootHeap.EventIndex
1601 Записывает в Allocation.EndEventIndex значение (uint32)-1
1602 Записывает в Allocation.StartTime значение Time
1603 Записывает в Allocation.EndTime значение std::numeric_limits<double>::infinity()
1604 Вызывает Allocation.SetAllocThreadId(ThreadId)
1605 Записывает в Allocation.FreeThreadId значение 0
1606 Записывает в Allocation.AllocCallstackId значение CallstackId
1607 Записывает в Allocation.FreeCallstackId значение 0
1608 Записывает в Allocation.MetadataId значение MetadataId
1609 Записывает в Allocation.Tag значение Tag
1610 Вызывает Allocation.SetHeapId(RootHeapId)
1611 Вызывает Allocation.SetFlags(EMemoryTraceHeapAllocationFlags::None)
1613 Вызывает RootHeap.UpdateHistogramByAllocSize(Size)
1616 Обновляет TotalAllocatedMemory операцией += с Size
1617 Операция — ++TotalLiveAllocations
1618 Вызывает SetMaxSampleU64(ETimelineU64::MaxTotalAllocatedMemory, TotalAllocatedMemory)
1619 Вызывает SetMaxSampleU32(ETimelineU32::MaxLiveAllocations, TotalLiveAllocations)
1620 Вызывает IncSampleU32(ETimelineU32::AllocEvents)
1622 Операция — ++AllocCount
1623 Если (RootHeap.EventIndex != ~0u)
1625   Операция — RootHeap.EventIndex++
1627 Иначе
1629   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Too many events!")
1630   Записывает в bInitialized значение false
```

<a id="sym-986416"></a>

## TraceServices::FAllocationsProvider::EditFree

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1636 · function

```
void TraceServices::FAllocationsProvider::EditFree(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId RootHeapId)
```

AST · строки 1636–1647

```
1638 Вызывает EditAccessCheck()
1640 Если (!bInitialized)
1642   Завершает вызов без значения
1645 Операция — ++FreeEvents
1646 Вызывает FreeInternal(ThreadId, Time, CallstackId, Address, RootHeapId)
```

<a id="sym-986417"></a>

## TraceServices::FAllocationsProvider::FreeInternal

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1651 · function

```
void TraceServices::FAllocationsProvider::FreeInternal(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId RootHeapId)
```

AST · строки 1651–1762

```
1653 Вызывает INSIGHTS_WATCH_API_LOGF(ThreadId, Time, Address, "Free 0x%llX : RootHeap=%u CallstackId=%u", Address, RootHeapId, CallstackId)
1654 Вызывает INSIGHTS_FILTER_EVENT(ThreadId, Time, Address, RootHeapId, CallstackId)
1656 Если (Address == 0 && RootHeapId == EMemoryTraceRootHeap::SystemMemory)
1658   Ветка препроцессора — #if INSIGHTS_WARNINGS_FOR_NULLPTR_ALLOCS
1659     Операция — ++FreeWarnings
1660     Если (FreeWarnings <= MaxLogMessagesPerWarningType)
1662       Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Free for address 0 : RootHeap=%u, Time=%f, CallstackId=%u", RootHeapId, Time, CallstackId)
1665   Завершает вызов без значения
1668 Если (!IsValidRootHeap(RootHeapId))
1670   Операция — ++FreeWarnings
1671   Если (FreeWarnings <= MaxLogMessagesPerWarningType)
1673     Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Free with invalid root heap id (%u).", RootHeapId)
1675   Завершает вызов без значения
1678 Объявляет — FRootHeap& RootHeap = *RootHeaps[RootHeapId];
1680 Вызывает RootHeap.SbTree->SetTimeForEvent(RootHeap.EventIndex, Time)
1682 Вызывает AdvanceTimelines(Time)
1684 Объявляет — FAllocationItem* Alloc = RootHeap.LiveAllocs->Remove(Address);
1685 Если (!Alloc)
1688   Записывает в Alloc значение RootHeap.LiveAllocs->FindHeapRef(Address)
1689   Если (Alloc)
1691     Вызывает INSIGHTS_WATCH_INDIRECT_API_LOGF("UnmarkAllocationAsHeap", ThreadId, Time, Address)
1692     Вызывает EditUnmarkAllocationAsHeap(ThreadId, Time, CallstackId, Address, Alloc->Heap)
1693     Вызывает RootHeap.SbTree->SetTimeForEvent(RootHeap.EventIndex, Time)
1694     Записывает в Alloc значение RootHeap.LiveAllocs->Remove(Address)
1695     Вызывает check(Alloc != nullptr)
1699 Ветка препроцессора — #if INSIGHTS_VALIDATE_FREE_EVENTS
1700   Если (!Alloc)
1702     Операция — ++FreeErrors
1703     Если (FreeErrors <= MaxLogMessagesPerErrorType)
1705       Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Invalid FREE event (Address=0x%llX, RootHeap=%u, Time=%f, CallstackId=%u)! A fake alloc will be created with size 0.", Address, RootHeapId, Time, CallstackId)
1709     Объявляет — constexpr uint64 FakeAllocSize = 0;
1710     Объявляет — constexpr uint32 FakeAllocAlignment = 0;
1711     Вызывает INSIGHTS_WATCH_INDIRECT_API_LOGF("Alloc", ThreadId, Time, Address)
1712     Вызывает AllocInternal(ThreadId, Time, CallstackId, Address, FakeAllocSize, FakeAllocAlignment, RootHeapId)
1713     Вызывает RootHeap.SbTree->SetTimeForEvent(RootHeap.EventIndex, Time)
1714     Записывает в Alloc значение RootHeap.LiveAllocs->Remove(Address)
1715     Вызывает check(Alloc != nullptr)
1719 Если (Alloc)
1721   Вызывает ensure(!Alloc->IsHeap())
1723   Вызывает Alloc->SetEndEventIndex(RootHeap.EventIndex)
1724   Вызывает Alloc->SetEndTime(Time)
1725   Вызывает Alloc->SetFreeThreadId(ThreadId)
1726   Записывает в Alloc->FreeCallstackId значение CallstackId
1728   Объявляет — const uint64 AllocSize = Alloc->GetSize();
1729   Объявляет — const uint32 EventDistance = Alloc->GetEventDistance();
1731   Вызывает RootHeap.SbTree->AddAlloc(Alloc)
1732   Записывает в Alloc значение nullptr
1734   Вызывает RootHeap.UpdateHistogramByEventDistance(EventDistance)
1737   Обновляет TotalAllocatedMemory операцией -= с AllocSize
1738   Операция — --TotalLiveAllocations
1739   Вызывает SetMinSampleU64(ETimelineU64::MinTotalAllocatedMemory, TotalAllocatedMemory)
1740   Вызывает SetMinSampleU32(ETimelineU32::MinLiveAllocations, TotalLiveAllocations)
1741   Вызывает IncSampleU32(ETimelineU32::FreeEvents)
1743 Иначе
1745   Операция — ++FreeErrors
1746   Если (FreeErrors <= MaxLogMessagesPerErrorType)
1748     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Invalid FREE event (Address=0x%llX, RootHeap=%u, Time=%f, CallstackId=%u)!", Address, RootHeapId, Time, CallstackId)
1752 Операция — ++FreeCount
1753 Если (RootHeap.EventIndex != ~0u)
1755   Операция — RootHeap.EventIndex++
1757 Иначе
1759   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Too many events!")
1760   Записывает в bInitialized значение false
```

<a id="sym-986418"></a>

## TraceServices::FAllocationsProvider::EditUpdateAlloc

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1766 · function

```
void TraceServices::FAllocationsProvider::EditUpdateAlloc(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId RootHeapId)
```

AST · строки 1766–1822

```
1768 Вызывает EditAccessCheck()
1770 Если (!bInitialized)
1772   Завершает вызов без значения
1775 Вызывает INSIGHTS_WATCH_API_LOGF(ThreadId, Time, Address, "UpdateAlloc 0x%llX : RootHeap=%u CallstackId=%u", Address, RootHeapId, CallstackId)
1776 Вызывает INSIGHTS_FILTER_EVENT(ThreadId, Time, Address, RootHeapId, CallstackId)
1778 Если (!IsValidRootHeap(RootHeapId))
1780   Операция — ++MiscWarnings
1781   Если (MiscWarnings <= MaxLogMessagesPerWarningType)
1783     Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Update alloc with invalid root heap id (%u).", RootHeapId)
1785   Завершает вызов без значения
1788 Объявляет — FRootHeap& RootHeap = *RootHeaps[RootHeapId];
1791 Объявляет — FAllocationItem* Alloc = RootHeap.LiveAllocs->FindRef(Address);
1792 Если (Alloc)
1794   Объявляет — const uint32 AllocCallstackId = Alloc->AllocCallstackId;
1795   Объявляет — const uint64 AllocSize = Alloc->GetSize();
1796   Объявляет — const uint32 AllocAlignment = Alloc->GetAlignment();
1797   Вызывает FreeInternal(ThreadId, Time, CallstackId, Address, RootHeapId)
1798   Вызывает AllocInternal(ThreadId, Time, AllocCallstackId, Address, AllocSize, AllocAlignment, RootHeapId)
1799   Завершает вызов без значения
1803 Записывает в Alloc значение RootHeap.LiveAllocs->FindHeapRef(Address)
1804 Если (Alloc)
1806   Объявляет — const uint32 AllocCallstackId = Alloc->AllocCallstackId;
1807   Объявляет — const uint64 AllocSize = Alloc->GetSize();
1808   Объявляет — const uint32 AllocAlignment = Alloc->GetAlignment();
1809   Объявляет — const HeapId AllocHeapId = Alloc->GetHeapId();
1810   Объявляет — const EMemoryTraceHeapAllocationFlags AllocHeapFlags = Alloc->GetFlags();
1811   Вызывает FreeInternal(ThreadId, Time, CallstackId, Address, RootHeapId)
1812   Вызывает AllocInternal(ThreadId, Time, AllocCallstackId, Address, AllocSize, AllocAlignment, RootHeapId)
1813   Вызывает EditMarkAllocationAsHeap(ThreadId, Time, AllocCallstackId, Address, AllocHeapId, AllocHeapFlags)
1814   Завершает вызов без значения
1817 Операция — ++MiscErrors
1818 Если (MiscErrors <= MaxLogMessagesPerErrorType)
1820   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] UpdateAlloc: Address 0x%llX not found (RootHeap=%u, Time=%f, CallstackId=%u)!", Address, RootHeapId, Time, CallstackId)
```

<a id="sym-986419"></a>

## TraceServices::FAllocationsProvider::EditSwapOp

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1826 · function

```
void TraceServices::FAllocationsProvider::EditSwapOp(uint32 ThreadId,double Time,uint64 UnmaskedPageAddress,EMemoryTraceSwapOperation SwapOp,uint64 CompressedPageSize,uint32 CallstackId)
```

AST · строки 1826–1978

```
1828 Вызывает EditAccessCheck()
1830 Если (!bInitialized)
1832   Завершает вызов без значения
1835 Операция — ++SwapOpEvents
1837 Объявляет — HeapId RootHeapId = EMemoryTraceRootHeap::SystemMemory;
1839 Если (!IsValidRootHeap(RootHeapId))
1841   Завершает вызов без значения
1844 Объявляет — FRootHeap& RootHeap = *RootHeaps[RootHeapId];
1846 Объявляет — const uint64 MaskedPagedAddress = UnmaskedPageAddress & (~(PlatformPageSize - 1));
1849 Если (SwapOp == EMemoryTraceSwapOperation::PageOut && RootHeap.LiveAllocs->FindSwapRef(MaskedPagedAddress) != nullptr)
1852   Операция — ++SwapErrors
1853   Если (SwapErrors <= MaxLogMessagesPerErrorType)
1855     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] EditSwapOp: Trying to swap out page 0x%llX that is currently already in swap (Time=%f, CallstackId=%u). A fake swap page in will be created.", MaskedPagedAddress, Time, CallstackId)
1858   Вызывает EditSwapOp(ThreadId, Time, UnmaskedPageAddress, EMemoryTraceSwapOperation::PageIn, CompressedPageSize, CallstackId)
1861 Вызывает RootHeap.SbTree->SetTimeForEvent(RootHeap.EventIndex, Time)
1863 Вызывает AdvanceTimelines(Time)
1865 Выбор ветви — switch(SwapOp)
1867   Ветка EMemoryTraceSwapOperation::PageOut
1869     Вызывает IncSampleU32(ETimelineU32::PageOutEvents)
1870     Выходит из ближайшего цикла или switch — break;
1872   Ветка EMemoryTraceSwapOperation::PageIn
1874     Вызывает IncSampleU32(ETimelineU32::PageInEvents)
1875     Выходит из ближайшего цикла или switch — break;
1877   Ветка EMemoryTraceSwapOperation::FreeInSwap
1879     Вызывает IncSampleU32(ETimelineU32::SwapFreeEvents)
1880     Выходит из ближайшего цикла или switch — break;
1882   Ветка default
1883     Выходит из ближайшего цикла или switch — break;
1886 Если (MaskedPagedAddress != 0)
1888   Выбор ветви — switch(SwapOp)
1890     Ветка EMemoryTraceSwapOperation::PageOut
1892       Обновляет TotalSwapMemory операцией += с PlatformPageSize
1893       Обновляет TotalCompressedSwapMemory операцией += с CompressedPageSize
1894       Вызывает SetMaxSampleU64(ETimelineU64::MaxTotalSwapMemory, TotalSwapMemory)
1895       Вызывает SetMaxSampleU64(ETimelineU64::MaxTotalCompressedSwapMemory, TotalCompressedSwapMemory)
1897       Объявляет — FAllocationItem* Alloc = RootHeap.LiveAllocs->AddNewSwap(MaskedPagedAddress);
1898       Объявляет — FAllocationItem& Allocation = *Alloc;
1900       Вызывает INSIGHTS_SLOW_CHECK(Allocation.Address == Address)
1901       Вызывает Allocation.SetSize(CompressedPageSize)
1902       Вызывает Allocation.SetAlignment(0)
1903       Записывает в Allocation.StartEventIndex значение RootHeap.EventIndex
1904       Записывает в Allocation.EndEventIndex значение (uint32)-1
1905       Записывает в Allocation.StartTime значение Time
1906       Записывает в Allocation.EndTime значение std::numeric_limits<double>::infinity()
1907       Вызывает Allocation.SetAllocThreadId(ThreadId)
1908       Записывает в Allocation.FreeThreadId значение 0
1909       Записывает в Allocation.AllocCallstackId значение CallstackId
1910       Записывает в Allocation.FreeCallstackId значение 0
1911       Записывает в Allocation.MetadataId значение MetadataProvider.InvalidMetadataId
1912       Записывает в Allocation.Tag значение 0
1913       Вызывает Allocation.SetHeapId(RootHeapId)
1914       Вызывает Allocation.SetFlags(EMemoryTraceHeapAllocationFlags::Swap)
1916       Вызывает RootHeap.UpdateHistogramByAllocSize(CompressedPageSize)
1917       Выходит из ближайшего цикла или switch — break;
1919     Ветка EMemoryTraceSwapOperation::PageIn
1920     Ветка EMemoryTraceSwapOperation::FreeInSwap
1922       Если (TotalSwapMemory >= PlatformPageSize)
1924         Обновляет TotalSwapMemory операцией -= с PlatformPageSize
1926       Вызывает SetMinSampleU64(ETimelineU64::MinTotalSwapMemory, TotalSwapMemory)
1928       Объявляет — FAllocationItem* Alloc = RootHeap.LiveAllocs->RemoveSwap(MaskedPagedAddress);
1930       Если (Alloc)
1932         Вызывает Alloc->SetEndEventIndex(RootHeap.EventIndex)
1933         Вызывает Alloc->SetEndTime(Time)
1934         Вызывает Alloc->SetFreeThreadId(ThreadId)
1935         Записывает в Alloc->FreeCallstackId значение CallstackId
1937         Объявляет — const uint64 AllocSize = Alloc->GetSize();
1938         Объявляет — const uint32 EventDistance = Alloc->GetEventDistance();
1940         Вызывает RootHeap.SbTree->AddAlloc(Alloc)
1941         Записывает в Alloc значение nullptr
1943         Вызывает RootHeap.UpdateHistogramByEventDistance(EventDistance)
1946         Записывает в CompressedPageSize значение AllocSize
1947         Если (TotalCompressedSwapMemory >= CompressedPageSize)
1949           Обновляет TotalCompressedSwapMemory операцией -= с CompressedPageSize
1951         Вызывает SetMinSampleU64(ETimelineU64::MinTotalCompressedSwapMemory, TotalCompressedSwapMemory)
1953       Иначе
1955         Операция — ++SwapErrors
1956         Если (SwapErrors <= MaxLogMessagesPerErrorType)
1958           Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] EditSwapOp: Trying to page in swap page 0x%llX that is currently not in swap (Time=%f, CallstackId=%u). Ignoring page in. Swap total compressed memory value will be invalid.", MaskedPagedAddress, Time, CallstackId)
1962       Выходит из ближайшего цикла или switch — break;
1964     Ветка default
1965       Выходит из ближайшего цикла или switch — break;
1969 Если (RootHeap.EventIndex != ~0u)
1971   Операция — RootHeap.EventIndex++
1973 Иначе
1975   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Too many events!")
1976   Записывает в bInitialized значение false
```

<a id="sym-986420"></a>

## TraceServices::FAllocationsProvider::EditHeapSpec

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1982 · function

```
void TraceServices::FAllocationsProvider::EditHeapSpec(HeapId Id,HeapId ParentId,const FStringView & Name,EMemoryTraceHeapFlags Flags)
```

AST · строки 1982–1989

```
1984 Вызывает EditAccessCheck()
1986 Вызывает INSIGHTS_API_LOGF(0u, 0.0, 0ull, "HeapSpec : Id=%u ParentId=%u Name=\"%.*ls\" Flags=0x%X", Id, ParentId, Name.Len(), Name.GetData(), uint32(Flags))
1988 Вызывает AddHeapSpec(Id, ParentId, Name, Flags)
```

<a id="sym-986421"></a>

## TraceServices::FAllocationsProvider::GetOrCreateHeapSpec

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 1993 · function

```
IAllocationsProvider::FHeapSpec & TraceServices::FAllocationsProvider::GetOrCreateHeapSpec(HeapId Id)
```

Границы Ctags · строки 1993–2016

```
1995 Если (Id < (uint32)HeapSpecs.Num())
1997   Если (HeapSpecs[Id] != nullptr)
1999     Возвращает *HeapSpecs[Id]
2002 Иначе
2004   Вызывает HeapSpecs.AddDefaulted(Id - HeapSpecs.Num() + 1)
2007 Объявляет — FHeapSpec* HeapSpec = new FHeapSpec();
2009 Записывает в HeapSpec->Id значение Id
2010 Записывает в HeapSpec->Parent значение nullptr
2011 Записывает в HeapSpec->Name значение GDefaultHeapName
2012 Записывает в HeapSpec->Flags значение EMemoryTraceHeapFlags::None
2014 Записывает в HeapSpecs[Id] значение HeapSpec
2015 Возвращает *HeapSpec
```

<a id="sym-986422"></a>

## TraceServices::FAllocationsProvider::FindParentRootHeapUnchecked

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2020 · function

```
FAllocationsProvider::FRootHeap & TraceServices::FAllocationsProvider::FindParentRootHeapUnchecked(HeapId Id) const
```

Границы Ctags · строки 2020–2028

```
2022 Объявляет — const FHeapSpec* HeapSpec = HeapSpecs[Id];
2023 Цикл с условием — while (HeapSpec->Parent != nullptr)
2025   Записывает в HeapSpec значение HeapSpec->Parent
2027 Возвращает *RootHeaps[HeapSpec->Id]
```

<a id="sym-986423"></a>

## TraceServices::FAllocationsProvider::CreateRootHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2032 · function

```
void TraceServices::FAllocationsProvider::CreateRootHeap(HeapId Id)
```

AST · строки 2032–2044

```
2034 Объявляет — FRootHeap* RootHeapPtr = new FRootHeap();
2036 Записывает в RootHeapPtr->HeapSpec значение &GetOrCreateHeapSpec(Id)
2038 Объявляет — constexpr uint32 ColumnShift = 17;
2039 Записывает в RootHeapPtr->SbTree значение new FSbTree(Session.GetLinearAllocator(), ColumnShift)
2041 Записывает в RootHeapPtr->LiveAllocs значение new FLiveAllocCollection()
2043 Записывает в RootHeaps[Id] значение RootHeapPtr
```

<a id="sym-986424"></a>

## TraceServices::FAllocationsProvider::AddHeapSpec

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2048 · function

```
void TraceServices::FAllocationsProvider::AddHeapSpec(HeapId Id,HeapId ParentId,const FStringView & Name,EMemoryTraceHeapFlags Flags)
```

AST с фрагментами · строки 2048–2138

```
2050 Объявляет — const TCHAR* HeapName = Session.StoreString(Name);
2052 Если (Id < MaxRootHeaps)
2054   Объявляет — FHeapSpec* HeapSpec = HeapSpecs[Id];
2055   Объявляет — FRootHeap* RootHeapPtr = RootHeaps[Id];
2057   Если (RootHeapPtr != nullptr)
2059     Вызывает check(HeapSpec != nullptr)
2060     Вызывает check(HeapSpec->Id == Id)
2062     Вызывает check(RootHeapPtr->HeapSpec == HeapSpec)
2063     Вызывает check(RootHeapPtr->SbTree != nullptr)
2064     Вызывает check(RootHeapPtr->LiveAllocs != nullptr)
2067     Если (Id != 0)
2069       Операция — ++HeapWarnings
2070       Если (HeapWarnings <= MaxLogMessagesPerWarningType)
2072         Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Root heap %u has changed from (\"%ls\", flags=%u) to (\"%ls\", flags=%u).", Id, HeapSpec->Name, int(HeapSpec->Flags), HeapName, int(Flags))
2081   Иначе
2083     Вызывает check(HeapSpec == nullptr)
2085     Вызывает CreateRootHeap(Id)
2087     Записывает в HeapSpec значение HeapSpecs[Id]
2088     Вызывает check(HeapSpec != nullptr)
2091   Записывает в HeapSpec->Name значение HeapName
2092   Записывает в HeapSpec->Flags значение Flags
2094 Иначе
2096   Объявляет — FHeapSpec& ParentHeapSpec = GetOrCreateHeapSpec(ParentId);
2097   Если (ParentHeapSpec.Name == GDefaultHeapName)
2099     Если (ParentId < MaxRootHeaps && RootHeaps[ParentId] == nullptr)
2101       Вызывает CreateRootHeap(ParentId)
2104     Операция — ++HeapWarnings
2105     Если (HeapWarnings <= MaxLogMessagesPerWarningType)
2107       Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Heap %u (\"%ls\") is used before its parent heap %u was announced.", Id, HeapName, ParentId)
2111   Если (IsValidHeap(Id))
2113     Объявляет — FHeapSpec& PreviousHeap = GetHeapSpecUnchecked(Id);
2114     Если (PreviousHeap.Name != GDefaultHeapName)
2116       Операция — ++HeapWarnings
2117       Если (HeapWarnings <= MaxLogMessagesPerWarningType)
2119         Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Heap %u has changed from (\"%ls\", parent=\"%ls\", flags=%u) to (\"%ls\", parent=\"%ls\", flags=%u).", Id, PreviousHeap.Name, PreviousHeap.Parent && PreviousHeap.Parent->Name ? PreviousHeap.Parent->Name : TEXT(""), int(PreviousHeap.Flags), HeapName, ParentHeapSpec.Name ? ParentHeapSpec.Name : TEXT(""), int(Flags))
2131   Объявляет — FHeapSpec& HeapSpec = GetOrCreateHeapSpec(Id);
2132   Записывает в HeapSpec.Parent значение &ParentHeapSpec
2133   Записывает в HeapSpec.Name значение HeapName
2134   Записывает в HeapSpec.Flags значение Flags
2136   Вызывает ParentHeapSpec.Children.Add(&HeapSpec)
```

<a id="sym-986425"></a>

## TraceServices::FAllocationsProvider::EditMarkAllocationAsHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2142 · function

```
void TraceServices::FAllocationsProvider::EditMarkAllocationAsHeap(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId Heap,EMemoryTraceHeapAllocationFlags Flags)
```

AST · строки 2142–2239

```
2144 Вызывает EditAccessCheck()
2146 Если (!bInitialized)
2148   Завершает вызов без значения
2151 Операция — ++HeapEvents
2153 Вызывает INSIGHTS_WATCH_API_LOGF(ThreadId, Time, Address, "MarkAllocAsHeap 0x%llX : Heap=%u Flags=0x%X CallstackId=%u", Address, Heap, uint32(Flags), CallstackId)
2155 Если (!IsValidHeap(Heap))
2157   Операция — ++HeapErrors
2158   Если (HeapErrors <= MaxLogMessagesPerErrorType)
2160     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HeapMarkAlloc: Heap %u is not valid (Address=0x%llX, Time=%f, CallstackId=%u)!", Heap, Address, Time, CallstackId)
2162   Завершает вызов без значения
2165 Объявляет — const FHeapSpec& HeapSpec = GetHeapSpecUnchecked(Heap);
2166 Объявляет — const FRootHeap& RootHeap = FindParentRootHeapUnchecked(Heap);
2168 Вызывает INSIGHTS_FILTER_EVENT(ThreadId, Time, Address, RootHeap.HeapSpec->Id, CallstackId)
2170 Ветка препроцессора — #if 0 // TODO
2171   Если (Heap == RootHeap.HeapSpec->Id)
2173     Операция — ++HeapWarnings
2174     Если (HeapWarnings <= MaxLogMessagesPerWarningType)
2176       Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] HeapMarkAlloc: Heap %u is a root heap (Address=0x%llX, Time=%f, CallstackId=%u)!", Heap, Address, Time, CallstackId)
2182 Объявляет — FAllocationItem* Alloc = RootHeap.LiveAllocs->Remove(Address);
2184 Ветка препроцессора — #if INSIGHTS_VALIDATE_HEAP_MARK_ALLOC_EVENTS
2185   Если (!Alloc)
2187     Операция — ++HeapErrors
2188     Если (HeapErrors <= MaxLogMessagesPerErrorType)
2190       Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HeapMarkAlloc: Could not find alloc with address 0x%llX (Heap=%u \"%ls\", Flags=%u, Time=%f, CallstackId=%u)!", Address, Heap, HeapSpec.Name, uint32(Flags), Time, CallstackId)
2191       Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HeapMarkAlloc: A fake alloc will be created with size 0.")
2195     Объявляет — constexpr uint64 FakeAllocSize = 0;
2196     Объявляет — constexpr uint32 FakeAllocAlignment = 0;
2197     Вызывает INSIGHTS_WATCH_INDIRECT_API_LOGF("Alloc", ThreadId, Time, Address)
2198     Вызывает AllocInternal(ThreadId, Time, CallstackId, Address, FakeAllocSize, FakeAllocAlignment, RootHeap.HeapSpec->Id)
2199     Вызывает RootHeap.SbTree->SetTimeForEvent(RootHeap.EventIndex, Time)
2200     Записывает в Alloc значение RootHeap.LiveAllocs->Remove(Address)
2201     Вызывает check(Alloc != nullptr)
2205 Если (Alloc)
2207   Вызывает check(Address == Alloc->Address)
2210   Вызывает ensure(EnumHasAnyFlags(Flags, EMemoryTraceHeapAllocationFlags::Heap))
2211   Вызывает ensure(!Alloc->IsHeap())
2212   Вызывает Alloc->AddHeapFlag()
2213   Вызывает Alloc->SetHeapId(Heap)
2214   Если (CallstackId != 0)
2216     Записывает в Alloc->AllocCallstackId значение CallstackId
2220   Вызывает RootHeap.LiveAllocs->AddHeap(Alloc)
2223   Обновляет TotalAllocatedMemory операцией -= с Alloc->GetSize()
2224   Операция — --TotalLiveAllocations
2225   Вызывает SetMinSampleU64(ETimelineU64::MinTotalAllocatedMemory, TotalAllocatedMemory)
2226   Вызывает SetMinSampleU32(ETimelineU32::MinLiveAllocations, TotalLiveAllocations)
2227   Вызывает IncSampleU32(ETimelineU32::FreeEvents)
2229 Иначе
2231   Операция — ++HeapErrors
2232   Если (HeapErrors <= MaxLogMessagesPerErrorType)
2234     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HeapMarkAlloc: Could not find alloc with address 0x%llX (Heap=%u \"%ls\", Flags=%u, Time=%f, CallstackId=%u)!", Address, Heap, HeapSpec.Name, uint32(Flags), Time, CallstackId)
2238 Операция — ++HeapCount
```

<a id="sym-986426"></a>

## TraceServices::FAllocationsProvider::EditUnmarkAllocationAsHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2243 · function

```
void TraceServices::FAllocationsProvider::EditUnmarkAllocationAsHeap(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId Heap)
```

AST с фрагментами · строки 2243–2445

```
2245 Вызывает EditAccessCheck()
2247 Если (!bInitialized)
2249   Завершает вызов без значения
2252 Операция — ++HeapEvents
2254 Вызывает INSIGHTS_WATCH_API_LOGF(ThreadId, Time, Address, "UnmarkAllocAsHeap 0x%llX : Heap=%u CallstackId=%u", Address, Heap, CallstackId)
2256 Если (!IsValidHeap(Heap))
2258   Операция — ++HeapErrors
2259   Если (HeapErrors <= MaxLogMessagesPerErrorType)
2261     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HeapUnmarkAlloc: Heap %u is not valid (Address=0x%llX, Time=%f, CallstackId=%u)!", Heap, Address, Time, CallstackId)
2263   Завершает вызов без значения
2266 Объявляет — const FHeapSpec& HeapSpec = GetHeapSpecUnchecked(Heap);
2267 Объявляет — const FRootHeap& RootHeap = FindParentRootHeapUnchecked(Heap);
2269 Вызывает INSIGHTS_FILTER_EVENT(ThreadId, Time, Address, RootHeap.HeapSpec->Id, CallstackId)
2271 Ветка препроцессора — #if 0 // TODO
2272   Если (Heap == RootHeap.HeapSpec->Id)
2274     Операция — ++HeapWarnings
2275     Если (HeapWarnings <= MaxLogMessagesPerWarningType)
2277       Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] HeapUnmarkAlloc: Heap %u is a root heap (Address=0x%llX, Time=%f, CallstackId=%u)!", Heap, Address, Time, CallstackId)
2283 Объявляет — FAllocationItem* Alloc = RootHeap.LiveAllocs->RemoveHeap(Address);
2285 Ветка препроцессора — #if INSIGHTS_VALIDATE_HEAP_UNMARK_ALLOC_EVENTS
2286   Если (!Alloc)
2288     Операция — ++HeapErrors
2289     Если (HeapErrors <= MaxLogMessagesPerErrorType)
2291       Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HeapUnmarkAlloc: Could not find heap with address 0x%llX (Heap=%u \"%ls\", Time=%f, CallstackId=%u)!", Address, Heap, HeapSpec.Name, Time, CallstackId)
2295     Записывает в Alloc значение RootHeap.LiveAllocs->Remove(Address)
2297     Если (!Alloc)
2299       Если (HeapErrors <= MaxLogMessagesPerErrorType)
2301         Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HeapUnmarkAlloc: A fake heap alloc will be created with size 0.")
2305       Объявляет — constexpr uint64 FakeAllocSize = 0;
2306       Объявляет — constexpr uint32 FakeAllocAlignment = 0;
2307       Вызывает INSIGHTS_WATCH_INDIRECT_API_LOGF("Alloc", ThreadId, Time, Address)
2308       Вызывает AllocInternal(ThreadId, Time, CallstackId, Address, FakeAllocSize, FakeAllocAlignment, RootHeap.HeapSpec->Id)
2309       Вызывает RootHeap.SbTree->SetTimeForEvent(RootHeap.EventIndex, Time)
2310       Записывает в Alloc значение RootHeap.LiveAllocs->Remove(Address)
2311       Вызывает check(Alloc != nullptr)
2313     Иначе
2315       Если (HeapErrors <= MaxLogMessagesPerErrorType)
2317         Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HeapUnmarkAlloc: An alloc (Size=%llu, CallstackId=%u) with this address exists. It will be temporary marked as heap.", Alloc->GetSize(), Alloc->AllocCallstackId)
2322     Обновляет TotalAllocatedMemory операцией -= с Alloc->GetSize()
2323     Операция — --TotalLiveAllocations
2324     Вызывает SetMinSampleU64(ETimelineU64::MinTotalAllocatedMemory, TotalAllocatedMemory)
2325     Вызывает SetMinSampleU32(ETimelineU32::MinLiveAllocations, TotalLiveAllocations)
2327     Ветка препроцессора — #if INSIGHTS_VALIDATE_ALLOC_EVENTS && INSIGHTS_DOUBLE_ALLOC_FREE_PREVIOUS
2329       Вызывает ensure(RootHeap.LiveAllocs->FindRef(Address) == nullptr)
2333     Вызывает ensure(!Alloc->IsHeap())
2334     Вызывает Alloc->AddHeapFlag()
2335     Вызывает Alloc->SetHeapId(Heap)
2336     Записывает в Alloc->AllocCallstackId значение CallstackId
2340 Если (Alloc)
2342   Вызывает check(Address == Alloc->Address)
2345   Объявляет — const bool bSearchLiveAllocs = EnumHasAnyFlags(HeapSpec.Flags, EMemoryTraceHeapFlags::NeverFrees);
2348   Если (bSearchLiveAllocs)
2351     Объявляет — uint64 AllocatedSizeInHeap = 0;
2352     Операция — struct FAllocInHeap { uint64 Address; uint64 Size; }
2357     Объявляет — TArray<FAllocInHeap> AllocsInHeap;
2358     Объявляет — const uint64 HeapSize = Alloc->GetSize();
2359     Объявляет — const uint64 EndAddress = Alloc->Address + HeapSize;
2360     Вызывает RootHeap.LiveAllocs->Enumerate(Address, EndAddress, [&AllocatedSizeInHeap, &AllocsInHeap] (const FAllocationItem& ChildAlloc) { const uint64 ChildAllocSize = ChildAlloc.GetSize(); AllocatedSizeInHeap += ChildAllocSize; AllocsInHeap.Add({ ChildAlloc.Address, ChildAllocSize }); })
2369     Если (AllocsInHeap.Num() > 0)
2371       Если (!EnumHasAnyFlags(HeapSpec.Flags, EMemoryTraceHeapFlags::NeverFrees))
2373         Операция — ++HeapWarnings
2374         Если (HeapWarnings <= MaxLogMessagesPerWarningType)
2377           Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] HeapUnmarkAlloc: %d memory leaks (%llu bytes) detected for heap %u (\"%ls\", Address=0x%llX, Size=%llu, Time=%f, CallstackId=%u)", AllocsInHeap.Num(), AllocatedSizeInHeap, Heap, HeapSpec.Name, Address, HeapSize, Time, CallstackId)
2379           Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] Top memory leaks:")
2380           Вызывает AllocsInHeap.Sort([this](const FAllocInHeap& A, const FAllocInHeap& B) -> bool { return A.Size > B.Size; })
2381           Объявляет — int NumAllocsInTop = 10;
2382           Перебор — for (const FAllocInHeap& AllocInHeap : AllocsInHeap)
2384             Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc]     alloc 0x%llX (%llu bytes)", AllocInHeap.Address, AllocInHeap.Size)
2385             Если (--NumAllocsInTop <= 0)
2387               Выходит из ближайшего цикла или switch — break;
2392       Ветка препроцессора — #if 0 // debug
2393         Операция — else { UE_LOGF(LogTraceServices, Log, "[MemAlloc] HeapUnmarkAlloc: %d memory allocs (%llu bytes) freed for heap %u (\"%ls\", Address=0x%llX, Size=%llu, Time=%f, CallstackId=%u)", AllocsInHeap.Num(), AllocatedSizeInHeap, Heap, HeapSpec.Name, Address, HeapSize, Time, CallstackId); }
2401       Перебор — for (const FAllocInHeap& AllocInHeap : AllocsInHeap)
2403         Вызывает INSIGHTS_WATCH_INDIRECT_API_LOGF("Free", ThreadId, Time, AllocInHeap.Address)
2404         Вызывает FreeInternal(ThreadId, Time, CallstackId, AllocInHeap.Address, RootHeap.HeapSpec->Id)
2409   Объявляет — const uint64 AllocSize = Alloc->GetSize();
2410   Объявляет — const uint32 AllocAlignment = Alloc->GetAlignment();
2411   Объявляет — const uint32 AllocCallstackId = Alloc->AllocCallstackId;
2412   Объявляет — const TagIdType AllocTag = Alloc->Tag;
2415   Вызывает ensure(Alloc->IsHeap())
2416   Вызывает Alloc->RemoveHeapFlag()
2417   Вызывает RootHeap.LiveAllocs->Add(Alloc)
2418   Записывает в Alloc значение nullptr
2421   Обновляет TotalAllocatedMemory операцией += с AllocSize
2422   Операция — ++TotalLiveAllocations
2423   Вызывает SetMaxSampleU64(ETimelineU64::MaxTotalAllocatedMemory, TotalAllocatedMemory)
2424   Вызывает SetMaxSampleU32(ETimelineU32::MaxLiveAllocations, TotalLiveAllocations)
2425   Вызывает IncSampleU32(ETimelineU32::AllocEvents)
2429   Объявляет — const uint8 Tracker = 1;
2430   Вызывает TagTracker.PushTagFromPtr(ThreadId, Tracker, AllocTag)
2431   Вызывает INSIGHTS_WATCH_INDIRECT_API_LOGF("Free", ThreadId, Time, Address)
2432   Вызывает FreeInternal(ThreadId, Time, CallstackId, Address, RootHeap.HeapSpec->Id)
2433   Вызывает INSIGHTS_WATCH_INDIRECT_API_LOGF("Alloc", ThreadId, Time, Address)
2434   Вызывает AllocInternal(ThreadId, Time, AllocCallstackId, Address, AllocSize, AllocAlignment, RootHeap.HeapSpec->Id)
2435   Вызывает TagTracker.PopTagFromPtr(ThreadId, Tracker)
2437 Иначе
2439   Операция — ++HeapErrors
2440   Если (HeapErrors <= MaxLogMessagesPerErrorType)
2442     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HeapUnmarkAlloc: Could not find heap with address 0x%llX (Heap=%u \"%ls\", Time=%f, CallstackId=%u)!", Address, Heap, HeapSpec.Name, Time, CallstackId)
```

<a id="sym-986427"></a>

## TraceServices::FAllocationsProvider::EditUnmarkAllocationAsHeap::__anon86f1c9fb0102

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2363 · function

```
TraceServices::FAllocationsProvider::EditUnmarkAllocationAsHeap::__anon86f1c9fb0102(const FAllocationItem& ChildAlloc)
```

Лямбда AST · строки 2363–2367

```
2361 Захват лямбды — [&AllocatedSizeInHeap, &AllocsInHeap]
2364 Объявляет — const uint64 ChildAllocSize = ChildAlloc.GetSize();
2365 Обновляет AllocatedSizeInHeap операцией += с ChildAllocSize
2366 Вызывает AllocsInHeap.Add({ ChildAlloc.Address, ChildAllocSize })
```

<a id="sym-986428"></a>

## TraceServices::FAllocationsProvider::EditUnmarkAllocationAsHeap::__anon86f1c9fb0202

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2380 · function

```
bool TraceServices::FAllocationsProvider::EditUnmarkAllocationAsHeap::__anon86f1c9fb0202(const FAllocInHeap& A, const FAllocInHeap& B)
```

Лямбда AST · строки 2380–2380

```
2380 Захват лямбды — [this]
2380 Возвращает A.Size > B.Size
```

<a id="sym-986429"></a>

## TraceServices::FAllocationsProvider::FRootHeap::UpdateHistogramByAllocSize

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2449 · function

```
void TraceServices::FAllocationsProvider::FRootHeap::UpdateHistogramByAllocSize(uint64 Size)
```

Границы Ctags · строки 2449–2476

```
2451 Если (Size > MaxAllocSize)
2453   Записывает в MaxAllocSize значение Size
2469 Объявляет — uint32 Index = 0;
2470 Если (Size != 0)
2472   Записывает в Index значение 65 - static_cast<uint32>(FMath::CountLeadingZeros64(Size - 1))
2473   Вызывает check(Index < NumAllocSizeHistogramPow2)
2475 Операция — ++AllocSizeHistogramPow2[Index]
```

<a id="sym-986430"></a>

## TraceServices::FAllocationsProvider::FRootHeap::UpdateHistogramByEventDistance

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2480 · function

```
void TraceServices::FAllocationsProvider::FRootHeap::UpdateHistogramByEventDistance(uint32 EventDistance)
```

Границы Ctags · строки 2480–2519

```
2482 Если (EventDistance > MaxEventDistance)
2484   Записывает в MaxEventDistance значение EventDistance
2498 Объявляет — uint32 Index;
2499 Если (EventDistance == 0)
2501   Записывает в Index значение 0
2503 Иначе
2503   Если (EventDistance != uint32(-1))
2505     Операция — --EventDistance
2506     Записывает в Index значение 1
2507     Цикл с условием — while (EventDistance > 0)
2509       Операция — ++Index
2510       Обновляет EventDistance операцией /= с 10
2512     Вызывает check(Index < NumEventDistanceHistogramPow10 - 1)
2514   Иначе
2516     Записывает в Index значение NumEventDistanceHistogramPow10 - 1
2518 Операция — ++EventDistanceHistogramPow10[Index]
```

<a id="sym-986431"></a>

## TraceServices::FAllocationsProvider::FRootHeap::LogStats

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2523 · function

```
void TraceServices::FAllocationsProvider::FRootHeap::LogStats()
```

Границы Ctags · строки 2523–2537

```
2525 Если (EventIndex == 0)
2527   Завершает вызов без значения
2530 Вызывает check(HeapSpec != nullptr)
2532 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] RootHeap %u (%ls) : %u events, %u live allocs, max alloc size = %llu bytes, max event distance = %u", uint32(HeapSpec->Id), HeapSpec->Name, EventIndex, LiveAllocs->Num(), MaxAllocSize, MaxEventDistance)
2535 Вызывает LogAllocSizeHistogram()
2536 Вызывает LogEventDistanceHistogram()
```

<a id="sym-986432"></a>

## TraceServices::Pow2ToString

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2541 · function

```
FUtf8String TraceServices::Pow2ToString(uint32 Pow2,const UTF8CHAR * UnitName=UTF8TEXT (""),bool bAddSpaceBeforeUnit=false)
```

AST · строки 2541–2570

```
2543 Объявляет — const ANSICHAR* UnitPrefixes[] = { "", "Ki", "Mi", "Gi", "Ti", "Pi", "Ei" };
2544 Объявляет — constexpr int32 NumPrefixes = UE_ARRAY_COUNT(UnitPrefixes);
2546 Объявляет — uint32 Pow = 10;
2547 Цикл — for (int32 Index = 0; Index < NumPrefixes; ++Index)
2549   Если (Pow2 < Pow)
2551     Если (bAddSpaceBeforeUnit)
2553       Если (UnitPrefixes[Index][0] == 0 && UnitName[0] == 0)
2555         Возвращает FUtf8String::Printf("%u", 1u << (Pow2 + 10 - Pow))
2557       Иначе
2559         Возвращает FUtf8String::Printf("%u %s%s", 1u << (Pow2 + 10 - Pow), UnitPrefixes[Index], UnitName)
2562     Иначе
2564       Возвращает FUtf8String::Printf("%u%s%s", 1u << (Pow2 + 10 - Pow), UnitPrefixes[Index], UnitName)
2567   Обновляет Pow операцией += с 10
2569 Возвращает "inf"
```

<a id="sym-986433"></a>

## TraceServices::Pow2BytesToString

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2574 · function

```
FUtf8String TraceServices::Pow2BytesToString(uint32 Pow2)
```

AST · строки 2574–2577

```
2576 Возвращает Pow2ToString(Pow2, UTF8TEXT("B"), true)
```

<a id="sym-986434"></a>

## TraceServices::Pow10ToString

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2581 · function

```
FUtf8String TraceServices::Pow10ToString(uint32 Pow10,const UTF8CHAR * UnitName=UTF8TEXT (""),bool bAddSpaceBeforeUnit=false)
```

AST · строки 2581–2616

```
2583 Объявляет — const ANSICHAR* UnitPrefixes[] = { "", "K", "M", "G", "T", "P", "E" };
2584 Объявляет — constexpr int32 NumPrefixes = UE_ARRAY_COUNT(UnitPrefixes);
2586 Объявляет — uint32 Pow = 3;
2587 Цикл — for (int32 Index = 0; Index < NumPrefixes; ++Index)
2589   Если (Pow10 < Pow)
2591     Объявляет — uint64 Value = 1ull;
2592     Объявляет — const uint32 ShiftCount = Pow10 + 3 - Pow;
2593     Цикл — for (uint32 Shift = 0; Shift < ShiftCount; ++Shift)
2595       Обновляет Value операцией *= с 10
2597     Если (bAddSpaceBeforeUnit)
2599       Если (UnitPrefixes[Index][0] == 0 && UnitName[0] == 0)
2601         Возвращает FUtf8String::Printf("%llu", Value)
2603       Иначе
2605         Возвращает FUtf8String::Printf("%llu %s%s", Value, UnitPrefixes[Index], UnitName)
2608     Иначе
2610       Возвращает FUtf8String::Printf("%llu%s%s", Value, UnitPrefixes[Index], UnitName)
2613   Обновляет Pow операцией += с 3
2615 Возвращает "inf"
```

<a id="sym-986435"></a>

## TraceServices::Pow10EventsToString

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2620 · function

```
FUtf8String TraceServices::Pow10EventsToString(uint32 Pow10)
```

AST · строки 2620–2623

```
2622 Возвращает Pow10ToString(Pow10, UTF8TEXT(""), false)
```

<a id="sym-986436"></a>

## TraceServices::CountToString

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2627 · function

```
FUtf8String TraceServices::CountToString(uint64 Count)
```

AST · строки 2627–2635

```
2629 Объявляет — FUtf8String Out = FUtf8String::Printf("%llu", Count);
2630 Цикл — for (int32 Index = Out.Len() - 3; Index > 0; Index -= 3)
2632   Вызывает Out.InsertAt(Index, ',')
2634 Возвращает Out
```

<a id="sym-986437"></a>

## TraceServices::FAllocationsProvider::FRootHeap::LogAllocSizeHistogram

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2639 · function

```
void TraceServices::FAllocationsProvider::FRootHeap::LogAllocSizeHistogram()
```

Границы Ctags · строки 2639–2717

```
2641 Объявляет — uint32 StartIndex = 0;
2642 Цикл с условием — while (StartIndex < NumAllocSizeHistogramPow2 && AllocSizeHistogramPow2[StartIndex] == 0)
2644   Операция — ++StartIndex
2647 Объявляет — uint32 EndIndex = NumAllocSizeHistogramPow2;
2648 Цикл с условием — while (EndIndex > 0 && AllocSizeHistogramPow2[EndIndex - 1] == 0)
2650   Операция — --EndIndex
2653 Если (StartIndex >= EndIndex)
2655   Завершает вызов без значения
2658 Вызывает check(HeapSpec != nullptr)
2659 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Alloc Size Histogram (%ls):", HeapSpec->Name)
2674 Объявляет — uint64 Sum = 0;
2675 Цикл — for (uint32 Index = StartIndex; Index < EndIndex; ++Index)
2677   Обновляет Sum операцией += с AllocSizeHistogramPow2[Index]
2679 Объявляет — uint64 PartialSum = 0;
2680 Объявляет — double PercentFactor = 100.0 / (double)Sum;
2682 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] -----------------------------------------------------------")
2683 Цикл — for (uint32 Index = StartIndex; Index < EndIndex; ++Index)
2685   Объявляет — const uint64 Count = AllocSizeHistogramPow2[Index];
2686   Если (Count == 0)
2688     Переходит к следующей итерации — continue;
2690   Обновляет PartialSum операцией += с Count
2691   Объявляет — const double Percent = (double)Count * PercentFactor;
2692   Объявляет — const double CumulativePercent = (double)PartialSum * PercentFactor;
2693   Если (Index == 65)
2696     Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] (%8s .. %-8s) %11s %4.01f%% %11s %5.01f%%", *Pow2BytesToString(Index - 2), *Pow2BytesToString(Index - 1), *CountToString(Count), Percent, *CountToString(PartialSum), CumulativePercent)
2699   Иначе
2699     Если (Index > 2)
2702       Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] (%8s .. %-8s] %11s %4.01f%% %11s %5.01f%%", *Pow2BytesToString(Index - 2), *Pow2BytesToString(Index - 1), *CountToString(Count), Percent, *CountToString(PartialSum), CumulativePercent)
2705     Иначе
2705       Если (Index == 1)
2707         Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] [     1 byte         ] %11s %4.01f%% %11s %5.01f%%", *CountToString(Count), Percent, *CountToString(PartialSum), CumulativePercent)
2710       Иначе
2712         Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] [     %u bytes        ] %11s %4.01f%% %11s %5.01f%%", Index, *CountToString(Count), Percent, *CountToString(PartialSum), CumulativePercent)
2716 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] -----------------------------------------------------------")
```

<a id="sym-986438"></a>

## TraceServices::FAllocationsProvider::FRootHeap::LogEventDistanceHistogram

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2721 · function

```
void TraceServices::FAllocationsProvider::FRootHeap::LogEventDistanceHistogram()
```

Границы Ctags · строки 2721–2805

```
2723 Объявляет — uint32 StartIndex = 0;
2724 Цикл с условием — while (StartIndex < NumEventDistanceHistogramPow10 && EventDistanceHistogramPow10[StartIndex] == 0)
2726   Операция — ++StartIndex
2729 Объявляет — uint32 EndIndex = NumEventDistanceHistogramPow10;
2730 Цикл с условием — while (EndIndex > 0 && EventDistanceHistogramPow10[EndIndex - 1] == 0)
2732   Операция — --EndIndex
2735 Если (StartIndex >= EndIndex)
2737   Завершает вызов без значения
2740 Вызывает check(HeapSpec != nullptr)
2741 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Event Distance Histogram (%ls):", HeapSpec->Name)
2754 Объявляет — uint64 Sum = LiveAllocs->Num();
2755 Цикл — for (uint32 Index = StartIndex; Index < EndIndex; ++Index)
2757   Обновляет Sum операцией += с EventDistanceHistogramPow10[Index]
2759 Объявляет — uint64 PartialSum = 0;
2760 Объявляет — double PercentFactor = 100.0 / (double)Sum;
2762 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] -----------------------------------------------------------")
2763 Цикл — for (uint32 Index = StartIndex; Index < EndIndex; ++Index)
2765   Объявляет — const uint64 Count = EventDistanceHistogramPow10[Index];
2766   Если (Count == 0)
2768     Переходит к следующей итерации — continue;
2770   Обновляет PartialSum операцией += с Count
2771   Объявляет — const double Percent = (double)Count * PercentFactor;
2772   Объявляет — const double CumulativePercent = (double)PartialSum * PercentFactor;
2773   Если (Index == NumEventDistanceHistogramPow10 - 1)
2775     Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] [     MAX_uint32     ] %11s %4.01f%% %11s %5.01f%%", *CountToString(Count), Percent, *CountToString(PartialSum), CumulativePercent)
2778   Иначе
2778     Если (Index > 1)
2781       Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] (%8s .. %-8s] %11s %4.01f%% %11s %5.01f%%", *Pow10EventsToString(Index - 2), *Pow10EventsToString(Index - 1), *CountToString(Count), Percent, *CountToString(PartialSum), CumulativePercent)
2784     Иначе
2784       Если (Index == 1)
2786         Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] [       1 event      ] %11s %4.01f%% %11s %5.01f%%", *CountToString(Count), Percent, *CountToString(PartialSum), CumulativePercent)
2789       Иначе
2789         Если (Index == 0)
2791           Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] [       0 events     ] %11s %4.01f%% %11s %5.01f%%", *CountToString(Count), Percent, *CountToString(PartialSum), CumulativePercent)
2795 Если (LiveAllocs->Num() > 0)
2797   Объявляет — const uint64 Count = LiveAllocs->Num();
2798   Обновляет PartialSum операцией += с Count
2799   Объявляет — const double Percent = (double)Count * PercentFactor;
2800   Объявляет — const double CumulativePercent = (double)PartialSum * PercentFactor;
2801   Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] (   \u221E (live allocs)  ) %11s %4.01f%% %11s %5.01f%%", *CountToString(Count), Percent, *CountToString(PartialSum), CumulativePercent)
2804 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] -----------------------------------------------------------")
```

<a id="sym-986439"></a>

## TraceServices::FAllocationsProvider::AdvanceTimelines

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2809 · function

```
void TraceServices::FAllocationsProvider::AdvanceTimelines(double Time)
```

AST · строки 2809–2858

```
2812 Если (Time - SampleStartTimestamp > DefaultTimelineSampleGranularity)
2815   Вызывает Timeline.EmplaceBack(SampleStartTimestamp)
2816   Цикл — for (int32 TimelineIndex = 0; TimelineIndex < NumTimelinesU64; ++TimelineIndex)
2818     Вызывает ValueTimelinesU64[TimelineIndex]->EmplaceBack(SampleValuesU64[TimelineIndex])
2820   Цикл — for (int32 TimelineIndex = 0; TimelineIndex < NumTimelinesU32; ++TimelineIndex)
2822     Вызывает ValueTimelinesU32[TimelineIndex]->EmplaceBack(SampleValuesU32[TimelineIndex])
2826   Записывает в SampleStartTimestamp значение Time
2827   Вызывает SetSampleU64(ETimelineU64::MinTotalAllocatedMemory, TotalAllocatedMemory)
2828   Вызывает SetSampleU64(ETimelineU64::MaxTotalAllocatedMemory, TotalAllocatedMemory)
2829   Вызывает SetSampleU32(ETimelineU32::MinLiveAllocations, TotalLiveAllocations)
2830   Вызывает SetSampleU32(ETimelineU32::MaxLiveAllocations, TotalLiveAllocations)
2831   Вызывает SetSampleU64(ETimelineU64::MinTotalSwapMemory, TotalSwapMemory)
2832   Вызывает SetSampleU64(ETimelineU64::MaxTotalSwapMemory, TotalSwapMemory)
2833   Вызывает SetSampleU64(ETimelineU64::MinTotalCompressedSwapMemory, TotalCompressedSwapMemory)
2834   Вызывает SetSampleU64(ETimelineU64::MaxTotalCompressedSwapMemory, TotalCompressedSwapMemory)
2835   Вызывает SetSampleU32(ETimelineU32::AllocEvents, 0)
2836   Вызывает SetSampleU32(ETimelineU32::FreeEvents, 0)
2837   Вызывает SetSampleU32(ETimelineU32::PageInEvents, 0)
2838   Вызывает SetSampleU32(ETimelineU32::PageOutEvents, 0)
2839   Вызывает SetSampleU32(ETimelineU32::SwapFreeEvents, 0)
2842   Если (Time - SampleEndTimestamp > DefaultTimelineSampleGranularity)
2845     Вызывает Timeline.EmplaceBack(SampleEndTimestamp)
2846     Цикл — for (int32 TimelineIndex = 0; TimelineIndex < NumTimelinesU64; ++TimelineIndex)
2848       Вызывает ValueTimelinesU64[TimelineIndex]->EmplaceBack(SampleValuesU64[TimelineIndex])
2850     Цикл — for (int32 TimelineIndex = 0; TimelineIndex < NumTimelinesU32; ++TimelineIndex)
2852       Вызывает ValueTimelinesU32[TimelineIndex]->EmplaceBack(SampleValuesU32[TimelineIndex])
2857 Записывает в SampleEndTimestamp значение Time
```

<a id="sym-986440"></a>

## TraceServices::FAllocationsProvider::EditPushTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2862 · function

```
void TraceServices::FAllocationsProvider::EditPushTag(uint32 ThreadId,uint8 Tracker,TagIdType Tag)
```

AST · строки 2862–2867

```
2864 Вызывает EditAccessCheck()
2866 Вызывает TagTracker.PushTag(ThreadId, Tracker, Tag)
```

<a id="sym-986441"></a>

## TraceServices::FAllocationsProvider::EditPopTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2871 · function

```
void TraceServices::FAllocationsProvider::EditPopTag(uint32 ThreadId,uint8 Tracker)
```

AST · строки 2871–2876

```
2873 Вызывает EditAccessCheck()
2875 Вызывает TagTracker.PopTag(ThreadId, Tracker)
```

<a id="sym-986442"></a>

## TraceServices::FAllocationsProvider::EditPushTagFromPtr

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2880 · function

```
void TraceServices::FAllocationsProvider::EditPushTagFromPtr(uint32 ThreadId,uint8 Tracker,uint64 Ptr,HeapId RootHeapId)
```

AST · строки 2880–2920

```
2882 Вызывает EditAccessCheck()
2884 Если (!bInitialized)
2887   Вызывает TagTracker.PushTagFromPtr(ThreadId, Tracker, 0)
2888   Завершает вызов без значения
2891 Объявляет — const FAllocationItem* Alloc = nullptr;
2893 Если (IsValidRootHeap(RootHeapId))
2895   Объявляет — const FRootHeap& RootHeap = GetRootHeapUnchecked(RootHeapId);
2896   Записывает в Alloc значение RootHeap.LiveAllocs->FindRef(Ptr)
2898 Иначе
2900   Операция — ++MiscErrors
2901   Если (MiscErrors <= MaxLogMessagesPerErrorType)
2903     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Invalid root heap (%u) for MemoryScopePtr or ReallocFree event!", RootHeapId)
2907 Объявляет — const TagIdType Tag = Alloc ? Alloc->Tag : 0;
2908 Вызывает TagTracker.PushTagFromPtr(ThreadId, Tracker, Tag)
2910 Вызывает INSIGHTS_FILTER_EVENT(ThreadId, 0.0, Ptr, RootHeapId, 0)
2912 Если (!Alloc)
2914   Операция — ++MiscErrors
2915   Если (MiscErrors <= MaxLogMessagesPerErrorType)
2917     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Invalid address (0x%llX) for MemoryScopePtr or ReallocFree event!", Ptr)
```

<a id="sym-986443"></a>

## TraceServices::FAllocationsProvider::EditPopTagFromPtr

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2924 · function

```
void TraceServices::FAllocationsProvider::EditPopTagFromPtr(uint32 ThreadId,uint8 Tracker)
```

AST · строки 2924–2929

```
2926 Вызывает EditAccessCheck()
2928 Вызывает TagTracker.PopTagFromPtr(ThreadId, Tracker)
```

<a id="sym-986444"></a>

## TraceServices::FAllocationsProvider::EditOnAnalysisCompleted

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 2933 · function

```
void TraceServices::FAllocationsProvider::EditOnAnalysisCompleted(double Time)
```

AST · строки 2933–3025

```
2935 Вызывает EditAccessCheck()
2937 Если (!bInitialized)
2939   Если (TagTracker.GetNumErrors() > 0)
2941     Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] TagTracker errors: %u", TagTracker.GetNumErrors())
2943   Завершает вызов без значения
2947 Вызывает AdvanceTimelines(std::numeric_limits<double>::infinity())
2949 Ветка препроцессора — #if 0
2950   Вызывает DebugPrint()
2953 Цикл — for (uint32 RootHeapIdx = 0; RootHeapIdx < MaxRootHeaps; ++RootHeapIdx)
2955   Объявляет — FRootHeap* RootHeap = RootHeaps[RootHeapIdx];
2956   Если (RootHeap)
2958     Вызывает RootHeap->SbTree->Validate()
2964 Если (AllocWarnings > 0 || FreeWarnings > 0 || HeapWarnings > 0 || SwapWarnings > 0 || MiscWarnings > 0)
2966   Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] %llu warnings (%llu ALLOC + %llu FREE + %llu HEAP + %llu SWAP + %llu other)", AllocWarnings + FreeWarnings + HeapWarnings + SwapWarnings + MiscWarnings, AllocWarnings, FreeWarnings, HeapWarnings, SwapWarnings, MiscWarnings)
2970 Если (TagTracker.GetNumWarnings() > 0)
2972   Вызывает UE_LOGF(LogTraceServices, Warning, "[MemAlloc] TagTracker warnings: %u", TagTracker.GetNumWarnings())
2975 Если (AllocErrors > 0)
2977   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] ALLOC event errors: %llu", AllocErrors)
2979 Если (FreeErrors > 0)
2981   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] FREE event errors: %llu", FreeErrors)
2983 Если (HeapErrors > 0)
2985   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] HEAP event errors: %llu", HeapErrors)
2987 Если (SwapErrors > 0)
2989   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] SWAP event errors: %llu", SwapErrors)
2991 Если (MiscErrors > 0)
2993   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Other errors: %llu", MiscErrors)
2995 Если (TagTracker.GetNumErrors() > 0)
2997   Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] TagTracker errors: %u", TagTracker.GetNumErrors())
3000 Объявляет — uint64 TotalEventCount = 0;
3001 Цикл — for (uint32 RootHeapIdx = 0; RootHeapIdx < MaxRootHeaps; ++RootHeapIdx)
3003   Объявляет — FRootHeap* RootHeap = RootHeaps[RootHeapIdx];
3004   Если (RootHeap)
3006     Вызывает RootHeap->LogStats()
3007     Обновляет TotalEventCount операцией += с RootHeap->EventIndex
3011 Объявляет — uint32 NumHeapSpecs = 0;
3012 Перебор — for (FHeapSpec* HeapSpec : HeapSpecs)
3014   Если (HeapSpec)
3016     Операция — ++NumHeapSpecs
3020 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Total Indexed: %llu events", TotalEventCount)
3021 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Traced: %llu alloc events, %llu free events, %llu heap events, %llu swap op events", AllocEvents, FreeEvents, HeapEvents, SwapOpEvents)
3023 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Analysis completed (%llu allocs, %llu frees, %llu heaps, %u heap specs).", AllocCount, FreeCount, HeapCount, NumHeapSpecs)
```

<a id="sym-986445"></a>

## TraceServices::FAllocationsProvider::EnumerateRootHeaps

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3029 · function

```
void TraceServices::FAllocationsProvider::EnumerateRootHeaps(TFunctionRef<void (HeapId Id,const FHeapSpec &)> Callback) const
```

AST · строки 3029–3047

```
3031 Вызывает ReadAccessCheck()
3033 Цикл — for (uint32 RootHeapIdx = 0; RootHeapIdx < MaxRootHeaps; ++RootHeapIdx)
3035   Объявляет — FRootHeap* RootHeap = RootHeaps[RootHeapIdx];
3036   Если (RootHeap)
3038     Вызывает check(RootHeap->HeapSpec != nullptr)
3039     Объявляет — const FHeapSpec& HeapSpec = *RootHeap->HeapSpec;
3040     Вызывает check(HeapSpec.Parent == nullptr)
3041     Если (HeapSpec.Name != nullptr)
3043       Вызывает Callback(HeapSpec.Id, HeapSpec)
```

<a id="sym-986446"></a>

## TraceServices::FAllocationsProvider::EnumerateHeaps

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3051 · function

```
void TraceServices::FAllocationsProvider::EnumerateHeaps(TFunctionRef<void (HeapId Id,const FHeapSpec &)> Callback) const
```

AST · строки 3051–3068

```
3053 Вызывает ReadAccessCheck()
3055 Объявляет — const uint32 NumHeapSpecs = HeapSpecs.Num();
3056 Цикл — for (uint32 HeapSpecIdx = 0; HeapSpecIdx < NumHeapSpecs; ++HeapSpecIdx)
3058   Объявляет — const FHeapSpec* HeapSpecPtr = HeapSpecs[HeapSpecIdx];
3059   Если (HeapSpecPtr)
3061     Объявляет — const FHeapSpec& HeapSpec = *HeapSpecPtr;
3062     Если (HeapSpec.Name != nullptr)
3064       Вызывает Callback(HeapSpec.Id, HeapSpec)
```

<a id="sym-986447"></a>

## TraceServices::FAllocationsProvider::GetTimelineIndexRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3072 · function

```
void TraceServices::FAllocationsProvider::GetTimelineIndexRange(double StartTime,double EndTime,int32 & StartIndex,int32 & EndIndex) const
```

AST · строки 3072–3119

```
3074 Операция — using PageType = const TPagedArrayPage<double>;
3076 Объявляет — PageType* PageData = Timeline.GetPages();
3077 Если (PageData)
3079   Объявляет — const int32 NumPoints = static_cast<int32>(Timeline.Num());
3081   Объявляет — const int32 NumPages = static_cast<int32>(Timeline.NumPages());
3082   Объявляет — TArrayView<PageType, int32> Pages(PageData, NumPages);
3084   Объявляет — const int32 StartPageIndex = Algo::UpperBoundBy(Pages, StartTime, [](PageType& Page) { return Page.Items[0]; }) - 1;
3085   Если (StartPageIndex < 0)
3087     Записывает в StartIndex значение -1
3089   Иначе
3091     Объявляет — PageType& Page = PageData[StartPageIndex];
3092     Объявляет — TArrayView<double> PageValues(Page.Items, static_cast<int32>(Page.Count));
3093     Объявляет — const int32 Index = Algo::UpperBound(PageValues, StartTime) - 1;
3094     Вызывает check(Index >= 0)
3095     Записывает в StartIndex значение StartPageIndex * static_cast<int32>(Timeline.GetPageSize()) + Index
3096     Вызывает check(Index < NumPoints)
3099   Объявляет — const int32 EndPageIndex = Algo::UpperBoundBy(Pages, EndTime, [](PageType& Page) { return Page.Items[0]; }) - 1;
3100   Если (EndPageIndex < 0)
3102     Записывает в EndIndex значение -1
3104   Иначе
3106     Объявляет — PageType& Page = PageData[EndPageIndex];
3107     Объявляет — TArrayView<double> PageValues(Page.Items, static_cast<int32>(Page.Count));
3108     Объявляет — const int32 Index = Algo::UpperBound(PageValues, EndTime) - 1;
3109     Вызывает check(Index >= 0)
3110     Записывает в EndIndex значение EndPageIndex * static_cast<int32>(Timeline.GetPageSize()) + Index
3111     Вызывает check(Index < NumPoints)
3114 Иначе
3116   Записывает в StartIndex значение -1
3117   Записывает в EndIndex значение -1
```

<a id="sym-986448"></a>

## TraceServices::FAllocationsProvider::GetTimelineIndexRange::__anon86f1c9fb0302

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3084 · function

```
TraceServices::FAllocationsProvider::GetTimelineIndexRange::__anon86f1c9fb0302(PageType& Page)
```

Лямбда AST · строки 3084–3084

```
3084 Захват лямбды — []
3084 Возвращает Page.Items[0]
```

<a id="sym-986449"></a>

## TraceServices::FAllocationsProvider::GetTimelineIndexRange::__anon86f1c9fb0402

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3099 · function

```
TraceServices::FAllocationsProvider::GetTimelineIndexRange::__anon86f1c9fb0402(PageType& Page)
```

Лямбда AST · строки 3099–3099

```
3099 Захват лямбды — []
3099 Возвращает Page.Items[0]
```

<a id="sym-986450"></a>

## TraceServices::FAllocationsProvider::EnumerateTimeline

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3123 · function

```
void TraceServices::FAllocationsProvider::EnumerateTimeline(ETimelineU64 TimelineIndex,int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint64 Value)> Callback) const
```

AST · строки 3123–3168

```
3125 Вызывает ReadAccessCheck()
3127 Если (int32(TimelineIndex) < 0 || int32(TimelineIndex) >= NumTimelinesU64 || ValueTimelinesU64[int32(TimelineIndex)] == nullptr)
3131   Завершает вызов без значения
3133 Объявляет — const TPagedArray<uint64>& ValueTimeline = *ValueTimelinesU64[int32(TimelineIndex)];
3135 Объявляет — const int32 NumPoints = static_cast<int32>(Timeline.Num());
3136 Записывает в StartIndex значение FMath::Max(StartIndex, 0)
3137 Записывает в EndIndex значение FMath::Min(EndIndex + 1, NumPoints)
3138 Если (StartIndex >= EndIndex)
3140   Завершает вызов без значения
3143 Объявляет — auto TimeIt = Timeline.GetIteratorFromItem(StartIndex);
3144 Объявляет — auto ValueIt = ValueTimeline.GetIteratorFromItem(StartIndex);
3146 Объявляет — double PrevTime = *TimeIt;
3147 Объявляет — uint64 PrevValue = *ValueIt;
3148 Операция — ++TimeIt
3149 Операция — ++ValueIt
3151 Цикл — for (int32 Index = StartIndex + 1; Index < EndIndex; ++Index, ++TimeIt, ++ValueIt)
3153   Объявляет — const double Time = *TimeIt;
3154   Вызывает Callback(PrevTime, Time - PrevTime, PrevValue)
3155   Записывает в PrevTime значение *TimeIt
3156   Записывает в PrevValue значение *ValueIt
3159 Если (EndIndex < NumPoints)
3161   Объявляет — const double Time = *TimeIt;
3162   Вызывает Callback(PrevTime, Time - PrevTime, PrevValue)
3164 Иначе
3166   Вызывает Callback(PrevTime, std::numeric_limits<double>::infinity(), PrevValue)
```

<a id="sym-986451"></a>

## TraceServices::FAllocationsProvider::EnumerateTimeline

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3172 · function

```
void TraceServices::FAllocationsProvider::EnumerateTimeline(ETimelineU32 TimelineIndex,int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

AST · строки 3172–3217

```
3174 Вызывает ReadAccessCheck()
3176 Если (int32(TimelineIndex) < 0 || int32(TimelineIndex) >= NumTimelinesU32 || ValueTimelinesU32[int32(TimelineIndex)] == nullptr)
3180   Завершает вызов без значения
3182 Объявляет — const TPagedArray<uint32>& ValueTimeline = *ValueTimelinesU32[int32(TimelineIndex)];
3184 Объявляет — const int32 NumPoints = static_cast<int32>(Timeline.Num());
3185 Записывает в StartIndex значение FMath::Max(StartIndex, 0)
3186 Записывает в EndIndex значение FMath::Min(EndIndex + 1, NumPoints)
3187 Если (StartIndex >= EndIndex)
3189   Завершает вызов без значения
3192 Объявляет — auto TimeIt = Timeline.GetIteratorFromItem(StartIndex);
3193 Объявляет — auto ValueIt = ValueTimeline.GetIteratorFromItem(StartIndex);
3195 Объявляет — double PrevTime = *TimeIt;
3196 Объявляет — uint32 PrevValue = *ValueIt;
3197 Операция — ++TimeIt
3198 Операция — ++ValueIt
3200 Цикл — for (int32 Index = StartIndex + 1; Index < EndIndex; ++Index, ++TimeIt, ++ValueIt)
3202   Объявляет — const double Time = *TimeIt;
3203   Вызывает Callback(PrevTime, Time - PrevTime, PrevValue)
3204   Записывает в PrevTime значение *TimeIt
3205   Записывает в PrevValue значение *ValueIt
3208 Если (EndIndex < NumPoints)
3210   Объявляет — const double Time = *TimeIt;
3211   Вызывает Callback(PrevTime, Time - PrevTime, PrevValue)
3213 Иначе
3215   Вызывает Callback(PrevTime, std::numeric_limits<double>::infinity(), PrevValue)
```

<a id="sym-986452"></a>

## TraceServices::FAllocationsProvider::EnumerateTags

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3221 · function

```
void TraceServices::FAllocationsProvider::EnumerateTags(TFunctionRef<void (const TCHAR *,const TCHAR *,TagIdType,TagIdType)> Callback) const
```

AST · строки 3221–3226

```
3223 Вызывает ReadAccessCheck()
3225 Вызывает TagTracker.EnumerateTags(Callback)
```

<a id="sym-986453"></a>

## TraceServices::FAllocationsProvider::DebugPrint

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3230 · function

```
void TraceServices::FAllocationsProvider::DebugPrint() const
```

AST · строки 3230–3242

```
3232 Вызывает ReadAccessCheck()
3234 Цикл — for (uint32 RootHeapIdx = 0; RootHeapIdx < MaxRootHeaps; ++RootHeapIdx)
3236   Объявляет — FRootHeap* RootHeap = RootHeaps[RootHeapIdx];
3237   Если (RootHeap)
3239     Вызывает RootHeap->SbTree->DebugPrint()
```

<a id="sym-986454"></a>

## TraceServices::FAllocationsProvider::StartQuery

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3246 · function

```
IAllocationsProvider::FQueryHandle TraceServices::FAllocationsProvider::StartQuery(const IAllocationsProvider::FQueryParams & Params) const
```

AST · строки 3246–3250

```
3248 Объявляет — auto* Inner = new FAllocationsQuery(*this, Params);
3249 Возвращает IAllocationsProvider::FQueryHandle(Inner)
```

<a id="sym-986455"></a>

## TraceServices::FAllocationsProvider::CancelQuery

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3254 · function

```
void TraceServices::FAllocationsProvider::CancelQuery(FQueryHandle Query) const
```

AST · строки 3254–3258

```
3256 Объявляет — auto* Inner = (FAllocationsQuery*)Query;
3257 Возвращает Inner->Cancel()
```

<a id="sym-986456"></a>

## TraceServices::FAllocationsProvider::PollQuery

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3262 · function

```
const IAllocationsProvider::FQueryStatus TraceServices::FAllocationsProvider::PollQuery(FQueryHandle Query) const
```

AST · строки 3262–3266

```
3264 Объявляет — auto* Inner = (FAllocationsQuery*)Query;
3265 Возвращает Inner->Poll()
```

<a id="sym-986457"></a>

## TraceServices::FAllocationsProvider::GetPlatformPageSize

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3270 · function

```
uint64 TraceServices::FAllocationsProvider::GetPlatformPageSize() const
```

Выбирает возвращаемое выражение по условию bInitialized. При истинном условии вычисляется PlatformPageSize, при ложном — 4096.

AST · строки 3270–3273

```
3272 Возвращает bInitialized ? PlatformPageSize : 4096
```

<a id="sym-986458"></a>

## TraceServices::FAllocationsProvider::EnumerateLiveAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3277 · function

```
void TraceServices::FAllocationsProvider::EnumerateLiveAllocs(TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

AST · строки 3277–3289

```
3279 Вызывает ReadAccessCheck()
3281 Цикл — for (uint32 RootHeapIdx = 0; RootHeapIdx < MaxRootHeaps; ++RootHeapIdx)
3283   Объявляет — FRootHeap* RootHeap = RootHeaps[RootHeapIdx];
3284   Если (RootHeap)
3286     Вызывает RootHeap->LiveAllocs->Enumerate(Callback)
```

<a id="sym-986459"></a>

## TraceServices::FAllocationsProvider::GetNumLiveAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3293 · function

```
uint32 TraceServices::FAllocationsProvider::GetNumLiveAllocs() const
```

AST · строки 3293–3298

```
3295 Вызывает ReadAccessCheck()
3297 Возвращает TotalLiveAllocations
```

<a id="sym-986460"></a>

## TraceServices::GetAllocationsProviderName

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3302 · function

```
FName TraceServices::GetAllocationsProviderName()
```

AST · строки 3302–3306

```
3304 Объявляет — static const FName Name("AllocationsProvider");
3305 Возвращает Name
```

<a id="sym-986461"></a>

## TraceServices::ReadAllocationsProvider

Source/Developer/TraceServices/Private/Model/AllocationsProvider.cpp, строка 3310 · function

```
const IAllocationsProvider * TraceServices::ReadAllocationsProvider(const IAnalysisSession & Session)
```

AST · строки 3310–3313

```
3312 Возвращает Session.ReadProvider<IAllocationsProvider>(GetAllocationsProviderName())
```

<a id="sym-986462"></a>

## TraceServices::FTagTracker::FTagStackEntry::IsPtrScope

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 46 · function

```
bool TraceServices::FTagTracker::FTagStackEntry::IsPtrScope() const
```

AST · строки 46–46

```
46 Возвращает ((uint32(Flags) & uint32(ETagStackFlags::PtrScope)) != 0)
```

<a id="sym-986463"></a>

## TraceServices::FTagTracker::FTagTracker

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 62 · prototype

```
TraceServices::FTagTracker::FTagTracker(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986343)

<a id="sym-986464"></a>

## TraceServices::FTagTracker::AddTagSpec

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 63 · prototype

```
void TraceServices::FTagTracker::AddTagSpec(TagIdType Tag,TagIdType ParentTag,const TCHAR * Display)
```

[Разбор связанной реализации](symbols-0987.md#sym-986344)

<a id="sym-986465"></a>

## TraceServices::FTagTracker::PushTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 64 · prototype

```
void TraceServices::FTagTracker::PushTag(uint32 ThreadId,uint8 Tracker,TagIdType Tag)
```

[Разбор связанной реализации](symbols-0987.md#sym-986346)

<a id="sym-986466"></a>

## TraceServices::FTagTracker::PopTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 65 · prototype

```
void TraceServices::FTagTracker::PopTag(uint32 ThreadId,uint8 Tracker)
```

[Разбор связанной реализации](symbols-0987.md#sym-986347)

<a id="sym-986467"></a>

## TraceServices::FTagTracker::GetCurrentTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 66 · prototype

```
TagIdType TraceServices::FTagTracker::GetCurrentTag(uint32 ThreadId,uint8 Tracker) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986348)

<a id="sym-986468"></a>

## TraceServices::FTagTracker::GetTagString

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 67 · prototype

```
const TCHAR * TraceServices::FTagTracker::GetTagString(TagIdType Tag) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986349)

<a id="sym-986469"></a>

## TraceServices::FTagTracker::GetTagFullPath

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 68 · prototype

```
const TCHAR * TraceServices::FTagTracker::GetTagFullPath(TagIdType Tag) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986350)

<a id="sym-986470"></a>

## TraceServices::FTagTracker::EnumerateTags

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 69 · prototype

```
void TraceServices::FTagTracker::EnumerateTags(TFunctionRef<void (const TCHAR *,const TCHAR *,TagIdType,TagIdType)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986351)

<a id="sym-986471"></a>

## TraceServices::FTagTracker::PushTagFromPtr

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 71 · prototype

```
void TraceServices::FTagTracker::PushTagFromPtr(uint32 ThreadId,uint8 Tracker,TagIdType Tag)
```

[Разбор связанной реализации](symbols-0987.md#sym-986352)

<a id="sym-986472"></a>

## TraceServices::FTagTracker::PopTagFromPtr

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 72 · prototype

```
void TraceServices::FTagTracker::PopTagFromPtr(uint32 ThreadId,uint8 Tracker)
```

[Разбор связанной реализации](symbols-0987.md#sym-986353)

<a id="sym-986473"></a>

## TraceServices::FTagTracker::HasTagFromPtrScope

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 73 · prototype

```
bool TraceServices::FTagTracker::HasTagFromPtrScope(uint32 ThreadId,uint8 Tracker) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986354)

<a id="sym-986474"></a>

## TraceServices::FTagTracker::GetNumErrors

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 75 · function

```
uint32 TraceServices::FTagTracker::GetNumErrors() const
```

AST · строки 75–75

```
75 Возвращает NumErrors
```

<a id="sym-986475"></a>

## TraceServices::FTagTracker::GetNumWarnings

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 76 · function

```
uint32 TraceServices::FTagTracker::GetNumWarnings() const
```

AST · строки 76–76

```
76 Возвращает NumWarnings
```

<a id="sym-986476"></a>

## TraceServices::FTagTracker::BuildTagPath

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 79 · prototype

```
void TraceServices::FTagTracker::BuildTagPath(FStringBuilderBase & OutString,FStringView Name,TagIdType ParentTagId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986345)

<a id="sym-986477"></a>

## TraceServices::FTagTracker::GetTrackerThreadId

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 80 · function

```
uint32 TraceServices::FTagTracker::GetTrackerThreadId(uint32 ThreadId,uint8 Tracker)
```

AST · строки 80–83

```
82 Возвращает (Tracker << TrackerIdShift) | (~TrackerIdMask & ThreadId)
```

<a id="sym-986478"></a>

## TraceServices::FShortLivingAllocs::FShortLivingAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 109 · prototype

```
TraceServices::FShortLivingAllocs::FShortLivingAllocs()
```

[Разбор связанной реализации](symbols-0987.md#sym-986375)

<a id="sym-986479"></a>

## TraceServices::FShortLivingAllocs::~FShortLivingAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 110 · prototype

```
TraceServices::FShortLivingAllocs::~FShortLivingAllocs()
```

[Разбор связанной реализации](symbols-0987.md#sym-986376)

<a id="sym-986480"></a>

## TraceServices::FShortLivingAllocs::Reset

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 112 · prototype

```
void TraceServices::FShortLivingAllocs::Reset()
```

[Разбор связанной реализации](symbols-0987.md#sym-986377)

<a id="sym-986481"></a>

## TraceServices::FShortLivingAllocs::IsFull

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 114 · function

```
bool TraceServices::FShortLivingAllocs::IsFull() const
```

Результат определяет оператор == для левого операнда AllocCount и правого операнда MaxAllocCount.

AST · строки 114–114

```
114 Возвращает AllocCount == MaxAllocCount
```

<a id="sym-986482"></a>

## TraceServices::FShortLivingAllocs::Num

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 115 · function

```
int32 TraceServices::FShortLivingAllocs::Num() const
```

AST · строки 115–115

```
115 Возвращает AllocCount
```

<a id="sym-986483"></a>

## TraceServices::FShortLivingAllocs::FindRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 119 · prototype

```
FAllocationItem * TraceServices::FShortLivingAllocs::FindRef(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986378)

Комментарий исходника

```
Finds the allocation with the specified address.
Returns the found allocation or nullptr if not found.
```

<a id="sym-986484"></a>

## TraceServices::FShortLivingAllocs::FindRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 123 · prototype

```
FAllocationItem * TraceServices::FShortLivingAllocs::FindRange(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986379)

Комментарий исходника

```
Finds an allocation containing the specified address.
Returns the found allocation or nullptr if not found.
```

<a id="sym-986485"></a>

## TraceServices::FShortLivingAllocs::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 125 · prototype

```
void TraceServices::FShortLivingAllocs::Enumerate(TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986380)

<a id="sym-986486"></a>

## TraceServices::FShortLivingAllocs::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 126 · prototype

```
void TraceServices::FShortLivingAllocs::Enumerate(uint64 StartAddress,uint64 EndAddress,TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986381)

<a id="sym-986487"></a>

## TraceServices::FShortLivingAllocs::AddAndRemoveOldest

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 131 · prototype

```
FAllocationItem * TraceServices::FShortLivingAllocs::AddAndRemoveOldest(FAllocationItem * Alloc)
```

[Разбор связанной реализации](symbols-0987.md#sym-986382)

Комментарий исходника

```
The collection keeps ownership of FAllocationItem* until Remove is called or until the oldest allocation is removed.
Returns the removed oldest allocation if collection is already full; nullptr otherwise.
The caller receives ownership of the removed oldest allocation, if a valid pointer is returned.
```

<a id="sym-986488"></a>

## TraceServices::FShortLivingAllocs::Remove

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 134 · prototype

```
FAllocationItem * TraceServices::FShortLivingAllocs::Remove(uint64 Address)
```

[Разбор связанной реализации](symbols-0987.md#sym-986383)

Комментарий исходника

```
The caller takes ownership of FAllocationItem*. Returns nullptr if Address is not found.
```

<a id="sym-986489"></a>

## TraceServices::FHeapAllocs::FHeapAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 164 · prototype

```
TraceServices::FHeapAllocs::FHeapAllocs()
```

[Разбор связанной реализации](symbols-0987.md#sym-986384)

<a id="sym-986490"></a>

## TraceServices::FHeapAllocs::~FHeapAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 165 · prototype

```
TraceServices::FHeapAllocs::~FHeapAllocs()
```

[Разбор связанной реализации](symbols-0987.md#sym-986385)

<a id="sym-986491"></a>

## TraceServices::FHeapAllocs::Reset

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 167 · prototype

```
void TraceServices::FHeapAllocs::Reset()
```

[Разбор связанной реализации](symbols-0987.md#sym-986386)

<a id="sym-986492"></a>

## TraceServices::FHeapAllocs::Num

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 169 · function

```
int32 TraceServices::FHeapAllocs::Num() const
```

AST · строки 169–169

```
169 Возвращает AllocCount
```

<a id="sym-986493"></a>

## TraceServices::FHeapAllocs::FindRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 173 · prototype

```
FAllocationItem * TraceServices::FHeapAllocs::FindRef(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986387)

Комментарий исходника

```
Finds the last heap allocation with specified address.
Returns the found allocation or nullptr if not found.
```

<a id="sym-986494"></a>

## TraceServices::FHeapAllocs::FindRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 177 · prototype

```
FAllocationItem * TraceServices::FHeapAllocs::FindRange(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986388)

Комментарий исходника

```
Finds a heap allocation containing the specified address.
Returns the found allocation or nullptr if not found.
```

<a id="sym-986495"></a>

## TraceServices::FHeapAllocs::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 179 · prototype

```
void TraceServices::FHeapAllocs::Enumerate(TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986389)

<a id="sym-986496"></a>

## TraceServices::FHeapAllocs::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 180 · prototype

```
void TraceServices::FHeapAllocs::Enumerate(uint64 StartAddress,uint64 EndAddress,TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986390)

<a id="sym-986497"></a>

## TraceServices::FHeapAllocs::Add

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 183 · prototype

```
void TraceServices::FHeapAllocs::Add(FAllocationItem * Alloc)
```

[Разбор связанной реализации](symbols-0987.md#sym-986391)

Комментарий исходника

```
The collection keeps ownership of FAllocationItem* until Remove is called.
```

<a id="sym-986498"></a>

## TraceServices::FHeapAllocs::Remove

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 186 · prototype

```
FAllocationItem * TraceServices::FHeapAllocs::Remove(uint64 Address)
```

[Разбор связанной реализации](symbols-0987.md#sym-986392)

Комментарий исходника

```
The caller takes ownership of FAllocationItem*. Returns nullptr if Address is not found.
```

<a id="sym-986499"></a>

## TraceServices::FLiveAllocCollection::FLiveAllocCollection

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 198 · prototype

```
TraceServices::FLiveAllocCollection::FLiveAllocCollection()
```

[Разбор связанной реализации](symbols-0987.md#sym-986393)

<a id="sym-986500"></a>

## TraceServices::FLiveAllocCollection::~FLiveAllocCollection

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 199 · prototype

```
TraceServices::FLiveAllocCollection::~FLiveAllocCollection()
```

[Разбор связанной реализации](symbols-0987.md#sym-986394)

<a id="sym-986501"></a>

## TraceServices::FLiveAllocCollection::Num

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 201 · function

```
uint32 TraceServices::FLiveAllocCollection::Num() const
```

AST · строки 201–201

```
201 Возвращает TotalAllocCount
```

<a id="sym-986502"></a>

## TraceServices::FLiveAllocCollection::PeakCount

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 202 · function

```
uint32 TraceServices::FLiveAllocCollection::PeakCount() const
```

AST · строки 202–202

```
202 Возвращает MaxAllocCount
```

<a id="sym-986503"></a>

## TraceServices::FLiveAllocCollection::FindRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 206 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindRef(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986395)

Комментарий исходника

```
Finds the allocation with specified address.
Returns the found allocation or nullptr if not found.
```

<a id="sym-986504"></a>

## TraceServices::FLiveAllocCollection::FindHeapRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 210 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindHeapRef(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986396)

Комментарий исходника

```
Finds the heap allocation with specified address.
Returns the found allocation or nullptr if not found.
```

<a id="sym-986505"></a>

## TraceServices::FLiveAllocCollection::FindSwapRef

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 214 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindSwapRef(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986397)

Комментарий исходника

```
Finds the swap allocation with specified address.
Returns the found allocation or nullptr if not found.
```

<a id="sym-986506"></a>

## TraceServices::FLiveAllocCollection::FindByAddressRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 218 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindByAddressRange(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986398)

Комментарий исходника

```
Finds an allocation containing the address.
Returns the found allocation or nullptr if not found.
```

<a id="sym-986507"></a>

## TraceServices::FLiveAllocCollection::FindHeapByAddressRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 222 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::FindHeapByAddressRange(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986399)

Комментарий исходника

```
Finds the heap allocation containing the address.
Returns the found allocation or nullptr if not found.
```

<a id="sym-986508"></a>

## TraceServices::FLiveAllocCollection::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 225 · prototype

```
void TraceServices::FLiveAllocCollection::Enumerate(TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986400)

Комментарий исходника

```
Enumerates all allocations (including heap allocations).
```

<a id="sym-986509"></a>

## TraceServices::FLiveAllocCollection::Enumerate

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 228 · prototype

```
void TraceServices::FLiveAllocCollection::Enumerate(uint64 StartAddress,uint64 EndAddress,TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986401)

Комментарий исходника

```
Enumerates allocations in a specified address range (including heap allocations).
```

<a id="sym-986510"></a>

## TraceServices::FLiveAllocCollection::AddNew

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 233 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::AddNew(uint64 Address)
```

[Разбор связанной реализации](symbols-0987.md#sym-986402)

Комментарий исходника

```
Adds a new allocation with specified address.
The collection keeps ownership of FAllocationItem* until Remove is called.
Returns the new added allocation.
```

<a id="sym-986511"></a>

## TraceServices::FLiveAllocCollection::Add

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 237 · prototype

```
void TraceServices::FLiveAllocCollection::Add(FAllocationItem * Alloc)
```

[Разбор связанной реализации](symbols-0987.md#sym-986403)

Комментарий исходника

```
Adds a new allocation.
The collection keeps ownership of FAllocationItem* until Remove is called.
```

<a id="sym-986512"></a>

## TraceServices::FLiveAllocCollection::AddNewHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 242 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::AddNewHeap(uint64 Address)
```

[Разбор связанной реализации](symbols-0987.md#sym-986404)

Комментарий исходника

```
Adds a new heap allocation with specified address.
The collection keeps ownership of FAllocationItem* until RemoveHeap is called.
Returns the new added allocation.
```

<a id="sym-986513"></a>

## TraceServices::FLiveAllocCollection::AddHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 246 · prototype

```
void TraceServices::FLiveAllocCollection::AddHeap(FAllocationItem * HeapAlloc)
```

[Разбор связанной реализации](symbols-0987.md#sym-986405)

Комментарий исходника

```
Adds a new heap allocation.
The collection keeps ownership of FAllocationItem* until RemoveHeap is called.
```

<a id="sym-986514"></a>

## TraceServices::FLiveAllocCollection::Remove

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 251 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::Remove(uint64 Address)
```

[Разбор связанной реализации](symbols-0987.md#sym-986406)

Комментарий исходника

```
Removes an allocation with specified address.
The caller takes ownership of FAllocationItem*.
Returns the removed allocation or nullptr if not found.
```

<a id="sym-986515"></a>

## TraceServices::FLiveAllocCollection::RemoveHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 256 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::RemoveHeap(uint64 Address)
```

[Разбор связанной реализации](symbols-0987.md#sym-986407)

Комментарий исходника

```
Removes a heap allocation with specified address.
The caller takes ownership of FAllocationItem*.
Returns the removed heap allocation or nullptr if not found.
```

<a id="sym-986516"></a>

## TraceServices::FLiveAllocCollection::AddNewSwap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 261 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::AddNewSwap(uint64 Address)
```

[Разбор связанной реализации](symbols-0987.md#sym-986408)

Комментарий исходника

```
Adds a new swap allocation with specified address (a memory page that was moved to swap).
The collection keeps ownership of FAllocationItem* until RemoveSwap is called.
Returns the new added allocation.
```

<a id="sym-986517"></a>

## TraceServices::FLiveAllocCollection::AddSwap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 265 · prototype

```
void TraceServices::FLiveAllocCollection::AddSwap(FAllocationItem * SwapAlloc)
```

[Разбор связанной реализации](symbols-0987.md#sym-986409)

Комментарий исходника

```
Adds a new swap allocation.
The collection keeps ownership of FAllocationItem* until RemoveSwap is called.
```

<a id="sym-986518"></a>

## TraceServices::FLiveAllocCollection::RemoveSwap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 270 · prototype

```
FAllocationItem * TraceServices::FLiveAllocCollection::RemoveSwap(uint64 Address)
```

[Разбор связанной реализации](symbols-0987.md#sym-986410)

Комментарий исходника

```
Removes a swap allocation with specified address.
The caller takes ownership of FAllocationItem*.
Returns the removed swap allocation or nullptr if not found.
```

<a id="sym-986519"></a>

## TraceServices::FAllocationsProvider::FRootHeap::UpdateHistogramByAllocSize

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 297 · prototype

```
void TraceServices::FAllocationsProvider::FRootHeap::UpdateHistogramByAllocSize(uint64 Size)
```

[Разбор связанной реализации](symbols-0987.md#sym-986429)

<a id="sym-986520"></a>

## TraceServices::FAllocationsProvider::FRootHeap::UpdateHistogramByEventDistance

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 298 · prototype

```
void TraceServices::FAllocationsProvider::FRootHeap::UpdateHistogramByEventDistance(uint32 EventDistance)
```

[Разбор связанной реализации](symbols-0987.md#sym-986430)

<a id="sym-986521"></a>

## TraceServices::FAllocationsProvider::FRootHeap::LogStats

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 300 · prototype

```
void TraceServices::FAllocationsProvider::FRootHeap::LogStats()
```

[Разбор связанной реализации](symbols-0987.md#sym-986431)

<a id="sym-986522"></a>

## TraceServices::FAllocationsProvider::FRootHeap::LogAllocSizeHistogram

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 301 · prototype

```
void TraceServices::FAllocationsProvider::FRootHeap::LogAllocSizeHistogram()
```

[Разбор связанной реализации](symbols-0987.md#sym-986437)

<a id="sym-986523"></a>

## TraceServices::FAllocationsProvider::FRootHeap::LogEventDistanceHistogram

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 302 · prototype

```
void TraceServices::FAllocationsProvider::FRootHeap::LogEventDistanceHistogram()
```

[Разбор связанной реализации](symbols-0987.md#sym-986438)

<a id="sym-986524"></a>

## TraceServices::FAllocationsProvider::FAllocationsProvider

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 322 · prototype

```
TraceServices::FAllocationsProvider::FAllocationsProvider(IAnalysisSession & InSession,FMetadataProvider & InMetadataProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986411)

<a id="sym-986525"></a>

## TraceServices::FAllocationsProvider::~FAllocationsProvider

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 323 · prototype

```
TraceServices::FAllocationsProvider::~FAllocationsProvider()
```

[Разбор связанной реализации](symbols-0987.md#sym-986412)

<a id="sym-986526"></a>

## TraceServices::FAllocationsProvider::BeginRead

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 328 · function

```
void TraceServices::FAllocationsProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GAllocationsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 328–328

```
328 Вызывает Lock.BeginRead(GAllocationsProviderLockState)
```

<a id="sym-986527"></a>

## TraceServices::FAllocationsProvider::EndRead

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 329 · function

```
void TraceServices::FAllocationsProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GAllocationsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 329–329

```
329 Вызывает Lock.EndRead(GAllocationsProviderLockState)
```

<a id="sym-986528"></a>

## TraceServices::FAllocationsProvider::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 330 · function

```
void TraceServices::FAllocationsProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GAllocationsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 330–330

```
330 Вызывает Lock.ReadAccessCheck(GAllocationsProviderLockState)
```

<a id="sym-986529"></a>

## TraceServices::FAllocationsProvider::IsInitialized

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 332 · function

```
bool TraceServices::FAllocationsProvider::IsInitialized() const
```

AST · строки 332–332

```
332 Вызывает ReadAccessCheck()
332 Возвращает bInitialized
```

<a id="sym-986530"></a>

## TraceServices::FAllocationsProvider::HasAllocationEvents

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 334 · function

```
bool TraceServices::FAllocationsProvider::HasAllocationEvents() const
```

AST · строки 334–334

```
334 Вызывает ReadAccessCheck()
334 Возвращает AllocEvents > 0 || FreeEvents > 0 || HeapEvents > 0
```

<a id="sym-986531"></a>

## TraceServices::FAllocationsProvider::HasSwapOpEvents

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 336 · function

```
bool TraceServices::FAllocationsProvider::HasSwapOpEvents() const
```

AST · строки 336–336

```
336 Вызывает ReadAccessCheck()
336 Возвращает SwapOpEvents > 0
```

<a id="sym-986532"></a>

## TraceServices::FAllocationsProvider::EnumerateTags

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 338 · prototype

```
void TraceServices::FAllocationsProvider::EnumerateTags(TFunctionRef<void (const TCHAR *,const TCHAR *,TagIdType,TagIdType)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986452)

<a id="sym-986533"></a>

## TraceServices::FAllocationsProvider::GetTagName

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 340 · function

```
const TCHAR * TraceServices::FAllocationsProvider::GetTagName(TagIdType Tag) const
```

AST · строки 340–340

```
340 Вызывает ReadAccessCheck()
340 Возвращает TagTracker.GetTagString(Tag)
```

<a id="sym-986534"></a>

## TraceServices::FAllocationsProvider::GetTagFullPath

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 341 · function

```
const TCHAR * TraceServices::FAllocationsProvider::GetTagFullPath(TagIdType Tag) const
```

AST · строки 341–341

```
341 Вызывает ReadAccessCheck()
341 Возвращает TagTracker.GetTagFullPath(Tag)
```

<a id="sym-986535"></a>

## TraceServices::FAllocationsProvider::HasTagFromPtrScope

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 342 · function

```
bool TraceServices::FAllocationsProvider::HasTagFromPtrScope(uint32 ThreadId,uint8 Tracker) const
```

AST · строки 342–342

```
342 Вызывает ReadAccessCheck()
342 Возвращает TagTracker.HasTagFromPtrScope(ThreadId, Tracker)
```

<a id="sym-986536"></a>

## TraceServices::FAllocationsProvider::EnumerateRootHeaps

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 344 · prototype

```
void TraceServices::FAllocationsProvider::EnumerateRootHeaps(TFunctionRef<void (HeapId Id,const FHeapSpec &)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986445)

<a id="sym-986537"></a>

## TraceServices::FAllocationsProvider::EnumerateHeaps

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 345 · prototype

```
void TraceServices::FAllocationsProvider::EnumerateHeaps(TFunctionRef<void (HeapId Id,const FHeapSpec &)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986446)

<a id="sym-986538"></a>

## TraceServices::FAllocationsProvider::GetTimelineNumPoints

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 347 · function

```
int32 TraceServices::FAllocationsProvider::GetTimelineNumPoints() const
```

AST · строки 347–347

```
347 Вызывает ReadAccessCheck()
347 Возвращает static_cast<int32>(Timeline.Num())
```

<a id="sym-986539"></a>

## TraceServices::FAllocationsProvider::GetTimelineIndexRange

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 348 · prototype

```
void TraceServices::FAllocationsProvider::GetTimelineIndexRange(double StartTime,double EndTime,int32 & StartIndex,int32 & EndIndex) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986447)

<a id="sym-986540"></a>

## TraceServices::FAllocationsProvider::EnumerateTimeline

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 350 · prototype

```
void TraceServices::FAllocationsProvider::EnumerateTimeline(ETimelineU64 Timeline,int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint64 Value)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986450)

<a id="sym-986541"></a>

## TraceServices::FAllocationsProvider::EnumerateTimeline

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 351 · prototype

```
void TraceServices::FAllocationsProvider::EnumerateTimeline(ETimelineU32 Timeline,int32 StartIndex,int32 EndIndex,TFunctionRef<void (double Time,double Duration,uint32 Value)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986451)

<a id="sym-986542"></a>

## TraceServices::FAllocationsProvider::StartQuery

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 353 · prototype

```
FQueryHandle TraceServices::FAllocationsProvider::StartQuery(const FQueryParams & Params) const
```

Реализация для этой записи пока не установлена.

<a id="sym-986543"></a>

## TraceServices::FAllocationsProvider::CancelQuery

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 354 · prototype

```
void TraceServices::FAllocationsProvider::CancelQuery(FQueryHandle Query) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986455)

<a id="sym-986544"></a>

## TraceServices::FAllocationsProvider::PollQuery

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 355 · prototype

```
const FQueryStatus TraceServices::FAllocationsProvider::PollQuery(FQueryHandle Query) const
```

Реализация для этой записи пока не установлена.

<a id="sym-986545"></a>

## TraceServices::FAllocationsProvider::GetPlatformPageSize

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 357 · prototype

```
uint64 TraceServices::FAllocationsProvider::GetPlatformPageSize() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986457)

<a id="sym-986546"></a>

## TraceServices::FAllocationsProvider::GetSbTreeUnchecked

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 359 · function

```
const FSbTree * TraceServices::FAllocationsProvider::GetSbTreeUnchecked(HeapId Heap) const
```

AST · строки 359–359

```
359 Вызывает ReadAccessCheck()
359 Возвращает RootHeaps[Heap]->SbTree
```

<a id="sym-986547"></a>

## TraceServices::FAllocationsProvider::EnumerateLiveAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 361 · prototype

```
void TraceServices::FAllocationsProvider::EnumerateLiveAllocs(TFunctionRef<void (const FAllocationItem & Alloc)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986458)

<a id="sym-986548"></a>

## TraceServices::FAllocationsProvider::GetNumLiveAllocs

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 362 · prototype

```
uint32 TraceServices::FAllocationsProvider::GetNumLiveAllocs() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986459)

<a id="sym-986549"></a>

## TraceServices::FAllocationsProvider::DebugPrint

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 364 · prototype

```
void TraceServices::FAllocationsProvider::DebugPrint() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986453)

<a id="sym-986550"></a>

## TraceServices::FAllocationsProvider::BeginEdit

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 369 · function

```
void TraceServices::FAllocationsProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GAllocationsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 369–369

```
369 Вызывает Lock.BeginWrite(GAllocationsProviderLockState)
```

<a id="sym-986551"></a>

## TraceServices::FAllocationsProvider::EndEdit

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 370 · function

```
void TraceServices::FAllocationsProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GAllocationsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 370–370

```
370 Вызывает Lock.EndWrite(GAllocationsProviderLockState)
```

<a id="sym-986552"></a>

## TraceServices::FAllocationsProvider::EditAccessCheck

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 371 · function

```
void TraceServices::FAllocationsProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GAllocationsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 371–371

```
371 Вызывает Lock.WriteAccessCheck(GAllocationsProviderLockState)
```

<a id="sym-986553"></a>

## TraceServices::FAllocationsProvider::EditInit

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 373 · prototype

```
void TraceServices::FAllocationsProvider::EditInit(double Time,uint8 MinAlignment,uint64 PlatformPageSize)
```

[Разбор связанной реализации](symbols-0987.md#sym-986413)

<a id="sym-986554"></a>

## TraceServices::FAllocationsProvider::EditAlloc

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 375 · prototype

```
void TraceServices::FAllocationsProvider::EditAlloc(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,uint64 Size,uint32 Alignment,HeapId RootHeap)
```

[Разбор связанной реализации](symbols-0987.md#sym-986414)

<a id="sym-986555"></a>

## TraceServices::FAllocationsProvider::EditFree

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 376 · prototype

```
void TraceServices::FAllocationsProvider::EditFree(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId RootHeap)
```

[Разбор связанной реализации](symbols-0987.md#sym-986416)

<a id="sym-986556"></a>

## TraceServices::FAllocationsProvider::EditUpdateAlloc

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 377 · prototype

```
void TraceServices::FAllocationsProvider::EditUpdateAlloc(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId RootHeap)
```

[Разбор связанной реализации](symbols-0987.md#sym-986418)

<a id="sym-986557"></a>

## TraceServices::FAllocationsProvider::EditSwapOp

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 378 · prototype

```
void TraceServices::FAllocationsProvider::EditSwapOp(uint32 ThreadId,double Time,uint64 UnmaskedPageAddress,EMemoryTraceSwapOperation SwapOp,uint64 CompressedPageSize,uint32 CallstackId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986419)

<a id="sym-986558"></a>

## TraceServices::FAllocationsProvider::EditHeapSpec

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 380 · prototype

```
void TraceServices::FAllocationsProvider::EditHeapSpec(HeapId Id,HeapId ParentId,const FStringView & Name,EMemoryTraceHeapFlags Flags)
```

[Разбор связанной реализации](symbols-0987.md#sym-986420)

<a id="sym-986559"></a>

## TraceServices::FAllocationsProvider::EditMarkAllocationAsHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 381 · prototype

```
void TraceServices::FAllocationsProvider::EditMarkAllocationAsHeap(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId Heap,EMemoryTraceHeapAllocationFlags Flags)
```

[Разбор связанной реализации](symbols-0987.md#sym-986425)

<a id="sym-986560"></a>

## TraceServices::FAllocationsProvider::EditUnmarkAllocationAsHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 382 · prototype

```
void TraceServices::FAllocationsProvider::EditUnmarkAllocationAsHeap(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId Heap)
```

[Разбор связанной реализации](symbols-0987.md#sym-986426)

<a id="sym-986561"></a>

## TraceServices::FAllocationsProvider::EditAddTagSpec

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 384 · function

```
void TraceServices::FAllocationsProvider::EditAddTagSpec(TagIdType Tag,TagIdType ParentTag,const TCHAR * Display)
```

AST · строки 384–384

```
384 Вызывает EditAccessCheck()
384 Вызывает TagTracker.AddTagSpec(Tag, ParentTag, Display)
```

<a id="sym-986562"></a>

## TraceServices::FAllocationsProvider::EditPushTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 385 · prototype

```
void TraceServices::FAllocationsProvider::EditPushTag(uint32 ThreadId,uint8 Tracker,TagIdType Tag)
```

[Разбор связанной реализации](symbols-0987.md#sym-986440)

<a id="sym-986563"></a>

## TraceServices::FAllocationsProvider::EditPopTag

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 386 · prototype

```
void TraceServices::FAllocationsProvider::EditPopTag(uint32 ThreadId,uint8 Tracker)
```

[Разбор связанной реализации](symbols-0987.md#sym-986441)

<a id="sym-986564"></a>

## TraceServices::FAllocationsProvider::EditPushTagFromPtr

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 387 · prototype

```
void TraceServices::FAllocationsProvider::EditPushTagFromPtr(uint32 ThreadId,uint8 Tracker,uint64 Ptr,HeapId RootHeapId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986442)

<a id="sym-986565"></a>

## TraceServices::FAllocationsProvider::EditPopTagFromPtr

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 388 · prototype

```
void TraceServices::FAllocationsProvider::EditPopTagFromPtr(uint32 ThreadId,uint8 Tracker)
```

[Разбор связанной реализации](symbols-0987.md#sym-986443)

<a id="sym-986566"></a>

## TraceServices::FAllocationsProvider::EditOnAnalysisCompleted

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 390 · prototype

```
void TraceServices::FAllocationsProvider::EditOnAnalysisCompleted(double Time)
```

[Разбор связанной реализации](symbols-0987.md#sym-986444)

<a id="sym-986567"></a>

## TraceServices::FAllocationsProvider::AllocInternal

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 395 · prototype

```
void TraceServices::FAllocationsProvider::AllocInternal(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,uint64 Size,uint32 Alignment,HeapId RootHeap)
```

[Разбор связанной реализации](symbols-0987.md#sym-986415)

<a id="sym-986568"></a>

## TraceServices::FAllocationsProvider::FreeInternal

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 396 · prototype

```
void TraceServices::FAllocationsProvider::FreeInternal(uint32 ThreadId,double Time,uint32 CallstackId,uint64 Address,HeapId RootHeap)
```

[Разбор связанной реализации](symbols-0987.md#sym-986417)

<a id="sym-986569"></a>

## TraceServices::FAllocationsProvider::ShouldIgnoreEvent

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 398 · prototype

```
bool TraceServices::FAllocationsProvider::ShouldIgnoreEvent(uint32 ThreadId,double Time,uint64 Address,HeapId RootHeapId,uint32 CallstackId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986341)

<a id="sym-986570"></a>

## TraceServices::FAllocationsProvider::AdvanceTimelines

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 399 · prototype

```
void TraceServices::FAllocationsProvider::AdvanceTimelines(double Time)
```

[Разбор связанной реализации](symbols-0987.md#sym-986439)

<a id="sym-986571"></a>

## TraceServices::FAllocationsProvider::AddHeapSpec

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 400 · prototype

```
void TraceServices::FAllocationsProvider::AddHeapSpec(HeapId Id,HeapId ParentId,const FStringView & Name,EMemoryTraceHeapFlags Flags)
```

[Разбор связанной реализации](symbols-0987.md#sym-986424)

<a id="sym-986572"></a>

## TraceServices::FAllocationsProvider::IsValidHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 402 · function

```
bool TraceServices::FAllocationsProvider::IsValidHeap(HeapId HeapId) const
```

AST · строки 402–405

```
404 Возвращает HeapId < (uint32)HeapSpecs.Num() && HeapSpecs[HeapId] != nullptr
```

<a id="sym-986573"></a>

## TraceServices::FAllocationsProvider::GetHeapSpecUnchecked

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 407 · function

```
FHeapSpec & TraceServices::FAllocationsProvider::GetHeapSpecUnchecked(HeapId Id) const
```

Границы Ctags · строки 407–410

```
409 Возвращает *HeapSpecs[Id]
```

<a id="sym-986574"></a>

## TraceServices::FAllocationsProvider::GetOrCreateHeapSpec

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 412 · prototype

```
FHeapSpec & TraceServices::FAllocationsProvider::GetOrCreateHeapSpec(HeapId Id)
```

[Разбор связанной реализации](symbols-0987.md#sym-986421)

<a id="sym-986575"></a>

## TraceServices::FAllocationsProvider::IsValidRootHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 414 · function

```
bool TraceServices::FAllocationsProvider::IsValidRootHeap(HeapId RootHeapId) const
```

AST · строки 414–417

```
416 Возвращает RootHeapId < MaxRootHeaps && RootHeaps[RootHeapId] != nullptr
```

<a id="sym-986576"></a>

## TraceServices::FAllocationsProvider::GetRootHeapUnchecked

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 419 · function

```
FRootHeap & TraceServices::FAllocationsProvider::GetRootHeapUnchecked(HeapId RootHeapId) const
```

Границы Ctags · строки 419–422

```
421 Возвращает *RootHeaps[RootHeapId]
```

<a id="sym-986577"></a>

## TraceServices::FAllocationsProvider::FindParentRootHeapUnchecked

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 424 · prototype

```
FRootHeap & TraceServices::FAllocationsProvider::FindParentRootHeapUnchecked(HeapId HeapId) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986422)

<a id="sym-986578"></a>

## TraceServices::FAllocationsProvider::CreateRootHeap

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 425 · prototype

```
void TraceServices::FAllocationsProvider::CreateRootHeap(HeapId Id)
```

[Разбор связанной реализации](symbols-0987.md#sym-986423)

<a id="sym-986579"></a>

## TraceServices::FAllocationsProvider::SetSampleU64

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 427 · function

```
void TraceServices::FAllocationsProvider::SetSampleU64(ETimelineU64 TimelineIndex,uint64 Value)
```

AST · строки 427–431

```
429 Объявляет — uint64& Sample = SampleValuesU64[int32(TimelineIndex)];
430 Записывает в Sample значение Value
```

<a id="sym-986580"></a>

## TraceServices::FAllocationsProvider::SetMinSampleU64

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 432 · function

```
void TraceServices::FAllocationsProvider::SetMinSampleU64(ETimelineU64 TimelineIndex,uint64 Value)
```

AST · строки 432–436

```
434 Объявляет — uint64& Sample = SampleValuesU64[int32(TimelineIndex)];
435 Записывает в Sample значение FMath::Min(Sample, Value)
```

<a id="sym-986581"></a>

## TraceServices::FAllocationsProvider::SetMaxSampleU64

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 437 · function

```
void TraceServices::FAllocationsProvider::SetMaxSampleU64(ETimelineU64 TimelineIndex,uint64 Value)
```

AST · строки 437–441

```
439 Объявляет — uint64& Sample = SampleValuesU64[int32(TimelineIndex)];
440 Записывает в Sample значение FMath::Max(Sample, Value)
```

<a id="sym-986582"></a>

## TraceServices::FAllocationsProvider::SetSampleU32

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 442 · function

```
void TraceServices::FAllocationsProvider::SetSampleU32(ETimelineU32 TimelineIndex,uint32 Value)
```

AST · строки 442–446

```
444 Объявляет — uint32& Sample = SampleValuesU32[int32(TimelineIndex)];
445 Записывает в Sample значение Value
```

<a id="sym-986583"></a>

## TraceServices::FAllocationsProvider::SetMinSampleU32

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 447 · function

```
void TraceServices::FAllocationsProvider::SetMinSampleU32(ETimelineU32 TimelineIndex,uint32 Value)
```

AST · строки 447–451

```
449 Объявляет — uint32& Sample = SampleValuesU32[int32(TimelineIndex)];
450 Записывает в Sample значение FMath::Min(Sample, Value)
```

<a id="sym-986584"></a>

## TraceServices::FAllocationsProvider::SetMaxSampleU32

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 452 · function

```
void TraceServices::FAllocationsProvider::SetMaxSampleU32(ETimelineU32 TimelineIndex,uint32 Value)
```

AST · строки 452–456

```
454 Объявляет — uint32& Sample = SampleValuesU32[int32(TimelineIndex)];
455 Записывает в Sample значение FMath::Max(Sample, Value)
```

<a id="sym-986585"></a>

## TraceServices::FAllocationsProvider::IncSampleU32

Source/Developer/TraceServices/Private/Model/AllocationsProvider.h, строка 457 · function

```
void TraceServices::FAllocationsProvider::IncSampleU32(ETimelineU32 TimelineIndex)
```

AST · строки 457–461

```
459 Объявляет — uint32& Sample = SampleValuesU32[int32(TimelineIndex)];
460 Операция — ++Sample
```

<a id="sym-986586"></a>

## TraceServices::FAllocationsQueryAsyncTask::FAllocationsQueryAsyncTask

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 23 · function

```
TraceServices::FAllocationsQueryAsyncTask::FAllocationsQueryAsyncTask(FAllocationsQuery * InQuery)
```

Выполняет присваивание QueryPtr из InQuery. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в QueryPtr значение InQuery
```

<a id="sym-986587"></a>

## TraceServices::FAllocationsQueryAsyncTask::GetStatId

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 28 · function

```
TStatId TraceServices::FAllocationsQueryAsyncTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAllocationsQueryAsyncTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAllocationsQueryAsyncTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-986588"></a>

## TraceServices::FAllocationsQueryAsyncTask::GetDesiredThread

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 29 · function

```
ENamedThreads::Type TraceServices::FAllocationsQueryAsyncTask::GetDesiredThread()
```

AST · строки 29–29

```
29 Возвращает ENamedThreads::Type::AnyThread
```

<a id="sym-986589"></a>

## TraceServices::FAllocationsQueryAsyncTask::GetSubsequentsMode

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 30 · function

```
ESubsequentsMode::Type TraceServices::FAllocationsQueryAsyncTask::GetSubsequentsMode()
```

AST · строки 30–30

```
30 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-986590"></a>

## TraceServices::FAllocationsQueryAsyncTask::DoTask

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 32 · function

```
void TraceServices::FAllocationsQueryAsyncTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 32–38

```
34 Если (QueryPtr)
36   Вызывает QueryPtr->Run()
```

<a id="sym-986591"></a>

## TraceServices::FAllocationsQuery::FAllocationsQuery

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 48 · function

```
TraceServices::FAllocationsQuery::FAllocationsQuery(const FAllocationsProvider & InAllocationProvider,const IAllocationsProvider::FQueryParams & InParams)
```

AST · строки 48–56

```
49 Инициализирует — : AllocationsProvider(InAllocationProvider) , Params(InParams) , IsWorking(true) , IsCanceling(false)
55 Записывает в CompletedEvent значение TGraphTask<FAllocationsQueryAsyncTask>::CreateTask().ConstructAndDispatchWhenReady(this)
```

<a id="sym-986592"></a>

## TraceServices::FAllocationsQuery::Cancel

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 60 · function

```
void TraceServices::FAllocationsQuery::Cancel()
```

AST · строки 60–69

```
62 Если (CompletedEvent.IsValid())
65   Записывает в IsCanceling значение true
66   Вызывает CompletedEvent->Wait()
68 Операция — delete this
```

<a id="sym-986593"></a>

## TraceServices::FAllocationsQuery::Poll

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 73 · function

```
IAllocationsProvider::FQueryStatus TraceServices::FAllocationsQuery::Poll()
```

AST · строки 73–95

```
75 Объявляет — IAllocationsProvider::FQueryStatus Status = {};
77 Объявляет — FAllocationsImpl* Allocations = nullptr;
78 Если (Results.Dequeue(Allocations))
80   Записывает в Status.Status значение IAllocationsProvider::EQueryStatus::Available
81   Записывает в Status.Handle значение UPTRINT(Allocations)
82   Возвращает Status
85 Если (IsWorking)
87   Записывает в Status.Status значение IAllocationsProvider::EQueryStatus::Working
89 Иначе
91   Записывает в Status.Status значение IAllocationsProvider::EQueryStatus::Done
93 Записывает в Status.Handle значение 0
94 Возвращает Status
```

<a id="sym-986594"></a>

## TraceServices::FAllocationsQuery::Run

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 99 · function

```
void TraceServices::FAllocationsQuery::Run()
```

AST · строки 99–189

```
104 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
106 Объявляет — uint32 CellCount = 0;
107 Объявляет — uint32 TotalAllocationCount = 0;
109 Вызывает AllocationsProvider.BeginRead()
111 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Processing %d live allocs...", AllocationsProvider.GetNumLiveAllocs())
113 Объявляет — FAllocationsImpl* LiveAllocsResult = new FAllocationsImpl();
114 Вызывает QueryLiveAllocs(LiveAllocsResult->Items)
116 Объявляет — const uint32 NumLiveAllocs = static_cast<uint32>(LiveAllocsResult->Items.Num());
117 Если (NumLiveAllocs != 0)
119   Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Enqueue %u live allocs...", NumLiveAllocs)
120   Обновляет TotalAllocationCount операцией += с NumLiveAllocs
122   Вызывает Results.Enqueue(LiveAllocsResult)
124 Иначе
126   Операция — delete LiveAllocsResult
129 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Detecting cells...")
131 Объявляет — TArray<HeapId> Heaps;
132 Объявляет — TArray<const FSbTreeCell*> Cells;
134 Вызывает AllocationsProvider.EnumerateRootHeaps([&Heaps](HeapId Heap, const IAllocationsProvider::FHeapSpec& Spec) { Heaps.Add(Heap); })
139 Перебор — for (HeapId Heap : Heaps)
141   Если (!IsCanceling)
143     Объявляет — const FSbTree* SbTree = AllocationsProvider.GetSbTreeUnchecked(Heap);
144     Вызывает SbTree->Query(Cells, Params)
148 Обновляет CellCount операцией += с Cells.Num()
150 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] %d cells to process", Cells.Num())
151 Объявляет — uint32 CellIndex = 0;
153 Перебор — for (const FSbTreeCell* Cell : Cells)
155   Если (IsCanceling)
157     Выходит из ближайшего цикла или switch — break;
160   Операция — ++CellIndex
161   Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Processing cell %u (%u allocs)...", CellIndex, Cell->GetAllocCount())
163   Объявляет — FAllocationsImpl* CellResult = new FAllocationsImpl();
165   Вызывает Cell->Query(CellResult->Items, Params)
167   Объявляет — const uint32 NumAllocs = static_cast<uint32>(CellResult->Items.Num());
168   Если (NumAllocs != 0)
170     Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Enqueue %u allocs...", NumAllocs)
171     Обновляет TotalAllocationCount операцией += с NumAllocs
173     Вызывает Results.Enqueue(CellResult)
175   Иначе
177     Операция — delete CellResult
181 Вызывает AllocationsProvider.EndRead()
183 Записывает в IsWorking значение false
185 Объявляет — uint64 EndTime = FPlatformTime::Cycles64();
186 Объявляет — const double TotalTime = static_cast<double>(EndTime - StartTime) * FPlatformTime::GetSecondsPerCycle64();
187 Вызывает UE_LOGF(LogTraceServices, Log, "[MemAlloc] Allocations query completed in %.3fs (%u cells, %u allocations)", TotalTime, CellCount, TotalAllocationCount)
```

<a id="sym-986595"></a>

## TraceServices::FAllocationsQuery::Run::__anon18c9e9a60102

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 135 · function

```
TraceServices::FAllocationsQuery::Run::__anon18c9e9a60102(HeapId Heap, const IAllocationsProvider::FHeapSpec& Spec)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&Heaps]
136 Вызывает Heaps.Add(Heap)
```

<a id="sym-986596"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 193 · function

```
void TraceServices::FAllocationsQuery::QueryLiveAllocs(TArray<const FAllocationItem * > & OutAllocs) const
```

AST · строки 193–430

```
199 Выбор ветви — switch (Params.Rule)
201   Ветка IAllocationsProvider::EQueryRule::aAf
203     Объявляет — const double Time = Params.TimeA;
204     Вызывает AllocationsProvider.EnumerateLiveAllocs([Time, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime <= Time && Time <= Alloc.EndTime) { OutAllocs.Add(&Alloc); } })
212     Выходит из ближайшего цикла или switch — break;
214   Ветка IAllocationsProvider::EQueryRule::afA
216     Объявляет — const double Time = Params.TimeA;
217     Вызывает AllocationsProvider.EnumerateLiveAllocs([Time, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.EndTime <= Time) { OutAllocs.Add(&Alloc); } })
225     Выходит из ближайшего цикла или switch — break;
227   Ветка IAllocationsProvider::EQueryRule::Aaf
229     Объявляет — const double Time = Params.TimeA;
230     Вызывает AllocationsProvider.EnumerateLiveAllocs([Time, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime >= Time) { OutAllocs.Add(&Alloc); } })
238     Выходит из ближайшего цикла или switch — break;
240   Ветка IAllocationsProvider::EQueryRule::aAfB
242     Объявляет — const double TimeA = Params.TimeA;
243     Объявляет — const double TimeB = Params.TimeB;
244     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime <= TimeA && Alloc.EndTime >= TimeA && Alloc.EndTime <= TimeB) { OutAllocs.Add(&Alloc); } })
252     Выходит из ближайшего цикла или switch — break;
254   Ветка IAllocationsProvider::EQueryRule::AaBf
256     Объявляет — const double TimeA = Params.TimeA;
257     Объявляет — const double TimeB = Params.TimeB;
258     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeB) { OutAllocs.Add(&Alloc); } })
266     Выходит из ближайшего цикла или switch — break;
268   Ветка IAllocationsProvider::EQueryRule::aAfaBf
270     Объявляет — const double TimeA = Params.TimeA;
271     Объявляет — const double TimeB = Params.TimeB;
272     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, &OutAllocs](const FAllocationItem& Alloc) { if ((Alloc.StartTime <= TimeA && Alloc.EndTime >= TimeA && Alloc.EndTime <= TimeB) || // decline (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeB)) // growth { OutAllocs.Add(&Alloc); } })
281     Выходит из ближайшего цикла или switch — break;
283   Ветка IAllocationsProvider::EQueryRule::AfB
285     Объявляет — const double TimeA = Params.TimeA;
286     Объявляет — const double TimeB = Params.TimeB;
287     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.EndTime >= TimeA && Alloc.EndTime <= TimeB) { OutAllocs.Add(&Alloc); } })
295     Выходит из ближайшего цикла или switch — break;
297   Ветка IAllocationsProvider::EQueryRule::AaB
299     Объявляет — const double TimeA = Params.TimeA;
300     Объявляет — const double TimeB = Params.TimeB;
301     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB) { OutAllocs.Add(&Alloc); } })
309     Выходит из ближайшего цикла или switch — break;
311   Ветка IAllocationsProvider::EQueryRule::AafB
313     Объявляет — const double TimeA = Params.TimeA;
314     Объявляет — const double TimeB = Params.TimeB;
315     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime >= TimeA && Alloc.EndTime <= TimeB) { OutAllocs.Add(&Alloc); } })
323     Выходит из ближайшего цикла или switch — break;
325   Ветка IAllocationsProvider::EQueryRule::aABf
327     Объявляет — const double TimeA = Params.TimeA;
328     Объявляет — const double TimeB = Params.TimeB;
329     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime <= TimeA && Alloc.EndTime >= TimeB) { OutAllocs.Add(&Alloc); } })
337     Выходит из ближайшего цикла или switch — break;
339   Ветка IAllocationsProvider::EQueryRule::AaBCf
341     Объявляет — const double TimeA = Params.TimeA;
342     Объявляет — const double TimeB = Params.TimeB;
343     Объявляет — const double TimeC = Params.TimeC;
344     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, TimeC, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeC) { OutAllocs.Add(&Alloc); } })
352     Выходит из ближайшего цикла или switch — break;
354   Ветка IAllocationsProvider::EQueryRule::AaBfC
356     Объявляет — const double TimeA = Params.TimeA;
357     Объявляет — const double TimeB = Params.TimeB;
358     Объявляет — const double TimeC = Params.TimeC;
359     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, TimeC, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeB && Alloc.EndTime <= TimeC) { OutAllocs.Add(&Alloc); } })
367     Выходит из ближайшего цикла или switch — break;
369   Ветка IAllocationsProvider::EQueryRule::aABfC
371     Объявляет — const double TimeA = Params.TimeA;
372     Объявляет — const double TimeB = Params.TimeB;
373     Объявляет — const double TimeC = Params.TimeC;
374     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, TimeC, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime <= TimeA && Alloc.EndTime >= TimeB && Alloc.EndTime <= TimeC) { OutAllocs.Add(&Alloc); } })
382     Выходит из ближайшего цикла или switch — break;
384   Ветка IAllocationsProvider::EQueryRule::AaBCfD
386     Объявляет — const double TimeA = Params.TimeA;
387     Объявляет — const double TimeB = Params.TimeB;
388     Объявляет — const double TimeC = Params.TimeC;
389     Объявляет — const double TimeD = Params.TimeD;
390     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, TimeC, TimeD, &OutAllocs](const FAllocationItem& Alloc) { if (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeC && Alloc.EndTime <= TimeD) { OutAllocs.Add(&Alloc); } })
398     Выходит из ближайшего цикла или switch — break;
400   Ветка IAllocationsProvider::EQueryRule::AoB
402     Объявляет — const double TimeA = Params.TimeA;
403     Объявляет — const double TimeB = Params.TimeB;
404     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, &OutAllocs](const FAllocationItem& Alloc) { if ((Alloc.IsSwap() && Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB) || (!Alloc.IsSwap() && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeA)) // include allocs that were freed between A and B { OutAllocs.Add(&Alloc); } })
413     Выходит из ближайшего цикла или switch — break;
415   Ветка IAllocationsProvider::EQueryRule::AiB
417     Объявляет — const double TimeA = Params.TimeA;
418     Объявляет — const double TimeB = Params.TimeB;
419     Вызывает AllocationsProvider.EnumerateLiveAllocs([TimeA, TimeB, &OutAllocs](const FAllocationItem& Alloc) { if ((Alloc.IsSwap() && Alloc.EndTime >= TimeA && Alloc.EndTime <= TimeB) || (!Alloc.IsSwap() && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeA)) // include allocs that were freed between A and B { OutAllocs.Add(&Alloc); } })
428     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-986597"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60202

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 205 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60202(const FAllocationItem& Alloc)
```

Лямбда AST · строки 205–210

```
204 Захват лямбды — [Time, &OutAllocs]
206 Если (Alloc.StartTime <= Time && Time <= Alloc.EndTime)
208   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986598"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60302

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 218 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60302(const FAllocationItem& Alloc)
```

Лямбда AST · строки 218–223

```
217 Захват лямбды — [Time, &OutAllocs]
219 Если (Alloc.EndTime <= Time)
221   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986599"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60402

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 231 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60402(const FAllocationItem& Alloc)
```

Лямбда AST · строки 231–236

```
230 Захват лямбды — [Time, &OutAllocs]
232 Если (Alloc.StartTime >= Time)
234   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986600"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60502

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 245 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60502(const FAllocationItem& Alloc)
```

Лямбда AST · строки 245–250

```
244 Захват лямбды — [TimeA, TimeB, &OutAllocs]
246 Если (Alloc.StartTime <= TimeA && Alloc.EndTime >= TimeA && Alloc.EndTime <= TimeB)
248   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986601"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60602

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 259 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60602(const FAllocationItem& Alloc)
```

Лямбда AST · строки 259–264

```
258 Захват лямбды — [TimeA, TimeB, &OutAllocs]
260 Если (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeB)
262   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986602"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60702

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 273 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60702(const FAllocationItem& Alloc)
```

Лямбда AST · строки 273–279

```
272 Захват лямбды — [TimeA, TimeB, &OutAllocs]
274 Если ((Alloc.StartTime <= TimeA && Alloc.EndTime >= TimeA && Alloc.EndTime <= TimeB) || // decline (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeB))
277   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986603"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60802

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 288 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60802(const FAllocationItem& Alloc)
```

Лямбда AST · строки 288–293

```
287 Захват лямбды — [TimeA, TimeB, &OutAllocs]
289 Если (Alloc.EndTime >= TimeA && Alloc.EndTime <= TimeB)
291   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986604"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60902

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 302 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60902(const FAllocationItem& Alloc)
```

Лямбда AST · строки 302–307

```
301 Захват лямбды — [TimeA, TimeB, &OutAllocs]
303 Если (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB)
305   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986605"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60a02

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 316 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60a02(const FAllocationItem& Alloc)
```

Лямбда AST · строки 316–321

```
315 Захват лямбды — [TimeA, TimeB, &OutAllocs]
317 Если (Alloc.StartTime >= TimeA && Alloc.EndTime <= TimeB)
319   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986606"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60b02

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 330 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60b02(const FAllocationItem& Alloc)
```

Лямбда AST · строки 330–335

```
329 Захват лямбды — [TimeA, TimeB, &OutAllocs]
331 Если (Alloc.StartTime <= TimeA && Alloc.EndTime >= TimeB)
333   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986607"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60c02

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 345 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60c02(const FAllocationItem& Alloc)
```

Лямбда AST · строки 345–350

```
344 Захват лямбды — [TimeA, TimeB, TimeC, &OutAllocs]
346 Если (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeC)
348   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986608"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60d02

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 360 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60d02(const FAllocationItem& Alloc)
```

Лямбда AST · строки 360–365

```
359 Захват лямбды — [TimeA, TimeB, TimeC, &OutAllocs]
361 Если (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeB && Alloc.EndTime <= TimeC)
363   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986609"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60e02

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 375 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60e02(const FAllocationItem& Alloc)
```

Лямбда AST · строки 375–380

```
374 Захват лямбды — [TimeA, TimeB, TimeC, &OutAllocs]
376 Если (Alloc.StartTime <= TimeA && Alloc.EndTime >= TimeB && Alloc.EndTime <= TimeC)
378   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986610"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60f02

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 391 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a60f02(const FAllocationItem& Alloc)
```

Лямбда AST · строки 391–396

```
390 Захват лямбды — [TimeA, TimeB, TimeC, TimeD, &OutAllocs]
392 Если (Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeC && Alloc.EndTime <= TimeD)
394   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986611"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a61002

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 405 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a61002(const FAllocationItem& Alloc)
```

Лямбда AST · строки 405–411

```
404 Захват лямбды — [TimeA, TimeB, &OutAllocs]
406 Если ((Alloc.IsSwap() && Alloc.StartTime >= TimeA && Alloc.StartTime <= TimeB) || (!Alloc.IsSwap() && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeA))
409   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986612"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a61102

Source/Developer/TraceServices/Private/Model/AllocationsQuery.cpp, строка 420 · function

```
TraceServices::FAllocationsQuery::QueryLiveAllocs::__anon18c9e9a61102(const FAllocationItem& Alloc)
```

Лямбда AST · строки 420–426

```
419 Захват лямбды — [TimeA, TimeB, &OutAllocs]
421 Если ((Alloc.IsSwap() && Alloc.EndTime >= TimeA && Alloc.EndTime <= TimeB) || (!Alloc.IsSwap() && Alloc.StartTime <= TimeB && Alloc.EndTime >= TimeA))
424   Вызывает OutAllocs.Add(&Alloc)
```

<a id="sym-986613"></a>

## TraceServices::FAllocationsQuery::FAllocationsQuery

Source/Developer/TraceServices/Private/Model/AllocationsQuery.h, строка 31 · prototype

```
TraceServices::FAllocationsQuery::FAllocationsQuery(const FAllocationsProvider & InAllocationsProvider,const IAllocationsProvider::FQueryParams & InParams)
```

[Разбор связанной реализации](symbols-0987.md#sym-986591)

<a id="sym-986614"></a>

## TraceServices::FAllocationsQuery::Cancel

Source/Developer/TraceServices/Private/Model/AllocationsQuery.h, строка 33 · prototype

```
void TraceServices::FAllocationsQuery::Cancel()
```

[Разбор связанной реализации](symbols-0987.md#sym-986592)

<a id="sym-986615"></a>

## TraceServices::FAllocationsQuery::Poll

Source/Developer/TraceServices/Private/Model/AllocationsQuery.h, строка 34 · prototype

```
IAllocationsProvider::FQueryStatus TraceServices::FAllocationsQuery::Poll()
```

[Разбор связанной реализации](symbols-0987.md#sym-986593)

<a id="sym-986616"></a>

## TraceServices::FAllocationsQuery::Run

Source/Developer/TraceServices/Private/Model/AllocationsQuery.h, строка 37 · prototype

```
void TraceServices::FAllocationsQuery::Run()
```

[Разбор связанной реализации](symbols-0987.md#sym-986594)

<a id="sym-986617"></a>

## TraceServices::FAllocationsQuery::QueryLiveAllocs

Source/Developer/TraceServices/Private/Model/AllocationsQuery.h, строка 38 · prototype

```
void TraceServices::FAllocationsQuery::QueryLiveAllocs(TArray<const FAllocationItem * > & OutAllocs) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986596)

<a id="sym-986618"></a>

## TraceServices::FBookmarkProvider::FBookmarkProvider

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 18 · function

```
TraceServices::FBookmarkProvider::FBookmarkProvider(IAnalysisSession & InSession)
```

AST · строки 18–21

```
19 Инициализирует — : Session(InSession)
20 Пустое тело функции.
```

<a id="sym-986619"></a>

## TraceServices::FBookmarkProvider::GetSpec

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 23 · function

```
FBookmarkSpec & TraceServices::FBookmarkProvider::GetSpec(uint64 BookmarkPoint)
```

Границы Ctags · строки 23–38

```
25 Вызывает Session.WriteAccessCheck()
27 Объявляет — TSharedPtr<FBookmarkSpec>* Found = SpecMap.Find(BookmarkPoint);
28 Если (Found)
30   Возвращает *Found->Get()
33 Объявляет — TSharedPtr<FBookmarkSpec> Spec = MakeShared<FBookmarkSpec>();
34 Записывает в Spec->File значение TEXT("<unknown>")
35 Записывает в Spec->FormatString значение TEXT("<unknown>")
36 Вызывает SpecMap.Add(BookmarkPoint, Spec)
37 Возвращает *Spec.Get()
```

<a id="sym-986620"></a>

## TraceServices::FBookmarkProvider::UpdateBookmarkSpec

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 40 · function

```
void TraceServices::FBookmarkProvider::UpdateBookmarkSpec(uint64 BookmarkPoint,const TCHAR * FormatString,const TCHAR * File,int32 Line)
```

AST · строки 40–48

```
42 Вызывает Session.WriteAccessCheck()
44 Объявляет — FBookmarkSpec& BookmarkSpec = GetSpec(BookmarkPoint);
45 Записывает в BookmarkSpec.FormatString значение FormatString
46 Записывает в BookmarkSpec.File значение File
47 Записывает в BookmarkSpec.Line значение Line
```

<a id="sym-986621"></a>

## TraceServices::FBookmarkProvider::AppendBookmark

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 50 · function

```
void TraceServices::FBookmarkProvider::AppendBookmark(uint64 BookmarkPoint,double Time,uint32 CallstackId,const uint8 * FormatArgs)
```

AST · строки 50–65

```
52 Вызывает Session.WriteAccessCheck()
54 Объявляет — FBookmarkSpec Spec = GetSpec(BookmarkPoint);
55 Вызывает FFormatArgsHelper::Format(FormatBuffer, FormatBufferSize - 1, TempBuffer, FormatBufferSize - 1, Spec.FormatString, FormatArgs)
56 Объявляет — TSharedRef<FBookmarkInternal> Bookmark = MakeShared<FBookmarkInternal>();
57 Записывает в Bookmark->Time значение Time
58 Записывает в Bookmark->Text значение Session.StoreString(FormatBuffer)
59 Записывает в Bookmark->CallstackId значение CallstackId
60 Вызывает Bookmarks.Add(Bookmark)
62 Вызывает CheckBookmarkForRegion(Bookmark)
64 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-986622"></a>

## TraceServices::FBookmarkProvider::AppendBookmark

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 67 · function

```
void TraceServices::FBookmarkProvider::AppendBookmark(uint64 BookmarkPoint,double Time,uint32 CallstackId,const TCHAR * Text)
```

AST · строки 67–80

```
69 Вызывает Session.WriteAccessCheck()
71 Объявляет — TSharedRef<FBookmarkInternal> Bookmark = MakeShared<FBookmarkInternal>();
72 Записывает в Bookmark->Time значение Time
73 Записывает в Bookmark->Text значение Text
74 Записывает в Bookmark->CallstackId значение CallstackId
75 Вызывает Bookmarks.Add(Bookmark)
77 Вызывает CheckBookmarkForRegion(Bookmark)
79 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-986623"></a>

## TraceServices::FBookmarkProvider::CheckBookmarkForRegion

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 82 · function

```
void TraceServices::FBookmarkProvider::CheckBookmarkForRegion(const TSharedRef<FBookmarkInternal> Bookmark) const
```

AST · строки 82–105

```
84 Объявляет — IEditableRegionProvider* EditableRegionProvider = Session.EditProvider<IEditableRegionProvider>(GetRegionProviderName());
85 Если (!EditableRegionProvider)
87   Завершает вызов без значения
90 Объявляет — const FStringView Text = Bookmark->Text;
92 Если (Text.StartsWith(RegionStartToken))
97   Объявляет — FProviderEditScopeLock _(*EditableRegionProvider);
98   Вызывает EditableRegionProvider->AppendRegionBegin(Text.RightChop(RegionStartToken.Len()).GetData(), Bookmark->Time)
100 Если (Text.StartsWith(RegionEndToken))
102   Объявляет — FProviderEditScopeLock _(*EditableRegionProvider);
103   Вызывает EditableRegionProvider->AppendRegionEnd(Text.RightChop(RegionEndToken.Len()).GetData(), Bookmark->Time)
```

<a id="sym-986624"></a>

## TraceServices::FBookmarkProvider::EnumerateBookmarks

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 107 · function

```
void TraceServices::FBookmarkProvider::EnumerateBookmarks(double IntervalStart,double IntervalEnd,TFunctionRef<void (const FBookmark &)> Callback) const
```

AST · строки 107–142

```
109 Вызывает Session.ReadAccessCheck()
111 Если (IntervalStart > IntervalEnd)
113   Завершает вызов без значения
115 Объявляет — int32 FirstBookmarkIndex = Algo::LowerBoundBy(Bookmarks, IntervalStart, [](const TSharedRef<FBookmarkInternal>& B) { return B->Time; });
119 Объявляет — int32 BookmarkCount = Bookmarks.Num();
120 Если (FirstBookmarkIndex >= BookmarkCount)
122   Завершает вызов без значения
124 Объявляет — int32 LastBookmarkIndex = Algo::UpperBoundBy(Bookmarks, IntervalEnd, [](const TSharedRef<FBookmarkInternal>& B) { return B->Time; });
128 Если (LastBookmarkIndex == 0)
130   Завершает вызов без значения
132 Операция — --LastBookmarkIndex
133 Цикл — for (int32 Index = FirstBookmarkIndex; Index <= LastBookmarkIndex; ++Index)
135   Объявляет — const FBookmarkInternal& InternalBookmark = Bookmarks[Index].Get();
136   Объявляет — FBookmark Bookmark;
137   Записывает в Bookmark.Time значение InternalBookmark.Time
138   Записывает в Bookmark.Text значение InternalBookmark.Text
139   Записывает в Bookmark.CallstackId значение InternalBookmark.CallstackId
140   Вызывает Callback(Bookmark)
```

<a id="sym-986625"></a>

## TraceServices::FBookmarkProvider::EnumerateBookmarks::__anon96b557600102

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 116 · function

```
TraceServices::FBookmarkProvider::EnumerateBookmarks::__anon96b557600102(const TSharedRef<FBookmarkInternal>& B)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — []
117 Возвращает B->Time
```

<a id="sym-986626"></a>

## TraceServices::FBookmarkProvider::EnumerateBookmarks::__anon96b557600202

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 125 · function

```
TraceServices::FBookmarkProvider::EnumerateBookmarks::__anon96b557600202(const TSharedRef<FBookmarkInternal>& B)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — []
126 Возвращает B->Time
```

<a id="sym-986627"></a>

## TraceServices::GetBookmarkProviderName

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 144 · function

```
FName TraceServices::GetBookmarkProviderName()
```

AST · строки 144–148

```
146 Объявляет — static const FName Name("BookmarkProvider");
147 Возвращает Name
```

<a id="sym-986628"></a>

## TraceServices::ReadBookmarkProvider

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 150 · function

```
const IBookmarkProvider & TraceServices::ReadBookmarkProvider(const IAnalysisSession & Session)
```

Границы Ctags · строки 150–153

```
152 Возвращает *Session.ReadProvider<IBookmarkProvider>(GetBookmarkProviderName())
```

<a id="sym-986629"></a>

## TraceServices::EditBookmarkProvider

Source/Developer/TraceServices/Private/Model/Bookmarks.cpp, строка 155 · function

```
IEditableBookmarkProvider & TraceServices::EditBookmarkProvider(IAnalysisSession & Session)
```

Границы Ctags · строки 155–158

```
157 Возвращает *Session.EditProvider<IEditableBookmarkProvider>(GetBookmarkProviderName())
```

<a id="sym-986630"></a>

## TraceServices::FBookmarkProvider::FBookmarkProvider

Source/Developer/TraceServices/Private/Model/BookmarksPrivate.h, строка 33 · prototype

```
TraceServices::FBookmarkProvider::FBookmarkProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986618)

<a id="sym-986631"></a>

## TraceServices::FBookmarkProvider::~FBookmarkProvider

Source/Developer/TraceServices/Private/Model/BookmarksPrivate.h, строка 34 · prototype

```
TraceServices::FBookmarkProvider::~FBookmarkProvider()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-986632"></a>

## TraceServices::FBookmarkProvider::GetSpec

Source/Developer/TraceServices/Private/Model/BookmarksPrivate.h, строка 36 · prototype

```
FBookmarkSpec & TraceServices::FBookmarkProvider::GetSpec(uint64 BookmarkPoint)
```

[Разбор связанной реализации](symbols-0987.md#sym-986619)

<a id="sym-986633"></a>

## TraceServices::FBookmarkProvider::GetBookmarkCount

Source/Developer/TraceServices/Private/Model/BookmarksPrivate.h, строка 37 · function

```
uint64 TraceServices::FBookmarkProvider::GetBookmarkCount() const
```

Возвращает результат Bookmarks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Bookmarks.Num()
```

<a id="sym-986634"></a>

## TraceServices::FBookmarkProvider::EnumerateBookmarks

Source/Developer/TraceServices/Private/Model/BookmarksPrivate.h, строка 38 · prototype

```
void TraceServices::FBookmarkProvider::EnumerateBookmarks(double IntervalStart,double IntervalEnd,TFunctionRef<void (const FBookmark &)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986624)

<a id="sym-986635"></a>

## TraceServices::FBookmarkProvider::UpdateBookmarkSpec

Source/Developer/TraceServices/Private/Model/BookmarksPrivate.h, строка 41 · prototype

```
void TraceServices::FBookmarkProvider::UpdateBookmarkSpec(uint64 BookmarkPoint,const TCHAR * FormatString,const TCHAR * File,int32 Line)
```

[Разбор связанной реализации](symbols-0987.md#sym-986620)

Комментарий исходника

```
implement IEditableBookmarkProvider
```

<a id="sym-986636"></a>

## TraceServices::FBookmarkProvider::AppendBookmark

Source/Developer/TraceServices/Private/Model/BookmarksPrivate.h, строка 42 · prototype

```
void TraceServices::FBookmarkProvider::AppendBookmark(uint64 BookmarkPoint,double Time,uint32 CallstackId,const uint8 * FormatArgs)
```

[Разбор связанной реализации](symbols-0987.md#sym-986621)

<a id="sym-986637"></a>

## TraceServices::FBookmarkProvider::AppendBookmark

Source/Developer/TraceServices/Private/Model/BookmarksPrivate.h, строка 43 · prototype

```
void TraceServices::FBookmarkProvider::AppendBookmark(uint64 BookmarkPoint,double Time,uint32 CallstackId,const TCHAR * Text)
```

[Разбор связанной реализации](symbols-0987.md#sym-986622)

<a id="sym-986638"></a>

## TraceServices::FBookmarkProvider::CheckBookmarkForRegion

Source/Developer/TraceServices/Private/Model/BookmarksPrivate.h, строка 48 · prototype

```
void TraceServices::FBookmarkProvider::CheckBookmarkForRegion(const TSharedRef<FBookmarkInternal> Shared) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986623)

Комментарий исходника

```
check whether a bookmark is actually a region marker from the deprecated/5.1 regions implementation.
will forward to IEditableRegionProvider in this case
```

<a id="sym-986639"></a>

## TraceServices::FCallstacksProvider::FCallstacksProvider

Source/Developer/TraceServices/Private/Model/CallstacksProvider.cpp, строка 35 · function

```
TraceServices::FCallstacksProvider::FCallstacksProvider(IAnalysisSession & InSession)
```

AST · строки 35–43

```
36 Инициализирует — : Session(InSession) , ModuleProvider(nullptr) , Callstacks(InSession.GetLinearAllocator(), CallstacksPerPage) , Frames(InSession.GetLinearAllocator(), FramesPerPage)
42 Объявляет — FCallstack& FirstCallstack = Callstacks.PushBack();
```

<a id="sym-986640"></a>

## TraceServices::FCallstacksProvider::AddCallstack

Source/Developer/TraceServices/Private/Model/CallstacksProvider.cpp, строка 47 · function

```
void TraceServices::FCallstacksProvider::AddCallstack(uint32 InCallstackId,const uint64 * InFrames,uint8 InFrameCount)
```

AST · строки 47–121

```
49 Если (InCallstackId == 0)
51   Завершает вызов без значения
54 Ветка препроцессора — #ifdef TRACE_CALLSTACK_STATS
55   Операция — GCallstackStats.Callstacks++
56   Обновляет GCallstackStats.Frames операцией += с InFrameCount
57   Операция — GCallstackStats.FrameCountHistogram[InFrameCount]++
63 Если (!ModuleProvider)
65   Записывает в ModuleProvider значение Session.EditProvider<IModuleProvider>(GetModuleProviderName())
68 Если (InFrameCount > 0)
71   Объявляет — const uint64 PageHeadroom = Frames.GetPageSize() - (Frames.Num() % Frames.GetPageSize());
72   Если (PageHeadroom < InFrameCount)
74     Объявляет — FRWScopeLock WriteLock(EntriesLock, SLT_Write);
75     Объявляет — uint64 EntriesToAdd = PageHeadroom + 1;
76     Тело цикла — do
76       Вызывает Frames.PushBack()
76     Условие продолжения — (--EntriesToAdd)
80   Цикл — for (uint32 FrameIdx = 0; FrameIdx < InFrameCount; ++FrameIdx)
82     Объявляет — FStackFrame& F = Frames.PushBack();
83     Записывает в F.Addr значение InFrames[FrameIdx]
85     Если (ModuleProvider)
89       Записывает в F.Symbol значение ModuleProvider->GetSymbol(InFrames[FrameIdx])
91     Иначе
93       Записывает в F.Symbol значение &GNeverResolveSymbol
99 Объявляет — FRWScopeLock WriteLock(EntriesLock, SLT_Write);
100 Объявляет — FCallstack* Callstack = nullptr;
101 Если (InCallstackId < Callstacks.Num())
103   Записывает в Callstack значение &Callstacks[InCallstackId]
105 Иначе
107   Цикл с условием — while (InCallstackId >= Callstacks.Num())
109     Записывает в Callstack значение &Callstacks.PushBack()
110     Вызывает Callstack->InitEmpty(Callstacks.Num() - 1)
113 Вызывает check(Callstack)
114 Вызывает check(Callstack->IsEmpty() && Callstack->GetEmptyId() == uint64(InCallstackId))
115 Если (InFrameCount > 0)
117   Вызывает check(InFrameCount <= Frames.Num())
118   Вызывает Callstack->Init(&Frames[Frames.Num() - InFrameCount], InFrameCount)
```

<a id="sym-986641"></a>

## TraceServices::FCallstacksProvider::AddCallstackWithHash

Source/Developer/TraceServices/Private/Model/CallstacksProvider.cpp, строка 125 · function

```
uint32 TraceServices::FCallstacksProvider::AddCallstackWithHash(uint64 InCallstackHash,const uint64 * InFrames,uint8 InFrameCount)
```

AST · строки 125–141

```
127 Если (InCallstackHash == 0)
129   Возвращает 0
132 Объявляет — uint32 CallstackId;
134 Объявляет — FRWScopeLock WriteLock(EntriesLock, SLT_Write);
135 Записывает в CallstackId значение static_cast<uint32>(Callstacks.Num())
136 Вызывает CallstackMap.Add(InCallstackHash, CallstackId)
139 Вызывает AddCallstack(CallstackId, InFrames, InFrameCount)
140 Возвращает CallstackId
```

<a id="sym-986642"></a>

## TraceServices::FCallstacksProvider::GetCallstackIdForHash

Source/Developer/TraceServices/Private/Model/CallstacksProvider.cpp, строка 145 · function

```
uint32 TraceServices::FCallstacksProvider::GetCallstackIdForHash(uint64 InCallstackHash) const
```

AST · строки 145–161

```
147 Если (InCallstackHash == 0)
149   Возвращает 0
151 Объявляет — FRWScopeLock ReadLock(EntriesLock, SLT_ReadOnly);
152 Объявляет — const uint32* CallstackIdPtr = CallstackMap.Find(InCallstackHash);
153 Если (CallstackIdPtr)
155   Возвращает *CallstackIdPtr
157 Иначе
159   Возвращает 0
```

<a id="sym-986643"></a>

## TraceServices::FCallstacksProvider::GetCallstack

Source/Developer/TraceServices/Private/Model/CallstacksProvider.cpp, строка 165 · function

```
const FCallstack * TraceServices::FCallstacksProvider::GetCallstack(uint32 CallstackId) const
```

AST · строки 165–176

```
167 Объявляет — FRWScopeLock ReadLock(EntriesLock, SLT_ReadOnly);
168 Если (CallstackId < Callstacks.Num())
170   Возвращает &Callstacks[CallstackId]
172 Иначе
174   Возвращает &GNotFoundCallstack
```

<a id="sym-986644"></a>

## TraceServices::FCallstacksProvider::GetCallstacks

Source/Developer/TraceServices/Private/Model/CallstacksProvider.cpp, строка 180 · function

```
void TraceServices::FCallstacksProvider::GetCallstacks(const TArrayView<uint32> & CallstackIds,FCallstack const ** OutCallstacks) const
```

AST · строки 180–198

```
182 Объявляет — uint64 OutIdx(0);
183 Вызывает check(OutCallstacks != nullptr)
185 Объявляет — FRWScopeLock ReadLock(EntriesLock, SLT_ReadOnly);
186 Перебор — for (uint64 CallstackId : CallstackIds)
188   Если (CallstackId < Callstacks.Num())
190     Записывает в OutCallstacks[OutIdx] значение &Callstacks[CallstackId]
192   Иначе
194     Записывает в OutCallstacks[OutIdx] значение &GNotFoundCallstack
196   Операция — OutIdx++
```

<a id="sym-986645"></a>

## TraceServices::GetCallstacksProviderName

Source/Developer/TraceServices/Private/Model/CallstacksProvider.cpp, строка 202 · function

```
FName TraceServices::GetCallstacksProviderName()
```

AST · строки 202–206

```
204 Объявляет — static const FName Name("CallstacksProvider");
205 Возвращает Name
```

<a id="sym-986646"></a>

## TraceServices::ReadCallstacksProvider

Source/Developer/TraceServices/Private/Model/CallstacksProvider.cpp, строка 210 · function

```
const ICallstacksProvider * TraceServices::ReadCallstacksProvider(const IAnalysisSession & Session)
```

AST · строки 210–213

```
212 Возвращает Session.ReadProvider<ICallstacksProvider>(GetCallstacksProviderName())
```

<a id="sym-986647"></a>

## TraceServices::FCallstacksProvider::FCallstacksProvider

Source/Developer/TraceServices/Private/Model/CallstacksProvider.h, строка 20 · prototype

```
TraceServices::FCallstacksProvider::FCallstacksProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986639)

<a id="sym-986648"></a>

## TraceServices::FCallstacksProvider::~FCallstacksProvider

Source/Developer/TraceServices/Private/Model/CallstacksProvider.h, строка 21 · prototype

```
TraceServices::FCallstacksProvider::~FCallstacksProvider()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-986649"></a>

## TraceServices::FCallstacksProvider::GetCallstack

Source/Developer/TraceServices/Private/Model/CallstacksProvider.h, строка 23 · prototype

```
const FCallstack * TraceServices::FCallstacksProvider::GetCallstack(uint32 CallstackId) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986643)

<a id="sym-986650"></a>

## TraceServices::FCallstacksProvider::GetCallstacks

Source/Developer/TraceServices/Private/Model/CallstacksProvider.h, строка 24 · prototype

```
void TraceServices::FCallstacksProvider::GetCallstacks(const TArrayView<uint32> & CallstackIds,FCallstack const ** OutCallstacks) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986644)

<a id="sym-986651"></a>

## TraceServices::FCallstacksProvider::AddCallstack

Source/Developer/TraceServices/Private/Model/CallstacksProvider.h, строка 25 · prototype

```
void TraceServices::FCallstacksProvider::AddCallstack(uint32 CallstackId,const uint64 * Frames,uint8 FrameCount)
```

[Разбор связанной реализации](symbols-0987.md#sym-986640)

<a id="sym-986652"></a>

## TraceServices::FCallstacksProvider::AddCallstackWithHash

Source/Developer/TraceServices/Private/Model/CallstacksProvider.h, строка 28 · prototype

```
uint32 TraceServices::FCallstacksProvider::AddCallstackWithHash(uint64 CallstackHash,const uint64 * Frames,uint8 FrameCount)
```

[Разбор связанной реализации](symbols-0987.md#sym-986641)

Комментарий исходника

```
Backward compatibility with legacy memory trace format (5.0-EA).
```

<a id="sym-986653"></a>

## TraceServices::FCallstacksProvider::GetCallstackIdForHash

Source/Developer/TraceServices/Private/Model/CallstacksProvider.h, строка 29 · prototype

```
uint32 TraceServices::FCallstacksProvider::GetCallstackIdForHash(uint64 CallstackHash) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986642)

<a id="sym-986654"></a>

## TraceServices::FChannelProvider::FChannelProvider

Source/Developer/TraceServices/Private/Model/Channel.cpp, строка 11 · function

```
TraceServices::FChannelProvider::FChannelProvider()
```

AST · строки 11–14

```
13 Записывает в TimeStamp значение FDateTime::Now()
```

<a id="sym-986655"></a>

## TraceServices::FChannelProvider::AnnounceChannel

Source/Developer/TraceServices/Private/Model/Channel.cpp, строка 16 · function

```
void TraceServices::FChannelProvider::AnnounceChannel(const TCHAR * InChannelName,uint32 Id,bool bReadOnly)
```

AST · строки 16–28

```
18 Объявляет — FString ChannelName(InChannelName);
20 Если (*InChannelName)
22   Записывает в ChannelName.GetCharArray()[0] значение TChar<TCHAR>::ToUpper(ChannelName.GetCharArray()[0])
25 Вызывает Channels.Add(FChannelEntry{ Id, ChannelName, false, bReadOnly })
27 Записывает в TimeStamp значение FDateTime::Now()
```

<a id="sym-986656"></a>

## TraceServices::FChannelProvider::UpdateChannel

Source/Developer/TraceServices/Private/Model/Channel.cpp, строка 30 · function

```
void TraceServices::FChannelProvider::UpdateChannel(uint32 Id,bool bEnabled)
```

AST · строки 30–44

```
32 Объявляет — const auto FoundEntry = Channels.FindByPredicate( [Id](const FChannelEntry& Entry) { return Entry.Id == Id; });
38 Если (FoundEntry)
40   Записывает в FoundEntry->bIsEnabled значение bEnabled
43 Записывает в TimeStamp значение FDateTime::Now()
```

<a id="sym-986657"></a>

## TraceServices::FChannelProvider::UpdateChannel::__anona493d4100102

Source/Developer/TraceServices/Private/Model/Channel.cpp, строка 34 · function

```
TraceServices::FChannelProvider::UpdateChannel::__anona493d4100102(const FChannelEntry& Entry)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [Id]
35 Возвращает Entry.Id == Id
```

<a id="sym-986658"></a>

## TraceServices::FChannelProvider::GetChannelCount

Source/Developer/TraceServices/Private/Model/Channel.cpp, строка 46 · function

```
uint64 TraceServices::FChannelProvider::GetChannelCount() const
```

Возвращает результат Channels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Channels.Num()
```

<a id="sym-986659"></a>

## TraceServices::FChannelProvider::GetChannels

Source/Developer/TraceServices/Private/Model/Channel.cpp, строка 51 · function

```
const TArray<FChannelEntry> & TraceServices::FChannelProvider::GetChannels() const
```

Границы Ctags · строки 51–54

```
53 Возвращает Channels
```

<a id="sym-986660"></a>

## TraceServices::FChannelProvider::GetTimeStamp

Source/Developer/TraceServices/Private/Model/Channel.cpp, строка 56 · function

```
FDateTime TraceServices::FChannelProvider::GetTimeStamp() const
```

AST · строки 56–59

```
58 Возвращает TimeStamp
```

<a id="sym-986661"></a>

## TraceServices::GetChannelProviderName

Source/Developer/TraceServices/Private/Model/Channel.cpp, строка 61 · function

```
FName TraceServices::GetChannelProviderName()
```

AST · строки 61–65

```
63 Объявляет — static const FName Name("ChannelProvider");
64 Возвращает Name
```

<a id="sym-986662"></a>

## TraceServices::ReadChannelProvider

Source/Developer/TraceServices/Private/Model/Channel.cpp, строка 67 · function

```
const IChannelProvider * TraceServices::ReadChannelProvider(const IAnalysisSession & Session)
```

AST · строки 67–70

```
69 Возвращает Session.ReadProvider<IChannelProvider>(GetChannelProviderName())
```

<a id="sym-986663"></a>

## TraceServices::FChannelProvider::FChannelProvider

Source/Developer/TraceServices/Private/Model/Channel.h, строка 15 · prototype

```
TraceServices::FChannelProvider::FChannelProvider()
```

[Разбор связанной реализации](symbols-0987.md#sym-986654)

<a id="sym-986664"></a>

## TraceServices::FChannelProvider::~FChannelProvider

Source/Developer/TraceServices/Private/Model/Channel.h, строка 16 · prototype

```
TraceServices::FChannelProvider::~FChannelProvider()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-986665"></a>

## TraceServices::FChannelProvider::AnnounceChannel

Source/Developer/TraceServices/Private/Model/Channel.h, строка 18 · prototype

```
void TraceServices::FChannelProvider::AnnounceChannel(const TCHAR * ChannelName,uint32 Id,bool bReadOnly)
```

[Разбор связанной реализации](symbols-0987.md#sym-986655)

<a id="sym-986666"></a>

## TraceServices::FChannelProvider::UpdateChannel

Source/Developer/TraceServices/Private/Model/Channel.h, строка 19 · prototype

```
void TraceServices::FChannelProvider::UpdateChannel(uint32 Id,bool bEnabled)
```

[Разбор связанной реализации](symbols-0987.md#sym-986656)

<a id="sym-986667"></a>

## TraceServices::FChannelProvider::GetChannelCount

Source/Developer/TraceServices/Private/Model/Channel.h, строка 21 · prototype

```
uint64 TraceServices::FChannelProvider::GetChannelCount() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986658)

<a id="sym-986668"></a>

## TraceServices::FChannelProvider::GetChannels

Source/Developer/TraceServices/Private/Model/Channel.h, строка 22 · prototype

```
const TArray<FChannelEntry> & TraceServices::FChannelProvider::GetChannels() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986659)

<a id="sym-986669"></a>

## TraceServices::FChannelProvider::GetTimeStamp

Source/Developer/TraceServices/Private/Model/Channel.h, строка 24 · prototype

```
FDateTime TraceServices::FChannelProvider::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986660)

<a id="sym-986670"></a>

## TraceServices::FContextSwitchesProvider::FContextSwitchesProvider

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 16 · function

```
TraceServices::FContextSwitchesProvider::FContextSwitchesProvider(IAnalysisSession & InSession)
```

AST · строки 16–20

```
17 Инициализирует — : Session(InSession) , NumCpuCores(0)
19 Пустое тело функции.
```

<a id="sym-986671"></a>

## TraceServices::FContextSwitchesProvider::~FContextSwitchesProvider

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 22 · function

```
TraceServices::FContextSwitchesProvider::~FContextSwitchesProvider()
```

AST · строки 22–38

```
24 Перебор — for (const auto& ContextSwitches : Threads)
26   Операция — delete ContextSwitches.Value
28 Вызывает Threads.Reset()
30 Перебор — for (const auto& CpuCoreEvents : CpuCores)
32   Если (CpuCoreEvents)
34     Операция — delete CpuCoreEvents
37 Вызывает CpuCores.Reset()
```

<a id="sym-986672"></a>

## TraceServices::FContextSwitchesProvider::HasData

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 40 · function

```
bool TraceServices::FContextSwitchesProvider::HasData() const
```

AST · строки 40–45

```
42 Вызывает ReadAccessCheck()
44 Возвращает Threads.Num() > 0
```

<a id="sym-986673"></a>

## TraceServices::FContextSwitchesProvider::GetSystemThreadId

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 47 · function

```
bool TraceServices::FContextSwitchesProvider::GetSystemThreadId(uint32 ThreadId,uint32 & OutSystemThreadId) const
```

AST · строки 47–58

```
49 Вызывает ReadAccessCheck()
51 Объявляет — const uint32* SystemThreadIdPtr = TraceToSystemThreadIdMap.Find(ThreadId);
52 Если (SystemThreadIdPtr)
54   Записывает в OutSystemThreadId значение *SystemThreadIdPtr
55   Возвращает true
57 Возвращает false
```

<a id="sym-986674"></a>

## TraceServices::FContextSwitchesProvider::GetThreadId

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 60 · function

```
bool TraceServices::FContextSwitchesProvider::GetThreadId(uint32 SystemThreadId,uint32 & OutThreadId) const
```

AST · строки 60–71

```
62 Вызывает ReadAccessCheck()
64 Объявляет — const uint32* ThreadIdPtr = SystemToTraceThreadIdMap.Find(SystemThreadId);
65 Если (ThreadIdPtr)
67   Записывает в OutThreadId значение *ThreadIdPtr
68   Возвращает true
70 Возвращает false
```

<a id="sym-986675"></a>

## TraceServices::FContextSwitchesProvider::GetSystemThreadId

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 73 · function

```
bool TraceServices::FContextSwitchesProvider::GetSystemThreadId(uint32 CoreNumber,double Time,uint32 & OutSystemThreadId) const
```

AST · строки 73–113

```
75 Вызывает ReadAccessCheck()
77 Если (CoreNumber >= (uint32)CpuCores.Num())
79   Возвращает false
82 Объявляет — const TPagedArray<FCpuCoreEvent>* CpuCoreEvents = CpuCores[CoreNumber];
83 Если (!CpuCoreEvents)
85   Возвращает false
88 Объявляет — uint64 PageIndex = Algo::LowerBoundBy(*CpuCoreEvents, Time, [](const TPagedArrayPage<FCpuCoreEvent>& In) -> double { return GetFirstItem(In)->Start; });
93 Если (PageIndex < GetNum(*CpuCoreEvents))
95   Объявляет — const TPagedArrayPage<FCpuCoreEvent>& Page = GetData(*CpuCoreEvents)[PageIndex];
96   Объявляет — uint64 Index = Algo::LowerBoundBy(Page, Time, [](const FCpuCoreEvent& In) -> double { return In.Start; });
101   Если (Index < GetNum(Page))
103     Объявляет — const FCpuCoreEvent& CpuCoreEvent = GetData(Page)[Index];
104     Если (CpuCoreEvent.Start >= Time && CpuCoreEvent.End < Time)
106       Записывает в OutSystemThreadId значение CpuCoreEvent.SystemThreadId
107       Возвращает true
112 Возвращает false
```

<a id="sym-986676"></a>

## TraceServices::FContextSwitchesProvider::GetSystemThreadId::__anon0c1854060102

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 89 · function

```
double TraceServices::FContextSwitchesProvider::GetSystemThreadId::__anon0c1854060102(const TPagedArrayPage<FCpuCoreEvent>& In)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает GetFirstItem(In)->Start
```

<a id="sym-986677"></a>

## TraceServices::FContextSwitchesProvider::GetSystemThreadId::__anon0c1854060202

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 97 · function

```
double TraceServices::FContextSwitchesProvider::GetSystemThreadId::__anon0c1854060202(const FCpuCoreEvent& In)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — []
98 Возвращает In.Start
```

<a id="sym-986678"></a>

## TraceServices::FContextSwitchesProvider::GetThreadId

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 115 · function

```
bool TraceServices::FContextSwitchesProvider::GetThreadId(uint32 CoreNumber,double Time,uint32 & OutThreadId) const
```

AST · строки 115–126

```
117 Вызывает ReadAccessCheck()
119 Объявляет — uint32 SystemThreadId;
120 Если (GetSystemThreadId(CoreNumber, Time, SystemThreadId))
122   Возвращает GetThreadId(SystemThreadId, OutThreadId)
125 Возвращает false
```

<a id="sym-986679"></a>

## TraceServices::FContextSwitchesProvider::GetCoreNumber

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 128 · function

```
bool TraceServices::FContextSwitchesProvider::GetCoreNumber(uint32 ThreadId,double Time,uint32 & OutCoreNumber) const
```

AST · строки 128–163

```
130 Вызывает ReadAccessCheck()
132 Объявляет — const TPagedArray<FContextSwitch>* ContextSwitches = GetContextSwitches(ThreadId);
133 Если (!ContextSwitches)
135   Возвращает false
138 Объявляет — uint64 PageIndex = Algo::LowerBoundBy(*ContextSwitches, Time, [](const TPagedArrayPage<FContextSwitch>& In) -> double { return GetFirstItem(In)->Start; });
143 Если (PageIndex < GetNum(*ContextSwitches))
145   Объявляет — const TPagedArrayPage<FContextSwitch>& Page = GetData(*ContextSwitches)[PageIndex];
146   Объявляет — uint64 Index = Algo::LowerBoundBy(Page, Time, [](const FContextSwitch& In) -> double { return In.Start; });
151   Если (Index < GetNum(Page))
153     Объявляет — const FContextSwitch& ContextSwitch = GetData(Page)[Index];
154     Если (ContextSwitch.Start >= Time && ContextSwitch.End < Time)
156       Записывает в OutCoreNumber значение ContextSwitch.CoreNumber
157       Возвращает true
162 Возвращает false
```

<a id="sym-986680"></a>

## TraceServices::FContextSwitchesProvider::GetCoreNumber::__anon0c1854060302

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 139 · function

```
double TraceServices::FContextSwitchesProvider::GetCoreNumber::__anon0c1854060302(const TPagedArrayPage<FContextSwitch>& In)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — []
140 Возвращает GetFirstItem(In)->Start
```

<a id="sym-986681"></a>

## TraceServices::FContextSwitchesProvider::GetCoreNumber::__anon0c1854060402

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 147 · function

```
double TraceServices::FContextSwitchesProvider::GetCoreNumber::__anon0c1854060402(const FContextSwitch& In)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает In.Start
```

<a id="sym-986682"></a>

## TraceServices::FContextSwitchesProvider::EnumerateCpuCores

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 165 · function

```
void TraceServices::FContextSwitchesProvider::EnumerateCpuCores(CpuCoreCallback Callback) const
```

AST · строки 165–179

```
167 Вызывает ReadAccessCheck()
169 Объявляет — const uint32 CoreCount = (uint32)CpuCores.Num();
170 Цикл — for (uint32 CoreNumber = 0; CoreNumber < CoreCount; ++CoreNumber)
172   Если (CpuCores[CoreNumber] != nullptr)
174     Объявляет — FCpuCoreInfo CpuCoreInfo;
175     Записывает в CpuCoreInfo.CoreNumber значение CoreNumber
176     Вызывает Callback(CpuCoreInfo)
```

<a id="sym-986683"></a>

## TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEvents

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 181 · function

```
void TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEvents(uint32 CoreNumber,double StartTime,double EndTime,CpuCoreEventCallback Callback) const
```

AST · строки 181–220

```
183 Вызывает ReadAccessCheck()
185 Если (CoreNumber >= (uint32)CpuCores.Num())
187   Завершает вызов без значения
190 Объявляет — const TPagedArray<FCpuCoreEvent>* CpuCoreEvents = CpuCores[CoreNumber];
191 Если (CpuCoreEvents == nullptr)
193   Завершает вызов без значения
196 Объявляет — uint64 PageIndex = Algo::UpperBoundBy(*CpuCoreEvents, StartTime, [](const TPagedArrayPage<FCpuCoreEvent>& Page) { return Page.Items[0].Start; });
201 Если (PageIndex > 0)
203   Операция — --PageIndex
206 Объявляет — auto Iterator = CpuCoreEvents->GetIteratorFromPage(PageIndex);
207 Объявляет — const FCpuCoreEvent* CurrentCpuCoreEvent = Iterator.GetCurrentItem();
208 Цикл с условием — while (CurrentCpuCoreEvent && CurrentCpuCoreEvent->Start < EndTime)
210   Если (CurrentCpuCoreEvent->End > StartTime)
212     Если (Callback(*CurrentCpuCoreEvent) == EContextSwitchEnumerationResult::Stop)
214       Выходит из ближайшего цикла или switch — break;
218   Записывает в CurrentCpuCoreEvent значение Iterator.NextItem()
```

<a id="sym-986684"></a>

## TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEvents::__anon0c1854060502

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 197 · function

```
TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEvents::__anon0c1854060502(const TPagedArrayPage<FCpuCoreEvent>& Page)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — []
198 Возвращает Page.Items[0].Start
```

<a id="sym-986685"></a>

## TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEventsBackwards

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 222 · function

```
void TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEventsBackwards(uint32 CoreNumber,double EndTime,double StartTime,CpuCoreEventCallback Callback) const
```

AST · строки 222–263

```
224 Вызывает ReadAccessCheck()
226 Если (CoreNumber >= (uint32)CpuCores.Num())
228   Завершает вызов без значения
231 Объявляет — const TPagedArray<FCpuCoreEvent>* CpuCoreEvents = CpuCores[CoreNumber];
232 Если (CpuCoreEvents == nullptr)
234   Завершает вызов без значения
237 Объявляет — uint64 PageIndex = Algo::UpperBoundBy(*CpuCoreEvents, EndTime, [](const TPagedArrayPage<FCpuCoreEvent>& Page) { return Page.Items[0].Start; });
242 Если (PageIndex == 0)
244   Завершает вызов без значения
247 Объявляет — auto Iterator = PageIndex < CpuCoreEvents->NumPages() ? CpuCoreEvents->GetIteratorFromPage(PageIndex) : CpuCoreEvents->GetIteratorFromItem(CpuCoreEvents->Num() - 1);
250 Объявляет — const FCpuCoreEvent* CurrentCpuCoreEvent = Iterator.GetCurrentItem();
251 Цикл с условием — while (CurrentCpuCoreEvent && CurrentCpuCoreEvent->End > StartTime)
253   Если (CurrentCpuCoreEvent->Start < EndTime)
255     Если (Callback(*CurrentCpuCoreEvent) == EContextSwitchEnumerationResult::Stop)
257       Выходит из ближайшего цикла или switch — break;
261   Записывает в CurrentCpuCoreEvent значение Iterator.PrevItem()
```

<a id="sym-986686"></a>

## TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEventsBackwards::__anon0c1854060602

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 238 · function

```
TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEventsBackwards::__anon0c1854060602(const TPagedArrayPage<FCpuCoreEvent>& Page)
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — []
239 Возвращает Page.Items[0].Start
```

<a id="sym-986687"></a>

## TraceServices::FContextSwitchesProvider::GetContextSwitches

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 265 · function

```
const TPagedArray<FContextSwitch> * TraceServices::FContextSwitchesProvider::GetContextSwitches(uint32 ThreadId) const
```

AST · строки 265–276

```
267 Вызывает ReadAccessCheck()
269 Если (TraceToSystemThreadIdMap.Contains(ThreadId))
271   Объявляет — auto ContextSwitches = Threads.Find(TraceToSystemThreadIdMap[ThreadId]);
272   Возвращает ContextSwitches ? *ContextSwitches : nullptr
275 Возвращает nullptr
```

<a id="sym-986688"></a>

## TraceServices::FContextSwitchesProvider::EnumerateContextSwitches

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 278 · function

```
void TraceServices::FContextSwitchesProvider::EnumerateContextSwitches(uint32 ThreadId,double StartTime,double EndTime,ContextSwitchCallback Callback) const
```

AST · строки 278–312

```
280 Вызывает ReadAccessCheck()
282 Объявляет — const TPagedArray<FContextSwitch>* ContextSwitches = GetContextSwitches(ThreadId);
283 Если (ContextSwitches == nullptr)
285   Завершает вызов без значения
288 Объявляет — uint64 PageIndex = Algo::UpperBoundBy(*ContextSwitches, StartTime, [](const TPagedArrayPage<FContextSwitch>& Page) { return Page.Items[0].Start; });
293 Если (PageIndex > 0)
295   Операция — --PageIndex
298 Объявляет — auto Iterator = ContextSwitches->GetIteratorFromPage(PageIndex);
299 Объявляет — const FContextSwitch* CurrentContextSwitch = Iterator.NextItem();
300 Цикл с условием — while (CurrentContextSwitch && CurrentContextSwitch->Start < EndTime)
302   Если (CurrentContextSwitch->End > StartTime)
304     Если (Callback(*CurrentContextSwitch) == EContextSwitchEnumerationResult::Stop)
306       Выходит из ближайшего цикла или switch — break;
310   Записывает в CurrentContextSwitch значение Iterator.NextItem()
```

<a id="sym-986689"></a>

## TraceServices::FContextSwitchesProvider::EnumerateContextSwitches::__anon0c1854060702

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 289 · function

```
TraceServices::FContextSwitchesProvider::EnumerateContextSwitches::__anon0c1854060702(const TPagedArrayPage<FContextSwitch>& Page)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — []
290 Возвращает Page.Items[0].Start
```

<a id="sym-986690"></a>

## TraceServices::FContextSwitchesProvider::AddTimingEvent

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 314 · function

```
void TraceServices::FContextSwitchesProvider::AddTimingEvent(uint32 SystemThreadId,double Start,double End,uint32 CoreNumber)
```

AST · строки 314–363

```
316 Вызывает EditAccessCheck()
321 Объявляет — TPagedArray<FContextSwitch>** ContextSwitches = Threads.Find(SystemThreadId);
322 Если (!ContextSwitches)
324   Записывает в ContextSwitches значение &Threads.Add(SystemThreadId, new TPagedArray<FContextSwitch>(Session.GetLinearAllocator(), 4096))
327 Объявляет — FContextSwitch& ContextSwitch = (*ContextSwitches)->PushBack();
328 Записывает в ContextSwitch.Start значение Start
329 Записывает в ContextSwitch.End значение End
330 Записывает в ContextSwitch.CoreNumber значение CoreNumber
335 Если (CoreNumber >= (uint32)CpuCores.Num())
337   Вызывает CpuCores.AddDefaulted(CoreNumber - CpuCores.Num() + 1)
339 Объявляет — TPagedArray<FCpuCoreEvent>* CpuCoreEvents = CpuCores[CoreNumber];
340 Если (!CpuCoreEvents)
342   Записывает в CpuCoreEvents значение new TPagedArray<FCpuCoreEvent>(Session.GetLinearAllocator(), 4096)
343   Операция — ++NumCpuCores
344   Записывает в CpuCores[CoreNumber] значение CpuCoreEvents
347 Ветка препроцессора — #if 0 // for debugging
348   Объявляет — auto Page = CpuCoreEvents->GetLastPage();
349   Если (Page)
351     Объявляет — const FCpuCoreEvent* LastCpuCoreEvent = TraceServices::GetLastItem(*Page);
352     Если (LastCpuCoreEvent)
354       Вызывает check(LastCpuCoreEvent->End <= Start)
359 Объявляет — FCpuCoreEvent& CpuCoreEvent = CpuCoreEvents->PushBack();
360 Записывает в CpuCoreEvent.Start значение Start
361 Записывает в CpuCoreEvent.End значение End
362 Записывает в CpuCoreEvent.SystemThreadId значение SystemThreadId
```

<a id="sym-986691"></a>

## TraceServices::FContextSwitchesProvider::AddThreadInfo

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 365 · function

```
void TraceServices::FContextSwitchesProvider::AddThreadInfo(uint32 ThreadId,uint32 SystemThreadId)
```

AST · строки 365–391

```
367 Вызывает EditAccessCheck()
369 Если (SystemThreadId == 0)
372   Завершает вызов без значения
375 Объявляет — uint32* OldSystemThreadIdPtr = TraceToSystemThreadIdMap.Find(ThreadId);
376 Если (OldSystemThreadIdPtr)
378   Объявляет — uint32 OldSystemThreadId = *OldSystemThreadIdPtr;
379   Если (ThreadId == 2 /*GameThread*/ && OldSystemThreadId != SystemThreadId)
383     Вызывает SystemToTraceThreadIdMap.Add(SystemThreadId, ThreadId)
384     Завершает вызов без значения
386   Вызывает ensure(OldSystemThreadId == SystemThreadId)
389 Вызывает TraceToSystemThreadIdMap.Add(ThreadId, SystemThreadId)
390 Вызывает SystemToTraceThreadIdMap.Add(SystemThreadId, ThreadId)
```

<a id="sym-986692"></a>

## TraceServices::FContextSwitchesProvider::AddThreadName

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 393 · function

```
void TraceServices::FContextSwitchesProvider::AddThreadName(uint32 SystemThreadId,uint32 SystemProcessId,FStringView Name)
```

AST · строки 393–396

```
394 Пустое тело функции.
```

<a id="sym-986693"></a>

## TraceServices::GetContextSwitchesProviderName

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 398 · function

```
FName TraceServices::GetContextSwitchesProviderName()
```

AST · строки 398–402

```
400 Объявляет — static const FName Name("ContextSwitchesProvider");
401 Возвращает Name
```

<a id="sym-986694"></a>

## TraceServices::ReadContextSwitchesProvider

Source/Developer/TraceServices/Private/Model/ContextSwitches.cpp, строка 404 · function

```
const IContextSwitchesProvider * TraceServices::ReadContextSwitchesProvider(const IAnalysisSession & Session)
```

AST · строки 404–407

```
406 Возвращает Session.ReadProvider<IContextSwitchesProvider>(GetContextSwitchesProviderName())
```

<a id="sym-986695"></a>

## TraceServices::FContextSwitchesProvider::FContextSwitchesProvider

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 24 · prototype

```
TraceServices::FContextSwitchesProvider::FContextSwitchesProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986670)

<a id="sym-986696"></a>

## TraceServices::FContextSwitchesProvider::~FContextSwitchesProvider

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 25 · prototype

```
TraceServices::FContextSwitchesProvider::~FContextSwitchesProvider()
```

[Разбор связанной реализации](symbols-0987.md#sym-986671)

<a id="sym-986697"></a>

## TraceServices::FContextSwitchesProvider::BeginRead

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 30 · function

```
void TraceServices::FContextSwitchesProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GContextSwitchesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает Lock.BeginRead(GContextSwitchesProviderLockState)
```

<a id="sym-986698"></a>

## TraceServices::FContextSwitchesProvider::EndRead

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 31 · function

```
void TraceServices::FContextSwitchesProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GContextSwitchesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает Lock.EndRead(GContextSwitchesProviderLockState)
```

<a id="sym-986699"></a>

## TraceServices::FContextSwitchesProvider::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 32 · function

```
void TraceServices::FContextSwitchesProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GContextSwitchesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает Lock.ReadAccessCheck(GContextSwitchesProviderLockState)
```

<a id="sym-986700"></a>

## TraceServices::FContextSwitchesProvider::HasData

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 34 · prototype

```
bool TraceServices::FContextSwitchesProvider::HasData() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986672)

<a id="sym-986701"></a>

## TraceServices::FContextSwitchesProvider::GetSystemThreadId

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 35 · prototype

```
bool TraceServices::FContextSwitchesProvider::GetSystemThreadId(uint32 ThreadId,uint32 & OutSystemThreadId) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986673)

<a id="sym-986702"></a>

## TraceServices::FContextSwitchesProvider::GetThreadId

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 36 · prototype

```
bool TraceServices::FContextSwitchesProvider::GetThreadId(uint32 SystemThreadId,uint32 & OutThreadId) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986674)

<a id="sym-986703"></a>

## TraceServices::FContextSwitchesProvider::GetSystemThreadId

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 37 · prototype

```
bool TraceServices::FContextSwitchesProvider::GetSystemThreadId(uint32 CoreNumber,double Time,uint32 & OutSystemThreadId) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986675)

<a id="sym-986704"></a>

## TraceServices::FContextSwitchesProvider::GetThreadId

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 38 · prototype

```
bool TraceServices::FContextSwitchesProvider::GetThreadId(uint32 CoreNumber,double Time,uint32 & OutThreadId) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986678)

<a id="sym-986705"></a>

## TraceServices::FContextSwitchesProvider::GetCoreNumber

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 39 · prototype

```
bool TraceServices::FContextSwitchesProvider::GetCoreNumber(uint32 ThreadId,double Time,uint32 & OutCoreNumber) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986679)

<a id="sym-986706"></a>

## TraceServices::FContextSwitchesProvider::GetThreadsSerial

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 40 · function

```
uint64 TraceServices::FContextSwitchesProvider::GetThreadsSerial() const
```

AST · строки 40–40

```
40 Вызывает ReadAccessCheck()
40 Возвращает uint64(Threads.Num())
```

<a id="sym-986707"></a>

## TraceServices::FContextSwitchesProvider::GetCpuCoresSerial

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 41 · function

```
uint64 TraceServices::FContextSwitchesProvider::GetCpuCoresSerial() const
```

AST · строки 41–41

```
41 Вызывает ReadAccessCheck()
41 Возвращает uint64(NumCpuCores)
```

<a id="sym-986708"></a>

## TraceServices::FContextSwitchesProvider::EnumerateCpuCores

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 42 · prototype

```
void TraceServices::FContextSwitchesProvider::EnumerateCpuCores(CpuCoreCallback Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986682)

<a id="sym-986709"></a>

## TraceServices::FContextSwitchesProvider::EnumerateContextSwitches

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 43 · prototype

```
void TraceServices::FContextSwitchesProvider::EnumerateContextSwitches(uint32 ThreadId,double StartTime,double EndTime,ContextSwitchCallback Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986688)

<a id="sym-986710"></a>

## TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEvents

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 44 · prototype

```
void TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEvents(uint32 CoreNumber,double StartTime,double EndTime,CpuCoreEventCallback Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986683)

<a id="sym-986711"></a>

## TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEventsBackwards

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 45 · prototype

```
void TraceServices::FContextSwitchesProvider::EnumerateCpuCoreEventsBackwards(uint32 CoreNumber,double EndTime,double StartTime,CpuCoreEventCallback Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986685)

<a id="sym-986712"></a>

## TraceServices::FContextSwitchesProvider::BeginEdit

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 50 · function

```
void TraceServices::FContextSwitchesProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GContextSwitchesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает Lock.BeginWrite(GContextSwitchesProviderLockState)
```

<a id="sym-986713"></a>

## TraceServices::FContextSwitchesProvider::EndEdit

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 51 · function

```
void TraceServices::FContextSwitchesProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GContextSwitchesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает Lock.EndWrite(GContextSwitchesProviderLockState)
```

<a id="sym-986714"></a>

## TraceServices::FContextSwitchesProvider::EditAccessCheck

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 52 · function

```
void TraceServices::FContextSwitchesProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GContextSwitchesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает Lock.WriteAccessCheck(GContextSwitchesProviderLockState)
```

<a id="sym-986715"></a>

## TraceServices::FContextSwitchesProvider::AddTimingEvent

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 54 · prototype

```
void TraceServices::FContextSwitchesProvider::AddTimingEvent(uint32 SystemThreadId,double StartTime,double EndTime,uint32 CoreNumber)
```

[Разбор связанной реализации](symbols-0987.md#sym-986690)

<a id="sym-986716"></a>

## TraceServices::FContextSwitchesProvider::AddThreadInfo

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 55 · prototype

```
void TraceServices::FContextSwitchesProvider::AddThreadInfo(uint32 ThreadId,uint32 SystemThreadId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986691)

<a id="sym-986717"></a>

## TraceServices::FContextSwitchesProvider::AddThreadName

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 56 · prototype

```
void TraceServices::FContextSwitchesProvider::AddThreadName(uint32 SystemThreadId,uint32 SystemProcessId,FStringView Name)
```

[Разбор связанной реализации](symbols-0987.md#sym-986692)

<a id="sym-986718"></a>

## TraceServices::FContextSwitchesProvider::GetNumCpuCoresWithEvents

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 61 · function

```
uint32 TraceServices::FContextSwitchesProvider::GetNumCpuCoresWithEvents() const
```

AST · строки 61–61

```
61 Возвращает NumCpuCores
```

<a id="sym-986719"></a>

## TraceServices::FContextSwitchesProvider::GetExclusiveMaxCpuCoreNumber

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 62 · function

```
uint32 TraceServices::FContextSwitchesProvider::GetExclusiveMaxCpuCoreNumber() const
```

Возвращает результат CpuCores.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает CpuCores.Num()
```

<a id="sym-986720"></a>

## TraceServices::FContextSwitchesProvider::GetContextSwitches

Source/Developer/TraceServices/Private/Model/ContextSwitchesPrivate.h, строка 63 · prototype

```
const TPagedArray<FContextSwitch> * TraceServices::FContextSwitchesProvider::GetContextSwitches(uint32 ThreadId) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986687)

<a id="sym-986721"></a>

## TraceServices::FPackageData::FPackageData

Source/Developer/TraceServices/Private/Model/CookProfilerProvider.cpp, строка 15 · function

```
TraceServices::FPackageData::FPackageData(uint64 InId)
```

AST · строки 15–20

```
16 Инициализирует — : Id(InId) , Name(GUnknownPackage) , AssetClass(GUnknownClass)
19 Пустое тело функции.
```

<a id="sym-986722"></a>

## TraceServices::FCookProfilerProvider::FCookProfilerProvider

Source/Developer/TraceServices/Private/Model/CookProfilerProvider.cpp, строка 22 · function

```
TraceServices::FCookProfilerProvider::FCookProfilerProvider(IAnalysisSession & InSession)
```

AST · строки 22–25

```
23 Инициализирует — : Session(InSession)
24 Пустое тело функции.
```

<a id="sym-986723"></a>

## TraceServices::FCookProfilerProvider::EnumeratePackages

Source/Developer/TraceServices/Private/Model/CookProfilerProvider.cpp, строка 27 · function

```
void TraceServices::FCookProfilerProvider::EnumeratePackages(double StartTime,double EndTime,EnumeratePackagesCallback Callback) const
```

AST · строки 27–38

```
29 Вызывает ReadAccessCheck()
31 Перебор — for (const FPackageData& Package : Packages)
33   Если (Callback(Package) == false)
35     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-986724"></a>

## TraceServices::FCookProfilerProvider::GetNumPackages

Source/Developer/TraceServices/Private/Model/CookProfilerProvider.cpp, строка 40 · function

```
uint32 TraceServices::FCookProfilerProvider::GetNumPackages() const
```

AST · строки 40–45

```
42 Вызывает ReadAccessCheck()
44 Возвращает (uint32) Packages.Num()
```

<a id="sym-986725"></a>

## TraceServices::FCookProfilerProvider::EditPackage

Source/Developer/TraceServices/Private/Model/CookProfilerProvider.cpp, строка 47 · function

```
FPackageData * TraceServices::FCookProfilerProvider::EditPackage(uint64 Id)
```

AST · строки 47–55

```
49 Вызывает EditAccessCheck()
51 Объявляет — uint32 Index = FindOrAddPackage(Id);
53 Объявляет — FPackageData& Package = Packages[Index];
54 Возвращает &Package
```

<a id="sym-986726"></a>

## TraceServices::FCookProfilerProvider::FindOrAddPackage

Source/Developer/TraceServices/Private/Model/CookProfilerProvider.cpp, строка 57 · function

```
uint32 TraceServices::FCookProfilerProvider::FindOrAddPackage(uint64 Id)
```

AST · строки 57–72

```
59 Вызывает EditAccessCheck()
61 Объявляет — uint32* Index = PackageIdToIndexMap.Find(Id);
62 Если (Index != nullptr)
64   Возвращает *Index
66 Иначе
68   Вызывает PackageIdToIndexMap.Add(Id, static_cast<uint32>(Packages.Num()))
69   Вызывает Packages.Emplace(Id)
70   Возвращает static_cast<uint32>(Packages.Num() - 1)
```

<a id="sym-986727"></a>

## TraceServices::FCookProfilerProvider::FindOrAddScopeEntries

Source/Developer/TraceServices/Private/Model/CookProfilerProvider.cpp, строка 74 · function

```
TPagedArray<FPackageScope> & TraceServices::FCookProfilerProvider::FindOrAddScopeEntries(uint32 ThreadId)
```

Границы Ctags · строки 74–85

```
76 Вызывает EditAccessCheck()
78 Объявляет — TPagedArray<FPackageScope>** ThreadScopeEntriesPtr = ScopeEntries.Find(ThreadId);
79 Если (ThreadScopeEntriesPtr == nullptr)
81   Возвращает *(ScopeEntries.Add(ThreadId, new TPagedArray<FPackageScope>(Session.GetLinearAllocator(), 4096)))
84 Возвращает **ThreadScopeEntriesPtr
```

<a id="sym-986728"></a>

## TraceServices::FCookProfilerProvider::AddScopeEntry

Source/Developer/TraceServices/Private/Model/CookProfilerProvider.cpp, строка 87 · function

```
void TraceServices::FCookProfilerProvider::AddScopeEntry(uint32 ThreadId,uint64 InPackageId,double Timestamp,EPackageEventStatType InType,bool InIsEnterScope)
```

AST · строки 87–93

```
89 Вызывает EditAccessCheck()
91 Объявляет — TPagedArray<FPackageScope>& Entries = FindOrAddScopeEntries(ThreadId);
92 Вызывает Entries.EmplaceBack(InPackageId, Timestamp, InType, InIsEnterScope)
```

<a id="sym-986729"></a>

## TraceServices::FCookProfilerProvider::CreateAggregation

Source/Developer/TraceServices/Private/Model/CookProfilerProvider.cpp, строка 95 · function

```
void TraceServices::FCookProfilerProvider::CreateAggregation(TArray64<FPackageData> & OutPackages) const
```

AST · строки 95–186

```
97 Операция — struct PackageStackEntry { double StartTime; EPackageEventStatType Type; uint64 InPackageId; double ExclTime = 0.0f; }
105 Объявляет — constexpr int MaxStackSize = 128;
106 Объявляет — PackageStackEntry Stack[128];
107 Объявляет — int32 Depth = 0;
108 Объявляет — double LastTime = 0;
110 Записывает в OutPackages значение Packages
112 Перебор — for (auto& Entry : ScopeEntries)
114   Объявляет — TPagedArray<FPackageScope>& Entries = *Entry.Value;
115   Цикл — for (auto Iterator = Entries.begin(); Iterator != Entries.end(); ++Iterator)
117     Объявляет — const FPackageScope& CurrentScope = *Iterator.GetCurrentItem();
118     Если (CurrentScope.bIsEnterScope)
121       Записывает в Stack[Depth] значение PackageStackEntry()
122       Записывает в Stack[Depth].InPackageId значение CurrentScope.PackageId
123       Записывает в Stack[Depth].Type значение CurrentScope.Type
124       Записывает в Stack[Depth].StartTime значение CurrentScope.Timestamp
126       Если (Depth > 0)
128         Обновляет Stack[Depth - 1].ExclTime операцией += с CurrentScope.Timestamp - LastTime
131       Вызывает verify(++Depth < MaxStackSize)
133     Иначе
135       Вызывает verify(--Depth >= 0)
136       Вызывает check(Stack[Depth].InPackageId == CurrentScope.PackageId)
137       Вызывает check(Stack[Depth].Type == CurrentScope.Type)
139       Обновляет Stack[Depth].ExclTime операцией += с CurrentScope.Timestamp - LastTime
140       Объявляет — double InclTime = CurrentScope.Timestamp - Stack[Depth].StartTime;
142       Объявляет — uint32 PackageIndex;
143       Объявляет — const uint32* Index = PackageIdToIndexMap.Find(Stack[Depth].InPackageId);
144       Если (Index != nullptr)
146         Записывает в PackageIndex значение *Index
148       Иначе
150         Переходит к следующей итерации — continue;
152       Объявляет — FPackageData& Package = OutPackages[PackageIndex];
154       Выбор ветви — switch (Stack[Depth].Type)
156         Ветка EPackageEventStatType::LoadPackage
158           Обновляет Package.LoadTimeIncl операцией += с InclTime
159           Обновляет Package.LoadTimeExcl операцией += с Stack[Depth].ExclTime
160           Выходит из ближайшего цикла или switch — break;
162         Ветка EPackageEventStatType::SavePackage
164           Обновляет Package.SaveTimeIncl операцией += с InclTime
165           Обновляет Package.SaveTimeExcl операцией += с Stack[Depth].ExclTime
166           Выходит из ближайшего цикла или switch — break;
168         Ветка EPackageEventStatType::BeginCacheForCookedPlatformData
170           Обновляет Package.BeginCacheForCookedPlatformDataIncl операцией += с InclTime
171           Обновляет Package.BeginCacheForCookedPlatformDataExcl операцией += с Stack[Depth].ExclTime
172           Выходит из ближайшего цикла или switch — break;
174         Ветка EPackageEventStatType::IsCachedCookedPlatformDataLoaded
176           Обновляет Package.IsCachedCookedPlatformDataLoadedIncl операцией += с InclTime
177           Обновляет Package.IsCachedCookedPlatformDataLoadedExcl операцией += с Stack[Depth].ExclTime
178           Выходит из ближайшего цикла или switch — break;
183     Записывает в LastTime значение CurrentScope.Timestamp
```

<a id="sym-986730"></a>

## TraceServices::FPackageScope::FPackageScope

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 18 · function

```
TraceServices::FPackageScope::FPackageScope()
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-986731"></a>

## TraceServices::FPackageScope::FPackageScope

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 21 · function

```
TraceServices::FPackageScope::FPackageScope(uint64 InPackageId,double InTimestamp,EPackageEventStatType InType,bool InIsEnterScope)
```

AST · строки 21–26

```
22 Инициализирует — : PackageId(InPackageId) , Timestamp(InTimestamp) , Type(InType) , bIsEnterScope(InIsEnterScope)
26 Пустое тело функции.
```

<a id="sym-986732"></a>

## TraceServices::FCookProfilerProvider::FCookProfilerProvider

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 39 · prototype

```
TraceServices::FCookProfilerProvider::FCookProfilerProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986722)

<a id="sym-986733"></a>

## TraceServices::FCookProfilerProvider::~FCookProfilerProvider

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 40 · prototype

```
TraceServices::FCookProfilerProvider::~FCookProfilerProvider()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-986734"></a>

## TraceServices::FCookProfilerProvider::BeginRead

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 45 · function

```
void TraceServices::FCookProfilerProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GCookProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает Lock.BeginRead(GCookProviderLockState)
```

<a id="sym-986735"></a>

## TraceServices::FCookProfilerProvider::EndRead

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 46 · function

```
void TraceServices::FCookProfilerProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GCookProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает Lock.EndRead(GCookProviderLockState)
```

<a id="sym-986736"></a>

## TraceServices::FCookProfilerProvider::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 47 · function

```
void TraceServices::FCookProfilerProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GCookProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает Lock.ReadAccessCheck(GCookProviderLockState)
```

<a id="sym-986737"></a>

## TraceServices::FCookProfilerProvider::GetNumPackages

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 49 · prototype

```
uint32 TraceServices::FCookProfilerProvider::GetNumPackages() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986724)

<a id="sym-986738"></a>

## TraceServices::FCookProfilerProvider::EnumeratePackages

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 50 · prototype

```
void TraceServices::FCookProfilerProvider::EnumeratePackages(double StartTime,double EndTime,EnumeratePackagesCallback Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986723)

<a id="sym-986739"></a>

## TraceServices::FCookProfilerProvider::CreateAggregation

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 51 · prototype

```
void TraceServices::FCookProfilerProvider::CreateAggregation(TArray64<FPackageData> & OutPackages) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986729)

<a id="sym-986740"></a>

## TraceServices::FCookProfilerProvider::BeginEdit

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 56 · function

```
void TraceServices::FCookProfilerProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GCookProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает Lock.BeginWrite(GCookProviderLockState)
```

<a id="sym-986741"></a>

## TraceServices::FCookProfilerProvider::EndEdit

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 57 · function

```
void TraceServices::FCookProfilerProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GCookProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает Lock.EndWrite(GCookProviderLockState)
```

<a id="sym-986742"></a>

## TraceServices::FCookProfilerProvider::EditAccessCheck

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 58 · function

```
void TraceServices::FCookProfilerProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GCookProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает Lock.WriteAccessCheck(GCookProviderLockState)
```

<a id="sym-986743"></a>

## TraceServices::FCookProfilerProvider::EditPackage

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 60 · prototype

```
FPackageData * TraceServices::FCookProfilerProvider::EditPackage(uint64 Id)
```

[Разбор связанной реализации](symbols-0987.md#sym-986725)

<a id="sym-986744"></a>

## TraceServices::FCookProfilerProvider::AddScopeEntry

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 62 · prototype

```
void TraceServices::FCookProfilerProvider::AddScopeEntry(uint32 ThreadId,uint64 InPackageId,double Timestamp,EPackageEventStatType InType,bool InIsEnterScope)
```

[Разбор связанной реализации](symbols-0987.md#sym-986728)

<a id="sym-986745"></a>

## TraceServices::FCookProfilerProvider::FindOrAddPackage

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 67 · prototype

```
uint32 TraceServices::FCookProfilerProvider::FindOrAddPackage(uint64 Id)
```

[Разбор связанной реализации](symbols-0987.md#sym-986726)

<a id="sym-986746"></a>

## TraceServices::FCookProfilerProvider::FindOrAddScopeEntries

Source/Developer/TraceServices/Private/Model/CookProfilerProviderPrivate.h, строка 68 · prototype

```
TPagedArray<FPackageScope> & TraceServices::FCookProfilerProvider::FindOrAddScopeEntries(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986727)

<a id="sym-986747"></a>

## TraceServices::FCounter::FCounter

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 11 · function

```
TraceServices::FCounter::FCounter(ILinearAllocator & Allocator,const TArray64<double> & InFrameStartTimes)
```

AST · строки 11–16

```
12 Инициализирует — : FrameStartTimes(InFrameStartTimes) , IntCounterData(Allocator) , DoubleCounterData(Allocator)
15 Пустое тело функции.
```

<a id="sym-986748"></a>

## TraceServices::FCounter::SetIsFloatingPoint

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 18 · function

```
void TraceServices::FCounter::SetIsFloatingPoint(bool bInIsFloatingPoint)
```

Выполняет присваивание bIsFloatingPoint из bInIsFloatingPoint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в bIsFloatingPoint значение bInIsFloatingPoint
```

<a id="sym-986749"></a>

## TraceServices::FCounter::SetIsResetEveryFrame

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 23 · function

```
void TraceServices::FCounter::SetIsResetEveryFrame(bool bInIsResetEveryFrame)
```

Выполняет присваивание bIsResetEveryFrame из bInIsResetEveryFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в bIsResetEveryFrame значение bInIsResetEveryFrame
```

<a id="sym-986750"></a>

## TraceServices::EnumerateCounterValuesInternal

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 29 · function

```
void TraceServices::EnumerateCounterValuesInternal(const TCounterData<CounterType> & CounterData,const TArray64<double> & FrameStartTimes,bool bResetEveryFrame,double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,EnumerationType)> Callback)
```

AST · строки 29–71

```
31 Если (!CounterData.Num())
33   Завершает вызов без значения
36 Объявляет — TArray64<double> NoFrameStartTimes;
37 Объявляет — auto CounterIterator = bResetEveryFrame ? CounterData.GetIterator(FrameStartTimes) : CounterData.GetIterator(NoFrameStartTimes);
38 Объявляет — bool bFirstValue = true;
39 Объявляет — bool bFirstEnumeratedValue = true;
40 Объявляет — double LastTime = 0.0;
41 Объявляет — CounterType LastValue = CounterType();
42 Цикл с условием — while (CounterIterator)
44   Объявляет — const double Time = CounterIterator.GetCurrentTime();
45   Объявляет — const CounterType CurrentValue = CounterIterator.GetCurrentValue();
46   Если (Time >= IntervalStart)
48     Если (bFirstEnumeratedValue)
50       Если (!bFirstValue && bIncludeExternalBounds)
52         Вызывает Callback(LastTime, static_cast<EnumerationType>(LastValue))
54       Записывает в bFirstEnumeratedValue значение false
56     Если (Time > IntervalEnd)
58       Если (bIncludeExternalBounds)
60         Вызывает Callback(Time, static_cast<EnumerationType>(CurrentValue))
62       Выходит из ближайшего цикла или switch — break;
64     Вызывает Callback(Time, static_cast<EnumerationType>(CurrentValue))
66   Записывает в LastTime значение Time
67   Записывает в LastValue значение CurrentValue
68   Записывает в bFirstValue значение false
69   Операция — ++CounterIterator
```

<a id="sym-986751"></a>

## TraceServices::FCounter::EnumerateValues

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 73 · function

```
void TraceServices::FCounter::EnumerateValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,int64)> Callback) const
```

AST · строки 73–83

```
75 Если (bIsFloatingPoint)
77   Вызывает EnumerateCounterValuesInternal<double, int64>(DoubleCounterData, FrameStartTimes, bIsResetEveryFrame, IntervalStart, IntervalEnd, bIncludeExternalBounds, Callback)
79 Иначе
81   Вызывает EnumerateCounterValuesInternal<int64, int64>(IntCounterData, FrameStartTimes, bIsResetEveryFrame, IntervalStart, IntervalEnd, bIncludeExternalBounds, Callback)
```

<a id="sym-986752"></a>

## TraceServices::FCounter::EnumerateFloatValues

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 85 · function

```
void TraceServices::FCounter::EnumerateFloatValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,double)> Callback) const
```

AST · строки 85–95

```
87 Если (bIsFloatingPoint)
89   Вызывает EnumerateCounterValuesInternal<double, double>(DoubleCounterData, FrameStartTimes, bIsResetEveryFrame, IntervalStart, IntervalEnd, bIncludeExternalBounds, Callback)
91 Иначе
93   Вызывает EnumerateCounterValuesInternal<int64, double>(IntCounterData, FrameStartTimes, bIsResetEveryFrame, IntervalStart, IntervalEnd, bIncludeExternalBounds, Callback)
```

<a id="sym-986753"></a>

## TraceServices::EnumerateCounterOpsInternal

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 98 · function

```
void TraceServices::EnumerateCounterOpsInternal(const TCounterData<CounterType> & CounterData,const TArray64<double> & FrameStartTimes,bool bResetEveryFrame,double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,EnumerationType)> Callback)
```

AST · строки 98–143

```
100 Если (!CounterData.Num())
102   Завершает вызов без значения
105 Объявляет — TArray64<double> NoFrameStartTimes;
106 Объявляет — auto CounterIterator = bResetEveryFrame ? CounterData.GetIterator(FrameStartTimes) : CounterData.GetIterator(NoFrameStartTimes);
107 Объявляет — bool bFirstValue = true;
108 Объявляет — bool bFirstEnumeratedValue = true;
109 Объявляет — double LastTime = 0.0;
110 Объявляет — ECounterOpType LastOp = ECounterOpType::Set;
111 Объявляет — CounterType LastOpArgument = CounterType();
112 Цикл с условием — while (CounterIterator)
114   Объявляет — const double Time = CounterIterator.GetCurrentTime();
115   Объявляет — const ECounterOpType CurrentOp = CounterIterator.GetCurrentOp();
116   Объявляет — const CounterType CurrentOpArgument = CounterIterator.GetCurrentOpArgument();
117   Если (Time >= IntervalStart)
119     Если (bFirstEnumeratedValue)
121       Если (!bFirstValue && bIncludeExternalBounds)
123         Вызывает Callback(LastTime, LastOp, static_cast<EnumerationType>(LastOpArgument))
125       Записывает в bFirstEnumeratedValue значение false
127     Если (Time > IntervalEnd)
129       Если (bIncludeExternalBounds)
131         Вызывает Callback(Time, CurrentOp, static_cast<EnumerationType>(CurrentOpArgument))
133       Выходит из ближайшего цикла или switch — break;
135     Вызывает Callback(Time, CurrentOp, static_cast<EnumerationType>(CurrentOpArgument))
137   Записывает в LastTime значение Time
138   Записывает в LastOp значение CurrentOp
139   Записывает в LastOpArgument значение CurrentOpArgument
140   Записывает в bFirstValue значение false
141   Операция — ++CounterIterator
```

<a id="sym-986754"></a>

## TraceServices::FCounter::EnumerateOps

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 145 · function

```
void TraceServices::FCounter::EnumerateOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,int64)> Callback) const
```

AST · строки 145–155

```
147 Если (bIsFloatingPoint)
149   Вызывает EnumerateCounterOpsInternal<double, int64>(DoubleCounterData, FrameStartTimes, bIsResetEveryFrame, IntervalStart, IntervalEnd, bIncludeExternalBounds, Callback)
151 Иначе
153   Вызывает EnumerateCounterOpsInternal<int64, int64>(IntCounterData, FrameStartTimes, bIsResetEveryFrame, IntervalStart, IntervalEnd, bIncludeExternalBounds, Callback)
```

<a id="sym-986755"></a>

## TraceServices::FCounter::EnumerateFloatOps

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 157 · function

```
void TraceServices::FCounter::EnumerateFloatOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,double)> Callback) const
```

AST · строки 157–167

```
159 Если (bIsFloatingPoint)
161   Вызывает EnumerateCounterOpsInternal<double, double>(DoubleCounterData, FrameStartTimes, bIsResetEveryFrame, IntervalStart, IntervalEnd, bIncludeExternalBounds, Callback)
163 Иначе
165   Вызывает EnumerateCounterOpsInternal<int64, double>(IntCounterData, FrameStartTimes, bIsResetEveryFrame, IntervalStart, IntervalEnd, bIncludeExternalBounds, Callback)
```

<a id="sym-986756"></a>

## TraceServices::FCounter::AddValue

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 169 · function

```
void TraceServices::FCounter::AddValue(double Time,int64 Value)
```

AST · строки 169–179

```
171 Если (bIsFloatingPoint)
173   Вызывает DoubleCounterData.InsertOp(Time, ECounterOpType::Add, double(Value))
175 Иначе
177   Вызывает IntCounterData.InsertOp(Time, ECounterOpType::Add, Value)
```

<a id="sym-986757"></a>

## TraceServices::FCounter::AddValue

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 181 · function

```
void TraceServices::FCounter::AddValue(double Time,double Value)
```

AST · строки 181–191

```
183 Если (bIsFloatingPoint)
185   Вызывает DoubleCounterData.InsertOp(Time, ECounterOpType::Add, Value)
187 Иначе
189   Вызывает IntCounterData.InsertOp(Time, ECounterOpType::Add, int64(Value))
```

<a id="sym-986758"></a>

## TraceServices::FCounter::SetValue

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 193 · function

```
void TraceServices::FCounter::SetValue(double Time,int64 Value)
```

AST · строки 193–203

```
195 Если (bIsFloatingPoint)
197   Вызывает DoubleCounterData.InsertOp(Time, ECounterOpType::Set, double(Value))
199 Иначе
201   Вызывает IntCounterData.InsertOp(Time, ECounterOpType::Set, Value)
```

<a id="sym-986759"></a>

## TraceServices::FCounter::SetValue

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 205 · function

```
void TraceServices::FCounter::SetValue(double Time,double Value)
```

AST · строки 205–215

```
207 Если (bIsFloatingPoint)
209   Вызывает DoubleCounterData.InsertOp(Time, ECounterOpType::Set, Value)
211 Иначе
213   Вызывает IntCounterData.InsertOp(Time, ECounterOpType::Set, int64(Value))
```

<a id="sym-986760"></a>

## TraceServices::FCounterProvider::FCounterProvider

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 217 · function

```
TraceServices::FCounterProvider::FCounterProvider(IAnalysisSession & InSession,IFrameProvider & InFrameProvider)
```

AST · строки 217–221

```
218 Инициализирует — : Session(InSession) , FrameProvider(InFrameProvider)
220 Пустое тело функции.
```

<a id="sym-986761"></a>

## TraceServices::FCounterProvider::~FCounterProvider

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 223 · function

```
TraceServices::FCounterProvider::~FCounterProvider()
```

AST · строки 223–229

```
225 Перебор — for (const ICounter* Counter : Counters)
227   Операция — delete Counter
```

<a id="sym-986762"></a>

## TraceServices::FCounterProvider::EnumerateCounters

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 231 · function

```
void TraceServices::FCounterProvider::EnumerateCounters(TFunctionRef<void (uint32,const ICounter &)> Callback) const
```

AST · строки 231–238

```
233 Объявляет — uint32 Id = 0;
234 Перебор — for (const ICounter* Counter : Counters)
236   Вызывает Callback(Id++, *Counter)
```

<a id="sym-986763"></a>

## TraceServices::FCounterProvider::ReadCounter

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 240 · function

```
bool TraceServices::FCounterProvider::ReadCounter(uint32 CounterId,TFunctionRef<void (const ICounter &)> Callback) const
```

AST · строки 240–248

```
242 Если (CounterId >= uint32(Counters.Num()))
244   Возвращает false
246 Вызывает Callback(*Counters[CounterId])
247 Возвращает true
```

<a id="sym-986764"></a>

## TraceServices::FCounterProvider::GetCounter

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 250 · function

```
const ICounter * TraceServices::FCounterProvider::GetCounter(IEditableCounter * EditableCounter)
```

AST · строки 250–253

```
252 Возвращает static_cast<FCounter*>(EditableCounter)
```

<a id="sym-986765"></a>

## TraceServices::FCounterProvider::CreateEditableCounter

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 255 · function

```
IEditableCounter * TraceServices::FCounterProvider::CreateEditableCounter()
```

AST · строки 255–260

```
257 Объявляет — FCounter* Counter = new FCounter(Session.GetLinearAllocator(), FrameProvider.GetFrameStartTimes(TraceFrameType_Game));
258 Вызывает Counters.Add(Counter)
259 Возвращает Counter
```

<a id="sym-986766"></a>

## TraceServices::FCounterProvider::AddCounter

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 262 · function

```
void TraceServices::FCounterProvider::AddCounter(const ICounter * Counter)
```

Передаёт управление Counters.Add с аргументами Counter. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает Counters.Add(Counter)
```

<a id="sym-986767"></a>

## TraceServices::GetCounterProviderName

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 267 · function

```
FName TraceServices::GetCounterProviderName()
```

AST · строки 267–271

```
269 Объявляет — static const FName Name("CounterProvider");
270 Возвращает Name
```

<a id="sym-986768"></a>

## TraceServices::ReadCounterProvider

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 273 · function

```
const ICounterProvider & TraceServices::ReadCounterProvider(const IAnalysisSession & Session)
```

Границы Ctags · строки 273–276

```
275 Возвращает *Session.ReadProvider<ICounterProvider>(GetCounterProviderName())
```

<a id="sym-986769"></a>

## TraceServices::EditCounterProvider

Source/Developer/TraceServices/Private/Model/Counters.cpp, строка 278 · function

```
IEditableCounterProvider & TraceServices::EditCounterProvider(IAnalysisSession & Session)
```

Границы Ctags · строки 278–281

```
280 Возвращает *Session.EditProvider<IEditableCounterProvider>(GetCounterProviderName())
```

<a id="sym-986770"></a>

## TraceServices::TCounterDataIterator::TCounterDataIterator

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 30 · function

```
TraceServices::TCounterDataIterator::TCounterDataIterator(const TCounterData<ValueType> & Outer,const TArray64<double> & FrameStartTimes)
```

AST · строки 30–41

```
31 Инициализирует — : FrameStartTimesIterator(FrameStartTimes.CreateConstIterator()) , TimestampsIterator(Outer.Timestamps.GetIterator()) , OpTypesIterator(Outer.OpTypes.GetIterator()) , OpArgumentsIterator(Outer.OpArguments.GetIterator()) , CurrentTime(0.0) , CurrentOp(ECounterOpType::Set) , CurrentOpArgument(ValueType()) , CurrentValue(ValueType())
40 Вызывает UpdateValue()
```

<a id="sym-986771"></a>

## TraceServices::TCounterDataIterator::operator *

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 43 · function

```
const ValueType TraceServices::TCounterDataIterator::operator *() const
```

AST · строки 43–46

```
45 Возвращает CurrentValue
```

<a id="sym-986772"></a>

## TraceServices::TCounterDataIterator::GetCurrentTime

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 48 · function

```
const double TraceServices::TCounterDataIterator::GetCurrentTime() const
```

AST · строки 48–51

```
50 Возвращает CurrentTime
```

<a id="sym-986773"></a>

## TraceServices::TCounterDataIterator::GetCurrentOp

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 53 · function

```
const ECounterOpType TraceServices::TCounterDataIterator::GetCurrentOp() const
```

AST · строки 53–56

```
55 Возвращает CurrentOp
```

<a id="sym-986774"></a>

## TraceServices::TCounterDataIterator::GetCurrentOpArgument

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 58 · function

```
const ValueType TraceServices::TCounterDataIterator::GetCurrentOpArgument() const
```

AST · строки 58–61

```
60 Возвращает CurrentOpArgument
```

<a id="sym-986775"></a>

## TraceServices::TCounterDataIterator::GetCurrentValue

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 63 · function

```
const ValueType TraceServices::TCounterDataIterator::GetCurrentValue() const
```

AST · строки 63–66

```
65 Возвращает CurrentValue
```

<a id="sym-986776"></a>

## TraceServices::TCounterDataIterator::operator bool

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 68 · function

```
TraceServices::TCounterDataIterator::operator bool() const
```

Возвращает результат bool с аргументами TimestampsIterator. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–71

```
70 Возвращает bool(TimestampsIterator)
```

<a id="sym-986777"></a>

## TraceServices::TCounterDataIterator::operator ++

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 73 · function

```
TCounterDataIterator & TraceServices::TCounterDataIterator::operator ++()
```

Границы Ctags · строки 73–80

```
75 Операция — ++TimestampsIterator
76 Операция — ++OpTypesIterator
77 Операция — ++OpArgumentsIterator
78 Вызывает UpdateValue()
79 Возвращает *this
```

<a id="sym-986778"></a>

## TraceServices::TCounterDataIterator::operator ++

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 82 · function

```
TCounterDataIterator TraceServices::TCounterDataIterator::operator ++(int)
```

AST с фрагментами · строки 82–87

```
84 Объявляет — TCounterDataIterator Tmp(*this);
85 Вызывает this->operator++()
86 Возвращает Tmp
```

<a id="sym-986779"></a>

## TraceServices::TCounterDataIterator::UpdateValue

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 90 · function

```
void TraceServices::TCounterDataIterator::UpdateValue()
```

AST · строки 90–114

```
92 Объявляет — const double* Time = TimestampsIterator.GetCurrentItem();
93 Если (Time)
95   Объявляет — bool bIsNewFrame = false;
96   Цикл с условием — while (FrameStartTimesIterator && *FrameStartTimesIterator < *Time)
98     Записывает в bIsNewFrame значение true
99     Операция — ++FrameStartTimesIterator
101   Записывает в CurrentTime значение *Time
102   Записывает в CurrentOp значение bIsNewFrame ? ECounterOpType::Set : *OpTypesIterator
103   Записывает в CurrentOpArgument значение *OpArgumentsIterator
104   Выбор ветви — switch (CurrentOp)
106     Ветка ECounterOpType::Set
107       Записывает в CurrentValue значение CurrentOpArgument
108       Выходит из ближайшего цикла или switch — break;
109     Ветка ECounterOpType::Add
110       Обновляет CurrentValue операцией += с CurrentOpArgument
111       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-986780"></a>

## TraceServices::TCounterData::TCounterData

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 138 · function

```
TraceServices::TCounterData::TCounterData(ILinearAllocator & Allocator)
```

AST · строки 138–144

```
139 Инициализирует — : Timestamps(Allocator, 1024) , OpTypes(Allocator, 1024) , OpArguments(Allocator, 1024)
142 Пустое тело функции.
```

<a id="sym-986781"></a>

## TraceServices::TCounterData::InsertOp

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 146 · function

```
void TraceServices::TCounterData::InsertOp(double Timestamp,ECounterOpType OpType,ValueType OpArgument)
```

AST · строки 146–177

```
148 Объявляет — uint64 InsertionIndex;
149 Если (Timestamps.Num() == 0 || Timestamps.Last() <= Timestamp)
151   Записывает в InsertionIndex значение Timestamps.Num()
153 Иначе
153   Если (Timestamps.First() >= Timestamp)
155     Записывает в InsertionIndex значение 0
157   Иначе
159     Объявляет — auto TimestampIterator = Timestamps.GetIteratorFromItem(Timestamps.Num() - 1);
160     Объявляет — auto CurrentPage = TimestampIterator.GetCurrentPage();
161     Цикл с условием — while (*GetFirstItem(*CurrentPage) > Timestamp)
163       Записывает в CurrentPage значение TimestampIterator.PrevPage()
165     Вызывает check(CurrentPage != nullptr)
166     Объявляет — uint64 PageInsertionIndex = Algo::LowerBound(*CurrentPage, Timestamp);
167     Ветка препроцессора — #if USE_VARIABLE_PAGED_ARRAY
168       Записывает в InsertionIndex значение TimestampIterator.GetCurrentItemIndex() + PageInsertionIndex + 1 - CurrentPage->ItemCount
169       Ветка препроцессора — #else
170         Записывает в InsertionIndex значение TimestampIterator.GetCurrentPageIndex() * Timestamps.GetPageSize() + PageInsertionIndex
172     Вызывает check(InsertionIndex <= Timestamps.Num())
174 Записывает в Timestamps.Insert(InsertionIndex) значение Timestamp
175 Записывает в OpTypes.Insert(InsertionIndex) значение OpType
176 Записывает в OpArguments.Insert(InsertionIndex) значение OpArgument
```

<a id="sym-986782"></a>

## TraceServices::TCounterData::Num

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 179 · function

```
uint64 TraceServices::TCounterData::Num() const
```

Возвращает результат Timestamps.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает Timestamps.Num()
```

<a id="sym-986783"></a>

## TraceServices::TCounterData::GetIterator

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 184 · function

```
TIterator TraceServices::TCounterData::GetIterator(const TArray64<double> & FrameStartTimes) const
```

Возвращает результат TIterator с аргументами *this, FrameStartTimes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает TIterator(*this, FrameStartTimes)
```

<a id="sym-986784"></a>

## TraceServices::TCounterData::GetFirstTimestamp

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 189 · function

```
double TraceServices::TCounterData::GetFirstTimestamp() const
```

Возвращает результат Timestamps.First без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает Timestamps.First()
```

<a id="sym-986785"></a>

## TraceServices::TCounterData::GetLastTimestamp

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 190 · function

```
double TraceServices::TCounterData::GetLastTimestamp() const
```

Возвращает результат Timestamps.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает Timestamps.Last()
```

<a id="sym-986786"></a>

## TraceServices::FCounter::FCounter

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 212 · prototype

```
TraceServices::FCounter::FCounter(ILinearAllocator & Allocator,const TArray64<double> & FrameStartTimes)
```

[Разбор связанной реализации](symbols-0987.md#sym-986747)

<a id="sym-986787"></a>

## TraceServices::FCounter::GetName

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 215 · function

```
const TCHAR * TraceServices::FCounter::GetName() const
```

AST · строки 215–215

```
215 Возвращает Name
```

<a id="sym-986788"></a>

## TraceServices::FCounter::GetGroup

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 216 · function

```
const TCHAR * TraceServices::FCounter::GetGroup() const
```

AST · строки 216–216

```
216 Возвращает Group
```

<a id="sym-986789"></a>

## TraceServices::FCounter::GetDescription

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 217 · function

```
const TCHAR * TraceServices::FCounter::GetDescription() const
```

AST · строки 217–217

```
217 Возвращает Description
```

<a id="sym-986790"></a>

## TraceServices::FCounter::IsFloatingPoint

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 218 · function

```
bool TraceServices::FCounter::IsFloatingPoint() const
```

AST · строки 218–218

```
218 Возвращает bIsFloatingPoint
```

<a id="sym-986791"></a>

## TraceServices::FCounter::IsResetEveryFrame

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 219 · function

```
bool TraceServices::FCounter::IsResetEveryFrame() const
```

AST · строки 219–219

```
219 Возвращает bIsResetEveryFrame
```

<a id="sym-986792"></a>

## TraceServices::FCounter::GetDisplayHint

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 220 · function

```
ECounterDisplayHint TraceServices::FCounter::GetDisplayHint() const
```

AST · строки 220–220

```
220 Возвращает DisplayHint
```

<a id="sym-986793"></a>

## TraceServices::FCounter::EnumerateValues

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 221 · prototype

```
void TraceServices::FCounter::EnumerateValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,int64)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986751)

<a id="sym-986794"></a>

## TraceServices::FCounter::EnumerateFloatValues

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 222 · prototype

```
void TraceServices::FCounter::EnumerateFloatValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,double)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986752)

<a id="sym-986795"></a>

## TraceServices::FCounter::EnumerateOps

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 223 · prototype

```
void TraceServices::FCounter::EnumerateOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,int64)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986754)

<a id="sym-986796"></a>

## TraceServices::FCounter::EnumerateFloatOps

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 224 · prototype

```
void TraceServices::FCounter::EnumerateFloatOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,double)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986755)

<a id="sym-986797"></a>

## TraceServices::FCounter::SetName

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 227 · function

```
void TraceServices::FCounter::SetName(const TCHAR * InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 227–227

```
227 Записывает в Name значение InName
```

<a id="sym-986798"></a>

## TraceServices::FCounter::SetGroup

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 228 · function

```
void TraceServices::FCounter::SetGroup(const TCHAR * InGroup)
```

Выполняет присваивание Group из InGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–228

```
228 Записывает в Group значение InGroup
```

<a id="sym-986799"></a>

## TraceServices::FCounter::SetDescription

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 229 · function

```
void TraceServices::FCounter::SetDescription(const TCHAR * InDescription)
```

Выполняет присваивание Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–229

```
229 Записывает в Description значение InDescription
```

<a id="sym-986800"></a>

## TraceServices::FCounter::SetIsFloatingPoint

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 230 · prototype

```
void TraceServices::FCounter::SetIsFloatingPoint(bool bInIsFloatingPoint)
```

[Разбор связанной реализации](symbols-0987.md#sym-986748)

<a id="sym-986801"></a>

## TraceServices::FCounter::SetIsResetEveryFrame

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 231 · prototype

```
void TraceServices::FCounter::SetIsResetEveryFrame(bool bInIsResetEveryFrame)
```

[Разбор связанной реализации](symbols-0987.md#sym-986749)

<a id="sym-986802"></a>

## TraceServices::FCounter::SetDisplayHint

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 232 · function

```
void TraceServices::FCounter::SetDisplayHint(ECounterDisplayHint InDisplayHint)
```

Выполняет присваивание DisplayHint из InDisplayHint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–232

```
232 Записывает в DisplayHint значение InDisplayHint
```

<a id="sym-986803"></a>

## TraceServices::FCounter::AddValue

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 233 · prototype

```
void TraceServices::FCounter::AddValue(double Time,int64 Value)
```

[Разбор связанной реализации](symbols-0987.md#sym-986756)

<a id="sym-986804"></a>

## TraceServices::FCounter::AddValue

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 234 · prototype

```
void TraceServices::FCounter::AddValue(double Time,double Value)
```

[Разбор связанной реализации](symbols-0987.md#sym-986757)

<a id="sym-986805"></a>

## TraceServices::FCounter::SetValue

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 235 · prototype

```
void TraceServices::FCounter::SetValue(double Time,int64 Value)
```

[Разбор связанной реализации](symbols-0987.md#sym-986758)

<a id="sym-986806"></a>

## TraceServices::FCounter::SetValue

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 236 · prototype

```
void TraceServices::FCounter::SetValue(double Time,double Value)
```

[Разбор связанной реализации](symbols-0987.md#sym-986759)

<a id="sym-986807"></a>

## TraceServices::FCounterProvider::FCounterProvider

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 255 · prototype

```
TraceServices::FCounterProvider::FCounterProvider(IAnalysisSession & Session,IFrameProvider & FrameProvider)
```

[Разбор связанной реализации](symbols-0987.md#sym-986760)

<a id="sym-986808"></a>

## TraceServices::FCounterProvider::~FCounterProvider

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 256 · prototype

```
TraceServices::FCounterProvider::~FCounterProvider()
```

[Разбор связанной реализации](symbols-0987.md#sym-986761)

<a id="sym-986809"></a>

## TraceServices::FCounterProvider::GetCounterCount

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 261 · function

```
uint64 TraceServices::FCounterProvider::GetCounterCount() const
```

Возвращает результат Counters.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает Counters.Num()
```

<a id="sym-986810"></a>

## TraceServices::FCounterProvider::EnumerateCounters

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 262 · prototype

```
void TraceServices::FCounterProvider::EnumerateCounters(TFunctionRef<void (uint32,const ICounter &)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986762)

<a id="sym-986811"></a>

## TraceServices::FCounterProvider::ReadCounter

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 263 · prototype

```
bool TraceServices::FCounterProvider::ReadCounter(uint32 CounterId,TFunctionRef<void (const ICounter &)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986763)

<a id="sym-986812"></a>

## TraceServices::FCounterProvider::GetCounter

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 268 · prototype

```
const ICounter * TraceServices::FCounterProvider::GetCounter(IEditableCounter * EditableCounter)
```

[Разбор связанной реализации](symbols-0987.md#sym-986764)

<a id="sym-986813"></a>

## TraceServices::FCounterProvider::CreateEditableCounter

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 269 · prototype

```
IEditableCounter * TraceServices::FCounterProvider::CreateEditableCounter()
```

[Разбор связанной реализации](symbols-0987.md#sym-986765)

<a id="sym-986814"></a>

## TraceServices::FCounterProvider::AddCounter

Source/Developer/TraceServices/Private/Model/CountersPrivate.h, строка 270 · prototype

```
void TraceServices::FCounterProvider::AddCounter(const ICounter * Counter)
```

[Разбор связанной реализации](symbols-0987.md#sym-986766)

<a id="sym-986815"></a>

## TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnCount

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 9 · function

```
uint64 TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnCount() const
```

Границы Ctags · строки 9–12

```
11 Возвращает StatSeries.Num() + 1
```

<a id="sym-986816"></a>

## TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnName

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 14 · function

```
const TCHAR * TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnName(uint64 ColumnIndex) const
```

Границы Ctags · строки 14–24

```
16 Если (ColumnIndex == 0)
18   Возвращает TEXT("EVENTS")
20 Иначе
22   Возвращает StatSeries[static_cast<int32>(ColumnIndex - 1)]->Name
```

<a id="sym-986817"></a>

## TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnType

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 26 · function

```
ETableColumnType TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnType(uint64 ColumnIndex) const
```

Границы Ctags · строки 26–44

```
28 Если (ColumnIndex == 0)
30   Возвращает TableColumnType_CString
32 Иначе
34   Объявляет — ECsvStatSeriesType SeriesType = StatSeries[static_cast<int32>(ColumnIndex - 1)]->Type;
35   Если (SeriesType == CsvStatSeriesType_CustomStatInt)
37     Возвращает TableColumnType_Int
39   Иначе
41     Возвращает TableColumnType_Double
```

<a id="sym-986818"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::IsValid

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 46 · function

```
bool TraceServices::FCsvProfilerProvider::FTableReader::IsValid() const
```

Границы Ctags · строки 46–49

```
48 Возвращает CurrentRowIndex < (Capture.EndFrame - Capture.StartFrame)
```

<a id="sym-986819"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::NextRow

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 51 · function

```
void TraceServices::FCsvProfilerProvider::FTableReader::NextRow()
```

Границы Ctags · строки 51–54

```
53 Операция — ++CurrentRowIndex
```

<a id="sym-986820"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::SetRowIndex

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 56 · function

```
void TraceServices::FCsvProfilerProvider::FTableReader::SetRowIndex(uint64 RowIndex)
```

Границы Ctags · строки 56–59

```
58 Записывает в CurrentRowIndex значение IntCastChecked<uint32>(RowIndex)
```

<a id="sym-986821"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueBool

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 61 · function

```
bool TraceServices::FCsvProfilerProvider::FTableReader::GetValueBool(uint64 ColumnIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 61–64

```
63 Возвращает false
```

<a id="sym-986822"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValue

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 66 · function

```
const FCsvProfilerProvider::FStatSeriesValue * TraceServices::FCsvProfilerProvider::FTableReader::GetValue(uint64 ColumnIndex) const
```

Границы Ctags · строки 66–74

```
68 Если (!IsValid() || ColumnIndex == 0 || Capture.StatSeries.Num() <= ColumnIndex - 1)
70   Возвращает nullptr
72 Объявляет — const FStatSeriesValue* FindIt = Capture.StatSeries[static_cast<int32>(ColumnIndex - 1)]->Values.Find(Capture.StartFrame + CurrentRowIndex);
73 Возвращает FindIt
```

<a id="sym-986823"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueInt

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 76 · function

```
int64 TraceServices::FCsvProfilerProvider::FTableReader::GetValueInt(uint64 ColumnIndex) const
```

Границы Ctags · строки 76–84

```
78 Объявляет — const FStatSeriesValue* Value = GetValue(ColumnIndex);
79 Если (!Value)
81   Возвращает 0
83 Возвращает Value->Value.AsInt
```

<a id="sym-986824"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueFloat

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 86 · function

```
float TraceServices::FCsvProfilerProvider::FTableReader::GetValueFloat(uint64 ColumnIndex) const
```

Границы Ctags · строки 86–89

```
88 Возвращает static_cast<float>(GetValueDouble(ColumnIndex))
```

<a id="sym-986825"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueDouble

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 91 · function

```
double TraceServices::FCsvProfilerProvider::FTableReader::GetValueDouble(uint64 ColumnIndex) const
```

Границы Ctags · строки 91–99

```
93 Объявляет — const FStatSeriesValue* Value = GetValue(ColumnIndex);
94 Если (!Value)
96   Возвращает 0
98 Возвращает Value->Value.AsDouble
```

<a id="sym-986826"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueCString

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 101 · function

```
const TCHAR * TraceServices::FCsvProfilerProvider::FTableReader::GetValueCString(uint64 ColumnIndex) const
```

Границы Ctags · строки 101–113

```
103 Если (ColumnIndex != 0)
105   Возвращает nullptr
107 Объявляет — const FEvents* const* FindIt = Events.Find(Capture.StartFrame + CurrentRowIndex);
108 Если (!FindIt)
110   Возвращает TEXT("")
112 Возвращает (*FindIt)->SemiColonSeparatedEvents
```

<a id="sym-986827"></a>

## TraceServices::FCsvProfilerProvider::FTable::GetRowCount

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 115 · function

```
uint64 TraceServices::FCsvProfilerProvider::FTable::GetRowCount() const
```

Границы Ctags · строки 115–118

```
117 Возвращает Capture.EndFrame - Capture.StartFrame
```

<a id="sym-986828"></a>

## TraceServices::FCsvProfilerProvider::FTable::CreateReader

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 120 · function

```
IUntypedTableReader * TraceServices::FCsvProfilerProvider::FTable::CreateReader() const
```

Границы Ctags · строки 120–123

```
122 Возвращает new FCsvProfilerProvider::FTableReader(Capture, Events)
```

<a id="sym-986829"></a>

## TraceServices::FCsvProfilerProvider::FCsvProfilerProvider

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 125 · function

```
TraceServices::FCsvProfilerProvider::FCsvProfilerProvider(IAnalysisSession & InSession)
```

AST · строки 125–129

```
126 Инициализирует — : Session(InSession)
127 Пустое тело функции.
```

<a id="sym-986830"></a>

## TraceServices::FCsvProfilerProvider::~FCsvProfilerProvider

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 131 · function

```
TraceServices::FCsvProfilerProvider::~FCsvProfilerProvider()
```

AST · строки 131–142

```
133 Перебор — for (FCapture* Capture : Captures)
135   Операция — delete Capture
137 Операция — delete CurrentCapture
138 Перебор — for (FStatSeries* Series : StatSeries)
140   Операция — delete Series
```

<a id="sym-986831"></a>

## TraceServices::FCsvProfilerProvider::EnumerateCaptures

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 144 · function

```
void TraceServices::FCsvProfilerProvider::EnumerateCaptures(TFunctionRef<void (const FCaptureInfo &)> Callback) const
```

AST · строки 144–153

```
146 Вызывает Session.ReadAccessCheck()
148 Объявляет — uint32 Index = 0;
149 Перебор — for (const FCapture* Capture : Captures)
151   Вызывает Callback({ Capture->Metadata, Capture->Filename, Index++, uint32(Capture->EndFrame - Capture->StartFrame) })
```

<a id="sym-986832"></a>

## TraceServices::FCsvProfilerProvider::StartCapture

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 155 · function

```
void TraceServices::FCsvProfilerProvider::StartCapture(const TCHAR * Filename,uint32 FrameNumber)
```

AST · строки 155–164

```
157 Вызывает Session.WriteAccessCheck()
159 Вызывает check(!CurrentCapture)
160 Записывает в CurrentCapture значение new FCapture(Events)
161 Записывает в CurrentCapture->StartFrame значение FrameNumber
162 Записывает в CurrentCapture->EndFrame значение FrameNumber
163 Записывает в CurrentCapture->Filename значение Filename
```

<a id="sym-986833"></a>

## TraceServices::FCsvProfilerProvider::EndCapture

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 166 · function

```
void TraceServices::FCsvProfilerProvider::EndCapture(uint32 FrameNumber)
```

AST · строки 166–179

```
168 Вызывает Session.WriteAccessCheck()
170 Вызывает check(CurrentCapture)
172 Записывает в CurrentCapture->EndFrame значение FrameNumber
173 Вызывает check(CurrentCapture->EndFrame >= CurrentCapture->StartFrame)
175 Записывает в CurrentCapture->Metadata значение Metadata
177 Вызывает Captures.Add(CurrentCapture)
178 Записывает в CurrentCapture значение nullptr
```

<a id="sym-986834"></a>

## TraceServices::FCsvProfilerProvider::AddSeries

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 181 · function

```
uint64 TraceServices::FCsvProfilerProvider::AddSeries(const TCHAR * Name,ECsvStatSeriesType Type)
```

AST · строки 181–191

```
183 Вызывает Session.WriteAccessCheck()
185 Объявляет — FStatSeries* Series = new FStatSeries();
186 Записывает в Series->Name значение Name
187 Записывает в Series->Type значение Type
188 Объявляет — int32 ColumnIndex = StatSeries.Num();
189 Вызывает StatSeries.Add(Series)
190 Возвращает ColumnIndex
```

<a id="sym-986835"></a>

## TraceServices::FCsvProfilerProvider::GetValueRef

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 193 · function

```
FCsvProfilerProvider::FStatSeriesValue & TraceServices::FCsvProfilerProvider::GetValueRef(uint64 SeriesHandle,uint32 FrameNumber)
```

Границы Ctags · строки 193–202

```
195 Объявляет — FStatSeries* Series = StatSeries[static_cast<int32>(SeriesHandle)];
196 Если (CurrentCapture && !Series->Captures.Contains(Captures.Num()))
198   Вызывает CurrentCapture->StatSeries.Add(Series)
199   Вызывает Series->Captures.Add(Captures.Num())
201 Возвращает Series->Values.FindOrAdd(FrameNumber)
```

<a id="sym-986836"></a>

## TraceServices::FCsvProfilerProvider::SetValue

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 204 · function

```
void TraceServices::FCsvProfilerProvider::SetValue(uint64 SeriesHandle,uint32 FrameNumber,int64 Value)
```

AST · строки 204–210

```
206 Вызывает Session.WriteAccessCheck()
208 Объявляет — FStatSeriesValue& RowValue = GetValueRef(SeriesHandle, FrameNumber);
209 Записывает в RowValue.Value.AsInt значение Value
```

<a id="sym-986837"></a>

## TraceServices::FCsvProfilerProvider::SetValue

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 212 · function

```
void TraceServices::FCsvProfilerProvider::SetValue(uint64 SeriesHandle,uint32 FrameNumber,double Value)
```

AST · строки 212–218

```
214 Вызывает Session.WriteAccessCheck()
216 Объявляет — FStatSeriesValue& RowValue = GetValueRef(SeriesHandle, FrameNumber);
217 Записывает в RowValue.Value.AsDouble значение Value
```

<a id="sym-986838"></a>

## TraceServices::FCsvProfilerProvider::AddEvent

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 220 · function

```
void TraceServices::FCsvProfilerProvider::AddEvent(uint32 FrameNumber,const TCHAR * Text)
```

AST · строки 220–244

```
222 Вызывает Session.WriteAccessCheck()
224 Объявляет — FEvents* FrameEvents;
225 Объявляет — FEvents** FindIt = Events.Find(FrameNumber);
226 Если (!FindIt)
228   Записывает в FrameEvents значение new FEvents()
229   Вызывает Events.Add(FrameNumber, FrameEvents)
231 Иначе
233   Записывает в FrameEvents значение *FindIt
235 Если (FrameEvents->Events.Num())
237   Записывает в FrameEvents->SemiColonSeparatedEvents значение Session.StoreString(*(FString(FrameEvents->SemiColonSeparatedEvents) + ";" + Text))
239 Иначе
241   Записывает в FrameEvents->SemiColonSeparatedEvents значение Text
243 Вызывает FrameEvents->Events.Add(Text)
```

<a id="sym-986839"></a>

## TraceServices::FCsvProfilerProvider::SetMetadata

Source/Developer/TraceServices/Private/Model/CsvProfilerProvider.cpp, строка 246 · function

```
void TraceServices::FCsvProfilerProvider::SetMetadata(const TCHAR * Key,const TCHAR * Value)
```

AST · строки 246–251

```
248 Вызывает Session.WriteAccessCheck()
250 Вызывает Metadata.Add(Key, Value)
```

<a id="sym-986840"></a>

## TraceServices::FCsvProfilerProvider::FCsvProfilerProvider

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 23 · prototype

```
TraceServices::FCsvProfilerProvider::FCsvProfilerProvider(IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0987.md#sym-986829)

<a id="sym-986841"></a>

## TraceServices::FCsvProfilerProvider::~FCsvProfilerProvider

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 24 · prototype

```
TraceServices::FCsvProfilerProvider::~FCsvProfilerProvider()
```

[Разбор связанной реализации](symbols-0987.md#sym-986830)

<a id="sym-986842"></a>

## TraceServices::FCsvProfilerProvider::GetTable

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 25 · function

```
const IUntypedTable & TraceServices::FCsvProfilerProvider::GetTable(uint32 CaptureIndex) const
```

Границы Ctags · строки 25–25

```
25 Возвращает Captures[CaptureIndex]->Table
```

<a id="sym-986843"></a>

## TraceServices::FCsvProfilerProvider::EnumerateCaptures

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 26 · prototype

```
void TraceServices::FCsvProfilerProvider::EnumerateCaptures(TFunctionRef<void (const FCaptureInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986831)

<a id="sym-986844"></a>

## TraceServices::FCsvProfilerProvider::StartCapture

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 27 · prototype

```
void TraceServices::FCsvProfilerProvider::StartCapture(const TCHAR * Filename,uint32 FrameNumber)
```

[Разбор связанной реализации](symbols-0987.md#sym-986832)

<a id="sym-986845"></a>

## TraceServices::FCsvProfilerProvider::EndCapture

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 28 · prototype

```
void TraceServices::FCsvProfilerProvider::EndCapture(uint32 FrameNumber)
```

[Разбор связанной реализации](symbols-0987.md#sym-986833)

<a id="sym-986846"></a>

## TraceServices::FCsvProfilerProvider::AddSeries

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 29 · prototype

```
uint64 TraceServices::FCsvProfilerProvider::AddSeries(const TCHAR * Name,ECsvStatSeriesType Type)
```

[Разбор связанной реализации](symbols-0987.md#sym-986834)

<a id="sym-986847"></a>

## TraceServices::FCsvProfilerProvider::SetValue

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 30 · prototype

```
void TraceServices::FCsvProfilerProvider::SetValue(uint64 SeriesHandle,uint32 FrameNumber,double Value)
```

[Разбор связанной реализации](symbols-0987.md#sym-986837)

<a id="sym-986848"></a>

## TraceServices::FCsvProfilerProvider::SetValue

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 31 · prototype

```
void TraceServices::FCsvProfilerProvider::SetValue(uint64 SeriesHandle,uint32 FrameNumber,int64 Value)
```

[Разбор связанной реализации](symbols-0987.md#sym-986836)

<a id="sym-986849"></a>

## TraceServices::FCsvProfilerProvider::AddEvent

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 32 · prototype

```
void TraceServices::FCsvProfilerProvider::AddEvent(uint32 FrameNumber,const TCHAR * Text)
```

[Разбор связанной реализации](symbols-0987.md#sym-986838)

<a id="sym-986850"></a>

## TraceServices::FCsvProfilerProvider::SetMetadata

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 33 · prototype

```
void TraceServices::FCsvProfilerProvider::SetMetadata(const TCHAR * Key,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-0987.md#sym-986839)

<a id="sym-986851"></a>

## TraceServices::FCsvProfilerProvider::FStatSeriesValue::FStatSeriesValue

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 38 · function

```
TraceServices::FCsvProfilerProvider::FStatSeriesValue::FStatSeriesValue()
```

Выполняет присваивание Value.AsInt из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в Value.AsInt значение 0
```

<a id="sym-986852"></a>

## TraceServices::FCsvProfilerProvider::FTableLayout::FTableLayout

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 66 · function

```
TraceServices::FCsvProfilerProvider::FTableLayout::FTableLayout(const TArray<FStatSeries * > & InStatSeries)
```

AST · строки 66–70

```
67 Инициализирует — : StatSeries(InStatSeries)
68 Пустое тело функции.
```

<a id="sym-986853"></a>

## TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnCount

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 72 · prototype

```
uint64 TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnCount() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986815)

<a id="sym-986854"></a>

## TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnName

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 73 · prototype

```
const TCHAR * TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnName(uint64 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986816)

<a id="sym-986855"></a>

## TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnType

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 74 · prototype

```
ETableColumnType TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnType(uint64 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986817)

<a id="sym-986856"></a>

## TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnDisplayHintFlags

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 75 · function

```
uint32 TraceServices::FCsvProfilerProvider::FTableLayout::GetColumnDisplayHintFlags(uint64 ColumnIndex) const
```

AST · строки 75–78

```
77 Возвращает 0
```

<a id="sym-986857"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::FTableReader

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 88 · function

```
TraceServices::FCsvProfilerProvider::FTableReader::FTableReader(const FCapture & InCapture,const TMap<uint32,FEvents * > & InEvents)
```

AST · строки 88–93

```
89 Инициализирует — : Capture(InCapture) , Events(InEvents) , CurrentRowIndex(0)
92 Пустое тело функции.
```

<a id="sym-986858"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::IsValid

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 95 · prototype

```
bool TraceServices::FCsvProfilerProvider::FTableReader::IsValid() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986818)

<a id="sym-986859"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::NextRow

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 96 · prototype

```
void TraceServices::FCsvProfilerProvider::FTableReader::NextRow()
```

[Разбор связанной реализации](symbols-0987.md#sym-986819)

<a id="sym-986860"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::SetRowIndex

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 97 · prototype

```
void TraceServices::FCsvProfilerProvider::FTableReader::SetRowIndex(uint64 RowIndex)
```

[Разбор связанной реализации](symbols-0987.md#sym-986820)

<a id="sym-986861"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueBool

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 98 · prototype

```
bool TraceServices::FCsvProfilerProvider::FTableReader::GetValueBool(uint64 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986821)

<a id="sym-986862"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueInt

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 99 · prototype

```
int64 TraceServices::FCsvProfilerProvider::FTableReader::GetValueInt(uint64 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986823)

<a id="sym-986863"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueFloat

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 100 · prototype

```
float TraceServices::FCsvProfilerProvider::FTableReader::GetValueFloat(uint64 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986824)

<a id="sym-986864"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueDouble

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 101 · prototype

```
double TraceServices::FCsvProfilerProvider::FTableReader::GetValueDouble(uint64 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986825)

<a id="sym-986865"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValueCString

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 102 · prototype

```
const TCHAR * TraceServices::FCsvProfilerProvider::FTableReader::GetValueCString(uint64 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986826)

<a id="sym-986866"></a>

## TraceServices::FCsvProfilerProvider::FTableReader::GetValue

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 105 · prototype

```
const FStatSeriesValue * TraceServices::FCsvProfilerProvider::FTableReader::GetValue(uint64 ColumnIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-986867"></a>

## TraceServices::FCsvProfilerProvider::FTable::FTable

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 116 · function

```
TraceServices::FCsvProfilerProvider::FTable::FTable(const FCapture & InCapture,const TMap<uint32,FEvents * > & InEvents)
```

AST · строки 116–122

```
117 Инициализирует — : Layout(InCapture.StatSeries) , Capture(InCapture) , Events(InEvents)
120 Пустое тело функции.
```

<a id="sym-986868"></a>

## TraceServices::FCsvProfilerProvider::FTable::GetLayout

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 124 · function

```
const ITableLayout & TraceServices::FCsvProfilerProvider::FTable::GetLayout() const
```

Границы Ctags · строки 124–124

```
124 Возвращает Layout
```

<a id="sym-986869"></a>

## TraceServices::FCsvProfilerProvider::FTable::GetRowCount

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 125 · prototype

```
uint64 TraceServices::FCsvProfilerProvider::FTable::GetRowCount() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986827)

<a id="sym-986870"></a>

## TraceServices::FCsvProfilerProvider::FTable::CreateReader

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 126 · prototype

```
IUntypedTableReader * TraceServices::FCsvProfilerProvider::FTable::CreateReader() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986828)

<a id="sym-986871"></a>

## TraceServices::FCsvProfilerProvider::FCapture::FCapture

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 136 · function

```
TraceServices::FCsvProfilerProvider::FCapture::FCapture(const TMap<uint32,FEvents * > & Events)
```

AST · строки 136–140

```
137 Инициализирует — : Table(*this, Events)
138 Пустое тело функции.
```

<a id="sym-986872"></a>

## TraceServices::FCsvProfilerProvider::GetValueRef

Source/Developer/TraceServices/Private/Model/CsvProfilerProviderPrivate.h, строка 150 · prototype

```
FStatSeriesValue & TraceServices::FCsvProfilerProvider::GetValueRef(uint64 SeriesHandle,uint32 FrameNumber)
```

[Разбор связанной реализации](symbols-0987.md#sym-986835)

<a id="sym-986873"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 34 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY(LogDbgHelp)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-986874"></a>

## TraceServices::FDbgHelpResolver::FDbgHelpResolver

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 42 · function

```
TraceServices::FDbgHelpResolver::FDbgHelpResolver(IAnalysisSession & InSession,IResolvedSymbolFilter & InSymbolFilter)
```

AST · строки 42–60

```
43 Инициализирует — : Modules(InSession.GetLinearAllocator(), 128) , Session(InSession) , SymbolFilter(InSymbolFilter) , bRunWorkerThread(false) , bDrainThenStop(false)
57 Вызывает FSymbolHelper::GetSymbolSearchPaths(LogDbgHelp, ConfigSymbolSearchPaths)
59 Вызывает Start()
```

<a id="sym-986875"></a>

## TraceServices::FDbgHelpResolver::~FDbgHelpResolver

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 64 · function

```
TraceServices::FDbgHelpResolver::~FDbgHelpResolver()
```

AST · строки 64–71

```
66 Записывает в bRunWorkerThread значение false
67 Если (Thread)
69   Вызывает Thread->WaitForCompletion()
```

<a id="sym-986876"></a>

## TraceServices::FDbgHelpResolver::QueueModuleLoad

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 75 · function

```
void TraceServices::FDbgHelpResolver::QueueModuleLoad(const uint8 * ImageId,uint32 ImageIdSize,FModule * Module)
```

AST · строки 75–98

```
77 Вызывает check(Module != nullptr)
78 Вызывает ensure(GetModuleEntry(Module) == nullptr)
80 Объявляет — FWriteScopeLock _(ModulesLock);
83 Объявляет — FModuleEntry* Entry = &Modules.PushBack();
84 Записывает в Entry->Module значение Module
85 Записывает в Entry->ImageId значение TArrayView<const uint8>(ImageId, ImageIdSize)
88 Вызывает SortedModules.Add(Entry)
89 Вызывает Algo::Sort(SortedModules, [](const FModuleEntry* Lhs, const FModuleEntry* Rhs) { return Lhs->Module->Base < Rhs->Module->Base; })
91 Операция — ++ModulesDiscovered
94 Вызывает Module->Status.store(EModuleStatus::Pending)
97 Вызывает LoadSymbolsQueue.Enqueue(FQueuedModule{ Module, nullptr, Entry->ImageId })
```

<a id="sym-986877"></a>

## TraceServices::FDbgHelpResolver::QueueModuleLoad::__anon58ad849f0102

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 89 · function

```
TraceServices::FDbgHelpResolver::QueueModuleLoad::__anon58ad849f0102(const FModuleEntry* Lhs, const FModuleEntry* Rhs)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает Lhs->Module->Base < Rhs->Module->Base
```

<a id="sym-986878"></a>

## TraceServices::FDbgHelpResolver::QueueModuleReload

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 102 · function

```
void TraceServices::FDbgHelpResolver::QueueModuleReload(FModule * Module,const TCHAR * Path,TFunction<void (SymbolArray &)> ResolveOnSuccess)
```

AST · строки 102–144

```
104 Вызывает check(Module != nullptr)
107 Объявляет — FModuleEntry* Entry = GetModuleEntry(Module);
108 Если (!Entry)
110   Завершает вызов без значения
114 Если (Module->Status == EModuleStatus::Loaded)
116   Завершает вызов без значения
120 Объявляет — EModuleStatus PreviousStatus = Module->Status.exchange(EModuleStatus::Pending);
121 Если (PreviousStatus >= EModuleStatus::FailedStatusStart)
123   Операция — --ModulesFailed
126 Объявляет — FString PathStr(Path);
127 Вызывает FPaths::NormalizeDirectoryName(PathStr)
128 Объявляет — const TCHAR* OverrideSearchPath = Session.StoreString(PathStr);
130 Вызывает LoadSymbolsQueue.Enqueue(FQueuedModule{ Module, OverrideSearchPath, TArrayView<const uint8>(Entry->ImageId) })
132 Объявляет — SymbolArray SymbolsToResolve;
133 Вызывает ResolveOnSuccess(SymbolsToResolve)
134 Перебор — for(TTuple<uint64, FResolvedSymbol*> Pair : SymbolsToResolve)
136   Вызывает QueueSymbolResolve(Pair.Get<0>(), Pair.Get<1>())
139 Если (!bRunWorkerThread && Thread)
142   Вызывает Start()
```

<a id="sym-986879"></a>

## TraceServices::FDbgHelpResolver::QueueSymbolResolve

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 148 · function

```
void TraceServices::FDbgHelpResolver::QueueSymbolResolve(uint64 Address,FResolvedSymbol * Symbol)
```

Передаёт управление ResolveQueue.Enqueue с аргументами FQueuedAddress{ Address, Symbol }. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает ResolveQueue.Enqueue(FQueuedAddress{ Address, Symbol })
```

<a id="sym-986880"></a>

## TraceServices::FDbgHelpResolver::GetStats

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 155 · function

```
void TraceServices::FDbgHelpResolver::GetStats(IModuleProvider::FStats * OutStats) const
```

AST · строки 155–171

```
157 Объявляет — FReadScopeLock _(ModulesLock);
158 Вызывает FMemory::Memzero(*OutStats)
159 Цикл — for (uint32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex)
161   Объявляет — const FModule::SymbolStats& ModuleStats = Modules[ModuleIndex].Module->Stats;
162   Обновляет OutStats->SymbolsDiscovered операцией += с ModuleStats.Discovered.load()
163   Обновляет OutStats->SymbolsCached операцией += с ModuleStats.Cached.load()
164   Обновляет OutStats->SymbolsResolved операцией += с ModuleStats.Resolved.load()
165   Обновляет OutStats->SymbolsFailed операцией += с ModuleStats.Failed.load()
167 Обновляет OutStats->SymbolsFailed операцией += с NoModuleSymbols
168 Записывает в OutStats->ModulesDiscovered значение ModulesDiscovered.load()
169 Записывает в OutStats->ModulesFailed значение ModulesFailed.load()
170 Записывает в OutStats->ModulesLoaded значение ModulesLoaded.load()
```

<a id="sym-986881"></a>

## TraceServices::FDbgHelpResolver::HasFinishedResolving

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 175 · function

```
bool TraceServices::FDbgHelpResolver::HasFinishedResolving() const
```

AST · строки 175–178

```
177 Возвращает LoadSymbolsQueue.IsEmpty() && ResolveQueue.IsEmpty()
```

<a id="sym-986882"></a>

## TraceServices::FDbgHelpResolver::EnumerateSymbolSearchPaths

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 182 · function

```
void TraceServices::FDbgHelpResolver::EnumerateSymbolSearchPaths(TFunctionRef<void (FStringView Path)> Callback) const
```

AST · строки 182–190

```
185 Объявляет — FReadScopeLock _(CustomSymbolSearchPathsLock);
186 Вызывает Algo::ForEach(CustomSymbolSearchPaths, Callback)
189 Вызывает Algo::ForEach(ConfigSymbolSearchPaths, Callback)
```

<a id="sym-986883"></a>

## TraceServices::FDbgHelpResolver::OnAnalysisComplete

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 194 · function

```
void TraceServices::FDbgHelpResolver::OnAnalysisComplete()
```

Выполняет присваивание bDrainThenStop из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–199

```
198 Записывает в bDrainThenStop значение true
```

<a id="sym-986884"></a>

## TraceServices::FDbgHelpResolver::SetupSyms

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 203 · function

```
bool TraceServices::FDbgHelpResolver::SetupSyms()
```

AST · строки 203–221

```
206 Объявляет — static UPTRINT BaseHandle = 0x493;
207 Записывает в Handle значение ++BaseHandle
210 Объявляет — ULONG SymOpts = 0;
211 Обновляет SymOpts операцией |= с SYMOPT_LOAD_LINES
212 Обновляет SymOpts операцией |= с SYMOPT_OMAP_FIND_NEAREST
214 Обновляет SymOpts операцией |= с SYMOPT_EXACT_SYMBOLS
215 Обновляет SymOpts операцией |= с SYMOPT_IGNORE_NT_SYMPATH
216 Обновляет SymOpts операцией |= с SYMOPT_UNDNAME
218 Вызывает SymSetOptions(SymOpts)
220 Возвращает SymInitialize((HANDLE)Handle, NULL, FALSE)
```

<a id="sym-986885"></a>

## TraceServices::FDbgHelpResolver::FreeSyms

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 225 · function

```
void TraceServices::FDbgHelpResolver::FreeSyms() const
```

AST · строки 225–229

```
228 Вызывает SymCleanup((HANDLE)Handle)
```

<a id="sym-986886"></a>

## TraceServices::FDbgHelpResolver::Run

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 233 · function

```
uint32 TraceServices::FDbgHelpResolver::Run()
```

AST · строки 233–272

```
235 Объявляет — const bool bInitialized = SetupSyms();
237 Цикл с условием — while (bInitialized && bRunWorkerThread)
240   Цикл с условием — while (!LoadSymbolsQueue.IsEmpty() && bRunWorkerThread)
242     Объявляет — FQueuedModule Item;
243     Если (LoadSymbolsQueue.Dequeue(Item))
245       Вызывает LoadModuleSymbols(Item.Module, Item.Path, Item.ImageId)
250   Цикл с условием — while (!ResolveQueue.IsEmpty() && LoadSymbolsQueue.IsEmpty() && bRunWorkerThread)
252     Объявляет — FQueuedAddress Item;
253     Если (ResolveQueue.Dequeue(Item))
255       Вызывает ResolveSymbol(Item.Address, *Item.Target)
259   Если (bDrainThenStop && ResolveQueue.IsEmpty() && LoadSymbolsQueue.IsEmpty())
261     Записывает в bRunWorkerThread значение false
265   Вызывает FPlatformProcess::Sleep(0.2f)
269 Вызывает FreeSyms()
271 Возвращает 0
```

<a id="sym-986887"></a>

## TraceServices::FDbgHelpResolver::Start

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 276 · function

```
void TraceServices::FDbgHelpResolver::Start()
```

AST · строки 276–281

```
279 Записывает в bRunWorkerThread значение true
280 Записывает в Thread значение FRunnableThread::Create(this, TEXT("DbgHelpWorker"), 0, TPri_Normal)
```

<a id="sym-986888"></a>

## TraceServices::FDbgHelpResolver::Stop

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 285 · function

```
void TraceServices::FDbgHelpResolver::Stop()
```

Выполняет присваивание bRunWorkerThread из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–288

```
287 Записывает в bRunWorkerThread значение false
```

<a id="sym-986889"></a>

## TraceServices::FDbgHelpResolver::GetModuleEntry

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 292 · function

```
FDbgHelpResolver::FModuleEntry * TraceServices::FDbgHelpResolver::GetModuleEntry(FModule * Module) const
```

AST · строки 292–303

```
294 Объявляет — FReadScopeLock _(ModulesLock);
295 Перебор — for (FModuleEntry* Entry : SortedModules)
297   Если (Entry->Module == Module)
299     Возвращает Entry
302 Возвращает nullptr
```

<a id="sym-986890"></a>

## TraceServices::FDbgHelpResolver::GetModuleForAddress

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 307 · function

```
FDbgHelpResolver::FModuleEntry * TraceServices::FDbgHelpResolver::GetModuleForAddress(uint64 Address) const
```

AST · строки 307–316

```
309 Объявляет — FReadScopeLock _(ModulesLock);
310 Объявляет — const int32 EntryIdx = Algo::LowerBoundBy(SortedModules, Address, [](const FModuleEntry* Entry) { return Entry->Module->Base; }) - 1;
311 Если (EntryIdx < 0 || EntryIdx >= SortedModules.Num())
313   Возвращает nullptr
315 Возвращает SortedModules[EntryIdx]
```

<a id="sym-986891"></a>

## TraceServices::FDbgHelpResolver::GetModuleForAddress::__anon58ad849f0202

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 310 · function

```
TraceServices::FDbgHelpResolver::GetModuleForAddress::__anon58ad849f0202(const FModuleEntry* Entry)
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — []
310 Возвращает Entry->Module->Base
```

<a id="sym-986892"></a>

## TraceServices::FDbgHelpResolver::UpdateResolvedSymbol

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 320 · function

```
void TraceServices::FDbgHelpResolver::UpdateResolvedSymbol(FResolvedSymbol & Symbol,ESymbolQueryResult Result,const TCHAR * Module,const TCHAR * Name,const TCHAR * File,uint16 Line)
```

AST · строки 320–327

```
322 Записывает в Symbol.Module значение Module
323 Записывает в Symbol.Name значение Name
324 Записывает в Symbol.File значение File
325 Записывает в Symbol.Line значение Line
326 Вызывает Symbol.Result.store(Result, std::memory_order_release)
```

<a id="sym-986893"></a>

## TraceServices::FDbgHelpResolver::ResolveSymbol

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 331 · function

```
void TraceServices::FDbgHelpResolver::ResolveSymbol(uint64 Address,FResolvedSymbol & Target)
```

AST · строки 331–420

```
333 Если (Target.Result.load() == ESymbolQueryResult::OK)
335   Операция — ++AlreadyResolvedSymbols
336   Завершает вызов без значения
339 Объявляет — FModuleEntry* Entry = GetModuleForAddress(Address);
340 Если (!Entry)
342   Вызывает UE_LOGF(LogDbgHelp, Warning, "No module mapped to address 0x%llX.", Address)
343   Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::NotFound, GUnknownModuleTextDbgHelp, GUnknownModuleTextDbgHelp, GUnknownModuleTextDbgHelp, 0)
349   Вызывает SymbolFilter.Update(Target)
350   Операция — ++NoModuleSymbols
351   Завершает вызов без значения
353 Объявляет — FModule* Module = Entry->Module;
355 Операция — ++Module->Stats.Discovered
357 Объявляет — const EModuleStatus ModuleStatus = Module->Status.load();
358 Если (ModuleStatus != EModuleStatus::Loaded)
360   Операция — ++Module->Stats.Failed
361   Вызывает UpdateResolvedSymbol(Target, ModuleStatus == EModuleStatus::VersionMismatch ? ESymbolQueryResult::Mismatch : ESymbolQueryResult::NotLoaded, GUnknownModuleTextDbgHelp, GUnknownModuleTextDbgHelp, GUnknownModuleTextDbgHelp, 0)
367   Вызывает SymbolFilter.Update(Target)
368   Завершает вызов без значения
371 Объявляет — uint8 InfoBuffer[sizeof(SYMBOL_INFOW) + (MaxNameLen + 1) * sizeof(TCHAR)];
372 Объявляет — SYMBOL_INFOW* Info = (SYMBOL_INFOW*)InfoBuffer;
373 Записывает в Info->SizeOfStruct значение sizeof(SYMBOL_INFOW)
374 Записывает в Info->MaxNameLen значение MaxNameLen
377 Если (!SymFromAddrW((HANDLE)Handle, Address, NULL, Info))
379   Операция — ++Module->Stats.Failed
380   Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::NotFound, Module->Name, GUnknownModuleTextDbgHelp, GUnknownModuleTextDbgHelp, 0)
386   Вызывает SymbolFilter.Update(Target)
387   Завершает вызов без значения
390 Объявляет — const TCHAR* SymbolNameStr = Session.StoreString(Info->Name);
393 Объявляет — DWORD dwDisplacement;
394 Объявляет — IMAGEHLP_LINEW64 Line;
395 Записывает в Line.SizeOfStruct значение sizeof(IMAGEHLP_LINEW64)
397 Если (!SymGetLineFromAddrW64((HANDLE)Handle, Address, &dwDisplacement, &Line))
399   Операция — ++Module->Stats.Failed
400   Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::OK, Module->Name, SymbolNameStr, GUnknownModuleTextDbgHelp, 0)
406   Вызывает SymbolFilter.Update(Target)
407   Завершает вызов без значения
410 Объявляет — const TCHAR* SymbolFileStr = Session.StoreString(Line.FileName);
412 Операция — ++Module->Stats.Resolved
413 Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::OK, Module->Name, SymbolNameStr, SymbolFileStr, static_cast<uint16>(Line.LineNumber))
419 Вызывает SymbolFilter.Update(Target)
```

<a id="sym-986894"></a>

## TraceServices::FDbgHelpResolver::LoadModuleSymbols

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 424 · function

```
void TraceServices::FDbgHelpResolver::LoadModuleSymbols(FModule * Module,const TCHAR * OverrideSearchPath,const TArrayView<const uint8> ImageId)
```

AST · строки 424–546

```
426 Вызывает check(Module)
428 Объявляет — const uint64 Base = Module->Base;
429 Объявляет — const uint32 Size = Module->Size;
433 Объявляет — TStringBuilder<1024> UserSearchPath;
435 Если (OverrideSearchPath && *OverrideSearchPath != TEXT('\0'))
437   Вызывает UserSearchPath.Append(OverrideSearchPath)
438   Вызывает UserSearchPath.AppendChar(TEXT(';'))
440 Иначе
444   Объявляет — FReadScopeLock _(CustomSymbolSearchPathsLock);
445   Вызывает Algo::ForEach(CustomSymbolSearchPaths, [&UserSearchPath](const FString& Path) { if (!Path.IsEmpty()) { UserSearchPath.Append(Path); UserSearchPath.AppendChar(TEXT(';')); } })
457   Объявляет — FString ModuleNamePath = FPaths::GetPath(Module->FullName);
458   Вызывает FPaths::NormalizeDirectoryName(ModuleNamePath)
459   Если (!ModuleNamePath.IsEmpty())
461     Вызывает UserSearchPath.Append(ModuleNamePath)
462     Вызывает UserSearchPath.AppendChar(TEXT(';'))
468   Вызывает Algo::ForEach(ConfigSymbolSearchPaths, [&UserSearchPath](const FString& Path) { if (!Path.IsEmpty()) { UserSearchPath.Append(Path); UserSearchPath.AppendChar(TEXT(';')); } })
479 Если (!SymSetSearchPathW((HANDLE)Handle, UserSearchPath.ToString()))
481   Вызывает UE_LOGF(LogDbgHelp, Warning, "Unable to set symbol search path to '%ls'.", UserSearchPath.ToString())
483 Объявляет — TCHAR OutPath[1024];
484 Вызывает SymGetSearchPathW((HANDLE) Handle, OutPath, 1024)
485 Вызывает UE_LOGF(LogDbgHelp, Display, "Search path: %ls", OutPath)
489 Объявляет — const DWORD64 LoadedBaseAddress = SymLoadModuleExW((HANDLE)Handle, NULL, Module->Name, NULL, Base, Size, NULL, 0);
490 Объявляет — const bool bModuleLoaded = Base == LoadedBaseAddress;
491 Объявляет — bool bPdbLoaded = true;
492 Объявляет — bool bPdbMatchesImage = true;
493 Объявляет — IMAGEHLP_MODULEW ModuleInfo;
495 Если (bModuleLoaded)
497   Записывает в ModuleInfo.SizeOfStruct значение sizeof(IMAGEHLP_MODULEW)
498   Вызывает SymGetModuleInfoW((HANDLE)Handle, Base, &ModuleInfo)
500   Если (ModuleInfo.SymType != SymPdb)
502     Записывает в bPdbLoaded значение false
505   Иначе
505     Если (!ImageId.IsEmpty())
508       Операция — static_assert(sizeof(FGuid) == 16, "Expected 16 byte FGuid");
509       Вызывает check(ImageId.Num() == 20)
510       Объявляет — const FGuid* ModuleGuid = (FGuid*) ImageId.GetData();
511       Объявляет — const FGuid* PdbGuid = (FGuid*) &ModuleInfo.PdbSig70;
512       Записывает в bPdbMatchesImage значение *ModuleGuid == *PdbGuid
516 Объявляет — TStringBuilder<256> StatusMessage;
517 Объявляет — EModuleStatus Status;
518 Если (!bModuleLoaded || !bPdbLoaded)
522   Вызывает SymUnloadModule((HANDLE)Handle, Base)
523   Вызывает StatusMessage.Appendf(TEXT("Unable to load symbols for %s"), Module->Name)
524   Записывает в Status значение EModuleStatus::Failed
525   Операция — ++ModulesFailed
527 Иначе
527   Если (!bPdbMatchesImage)
531     Вызывает SymUnloadModule((HANDLE)Handle, Base)
532     Вызывает StatusMessage.Appendf(TEXT("Unable to load symbols for %s, pdb signature does not match."), Module->Name)
533     Записывает в Status значение EModuleStatus::VersionMismatch
534     Операция — ++ModulesFailed
536   Иначе
538     Вызывает StatusMessage.Appendf(TEXT("Loaded symbols for %s from %s."), Module->Name, ModuleInfo.LoadedPdbName)
539     Записывает в Status значение EModuleStatus::Loaded
540     Операция — ++ModulesLoaded
544 Записывает в Module->StatusMessage значение Session.StoreString(StatusMessage.ToView())
545 Вызывает Module->Status.store(Status)
```

<a id="sym-986895"></a>

## TraceServices::FDbgHelpResolver::LoadModuleSymbols::__anon58ad849f0302

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 447 · function

```
TraceServices::FDbgHelpResolver::LoadModuleSymbols::__anon58ad849f0302(const FString& Path)
```

Лямбда AST · строки 447–453

```
446 Захват лямбды — [&UserSearchPath]
448 Если (!Path.IsEmpty())
450   Вызывает UserSearchPath.Append(Path)
451   Вызывает UserSearchPath.AppendChar(TEXT(';'))
```

<a id="sym-986896"></a>

## TraceServices::FDbgHelpResolver::LoadModuleSymbols::__anon58ad849f0402

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.cpp, строка 470 · function

```
TraceServices::FDbgHelpResolver::LoadModuleSymbols::__anon58ad849f0402(const FString& Path)
```

Лямбда AST · строки 470–476

```
469 Захват лямбды — [&UserSearchPath]
471 Если (!Path.IsEmpty())
473   Вызывает UserSearchPath.Append(Path)
474   Вызывает UserSearchPath.AppendChar(TEXT(';'))
```

<a id="sym-986897"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDbgHelp,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-986898"></a>

## TraceServices::FDbgHelpResolver::FDbgHelpResolver

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 28 · prototype

```
TraceServices::FDbgHelpResolver::FDbgHelpResolver(IAnalysisSession & InSession,IResolvedSymbolFilter & InSymbolFilter)
```

[Разбор связанной реализации](symbols-0987.md#sym-986874)

<a id="sym-986899"></a>

## TraceServices::FDbgHelpResolver::~FDbgHelpResolver

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 29 · prototype

```
TraceServices::FDbgHelpResolver::~FDbgHelpResolver()
```

[Разбор связанной реализации](symbols-0987.md#sym-986875)

<a id="sym-986900"></a>

## TraceServices::FDbgHelpResolver::Start

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 31 · prototype

```
void TraceServices::FDbgHelpResolver::Start()
```

[Разбор связанной реализации](symbols-0987.md#sym-986887)

<a id="sym-986901"></a>

## TraceServices::FDbgHelpResolver::QueueModuleLoad

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 32 · prototype

```
void TraceServices::FDbgHelpResolver::QueueModuleLoad(const uint8 * ImageId,uint32 ImageIdSize,FModule * Module)
```

[Разбор связанной реализации](symbols-0987.md#sym-986876)

<a id="sym-986902"></a>

## TraceServices::FDbgHelpResolver::QueueModuleReload

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 33 · prototype

```
void TraceServices::FDbgHelpResolver::QueueModuleReload(FModule * Module,const TCHAR * Path,TFunction<void (SymbolArray &)> ResolveOnSuccess)
```

[Разбор связанной реализации](symbols-0987.md#sym-986878)

<a id="sym-986903"></a>

## TraceServices::FDbgHelpResolver::QueueSymbolResolve

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 34 · prototype

```
void TraceServices::FDbgHelpResolver::QueueSymbolResolve(uint64 Address,FResolvedSymbol * Symbol)
```

[Разбор связанной реализации](symbols-0987.md#sym-986879)

<a id="sym-986904"></a>

## TraceServices::FDbgHelpResolver::OnAnalysisComplete

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 35 · prototype

```
void TraceServices::FDbgHelpResolver::OnAnalysisComplete()
```

[Разбор связанной реализации](symbols-0987.md#sym-986883)

<a id="sym-986905"></a>

## TraceServices::FDbgHelpResolver::GetStats

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 36 · prototype

```
void TraceServices::FDbgHelpResolver::GetStats(IModuleProvider::FStats * OutStats) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986880)

<a id="sym-986906"></a>

## TraceServices::FDbgHelpResolver::HasFinishedResolving

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 37 · prototype

```
bool TraceServices::FDbgHelpResolver::HasFinishedResolving() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986881)

<a id="sym-986907"></a>

## TraceServices::FDbgHelpResolver::EnumerateSymbolSearchPaths

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 38 · prototype

```
void TraceServices::FDbgHelpResolver::EnumerateSymbolSearchPaths(TFunctionRef<void (FStringView Path)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986882)

<a id="sym-986908"></a>

## TraceServices::FDbgHelpResolver::SetupSyms

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 64 · prototype

```
bool TraceServices::FDbgHelpResolver::SetupSyms()
```

[Разбор связанной реализации](symbols-0987.md#sym-986884)

<a id="sym-986909"></a>

## TraceServices::FDbgHelpResolver::FreeSyms

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 65 · prototype

```
void TraceServices::FDbgHelpResolver::FreeSyms() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986885)

<a id="sym-986910"></a>

## TraceServices::FDbgHelpResolver::Run

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 66 · prototype

```
uint32 TraceServices::FDbgHelpResolver::Run()
```

[Разбор связанной реализации](symbols-0987.md#sym-986886)

<a id="sym-986911"></a>

## TraceServices::FDbgHelpResolver::Stop

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 67 · prototype

```
void TraceServices::FDbgHelpResolver::Stop()
```

[Разбор связанной реализации](symbols-0987.md#sym-986888)

<a id="sym-986912"></a>

## TraceServices::FDbgHelpResolver::GetModuleEntry

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 68 · prototype

```
FModuleEntry * TraceServices::FDbgHelpResolver::GetModuleEntry(FModule * Module) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986889)

<a id="sym-986913"></a>

## TraceServices::FDbgHelpResolver::GetModuleForAddress

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 69 · prototype

```
FModuleEntry * TraceServices::FDbgHelpResolver::GetModuleForAddress(uint64 Address) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986890)

<a id="sym-986914"></a>

## TraceServices::FDbgHelpResolver::UpdateResolvedSymbol

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 70 · prototype

```
void TraceServices::FDbgHelpResolver::UpdateResolvedSymbol(FResolvedSymbol & Symbol,ESymbolQueryResult Result,const TCHAR * Module,const TCHAR * Name,const TCHAR * File,uint16 Line)
```

[Разбор связанной реализации](symbols-0987.md#sym-986892)

<a id="sym-986915"></a>

## TraceServices::FDbgHelpResolver::ResolveSymbol

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 71 · prototype

```
void TraceServices::FDbgHelpResolver::ResolveSymbol(uint64 Address,FResolvedSymbol & Target)
```

[Разбор связанной реализации](symbols-0987.md#sym-986893)

<a id="sym-986916"></a>

## TraceServices::FDbgHelpResolver::LoadModuleSymbols

Source/Developer/TraceServices/Private/Model/DbgHelpResolver.h, строка 72 · prototype

```
void TraceServices::FDbgHelpResolver::LoadModuleSymbols(FModule * Module,const TCHAR * Path,const TArrayView<const uint8> ImageId)
```

[Разбор связанной реализации](symbols-0987.md#sym-986894)

<a id="sym-986917"></a>

## TraceServices::FDefinitionProvider::FDefinitionProvider

Source/Developer/TraceServices/Private/Model/DefinitionProvider.cpp, строка 12 · function

```
TraceServices::FDefinitionProvider::FDefinitionProvider(IAnalysisSession * InSession)
```

AST · строки 12–15

```
13 Инициализирует — : PageRemain(0)
14 Пустое тело функции.
```

<a id="sym-986918"></a>

## TraceServices::FDefinitionProvider::~FDefinitionProvider

Source/Developer/TraceServices/Private/Model/DefinitionProvider.cpp, строка 19 · function

```
TraceServices::FDefinitionProvider::~FDefinitionProvider()
```

AST · строки 19–25

```
21 Перебор — for (uint8* Page : Pages)
23   Вызывает FMemory::Free(Page)
```

<a id="sym-986919"></a>

## TraceServices::FDefinitionProvider::AddEntry

Source/Developer/TraceServices/Private/Model/DefinitionProvider.cpp, строка 29 · function

```
void TraceServices::FDefinitionProvider::AddEntry(uint64 Hash,const void * Ptr)
```

Передаёт управление Definitions.Add с аргументами Hash, Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Definitions.Add(Hash, Ptr)
```

<a id="sym-986920"></a>

## TraceServices::FDefinitionProvider::FindEntry

Source/Developer/TraceServices/Private/Model/DefinitionProvider.cpp, строка 36 · function

```
const void * TraceServices::FDefinitionProvider::FindEntry(uint64 Hash) const
```

Возвращает результат Definitions.FindRef с аргументами Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Definitions.FindRef(Hash)
```

<a id="sym-986921"></a>

## TraceServices::FDefinitionProvider::Allocate

Source/Developer/TraceServices/Private/Model/DefinitionProvider.cpp, строка 43 · function

```
void * TraceServices::FDefinitionProvider::Allocate(uint32 Size,uint32 Alignment)
```

AST · строки 43–60

```
45 Вызывает check(Size)
46 Вызывает check(Size <= PageSize)
47 Объявляет — uint8* Dest = nullptr;
48 Если (PageRemain > Size)
50   Записывает в Dest значение Pages.Last() + (PageSize - PageRemain)
52 Иначе
54   Записывает в Dest значение (uint8*)FMemory::MallocZeroed(PageSize)
55   Вызывает Pages.Add(Dest)
56   Записывает в PageRemain значение PageSize
58 Обновляет PageRemain операцией -= с Size
59 Возвращает Dest
```

<a id="sym-986922"></a>

## TraceServices::GetDefinitionProviderName

Source/Developer/TraceServices/Private/Model/DefinitionProvider.cpp, строка 64 · function

```
FName TraceServices::GetDefinitionProviderName()
```

AST · строки 64–68

```
66 Объявляет — static const FName Name("DefinitionProvider");
67 Возвращает Name
```

<a id="sym-986923"></a>

## TraceServices::ReadDefinitionProvider

Source/Developer/TraceServices/Private/Model/DefinitionProvider.cpp, строка 72 · function

```
const IDefinitionProvider * TraceServices::ReadDefinitionProvider(const IAnalysisSession & Session)
```

AST · строки 72–75

```
74 Возвращает Session.ReadProvider<IDefinitionProvider>(GetDefinitionProviderName())
```

<a id="sym-986924"></a>

## TraceServices::EditDefinitionProvider

Source/Developer/TraceServices/Private/Model/DefinitionProvider.cpp, строка 79 · function

```
IDefinitionProvider * TraceServices::EditDefinitionProvider(IAnalysisSession & Session)
```

AST · строки 79–82

```
81 Возвращает Session.EditProvider<IDefinitionProvider>(GetDefinitionProviderName())
```

<a id="sym-986925"></a>

## TraceServices::FDefinitionProvider::FDefinitionProvider

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 18 · prototype

```
TraceServices::FDefinitionProvider::FDefinitionProvider(IAnalysisSession * InSession)
```

[Разбор связанной реализации](symbols-0987.md#sym-986917)

<a id="sym-986926"></a>

## TraceServices::FDefinitionProvider::~FDefinitionProvider

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 19 · prototype

```
TraceServices::FDefinitionProvider::~FDefinitionProvider()
```

[Разбор связанной реализации](symbols-0987.md#sym-986918)

<a id="sym-986927"></a>

## TraceServices::FDefinitionProvider::BeginRead

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 21 · function

```
void TraceServices::FDefinitionProvider::BeginRead() const
```

Передаёт управление Lock.ReadLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Lock.ReadLock()
```

<a id="sym-986928"></a>

## TraceServices::FDefinitionProvider::EndRead

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 22 · function

```
void TraceServices::FDefinitionProvider::EndRead() const
```

Передаёт управление Lock.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает Lock.ReadUnlock()
```

<a id="sym-986929"></a>

## TraceServices::FDefinitionProvider::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 23 · function

```
void TraceServices::FDefinitionProvider::ReadAccessCheck() const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-986930"></a>

## TraceServices::FDefinitionProvider::BeginEdit

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 25 · function

```
void TraceServices::FDefinitionProvider::BeginEdit() const
```

Передаёт управление Lock.WriteLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает Lock.WriteLock()
```

<a id="sym-986931"></a>

## TraceServices::FDefinitionProvider::EndEdit

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 26 · function

```
void TraceServices::FDefinitionProvider::EndEdit() const
```

Передаёт управление Lock.WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает Lock.WriteUnlock()
```

<a id="sym-986932"></a>

## TraceServices::FDefinitionProvider::EditAccessCheck

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 27 · function

```
void TraceServices::FDefinitionProvider::EditAccessCheck() const
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-986933"></a>

## TraceServices::FDefinitionProvider::AddEntry

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 30 · prototype

```
void TraceServices::FDefinitionProvider::AddEntry(uint64 Hash,const void * Ptr)
```

[Разбор связанной реализации](symbols-0987.md#sym-986919)

<a id="sym-986934"></a>

## TraceServices::FDefinitionProvider::FindEntry

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 31 · prototype

```
const void * TraceServices::FDefinitionProvider::FindEntry(uint64 Hash) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986920)

<a id="sym-986935"></a>

## TraceServices::FDefinitionProvider::Allocate

Source/Developer/TraceServices/Private/Model/DefinitionProvider.h, строка 32 · prototype

```
void * TraceServices::FDefinitionProvider::Allocate(uint32 Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-0987.md#sym-986921)

<a id="sym-986936"></a>

## TraceServices::FDiagnosticsProvider::FDiagnosticsProvider

Source/Developer/TraceServices/Private/Model/Diagnostics.cpp, строка 10 · function

```
TraceServices::FDiagnosticsProvider::FDiagnosticsProvider(IAnalysisSession & InSession)
```

AST · строки 10–13

```
11 Инициализирует — : Session(InSession)
12 Пустое тело функции.
```

<a id="sym-986937"></a>

## TraceServices::FDiagnosticsProvider::SetSessionInfo

Source/Developer/TraceServices/Private/Model/Diagnostics.cpp, строка 15 · function

```
void TraceServices::FDiagnosticsProvider::SetSessionInfo(const FSessionInfo & InSessionInfo)
```

AST · строки 15–20

```
17 Вызывает Session.WriteAccessCheck()
18 Записывает в SessionInfo значение InSessionInfo
19 Записывает в bIsSessionInfoAvailable значение true
```

<a id="sym-986938"></a>

## TraceServices::FDiagnosticsProvider::IsSessionInfoAvailable

Source/Developer/TraceServices/Private/Model/Diagnostics.cpp, строка 22 · function

```
bool TraceServices::FDiagnosticsProvider::IsSessionInfoAvailable() const
```

AST · строки 22–26

```
24 Вызывает Session.ReadAccessCheck()
25 Возвращает bIsSessionInfoAvailable
```

<a id="sym-986939"></a>

## TraceServices::FDiagnosticsProvider::GetSessionInfo

Source/Developer/TraceServices/Private/Model/Diagnostics.cpp, строка 28 · function

```
const FSessionInfo & TraceServices::FDiagnosticsProvider::GetSessionInfo() const
```

Границы Ctags · строки 28–32

```
30 Вызывает Session.ReadAccessCheck()
31 Возвращает SessionInfo
```

<a id="sym-986940"></a>

## TraceServices::GetDiagnosticsProviderName

Source/Developer/TraceServices/Private/Model/Diagnostics.cpp, строка 34 · function

```
FName TraceServices::GetDiagnosticsProviderName()
```

AST · строки 34–38

```
36 Объявляет — static const FName Name("DiagnosticsProvider");
37 Возвращает Name
```

<a id="sym-986941"></a>

## TraceServices::ReadDiagnosticsProvider

Source/Developer/TraceServices/Private/Model/Diagnostics.cpp, строка 40 · function

```
const IDiagnosticsProvider * TraceServices::ReadDiagnosticsProvider(const IAnalysisSession & Session)
```

AST · строки 40–43

```
42 Возвращает Session.ReadProvider<IDiagnosticsProvider>(GetDiagnosticsProviderName())
```

<a id="sym-986942"></a>

## TraceServices::FDiagnosticsProvider::FDiagnosticsProvider

Source/Developer/TraceServices/Private/Model/DiagnosticsPrivate.h, строка 13 · prototype

```
TraceServices::FDiagnosticsProvider::FDiagnosticsProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986936)

<a id="sym-986943"></a>

## TraceServices::FDiagnosticsProvider::~FDiagnosticsProvider

Source/Developer/TraceServices/Private/Model/DiagnosticsPrivate.h, строка 14 · prototype

```
TraceServices::FDiagnosticsProvider::~FDiagnosticsProvider()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-986944"></a>

## TraceServices::FDiagnosticsProvider::IsSessionInfoAvailable

Source/Developer/TraceServices/Private/Model/DiagnosticsPrivate.h, строка 16 · prototype

```
bool TraceServices::FDiagnosticsProvider::IsSessionInfoAvailable() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986938)

<a id="sym-986945"></a>

## TraceServices::FDiagnosticsProvider::GetSessionInfo

Source/Developer/TraceServices/Private/Model/DiagnosticsPrivate.h, строка 17 · prototype

```
const FSessionInfo & TraceServices::FDiagnosticsProvider::GetSessionInfo() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986939)

<a id="sym-986946"></a>

## TraceServices::FDiagnosticsProvider::SetSessionInfo

Source/Developer/TraceServices/Private/Model/DiagnosticsPrivate.h, строка 18 · prototype

```
void TraceServices::FDiagnosticsProvider::SetSessionInfo(const FSessionInfo & InSessionInfo)
```

[Разбор связанной реализации](symbols-0987.md#sym-986937)

<a id="sym-986947"></a>

## TraceServices::FFileActivityProvider::FFileActivityProvider

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 11 · function

```
TraceServices::FFileActivityProvider::FFileActivityProvider(IAnalysisSession & InSession)
```

AST · строки 11–35

```
12 Инициализирует — : Session(InSession) , Files(InSession.GetLinearAllocator(), 1024) , FileActivities(InSession.GetLinearAllocator(), 1024) , FileActivityTable(FileActivities)
17 Вызывает FileActivityTable.EditLayout(). AddColumn<const TCHAR*>([](const FFileActivity& Row) { return Row.File ? Row.File->Path : TEXT("N/A"); }, TEXT("File")). AddColumn(&FFileActivity::StartTime, TEXT("StartTime")). AddColumn(&FFileActivity::EndTime, TEXT("EndTime")). AddColumn(&FFileActivity::ThreadId, TEXT("ThreadId")). AddColumn<const TCHAR*>([](const FFileActivity& Row) { return GetFileActivityTypeString(Row.ActivityType); }, TEXT("Type")). AddColumn(&FFileActivity::Offset, TEXT("Offset")). AddColumn(&FFileActivity::Size, TEXT("Size")). AddColumn(&FFileActivity::ActualSize, TEXT("ActualSize")). AddColumn(&FFileActivity::Failed, TEXT("Failed"))
```

<a id="sym-986948"></a>

## TraceServices::FFileActivityProvider::FFileActivityProvider::__anon8046e9e40102

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 19 · function

```
TraceServices::FFileActivityProvider::FFileActivityProvider::__anon8046e9e40102(const FFileActivity& Row)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — []
20 Возвращает Row.File ? Row.File->Path : TEXT("N/A")
```

<a id="sym-986949"></a>

## TraceServices::FFileActivityProvider::FFileActivityProvider::__anon8046e9e40202

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 27 · function

```
TraceServices::FFileActivityProvider::FFileActivityProvider::__anon8046e9e40202(const FFileActivity& Row)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Возвращает GetFileActivityTypeString(Row.ActivityType)
```

<a id="sym-986950"></a>

## TraceServices::FFileActivityProvider::EnumerateFileActivity

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 37 · function

```
void TraceServices::FFileActivityProvider::EnumerateFileActivity(TFunctionRef<bool (const FFileInfo &,const Timeline &)> Callback) const
```

AST · строки 37–47

```
39 Цикл — for (uint64 FileIndex = 0, FileCount = Files.Num(); FileIndex < FileCount; ++FileIndex)
41   Объявляет — const FFileInfoInternal& FileInfoInternal = Files[FileIndex];
42   Если (!Callback(FileInfoInternal.FileInfo, *FileInfoInternal.ActivityTimeline))
44     Завершает вызов без значения
```

<a id="sym-986951"></a>

## TraceServices::FFileActivityProvider::GetFileActivityTable

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 49 · function

```
const ITable<FFileActivity> & TraceServices::FFileActivityProvider::GetFileActivityTable() const
```

Границы Ctags · строки 49–52

```
51 Возвращает FileActivityTable
```

<a id="sym-986952"></a>

## TraceServices::FFileActivityProvider::GetFileIndex

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 54 · function

```
uint32 TraceServices::FFileActivityProvider::GetFileIndex(const TCHAR * Path)
```

AST · строки 54–62

```
56 Объявляет — uint32 FileIndex = static_cast<uint32>(Files.Num());
57 Объявляет — FFileInfoInternal& FileInfo = Files.PushBack();
58 Записывает в FileInfo.FileInfo.Id значение FileIndex
59 Записывает в FileInfo.FileInfo.Path значение Session.StoreString(Path)
60 Записывает в FileInfo.ActivityTimeline значение MakeShared<TimelineInternal>(Session.GetLinearAllocator())
61 Возвращает FileIndex
```

<a id="sym-986953"></a>

## TraceServices::FFileActivityProvider::GetUnknownFileIndex

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 64 · function

```
uint32 TraceServices::FFileActivityProvider::GetUnknownFileIndex()
```

AST · строки 64–67

```
66 Возвращает GetFileIndex(TEXT("Unknown"))
```

<a id="sym-986954"></a>

## TraceServices::FFileActivityProvider::BeginActivity

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 69 · function

```
uint64 TraceServices::FFileActivityProvider::BeginActivity(uint32 FileIndex,EFileActivityType Type,uint32 ThreadId,uint64 Offset,uint64 Size,double Time)
```

AST · строки 69–85

```
71 Объявляет — FFileInfoInternal& FileInfo = Files[FileIndex];
72 Объявляет — FFileActivity& FileActivity = FileActivities.PushBack();
73 Записывает в FileActivity.File значение &FileInfo.FileInfo
74 Записывает в FileActivity.Offset значение Offset
75 Записывает в FileActivity.Size значение Size
76 Записывает в FileActivity.ActualSize значение 0
77 Записывает в FileActivity.StartTime значение Time
78 Записывает в FileActivity.EndTime значение std::numeric_limits<double>::infinity()
79 Записывает в FileActivity.ThreadId значение ThreadId
80 Записывает в FileActivity.Failed значение false
81 Записывает в FileActivity.ActivityType значение Type
82 Записывает в FileActivity.FileHandle значение uint64(-1)
83 Записывает в FileActivity.ReadWriteHandle значение uint64(-1)
84 Возвращает FileInfo.ActivityTimeline->AppendBeginEvent(Time, &FileActivity)
```

<a id="sym-986955"></a>

## TraceServices::FFileActivityProvider::EndActivity

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 87 · function

```
void TraceServices::FFileActivityProvider::EndActivity(uint32 FileIndex,uint64 ActivityIndex,uint64 ActualSize,double Time,bool Failed)
```

AST · строки 87–94

```
89 Объявляет — FFileInfoInternal& FileInfo = Files[FileIndex];
90 Объявляет — FFileActivity* Activity = FileInfo.ActivityTimeline->EndEvent(ActivityIndex, Time);
91 Записывает в Activity->ActualSize значение ActualSize
92 Записывает в Activity->EndTime значение Time
93 Записывает в Activity->Failed значение Failed
```

<a id="sym-986956"></a>

## TraceServices::FFileActivityProvider::SetActivityFileHandle

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 96 · function

```
void TraceServices::FFileActivityProvider::SetActivityFileHandle(uint32 FileIndex,uint64 ActivityIndex,uint64 FileHandle)
```

AST · строки 96–101

```
98 Объявляет — FFileInfoInternal& FileInfo = Files[FileIndex];
99 Объявляет — FFileActivity* Activity = FileInfo.ActivityTimeline->GetEvent(ActivityIndex);
100 Записывает в Activity->FileHandle значение FileHandle
```

<a id="sym-986957"></a>

## TraceServices::FFileActivityProvider::SetActivityReadWriteHandle

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 103 · function

```
void TraceServices::FFileActivityProvider::SetActivityReadWriteHandle(uint32 FileIndex,uint64 ActivityIndex,uint64 ReadWriteHandle)
```

AST · строки 103–108

```
105 Объявляет — FFileInfoInternal& FileInfo = Files[FileIndex];
106 Объявляет — FFileActivity* Activity = FileInfo.ActivityTimeline->GetEvent(ActivityIndex);
107 Записывает в Activity->ReadWriteHandle значение ReadWriteHandle
```

<a id="sym-986958"></a>

## TraceServices::FFileActivityProvider::CheckActivityReadWriteHandle

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 110 · function

```
void TraceServices::FFileActivityProvider::CheckActivityReadWriteHandle(uint32 FileIndex,uint64 ActivityIndex,uint64 ReadWriteHandle)
```

AST · строки 110–115

```
112 Объявляет — FFileInfoInternal& FileInfo = Files[FileIndex];
113 Объявляет — FFileActivity* Activity = FileInfo.ActivityTimeline->GetEvent(ActivityIndex);
114 Вызывает check(Activity->ReadWriteHandle == ReadWriteHandle)
```

<a id="sym-986959"></a>

## TraceServices::FFileActivityProvider::GetFilePath

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 117 · function

```
const TCHAR * TraceServices::FFileActivityProvider::GetFilePath(uint32 FileIndex) const
```

AST · строки 117–120

```
119 Возвращает Files[FileIndex].FileInfo.Path
```

<a id="sym-986960"></a>

## TraceServices::GetFileActivityTypeString

Source/Developer/TraceServices/Private/Model/FileActivity.cpp, строка 122 · function

```
const TCHAR * TraceServices::GetFileActivityTypeString(EFileActivityType ActivityType)
```

AST · строки 122–136

```
124 Выбор ветви — switch (ActivityType)
126   Ветка FileActivityType_Open
127     Возвращает TEXT("Open")
128   Ветка FileActivityType_Close
129     Возвращает TEXT("Close")
130   Ветка FileActivityType_Read
131     Возвращает TEXT("Read")
132   Ветка FileActivityType_Write
133     Возвращает TEXT("Write")
135 Возвращает TEXT("Invalid")
```

<a id="sym-986961"></a>

## TraceServices::FFileActivityProvider::FFileActivityProvider

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 31 · prototype

```
TraceServices::FFileActivityProvider::FFileActivityProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986947)

<a id="sym-986962"></a>

## TraceServices::FFileActivityProvider::~FFileActivityProvider

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 32 · prototype

```
TraceServices::FFileActivityProvider::~FFileActivityProvider()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-986963"></a>

## TraceServices::FFileActivityProvider::EnumerateFileActivity

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 34 · prototype

```
void TraceServices::FFileActivityProvider::EnumerateFileActivity(TFunctionRef<bool (const FFileInfo &,const Timeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986950)

<a id="sym-986964"></a>

## TraceServices::FFileActivityProvider::GetFileActivityTable

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 35 · prototype

```
const ITable<FFileActivity> & TraceServices::FFileActivityProvider::GetFileActivityTable() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986951)

<a id="sym-986965"></a>

## TraceServices::FFileActivityProvider::GetFileIndex

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 36 · prototype

```
uint32 TraceServices::FFileActivityProvider::GetFileIndex(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0987.md#sym-986952)

<a id="sym-986966"></a>

## TraceServices::FFileActivityProvider::GetUnknownFileIndex

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 37 · prototype

```
uint32 TraceServices::FFileActivityProvider::GetUnknownFileIndex()
```

[Разбор связанной реализации](symbols-0987.md#sym-986953)

<a id="sym-986967"></a>

## TraceServices::FFileActivityProvider::BeginActivity

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 38 · prototype

```
uint64 TraceServices::FFileActivityProvider::BeginActivity(uint32 FileIndex,EFileActivityType Type,uint32 ThreadId,uint64 Offset,uint64 Size,double Time)
```

[Разбор связанной реализации](symbols-0987.md#sym-986954)

<a id="sym-986968"></a>

## TraceServices::FFileActivityProvider::EndActivity

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 39 · prototype

```
void TraceServices::FFileActivityProvider::EndActivity(uint32 FileIndex,uint64 ActivityIndex,uint64 ActualSize,double Time,bool Failed)
```

[Разбор связанной реализации](symbols-0987.md#sym-986955)

<a id="sym-986969"></a>

## TraceServices::FFileActivityProvider::SetActivityFileHandle

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 40 · prototype

```
void TraceServices::FFileActivityProvider::SetActivityFileHandle(uint32 FileIndex,uint64 ActivityIndex,uint64 FileHandle)
```

[Разбор связанной реализации](symbols-0987.md#sym-986956)

<a id="sym-986970"></a>

## TraceServices::FFileActivityProvider::SetActivityReadWriteHandle

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 41 · prototype

```
void TraceServices::FFileActivityProvider::SetActivityReadWriteHandle(uint32 FileIndex,uint64 ActivityIndex,uint64 ReadWriteHandle)
```

[Разбор связанной реализации](symbols-0987.md#sym-986957)

<a id="sym-986971"></a>

## TraceServices::FFileActivityProvider::CheckActivityReadWriteHandle

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 42 · prototype

```
void TraceServices::FFileActivityProvider::CheckActivityReadWriteHandle(uint32 FileIndex,uint64 ActivityIndex,uint64 ReadWriteHandle)
```

[Разбор связанной реализации](symbols-0987.md#sym-986958)

<a id="sym-986972"></a>

## TraceServices::FFileActivityProvider::GetFilePath

Source/Developer/TraceServices/Private/Model/FileActivity.h, строка 43 · prototype

```
const TCHAR * TraceServices::FFileActivityProvider::GetFilePath(uint32 FileIndex) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986959)

<a id="sym-986973"></a>

## TraceServices::FFrameProvider::FFrameProvider

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 14 · function

```
TraceServices::FFrameProvider::FFrameProvider(IAnalysisSession & InSession)
```

AST · строки 14–21

```
15 Инициализирует — : Session(InSession)
17 Цикл — for (int32 FrameType = 0; FrameType < TraceFrameType_Count; ++FrameType)
19   Вызывает Frames.Emplace(Session.GetLinearAllocator(), 65536)
```

<a id="sym-986974"></a>

## TraceServices::FFrameProvider::GetFrameCount

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 23 · function

```
uint64 TraceServices::FFrameProvider::GetFrameCount(ETraceFrameType FrameType) const
```

AST · строки 23–28

```
25 Вызывает Session.ReadAccessCheck()
27 Возвращает Frames[FrameType].Num()
```

<a id="sym-986975"></a>

## TraceServices::FFrameProvider::EnumerateFrames

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 30 · function

```
void TraceServices::FFrameProvider::EnumerateFrames(ETraceFrameType FrameType,uint64 StartIndex,uint64 EndIndex,TFunctionRef<void (const FFrame &)> Callback) const
```

AST · строки 30–43

```
32 Вызывает Session.ReadAccessCheck()
34 Записывает в EndIndex значение FMath::Min(EndIndex, Frames[FrameType].Num())
35 Если (StartIndex >= EndIndex)
37   Завершает вызов без значения
39 Цикл — for (auto Iterator = Frames[FrameType].GetIteratorFromItem(StartIndex); Iterator && Iterator->Index < EndIndex; ++Iterator)
41   Вызывает Callback(*Iterator)
```

<a id="sym-986976"></a>

## TraceServices::FFrameProvider::EnumerateFrames

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 45 · function

```
void TraceServices::FFrameProvider::EnumerateFrames(ETraceFrameType FrameType,double StartTime,double EndTime,TFunctionRef<void (const FFrame &)> Callback) const
```

AST · строки 45–65

```
47 Вызывает Session.ReadAccessCheck()
49 Объявляет — int64 StartIndex = Algo::LowerBound(FrameStartTimes[FrameType], StartTime);
50 Если (StartIndex > 0 && Frames[FrameType][StartIndex - 1].EndTime > StartTime)
52   Операция — --StartIndex
55 Цикл — for (uint64 Index = StartIndex; Index < Frames[FrameType].Num(); ++Index)
57   Объявляет — const FFrame& CurrentFrame = Frames[FrameType][Index];
58   Если (CurrentFrame.StartTime > EndTime)
60     Выходит из ближайшего цикла или switch — break;
63   Вызывает Callback(CurrentFrame)
```

<a id="sym-986977"></a>

## TraceServices::FFrameProvider::GetFrameFromTime

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 67 · function

```
bool TraceServices::FFrameProvider::GetFrameFromTime(ETraceFrameType FrameType,double Time,FFrame & OutFrame) const
```

AST · строки 67–79

```
69 Вызывает Session.ReadAccessCheck()
71 Объявляет — int64 LowerBound = Algo::LowerBound(FrameStartTimes[FrameType], Time);
72 Если (LowerBound <= 0)
74   Возвращает false
76 Вызывает check(LowerBound <= (int64)Frames[FrameType].Num())
77 Записывает в OutFrame значение Frames[FrameType][LowerBound - 1]
78 Возвращает true
```

<a id="sym-986978"></a>

## TraceServices::FFrameProvider::GetFrame

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 81 · function

```
const FFrame * TraceServices::FFrameProvider::GetFrame(ETraceFrameType FrameType,uint64 Index) const
```

AST · строки 81–94

```
83 Вызывает Session.ReadAccessCheck()
85 Объявляет — TPagedArray<FFrame> FramesOfType = Frames[FrameType];
86 Если (Index < FramesOfType.Num())
88   Возвращает &FramesOfType[Index]
90 Иначе
92   Возвращает nullptr
```

<a id="sym-986979"></a>

## TraceServices::FFrameProvider::BeginFrame

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 96 · function

```
void TraceServices::FFrameProvider::BeginFrame(ETraceFrameType FrameType,double Time)
```

AST · строки 96–109

```
98 Вызывает Session.WriteAccessCheck()
100 Объявляет — uint64 Index = Frames[FrameType].Num();
101 Объявляет — FFrame& Frame = Frames[FrameType].PushBack();
102 Записывает в Frame.StartTime значение Time
103 Записывает в Frame.EndTime значение std::numeric_limits<double>::infinity()
104 Записывает в Frame.Index значение Index
105 Записывает в Frame.FrameType значение FrameType
106 Вызывает FrameStartTimes[FrameType].Add(Time)
108 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-986980"></a>

## TraceServices::FFrameProvider::EndFrame

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 111 · function

```
void TraceServices::FFrameProvider::EndFrame(ETraceFrameType FrameType,double Time)
```

AST · строки 111–123

```
113 Вызывает Session.WriteAccessCheck()
116 Если (Frames[FrameType].Num() > 0)
118   Объявляет — FFrame& Frame = Frames[FrameType][Frames[FrameType].Num() - 1];
119   Записывает в Frame.EndTime значение Time
122 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-986981"></a>

## TraceServices::FFrameProvider::GetFrameNumberForTimestamp

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 125 · function

```
uint32 TraceServices::FFrameProvider::GetFrameNumberForTimestamp(ETraceFrameType FrameType,double Timestamp) const
```

AST · строки 125–136

```
127 Вызывает Session.ReadAccessCheck()
129 Объявляет — int64 LowerBound = Algo::LowerBound(FrameStartTimes[FrameType], Timestamp);
130 Если (LowerBound <= 0)
132   Возвращает 0
134 Вызывает check(LowerBound <= (int64)Frames[FrameType].Num())
135 Возвращает uint32(LowerBound - 1)
```

<a id="sym-986982"></a>

## TraceServices::GetFrameProviderName

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 138 · function

```
FName TraceServices::GetFrameProviderName()
```

AST · строки 138–142

```
140 Объявляет — static const FName Name("FrameProvider");
141 Возвращает Name
```

<a id="sym-986983"></a>

## TraceServices::ReadFrameProvider

Source/Developer/TraceServices/Private/Model/Frames.cpp, строка 144 · function

```
const IFrameProvider & TraceServices::ReadFrameProvider(const IAnalysisSession & Session)
```

Границы Ctags · строки 144–147

```
146 Возвращает *Session.ReadProvider<IFrameProvider>(GetFrameProviderName())
```

<a id="sym-986984"></a>

## TraceServices::FFrameProvider::FFrameProvider

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 18 · prototype

```
TraceServices::FFrameProvider::FFrameProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0987.md#sym-986973)

<a id="sym-986985"></a>

## TraceServices::FFrameProvider::~FFrameProvider

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 19 · prototype

```
TraceServices::FFrameProvider::~FFrameProvider()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-986986"></a>

## TraceServices::FFrameProvider::GetFrameCount

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 24 · prototype

```
uint64 TraceServices::FFrameProvider::GetFrameCount(ETraceFrameType FrameType) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986974)

<a id="sym-986987"></a>

## TraceServices::FFrameProvider::EnumerateFrames

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 25 · prototype

```
void TraceServices::FFrameProvider::EnumerateFrames(ETraceFrameType FrameType,uint64 StartIndex,uint64 EndIndex,TFunctionRef<void (const FFrame &)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986975)

<a id="sym-986988"></a>

## TraceServices::FFrameProvider::EnumerateFrames

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 26 · prototype

```
void TraceServices::FFrameProvider::EnumerateFrames(ETraceFrameType FrameType,double StartTime,double EndTime,TFunctionRef<void (const FFrame &)> Callback) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986976)

<a id="sym-986989"></a>

## TraceServices::FFrameProvider::GetFrameStartTimes

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 27 · function

```
const TArray64<double> & TraceServices::FFrameProvider::GetFrameStartTimes(ETraceFrameType FrameType) const
```

Возвращает результат индексирования FrameStartTimes значением FrameType. Проверка допустимости индекса внутри оператора [] зависит от типа FrameStartTimes.

Границы Ctags · строки 27–27

```
27 Возвращает FrameStartTimes[FrameType]
```

<a id="sym-986990"></a>

## TraceServices::FFrameProvider::GetFrameFromTime

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 28 · prototype

```
bool TraceServices::FFrameProvider::GetFrameFromTime(ETraceFrameType FrameType,double Time,FFrame & OutFrame) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986977)

<a id="sym-986991"></a>

## TraceServices::FFrameProvider::GetFrame

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 29 · prototype

```
const FFrame * TraceServices::FFrameProvider::GetFrame(ETraceFrameType FrameType,uint64 Index) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986978)

<a id="sym-986992"></a>

## TraceServices::FFrameProvider::GetFrameNumberForTimestamp

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 30 · prototype

```
uint32 TraceServices::FFrameProvider::GetFrameNumberForTimestamp(ETraceFrameType FrameType,double Time) const
```

[Разбор связанной реализации](symbols-0987.md#sym-986981)

<a id="sym-986993"></a>

## TraceServices::FFrameProvider::BeginFrame

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 35 · prototype

```
void TraceServices::FFrameProvider::BeginFrame(ETraceFrameType FrameType,double Time)
```

[Разбор связанной реализации](symbols-0987.md#sym-986979)

<a id="sym-986994"></a>

## TraceServices::FFrameProvider::EndFrame

Source/Developer/TraceServices/Private/Model/FramesPrivate.h, строка 36 · prototype

```
void TraceServices::FFrameProvider::EndFrame(ETraceFrameType FrameType,double Time)
```

[Разбор связанной реализации](symbols-0987.md#sym-986980)

<a id="sym-986995"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::FLoaderFrameCounter

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 12 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::FLoaderFrameCounter(ELoaderFrameCounterType InType,const TPagedArray<FLoaderFrame> & InFrames)
```

Границы Ctags · строки 12–17

```
15 Пустое тело функции.
```

<a id="sym-986996"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetName

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 19 · function

```
const TCHAR * TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetName() const
```

Границы Ctags · строки 19–30

```
21 Выбор ветви — switch (Type)
23   Ветка LoaderFrameCounterType_IoDispatcherThroughput
24     Возвращает TEXT("AssetLoading/IoDispatcher/Throughput")
25   Ветка LoaderFrameCounterType_LoaderThroughput
26     Возвращает TEXT("AssetLoading/AsyncLoading/Throughput")
28 Вызывает check(false)
29 Возвращает TEXT("")
```

<a id="sym-986997"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetGroup

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 32 · function

```
const TCHAR * TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetGroup() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 32–35

```
34 Возвращает nullptr
```

<a id="sym-986998"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetDescription

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 37 · function

```
const TCHAR * TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetDescription() const
```

Возвращает результат TEXT с аргументами "N/A". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37–40

```
39 Возвращает TEXT("N/A")
```

<a id="sym-986999"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::IsFloatingPoint

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 42 · function

```
bool TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::IsFloatingPoint() const
```

Границы Ctags · строки 42–51

```
44 Выбор ветви — switch (Type)
46   Ветка LoaderFrameCounterType_IoDispatcherThroughput
47   Ветка LoaderFrameCounterType_LoaderThroughput
48     Возвращает true
50 Возвращает false
```

<a id="sym-987000"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetDisplayHint

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 53 · function

```
ECounterDisplayHint TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetDisplayHint() const
```

Границы Ctags · строки 53–62

```
55 Выбор ветви — switch (Type)
57   Ветка LoaderFrameCounterType_IoDispatcherThroughput
58   Ветка LoaderFrameCounterType_LoaderThroughput
59     Возвращает CounterDisplayHint_Memory
61 Возвращает CounterDisplayHint_None
```

