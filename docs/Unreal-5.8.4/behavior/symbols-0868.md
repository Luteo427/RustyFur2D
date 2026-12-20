# Записи 867001–868000

[По модулям](README.md) · [Предыдущий том](symbols-0867.md) · [Следующий том](symbols-0869.md)

<a id="sym-867001"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 134 · prototype

```
UDMXLibrary * UE::DMXEditor::AutoAssign::FAutoAssignUtility::GetDMXLibrary(TArray<UDMXEntityFixturePatch * > FixturePatches) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866964)

Комментарий исходника

```
Gets the DMX Library from the patches, or returns nullptr if a valid DMX Library cannot be deduced from patches
```

<a id="sym-867002"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreateFreeElements

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 137 · prototype

```
TArray<TSharedRef<Private::FAutoAssignElement>> UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreateFreeElements(UDMXLibrary & DMXLibrary,const TArray<UDMXEntityFixturePatch * > & FixturePatches,int64 AbsoluteStartingChannel) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866965)

Комментарий исходника

```
Creates elements for ranges that are not patched in the DMX Library
```

<a id="sym-867003"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 140 · prototype

```
TArray<TSharedRef<Private::FAutoAssignElement>> UE::DMXEditor::AutoAssign::FAutoAssignUtility::CreatePatchElements(TArray<UDMXEntityFixturePatch * > FixturePatches) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866967)

Комментарий исходника

```
Creates elements from patches. Note also creates elements for gaps between the patches to remember offsets
```

<a id="sym-867004"></a>

## UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindOtherPatchesInLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/FixturePatchAutoAssignUtility.h, строка 143 · prototype

```
TArray<UDMXEntityFixturePatch * > UE::DMXEditor::AutoAssign::FAutoAssignUtility::FindOtherPatchesInLibrary(const UDMXLibrary & DMXLibrary,const TArray<UDMXEntityFixturePatch * > & FixturePatches) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866971)

Комментарий исходника

```
Helper to find other patches in the library
```

<a id="sym-867005"></a>

## FDMXEditorApplicationMode::GetLocalizedMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Modes/DMXEditorApplicationMode.cpp, строка 14 · function

```
FText FDMXEditorApplicationMode::GetLocalizedMode(const FName InMode)
```

AST · строки 14–25

```
16 Объявляет — static TMap< FName, FText > LocModes;
18 Если (LocModes.Num() == 0)
20   Вызывает LocModes.Add(DefaultsMode, LOCTEXT("DMXDefaultsMode", "Defaults"))
23 Вызывает check(InMode != NAME_None)
24 Возвращает LocModes[InMode]
```

<a id="sym-867006"></a>

## FDMXEditorDefaultApplicationMode::FDMXEditorDefaultApplicationMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Modes/DMXEditorApplicationMode.cpp, строка 27 · function

```
FDMXEditorDefaultApplicationMode::FDMXEditorDefaultApplicationMode(TSharedPtr<FDMXEditor> InDMXEditor)
```

AST · строки 27–55

```
28 Инициализирует — : FApplicationMode(FDMXEditorApplicationMode::DefaultsMode, FDMXEditorApplicationMode::GetLocalizedMode) , DMXEditorCachedPtr(InDMXEditor)
31 Объявляет — using namespace UE::DMX;
34 Вызывает DefaultsTabFactories.RegisterFactory(MakeShared<FDMXLibraryEditorTabSummoner>(InDMXEditor))
35 Вызывает DefaultsTabFactories.RegisterFactory(MakeShared<FDMXEditorFixtureTypesSummoner>(InDMXEditor))
36 Вызывает DefaultsTabFactories.RegisterFactory(MakeShared<FDMXEditorFixturePatchSummoner>(InDMXEditor))
39 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_SimpleAssetEditor_Layout_v6") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(FDMXEditorTabNames::DMXLibraryEditor, ETabState::OpenedTab) ->AddTab(FDMXEditorTabNames::DMXFixtureTypesEditor, ETabState::OpenedTab) ->AddTab(FDMXEditorTabNames::DMXFixturePatchEditor, ETabState::OpenedTab) ->SetForegroundTab(FDMXEditorTabNames::DMXLibraryEditor) ) )
54 Вызывает InDMXEditor->GetToolbarBuilder()->AddCompileToolbar(ToolbarExtender)
```

<a id="sym-867007"></a>

## FDMXEditorDefaultApplicationMode::RegisterTabFactories

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Modes/DMXEditorApplicationMode.cpp, строка 57 · function

```
void FDMXEditorDefaultApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 57–66

```
59 Если (TSharedPtr<FDMXEditor> DMXEditorPtr = DMXEditorCachedPtr.Pin())
61   Вызывает DMXEditorPtr->RegisterToolbarTab(InTabManager.ToSharedRef())
64   Вызывает DMXEditorPtr->PushTabFactories(DefaultsTabFactories)
```

<a id="sym-867008"></a>

## FDMXEditorApplicationMode::GetLocalizedMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Modes/DMXEditorApplicationMode.h, строка 20 · prototype

```
FText FDMXEditorApplicationMode::GetLocalizedMode(const FName InMode)
```

[Разбор связанной реализации](symbols-0868.md#sym-867005)

<a id="sym-867009"></a>

## FDMXEditorApplicationMode::FDMXEditorApplicationMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Modes/DMXEditorApplicationMode.h, строка 23 · prototype

```
FDMXEditorApplicationMode::FDMXEditorApplicationMode()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-867010"></a>

## FDMXEditorDefaultApplicationMode::FDMXEditorDefaultApplicationMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Modes/DMXEditorApplicationMode.h, строка 30 · prototype

```
FDMXEditorDefaultApplicationMode::FDMXEditorDefaultApplicationMode(TSharedPtr<FDMXEditor> InDMXEditor)
```

[Разбор связанной реализации](symbols-0868.md#sym-867006)

<a id="sym-867011"></a>

## FDMXEditorDefaultApplicationMode::RegisterTabFactories

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Modes/DMXEditorApplicationMode.h, строка 33 · prototype

```
void FDMXEditorDefaultApplicationMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0868.md#sym-867007)

Комментарий исходника

```
~ Begin FApplicationMode Interface
```

<a id="sym-867012"></a>

## __anonc20be6f30111::WriteSignalToFunctionChannelData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 22 · function

```
void __anonc20be6f30111::WriteSignalToFunctionChannelData(FDMXFunctionChannelData & MutableChannelData,const FFrameNumber & FrameNumber,const TArray<uint8> & UniverseData,bool bNormalizedValues)
```

AST · строки 22–139

```
24 Вызывает check(UniverseData.Num() == DMX_UNIVERSE_SIZE)
27 Объявляет — FMovieSceneFloatValue MovieSceneFloatValue;
28 Записывает в MovieSceneFloatValue.InterpMode значение ERichCurveInterpMode::RCIM_Linear
29 Записывает в MovieSceneFloatValue.TangentMode значение ERichCurveTangentMode::RCTM_None
31 Объявляет — bool bAcquiredValue = false;
32 Если (UDMXEntityFixturePatch* FixturePatch = MutableChannelData.GetFixturePatch().Get())
34   Если (MutableChannelData.IsCellChannel())
36     Объявляет — FDMXFixtureMatrix MatrixProperties;
37     Если (!FixturePatch->GetMatrixProperties(MatrixProperties))
39       Завершает вызов без значения
42     Объявляет — const FDMXFixtureCellAttribute* CellAttributePtr = MatrixProperties.CellAttributes.FindByPredicate([&MutableChannelData](const FDMXFixtureCellAttribute& CellAttribute) { return CellAttribute.Attribute.Name == MutableChannelData.GetAttributeName(); });
46     Если (CellAttributePtr)
48       Объявляет — TMap<FDMXAttributeName, int32> AttributeChannelMap;
49       Вызывает FixturePatch->GetMatrixCellChannelsAbsolute(MutableChannelData.GetCellCoordinate(), AttributeChannelMap)
51       Объявляет — const int32* ChannelPtr = AttributeChannelMap.Find(MutableChannelData.GetAttributeName());
53       Если (ChannelPtr)
55         Объявляет — const int32 ChannelIndex = *ChannelPtr - 1;
56         Если (ensure(UniverseData.IsValidIndex(ChannelIndex)))
58           Если (bNormalizedValues)
60             Записывает в MovieSceneFloatValue.Value значение UDMXEntityFixtureType::BytesToNormalizedValue(CellAttributePtr->DataType, CellAttributePtr->bUseLSBMode, &UniverseData[ChannelIndex])
62           Иначе
64             Записывает в MovieSceneFloatValue.Value значение UDMXEntityFixtureType::BytesToInt(CellAttributePtr->DataType, CellAttributePtr->bUseLSBMode, &UniverseData[ChannelIndex])
68         Записывает в bAcquiredValue значение true
72   Иначе
74     Если (const FDMXFixtureMode* ModePtr = FixturePatch->GetActiveMode())
76       Объявляет — int32 AbsoluteStartingChannel = FixturePatch->GetStartingChannel();
78       Объявляет — const FDMXFixtureFunction* FixtureFunctionPtr = ModePtr->Functions.FindByPredicate([&MutableChannelData](const FDMXFixtureFunction& Function) { return Function.Attribute.Name == MutableChannelData.GetAttributeName(); });
82       Если (FixtureFunctionPtr)
84         Объявляет — const FDMXFixtureFunction& Function = *FixtureFunctionPtr;
85         Объявляет — int32 AttributeIndex = AbsoluteStartingChannel + Function.Channel - 2;
87         Если (bNormalizedValues)
89           Записывает в MovieSceneFloatValue.Value значение UDMXEntityFixtureType::BytesToNormalizedValue(Function.DataType, Function.bUseLSBMode, &UniverseData[AttributeIndex])
91         Иначе
93           Записывает в MovieSceneFloatValue.Value значение UDMXEntityFixtureType::BytesToInt(Function.DataType, Function.bUseLSBMode, &UniverseData[AttributeIndex])
96         Записывает в bAcquiredValue значение true
102 Если (bAcquiredValue)
105   Объявляет — bool bFirstKeyframe = MutableChannelData.Times.Num() == 0;
107   Если (bFirstKeyframe)
110     Вызывает MutableChannelData.Times.Add(FrameNumber)
111     Вызывает MutableChannelData.Values.Add(MovieSceneFloatValue)
113   Иначе
115     Если (MutableChannelData.Times.Last() == FrameNumber)
118       Записывает в MutableChannelData.Times.Last() значение FrameNumber
119       Записывает в MutableChannelData.Values.Last() значение MovieSceneFloatValue
121     Иначе
123       Объявляет — FMovieSceneFloatValue PreviousValue = MutableChannelData.Values.Last();
126       Если (PreviousValue.Value != MovieSceneFloatValue.Value)
129         Вызывает MutableChannelData.Times.Add(FrameNumber - 1)
130         Вызывает MutableChannelData.Values.Add(PreviousValue)
133         Вызывает MutableChannelData.Times.Add(FrameNumber)
134         Вызывает MutableChannelData.Values.Add(MovieSceneFloatValue)
```

<a id="sym-867013"></a>

## __anonc20be6f30111::WriteSignalToFunctionChannelData::__anonc20be6f30202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 42 · function

```
__anonc20be6f30111::WriteSignalToFunctionChannelData::__anonc20be6f30202(const FDMXFixtureCellAttribute& CellAttribute)
```

Лямбда AST · строки 42–44

```
42 Захват лямбды — [&MutableChannelData]
43 Возвращает CellAttribute.Attribute.Name == MutableChannelData.GetAttributeName()
```

<a id="sym-867014"></a>

## __anonc20be6f30111::WriteSignalToFunctionChannelData::__anonc20be6f30302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 78 · function

```
__anonc20be6f30111::WriteSignalToFunctionChannelData::__anonc20be6f30302(const FDMXFixtureFunction& Function)
```

Лямбда AST · строки 78–80

```
78 Захват лямбды — [&MutableChannelData]
79 Возвращает Function.Attribute.Name == MutableChannelData.GetAttributeName()
```

<a id="sym-867015"></a>

## FDMXFunctionChannelData::FDMXFunctionChannelData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 146 · function

```
FDMXFunctionChannelData::FDMXFunctionChannelData(UDMXEntityFixturePatch * InFixturePatch,FDMXFixtureFunctionChannel * InFunctionChannel)
```

AST · строки 146–166

```
147 Инициализирует — : FixturePatch(InFixturePatch) , FunctionChannel(InFunctionChannel) , LocalUniverseID(-1) , bCellChannel(false) , CellCoordinate(FIntPoint(0, 0))
153 Если (FunctionChannel && FixturePatch.IsValid() && IsValid(FixturePatch->GetFixtureType()))
157   Записывает в LocalUniverseID значение FixturePatch->GetUniverseID()
158   Записывает в AttributeName значение FunctionChannel->AttributeName
159   Записывает в bCellChannel значение FunctionChannel->IsCellFunction()
161   Если (bCellChannel)
163     Записывает в CellCoordinate значение FunctionChannel->CellCoordinate
```

<a id="sym-867016"></a>

## FDMXFunctionChannelData::TryGetFunctionChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 168 · function

```
FDMXFixtureFunctionChannel * FDMXFunctionChannelData::TryGetFunctionChannel(const UMovieSceneDMXLibrarySection * MovieSceneDMXLibrarySection)
```

AST · строки 168–190

```
170 Если (IsValid(MovieSceneDMXLibrarySection) && FixturePatch.IsValid() && FunctionChannel)
173   Объявляет — const FDMXFixturePatchChannel* EqualPatchChannelPtr = MovieSceneDMXLibrarySection->GetFixturePatchChannels().FindByPredicate([this](const FDMXFixturePatchChannel& FixturePatchChannel) { return FixturePatchChannel.Reference.GetFixturePatch() == FixturePatch; });
177   Если (EqualPatchChannelPtr)
180     Объявляет — const FDMXFixtureFunctionChannel* EqualFunctionChannelPtr = EqualPatchChannelPtr->FunctionChannels.FindByPredicate([this](const FDMXFixtureFunctionChannel& FixtureFunctionChannel) { return FunctionChannel == &FixtureFunctionChannel; });
185     Возвращает FunctionChannel
189 Возвращает nullptr
```

<a id="sym-867017"></a>

## FDMXFunctionChannelData::TryGetFunctionChannel::__anonc20be6f30402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 173 · function

```
FDMXFunctionChannelData::TryGetFunctionChannel::__anonc20be6f30402(const FDMXFixturePatchChannel& FixturePatchChannel)
```

Лямбда AST · строки 173–175

```
173 Захват лямбды — [this]
174 Возвращает FixturePatchChannel.Reference.GetFixturePatch() == FixturePatch
```

<a id="sym-867018"></a>

## FDMXFunctionChannelData::TryGetFunctionChannel::__anonc20be6f30502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 180 · function

```
FDMXFunctionChannelData::TryGetFunctionChannel::__anonc20be6f30502(const FDMXFixtureFunctionChannel& FixtureFunctionChannel)
```

Лямбда AST · строки 180–182

```
180 Захват лямбды — [this]
181 Возвращает FunctionChannel == &FixtureFunctionChannel
```

<a id="sym-867019"></a>

## FDMXAsyncDMXRecorder::FDMXAsyncDMXRecorder

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 196 · function

```
FDMXAsyncDMXRecorder::FDMXAsyncDMXRecorder(UDMXLibrary * InDMXLibrary,UMovieSceneDMXLibrarySection * InMovieSceneDMXLibrarySection)
```

AST · строки 196–244

```
197 Инициализирует — : DMXLibrary(InDMXLibrary) , MovieSceneDMXLibrarySection(InMovieSceneDMXLibrarySection) , bRecordNormalizedValues(true) , RecordStartTime(0.0) , RecordStartFrame() , TickResolution() , bStartAtCurrentTimecode(true) , NumSignalsToProccess(0) , Thread(nullptr) , bThreadStopping(false) , bListenersStopped(true)
210 Если (IsValid(DMXLibrary) && IsValid(MovieSceneDMXLibrarySection))
212   Записывает в bRecordNormalizedValues значение InMovieSceneDMXLibrarySection->bUseNormalizedValues
214   Перебор — for (FDMXFixturePatchChannel& FixturePatchChannel : MovieSceneDMXLibrarySection->GetMutableFixturePatchChannels())
216     Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchChannel.Reference.GetFixturePatch();
219     Если (IsValid(FixturePatch))
221       Перебор — for (FDMXFixtureFunctionChannel& FixtureFunctionChannel : FixturePatchChannel.FunctionChannels)
223         Вызывает FunctionChannelDataArr.Add(FDMXFunctionChannelData(FixturePatch, &FixtureFunctionChannel))
230 Вызывает FunctionChannelDataArr.Sort([](const FDMXFunctionChannelData& First, const FDMXFunctionChannelData& Second) { return First.GetLocalUniverseID() < Second.GetLocalUniverseID(); })
235 Перебор — for (const FDMXPortSharedRef& Port : DMXLibrary->GenerateAllPortsSet())
237   Объявляет — TSharedRef<FDMXRawListener> NewListener = MakeShared<FDMXRawListener>(Port);
238   Вызывает RawListeners.Add(NewListener)
242 Объявляет — FString ThreadName = TEXT("AsyncDMXRecorder");
243 Записывает в Thread значение FRunnableThread::Create(this, *ThreadName, 0, TPri_Normal, FPlatformAffinity::GetPoolThreadMask())
```

<a id="sym-867020"></a>

## FDMXAsyncDMXRecorder::FDMXAsyncDMXRecorder::__anonc20be6f30602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 230 · function

```
FDMXAsyncDMXRecorder::FDMXAsyncDMXRecorder::__anonc20be6f30602(const FDMXFunctionChannelData& First, const FDMXFunctionChannelData& Second)
```

Лямбда AST · строки 230–232

```
230 Захват лямбды — []
231 Возвращает First.GetLocalUniverseID() < Second.GetLocalUniverseID()
```

<a id="sym-867021"></a>

## FDMXAsyncDMXRecorder::~FDMXAsyncDMXRecorder

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 246 · function

```
FDMXAsyncDMXRecorder::~FDMXAsyncDMXRecorder()
```

AST · строки 246–259

```
249 Перебор — for (const TSharedRef<FDMXRawListener>& Listener : RawListeners)
251   Вызывает Listener->Stop()
254 Если (Thread != nullptr)
256   Вызывает Thread->Kill(true)
257   Операция — delete Thread
```

<a id="sym-867022"></a>

## FDMXAsyncDMXRecorder::Init

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 261 · function

```
bool FDMXAsyncDMXRecorder::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 261–264

```
263 Возвращает true
```

<a id="sym-867023"></a>

## FDMXAsyncDMXRecorder::Run

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 266 · function

```
uint32 FDMXAsyncDMXRecorder::Run()
```

AST · строки 266–275

```
268 Цикл с условием — while (!bThreadStopping)
270   Вызывает Update()
271   Вызывает FPlatformProcess::Sleep(0.01f)
274 Возвращает 0
```

<a id="sym-867024"></a>

## FDMXAsyncDMXRecorder::Stop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 277 · function

```
void FDMXAsyncDMXRecorder::Stop()
```

Выполняет присваивание bThreadStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в bThreadStopping значение true
```

<a id="sym-867025"></a>

## FDMXAsyncDMXRecorder::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 282 · function

```
void FDMXAsyncDMXRecorder::Tick()
```

Передаёт управление Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает Update()
```

<a id="sym-867026"></a>

## FDMXAsyncDMXRecorder::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 287 · function

```
void FDMXAsyncDMXRecorder::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 287–291

```
289 Вызывает Collector.AddReferencedObject(DMXLibrary)
290 Вызывает Collector.AddReferencedObject(MovieSceneDMXLibrarySection)
```

<a id="sym-867027"></a>

## FDMXAsyncDMXRecorder::GetSingleThreadInterface

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 293 · function

```
FSingleThreadRunnable * FDMXAsyncDMXRecorder::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 293–296

```
295 Возвращает this
```

<a id="sym-867028"></a>

## FDMXAsyncDMXRecorder::StartRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 298 · function

```
void FDMXAsyncDMXRecorder::StartRecording(double InRecordStartTime,FFrameNumber InRecordStartFrame,FFrameRate InTickResolution)
```

AST · строки 298–330

```
300 Если (!IsValid(DMXLibrary))
302   Завершает вызов без значения
305 Если (bListenersStopped)
308   Вызывает SignalToLocalUniverseMap.Reset()
311   Объявляет — FTakeRecorderParameters Parameters;
312   Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
314   Записывает в bStartAtCurrentTimecode значение Parameters.Project.bStartAtCurrentTimecode
315   Записывает в RecordStartTime значение InRecordStartTime
316   Записывает в RecordStartFrame значение InRecordStartFrame
317   Записывает в TickResolution значение InTickResolution
320   Вызывает Thread->SetThreadPriority(TPri_Lowest)
323   Перебор — for (const TSharedRef<FDMXRawListener>& Listener : RawListeners)
325     Вызывает Listener->Start()
328   Записывает в bListenersStopped значение false
```

<a id="sym-867029"></a>

## FDMXAsyncDMXRecorder::StopRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 332 · function

```
void FDMXAsyncDMXRecorder::StopRecording()
```

AST · строки 332–352

```
334 Если (!IsValid(DMXLibrary))
336   Завершает вызов без значения
339 Если (!bListenersStopped)
342   Перебор — for (const TSharedRef<FDMXRawListener>& Listener : RawListeners)
344     Вызывает Listener->Stop()
347     Вызывает Thread->SetThreadPriority(TPri_Normal)
350   Записывает в bListenersStopped значение true
```

<a id="sym-867030"></a>

## FDMXAsyncDMXRecorder::GetNumSignalsToProccess

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 354 · function

```
int32 FDMXAsyncDMXRecorder::GetNumSignalsToProccess() const
```

AST · строки 354–360

```
357 Вызывает check(bListenersStopped)
359 Возвращает NumSignalsToProccess
```

<a id="sym-867031"></a>

## FDMXAsyncDMXRecorder::GetRecordedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 362 · function

```
TArray<FDMXFunctionChannelData> FDMXAsyncDMXRecorder::GetRecordedData() const
```

AST · строки 362–367

```
364 Вызывает check(bListenersStopped)
366 Возвращает FunctionChannelDataArr
```

<a id="sym-867032"></a>

## FDMXAsyncDMXRecorder::Update

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 369 · function

```
void FDMXAsyncDMXRecorder::Update()
```

AST · строки 369–414

```
372 Перебор — for (const TSharedRef<FDMXRawListener>& Listener : RawListeners)
374   Объявляет — FDMXSignalSharedPtr Signal;
375   Объявляет — int32 LocalUniverseID;
376   Цикл с условием — while (Listener->DequeueSignal(this, Signal, LocalUniverseID))
378     Вызывает SignalToLocalUniverseMap.Add(Signal.ToSharedRef(), LocalUniverseID)
383 Записывает в NumSignalsToProccess значение SignalToLocalUniverseMap.Num()
386 Перебор — for (const TTuple<FDMXSignalSharedRef, int32>& SignalToLocalUniverseKvp : SignalToLocalUniverseMap)
388   Объявляет — int32 LocalUniverseID = SignalToLocalUniverseKvp.Value;
390   Перебор — for (FDMXFunctionChannelData& MutableChannelData : FunctionChannelDataArr)
393     Если (MutableChannelData.GetLocalUniverseID() == LocalUniverseID)
395       Объявляет — const FDMXSignalSharedRef& Signal = SignalToLocalUniverseKvp.Key;
396       Объявляет — FFrameNumber FrameNumber = GetFrameNumberFromSignal(Signal);
398       Вызывает WriteSignalToFunctionChannelData(MutableChannelData, GetFrameNumberFromSignal(Signal), Signal->ChannelData, bRecordNormalizedValues)
403     Если (MutableChannelData.GetLocalUniverseID() > LocalUniverseID)
405       Выходит из ближайшего цикла или switch — break;
409   Операция — NumSignalsToProccess--
413 Вызывает SignalToLocalUniverseMap.Reset()
```

<a id="sym-867033"></a>

## FDMXAsyncDMXRecorder::GetFrameNumberFromSignal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.cpp, строка 416 · function

```
FFrameNumber FDMXAsyncDMXRecorder::GetFrameNumberFromSignal(const FDMXSignalSharedRef & Signal) const
```

AST · строки 416–426

```
418 Если (bStartAtCurrentTimecode)
420   Возвращает ((Signal->Timestamp - RecordStartTime) * TickResolution).FloorToFrame() + RecordStartFrame
422 Иначе
424   Возвращает ((Signal->Timestamp - RecordStartTime) * TickResolution).FloorToFrame()
```

<a id="sym-867034"></a>

## FDMXFunctionChannelData::FDMXFunctionChannelData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 31 · prototype

```
FDMXFunctionChannelData::FDMXFunctionChannelData()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-867035"></a>

## FDMXFunctionChannelData::FDMXFunctionChannelData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 33 · prototype

```
FDMXFunctionChannelData::FDMXFunctionChannelData(UDMXEntityFixturePatch * InFixturePatch,FDMXFixtureFunctionChannel * InFunctionChannel)
```

[Разбор связанной реализации](symbols-0868.md#sym-867015)

<a id="sym-867036"></a>

## FDMXFunctionChannelData::TryGetFunctionChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 44 · prototype

```
FDMXFixtureFunctionChannel * FDMXFunctionChannelData::TryGetFunctionChannel(const UMovieSceneDMXLibrarySection * InMovieSceneDMXLibrarySection)
```

[Разбор связанной реализации](symbols-0868.md#sym-867016)

Комментарий исходника

```
Returns a ptr to the function channel if it still exists, or nullptr if it turned invalid
```

<a id="sym-867037"></a>

## FDMXFunctionChannelData::GetLocalUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 46 · function

```
int32 FDMXFunctionChannelData::GetLocalUniverseID() const
```

AST · строки 46–46

```
46 Возвращает LocalUniverseID
```

<a id="sym-867038"></a>

## FDMXFunctionChannelData::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 48 · function

```
const TWeakObjectPtr<UDMXEntityFixturePatch> FDMXFunctionChannelData::GetFixturePatch() const
```

AST · строки 48–48

```
48 Возвращает FixturePatch
```

<a id="sym-867039"></a>

## FDMXFunctionChannelData::GetAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 50 · function

```
const FName & FDMXFunctionChannelData::GetAttributeName() const
```

Границы Ctags · строки 50–50

```
50 Возвращает AttributeName
```

<a id="sym-867040"></a>

## FDMXFunctionChannelData::IsCellChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 52 · function

```
bool FDMXFunctionChannelData::IsCellChannel() const
```

AST · строки 52–52

```
52 Возвращает bCellChannel
```

<a id="sym-867041"></a>

## FDMXFunctionChannelData::GetCellCoordinate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 54 · function

```
FIntPoint FDMXFunctionChannelData::GetCellCoordinate() const
```

AST · строки 54–54

```
54 Возвращает CellCoordinate
```

<a id="sym-867042"></a>

## FDMXAsyncDMXRecorder::FDMXAsyncDMXRecorder

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 85 · prototype

```
FDMXAsyncDMXRecorder::FDMXAsyncDMXRecorder(UDMXLibrary * InDMXLibrary,UMovieSceneDMXLibrarySection * InMovieSceneDMXLibrarySection)
```

[Разбор связанной реализации](symbols-0868.md#sym-867019)

<a id="sym-867043"></a>

## FDMXAsyncDMXRecorder::~FDMXAsyncDMXRecorder

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 87 · prototype

```
FDMXAsyncDMXRecorder::~FDMXAsyncDMXRecorder()
```

[Разбор связанной реализации](symbols-0868.md#sym-867021)

<a id="sym-867044"></a>

## FDMXAsyncDMXRecorder::Init

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 91 · prototype

```
bool FDMXAsyncDMXRecorder::Init()
```

[Разбор связанной реализации](symbols-0868.md#sym-867022)

Комментарий исходника

```
~Begin FRunnable Interface
```

<a id="sym-867045"></a>

## FDMXAsyncDMXRecorder::Run

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 92 · prototype

```
uint32 FDMXAsyncDMXRecorder::Run()
```

[Разбор связанной реализации](symbols-0868.md#sym-867023)

<a id="sym-867046"></a>

## FDMXAsyncDMXRecorder::Stop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 93 · prototype

```
void FDMXAsyncDMXRecorder::Stop()
```

[Разбор связанной реализации](symbols-0868.md#sym-867024)

<a id="sym-867047"></a>

## FDMXAsyncDMXRecorder::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 97 · prototype

```
void FDMXAsyncDMXRecorder::Tick()
```

[Разбор связанной реализации](symbols-0868.md#sym-867025)

Комментарий исходника

```
~Begin FSingleThreadRunnable Interface
```

<a id="sym-867048"></a>

## FDMXAsyncDMXRecorder::GetSingleThreadInterface

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 98 · prototype

```
class:FSingleThreadRunnable * FDMXAsyncDMXRecorder::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-0868.md#sym-867027)

<a id="sym-867049"></a>

## FDMXAsyncDMXRecorder::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 102 · prototype

```
void FDMXAsyncDMXRecorder::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0868.md#sym-867026)

Комментарий исходника

```
~Begin FGCObject Interface
```

<a id="sym-867050"></a>

## FDMXAsyncDMXRecorder::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 103 · function

```
FString FDMXAsyncDMXRecorder::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXAsyncDMXRecorder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает TEXT("FDMXAsyncDMXRecorder")
```

<a id="sym-867051"></a>

## FDMXAsyncDMXRecorder::StartRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 111 · prototype

```
void FDMXAsyncDMXRecorder::StartRecording(double InRecordStartTime,FFrameNumber InRecordStartFrame,FFrameRate InTickResolution)
```

[Разбор связанной реализации](symbols-0868.md#sym-867028)

Комментарий исходника

```
Starts to record incoming DMX
```

<a id="sym-867052"></a>

## FDMXAsyncDMXRecorder::StopRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 114 · prototype

```
void FDMXAsyncDMXRecorder::StopRecording()
```

[Разбор связанной реализации](symbols-0868.md#sym-867029)

Комментарий исходника

```
Stops the recording
```

<a id="sym-867053"></a>

## FDMXAsyncDMXRecorder::GetNumSignalsToProccess

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 117 · prototype

```
int32 FDMXAsyncDMXRecorder::GetNumSignalsToProccess() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867030)

Комментарий исходника

```
Returns the number of signals that remain to be proccessed.
```

<a id="sym-867054"></a>

## FDMXAsyncDMXRecorder::GetRecordedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 120 · prototype

```
TArray<FDMXFunctionChannelData> FDMXAsyncDMXRecorder::GetRecordedData() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867031)

Комментарий исходника

```
Returns the recorded data.
```

<a id="sym-867055"></a>

## FDMXAsyncDMXRecorder::GetFrameNumberFromSignal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 128 · prototype

```
FFrameNumber FDMXAsyncDMXRecorder::GetFrameNumberFromSignal(const FDMXSignalSharedRef & Signal) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867033)

Комментарий исходника

```
Returns the frame number from a signal
```

<a id="sym-867056"></a>

## FDMXAsyncDMXRecorder::Update

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXAsyncDMXRecorder.h, строка 131 · prototype

```
void FDMXAsyncDMXRecorder::Update()
```

[Разбор связанной реализации](symbols-0868.md#sym-867032)

Комментарий исходника

```
Processes newly received data
```

<a id="sym-867057"></a>

## FDMXLibrarySection::FDMXLibrarySection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 15 · function

```
FDMXLibrarySection::FDMXLibrarySection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 15–17

```
16 Инициализирует — : FSequencerSection(InSection), WeakSequencer(InSequencer)
17 Пустое тело функции.
```

<a id="sym-867058"></a>

## FDMXLibrarySection::BuildSectionContextMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 19 · function

```
void FDMXLibrarySection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & InObjectBinding)
```

AST · строки 19–164

```
21 Объявляет — UMovieSceneDMXLibrarySection* DMXSection = CastChecked<UMovieSceneDMXLibrarySection>(WeakSection.Get());
22 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
25 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("PatchesMenuSection", "Active Patches"))
26 Перебор — for (const FDMXFixturePatchChannel& PatchChannel : DMXSection->GetFixturePatchChannels())
28   Объявляет — UDMXEntityFixturePatch* Patch = PatchChannel.Reference.GetFixturePatch();
29   Если (Patch == nullptr || !Patch->IsValidLowLevelFast())
31     Переходит к следующей итерации — continue;
33   Объявляет — const FText&& PatchNameText = FText::FromString(Patch->GetDisplayName());
35   Объявляет — auto MakeActiveModeUIAction = [=](const FDMXFixtureMode& InMode, int32 InModeIndex)->FUIAction { return FUIAction( FExecuteAction::CreateLambda([=] { // Set Patch active mode if (PatchChannel.ActiveMode == InModeIndex) { return; } const FScopedTransaction Transaction(FText::Format( LOCTEXT("SetActiveModeTransaction", "Set {0} as {1} track's Active Mode"), FText::FromString(InMode.ModeName), PatchNameText)); DMXSection->Modify(); DMXSection->SetFixturePatchActiveMode(Patch, InModeIndex); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); }), FCanExecuteAction::CreateLambda([=] { UDMXEntityFixtureType* FixtureType = Patch->GetFixtureType(); if (!IsValid(Patch) || !IsValid(FixtureType) || !FixtureType->IsValidLowLevelFast() || InModeIndex >= FixtureType->Modes.Num()) { return false; } return FixtureType->Modes[InModeIndex].Functions.Num() > 0; }), FIsActionChecked::CreateLambda([=] { return PatchChannel.ActiveMode == InModeIndex; }) ); };
76   Объявляет — auto MakeFunctionChannelUIAction = [=](const FDMXFixtureFunction& InFunction, int32 InFunctionIndex)->FUIAction { return FUIAction( FExecuteAction::CreateLambda([=] { // Toggle Function Channel display const FScopedTransaction Transaction(FText::Format( LOCTEXT("ToggleFunctionChannelTransaction", "Toggle {0} channel track on {1} track"), FText::FromString(InFunction.FunctionName), PatchNameText)); DMXSection->Modify(); DMXSection->ToggleFixturePatchChannel(Patch, InFunctionIndex); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([=] { return DMXSection->GetFixturePatchChannelEnabled(Patch, InFunctionIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ); };
103   Объявляет — UDMXEntityFixtureType* FixtureType = Patch->GetFixtureType();
104   Если (!IsValid(FixtureType))
106     Переходит к следующей итерации — continue;
109   Объявляет — const FText&& Tooltip = FText::Format(LOCTEXT("PatchSubmenuTooltip", "Settings for the Fixture Functions under {0}"), PatchNameText);
110   Вызывает MenuBuilder.AddSubMenu( PatchNameText, Tooltip, FNewMenuDelegate::CreateLambda([=](FMenuBuilder& SubMenuBuilder) { // Patch sub menus will contain radio buttons to select the active mode // and toggles to display its function channels in the track // Modes section SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("PatchActiveModeMenuSection", "Active Mode")); { int32 ModeIndex = 0; for (const FDMXFixtureMode& Mode : FixtureType->Modes) { const FText&& ModeNameText = FText::FromString(Mode.ModeName); const FText&& ModeTooltip = FText::Format( LOCTEXT("ActiveModeTooltip", "Animate Functions from {0} mode"), ModeNameText); SubMenuBuilder.AddMenuEntry( ModeNameText, ModeTooltip, FSlateIcon(), MakeActiveModeUIAction(Mode, ModeIndex++), NAME_None, EUserInterfaceActionType::RadioButton); } } SubMenuBuilder.EndSection(); // Functions from Active Mode section SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("PatchFunctionsMenuSection", "Functions")); { if (PatchChannel.ActiveMode < FixtureType->Modes.Num()) { const FDMXFixtureMode& Mode = FixtureType->Modes[PatchChannel.ActiveMode]; int32 FunctionIndex = 0; for (const FDMXFixtureFunction& Function : Mode.Functions) { const FText&& FunctionNameText = FText::FromString(Function.FunctionName); const FText&& FunctionTooltip = FText::Format( LOCTEXT("FunctionChannelTooltip", "Toggle animation track for {0}"), FunctionNameText); SubMenuBuilder.AddMenuEntry( FunctionNameText, FunctionTooltip, FSlateIcon(), MakeFunctionChannelUIAction(Function, FunctionIndex++), NAME_None, EUserInterfaceActionType::ToggleButton); } } } SubMenuBuilder.EndSection(); }), FUIAction(), NAME_None, EUserInterfaceActionType::None)
163 Вызывает MenuBuilder.EndSection()
```

<a id="sym-867059"></a>

## FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 36 · function

```
FUIAction FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00102(const FDMXFixtureMode& InMode, int32 InModeIndex)
```

Лямбда AST · строки 36–74

```
35 Захват лямбды — [=]
37 Возвращает FUIAction( FExecuteAction::CreateLambda([=] { // Set Patch active mode if (PatchChannel.ActiveMode == InModeIndex) { return; } const FScopedTransaction Transaction(FText::Format( LOCTEXT("SetActiveModeTransaction", "Set {0} as {1} track's Active Mode"), FText::FromString(InMode.ModeName), PatchNameText)); DMXSection->Modify(); DMXSection->SetFixturePatchActiveMode(Patch, InModeIndex); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); }), FCanExecuteAction::CreateLambda([=] { UDMXEntityFixtureType* FixtureType = Patch->GetFixtureType(); if (!IsValid(Patch) || !IsValid(FixtureType) || !FixtureType->IsValidLowLevelFast() || InModeIndex >= FixtureType->Modes.Num()) { return false; } return FixtureType->Modes[InModeIndex].Functions.Num() > 0; }), FIsActionChecked::CreateLambda([=] { return PatchChannel.ActiveMode == InModeIndex; }) )
```

<a id="sym-867060"></a>

## FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00102::__anoncd4923c00202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 39 · function

```
FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00102::__anoncd4923c00202
```

Лямбда AST · строки 39–55

```
38 Захват лямбды — [=]
41 Если (PatchChannel.ActiveMode == InModeIndex)
43   Завершает вызов без значения
46 Объявляет — const FScopedTransaction Transaction(FText::Format( LOCTEXT("SetActiveModeTransaction", "Set {0} as {1} track's Active Mode"), FText::FromString(InMode.ModeName), PatchNameText));
51 Вызывает DMXSection->Modify()
52 Вызывает DMXSection->SetFixturePatchActiveMode(Patch, InModeIndex)
54 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-867061"></a>

## FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00102::__anoncd4923c00302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 57 · function

```
FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00102::__anoncd4923c00302
```

Лямбда AST · строки 57–68

```
56 Захват лямбды — [=]
58 Объявляет — UDMXEntityFixtureType* FixtureType = Patch->GetFixtureType();
59 Если (!IsValid(Patch) || !IsValid(FixtureType) || !FixtureType->IsValidLowLevelFast() || InModeIndex >= FixtureType->Modes.Num())
64   Возвращает false
67 Возвращает FixtureType->Modes[InModeIndex].Functions.Num() > 0
```

<a id="sym-867062"></a>

## FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00102::__anoncd4923c00402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 70 · function

```
FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00102::__anoncd4923c00402
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [=]
71 Возвращает PatchChannel.ActiveMode == InModeIndex
```

<a id="sym-867063"></a>

## FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 77 · function

```
FUIAction FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00502(const FDMXFixtureFunction& InFunction, int32 InFunctionIndex)
```

Лямбда AST · строки 77–100

```
76 Захват лямбды — [=]
78 Возвращает FUIAction( FExecuteAction::CreateLambda([=] { // Toggle Function Channel display const FScopedTransaction Transaction(FText::Format( LOCTEXT("ToggleFunctionChannelTransaction", "Toggle {0} channel track on {1} track"), FText::FromString(InFunction.FunctionName), PatchNameText)); DMXSection->Modify(); DMXSection->ToggleFixturePatchChannel(Patch, InFunctionIndex); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([=] { return DMXSection->GetFixturePatchChannelEnabled(Patch, InFunctionIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) )
```

<a id="sym-867064"></a>

## FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00502::__anoncd4923c00602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 80 · function

```
FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00502::__anoncd4923c00602
```

Лямбда AST · строки 80–91

```
79 Захват лямбды — [=]
82 Объявляет — const FScopedTransaction Transaction(FText::Format( LOCTEXT("ToggleFunctionChannelTransaction", "Toggle {0} channel track on {1} track"), FText::FromString(InFunction.FunctionName), PatchNameText));
87 Вызывает DMXSection->Modify()
88 Вызывает DMXSection->ToggleFixturePatchChannel(Patch, InFunctionIndex)
90 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-867065"></a>

## FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00502::__anoncd4923c00702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 94 · function

```
FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00502::__anoncd4923c00702
```

Лямбда AST · строки 94–98

```
93 Захват лямбды — [=]
95 Возвращает DMXSection->GetFixturePatchChannelEnabled(Patch, InFunctionIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-867066"></a>

## FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 112 · function

```
FDMXLibrarySection::BuildSectionContextMenu::__anoncd4923c00802(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 112–158

```
112 Захват лямбды — [=]
117 Вызывает SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("PatchActiveModeMenuSection", "Active Mode"))
119 Объявляет — int32 ModeIndex = 0;
120 Перебор — for (const FDMXFixtureMode& Mode : FixtureType->Modes)
122   Объявляет — const FText&& ModeNameText = FText::FromString(Mode.ModeName);
123   Объявляет — const FText&& ModeTooltip = FText::Format( LOCTEXT("ActiveModeTooltip", "Animate Functions from {0} mode"), ModeNameText);
126   Вызывает SubMenuBuilder.AddMenuEntry( ModeNameText, ModeTooltip, FSlateIcon(), MakeActiveModeUIAction(Mode, ModeIndex++), NAME_None, EUserInterfaceActionType::RadioButton)
133 Вызывает SubMenuBuilder.EndSection()
136 Вызывает SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("PatchFunctionsMenuSection", "Functions"))
138 Если (PatchChannel.ActiveMode < FixtureType->Modes.Num())
140   Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[PatchChannel.ActiveMode];
141   Объявляет — int32 FunctionIndex = 0;
142   Перебор — for (const FDMXFixtureFunction& Function : Mode.Functions)
144     Объявляет — const FText&& FunctionNameText = FText::FromString(Function.FunctionName);
145     Объявляет — const FText&& FunctionTooltip = FText::Format( LOCTEXT("FunctionChannelTooltip", "Toggle animation track for {0}"), FunctionNameText);
149     Вызывает SubMenuBuilder.AddMenuEntry( FunctionNameText, FunctionTooltip, FSlateIcon(), MakeFunctionChannelUIAction(Function, FunctionIndex++), NAME_None, EUserInterfaceActionType::ToggleButton)
157 Вызывает SubMenuBuilder.EndSection()
```

<a id="sym-867067"></a>

## FDMXLibrarySection::RequestDeleteCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 166 · function

```
bool FDMXLibrarySection::RequestDeleteCategory(const TArray<FName> & CategoryNamePath)
```

AST · строки 166–185

```
168 Объявляет — UMovieSceneDMXLibrarySection* DMXSection = CastChecked<UMovieSceneDMXLibrarySection>(WeakSection.Get());
169 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
171 Объявляет — const FName& PatchName = CategoryNamePath[CategoryNamePath.Num() - 1];
173 Объявляет — const FScopedTransaction Transaction(FText::Format( LOCTEXT("DeletePatchTrack", "Delete {0} from track"), FText::FromName(PatchName)));
177 Если (DMXSection->TryModify())
179   Вызывает DMXSection->RemoveFixturePatch(PatchName)
180   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
181   Возвращает true
184 Возвращает false
```

<a id="sym-867068"></a>

## FDMXLibrarySection::RequestDeleteKeyArea

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.cpp, строка 187 · function

```
bool FDMXLibrarySection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

AST · строки 187–220

```
189 Объявляет — UMovieSceneDMXLibrarySection* DMXSection = CastChecked<UMovieSceneDMXLibrarySection>(WeakSection.Get());
190 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
192 Объявляет — const FName& PatchName = KeyAreaNamePath[0];
195 Объявляет — const FString&& ChannelNamePath = KeyAreaNamePath[KeyAreaNamePath.Num() - 1].ToString();
196 Объявляет — TArray<FString> ChannelNamePathParts;
197 Объявляет — FName ChannelName = NAME_None;
198 Если (ChannelNamePath.ParseIntoArray(ChannelNamePathParts, TEXT(".")))
200   Записывает в ChannelName значение *ChannelNamePathParts[ChannelNamePathParts.Num() - 1]
203 Если (ChannelName == NAME_None)
205   Возвращает false
208 Объявляет — const FScopedTransaction Transaction(FText::Format( LOCTEXT("DeletePatchTrack", "Delete {0} from track"), FText::FromName(PatchName)));
212 Если (DMXSection->TryModify())
214   Вызывает DMXSection->ToggleFixturePatchChannel(PatchName, ChannelName)
215   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
216   Возвращает true
219 Возвращает false
```

<a id="sym-867069"></a>

## FDMXLibrarySection::FDMXLibrarySection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.h, строка 19 · prototype

```
FDMXLibrarySection::FDMXLibrarySection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0868.md#sym-867057)

<a id="sym-867070"></a>

## FDMXLibrarySection::BuildSectionContextMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.h, строка 26 · prototype

```
void FDMXLibrarySection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & InObjectBinding)
```

[Разбор связанной реализации](symbols-0868.md#sym-867058)

Комментарий исходника

```
Called when the user right clicks the keyframes area of the track
```

<a id="sym-867071"></a>

## FDMXLibrarySection::RequestDeleteCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.h, строка 29 · prototype

```
bool FDMXLibrarySection::RequestDeleteCategory(const TArray<FName> & CategoryNamePath)
```

[Разбор связанной реализации](symbols-0868.md#sym-867067)

Комментарий исходника

```
Called when the user deletes a Patch section
```

<a id="sym-867072"></a>

## FDMXLibrarySection::RequestDeleteKeyArea

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibrarySection.h, строка 32 · prototype

```
bool FDMXLibrarySection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

[Разбор связанной реализации](symbols-0868.md#sym-867068)

Комментарий исходника

```
Called when the user deletes a Patch's Function Channel section
```

<a id="sym-867073"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(DMXLibraryTrackEditorLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-867074"></a>

## FDMXLibraryTrackEditor::FDMXLibraryTrackEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 27 · function

```
FDMXLibraryTrackEditor::FDMXLibraryTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 27–29

```
28 Инициализирует — : FMovieSceneTrackEditor(InSequencer)
29 Пустое тело функции.
```

<a id="sym-867075"></a>

## FDMXLibraryTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 31 · function

```
TSharedRef<ISequencerTrackEditor> FDMXLibraryTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 31–34

```
33 Возвращает MakeShared<FDMXLibraryTrackEditor>(OwningSequencer)
```

<a id="sym-867076"></a>

## UE::DMX::CreateAssetPicker

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 38 · function

```
TSharedRef<SWidget> UE::DMX::CreateAssetPicker(FOnAssetSelected OnAssetSelected,FOnAssetEnterPressed OnAssetEnterPressed,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 38–68

```
40 Объявляет — UMovieSceneSequence* Sequence = InSequencer.IsValid() ? InSequencer.Pin()->GetFocusedMovieSceneSequence() : nullptr;
42 Объявляет — FAssetPickerConfig AssetPickerConfig;
44 Записывает в AssetPickerConfig.OnAssetSelected значение OnAssetSelected
45 Записывает в AssetPickerConfig.OnAssetEnterPressed значение OnAssetEnterPressed
46 Записывает в AssetPickerConfig.bAllowNullSelection значение false
47 Записывает в AssetPickerConfig.bAddFilterUI значение true
48 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
49 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
50 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
51 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UDMXLibrary::StaticClass()->GetClassPathName())
52 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("SequencerAssetPicker")
53 Вызывает AssetPickerConfig.AdditionalReferencingAssets.Add(FAssetData(Sequence))
56 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
58 Объявляет — TSharedPtr<ISequencer> Sequencer = InSequencer.Pin();
59 Объявляет — const float WidthOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserWidth() : 500.f;
60 Объявляет — const float HeightOverride = Sequencer.IsValid() ? Sequencer->GetSequencerSettings()->GetAssetBrowserHeight() : 400.f;
62 Возвращает SNew(SBox) .WidthOverride(WidthOverride) .HeightOverride(HeightOverride) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ]
```

<a id="sym-867077"></a>

## FDMXLibraryTrackEditor::BuildTrackContextMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 71 · function

```
void FDMXLibraryTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 71–118

```
73 Объявляет — UMovieSceneDMXLibraryTrack* DMXTrack = Cast<UMovieSceneDMXLibraryTrack>(Track);
75 Объявляет — auto AssignAsset = [DMXTrack](const FAssetData& InAssetData) { UDMXLibrary* DMXLibrary = Cast<UDMXLibrary>(InAssetData.GetAsset()); if (DMXLibrary) { if (DMXTrack->GetDMXLibrary() != DMXLibrary) { FScopedTransaction Transaction(LOCTEXT("SetDMXAssetTransaction", "Assign DMX Library to track")); DMXTrack->Modify(); for (UMovieSceneSection* Section : DMXTrack->GetAllSections()) { if (UMovieSceneDMXLibrarySection* DMXLibrarySection = Cast<UMovieSceneDMXLibrarySection>(Section)) { DMXLibrarySection->Modify(); } } DMXTrack->SetDMXLibrary(DMXLibrary); } } FSlateApplication::Get().DismissAllMenus(); };
100 Объявляет — auto AssignAssetEnterPressed = [AssignAsset](const TArray<FAssetData>& InAssetData) { if (InAssetData.Num() > 0) { AssignAsset(InAssetData[0].GetAsset()); } };
108 Объявляет — auto SubMenuCallback = [this, AssignAsset, AssignAssetEnterPressed](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddWidget(UE::DMX::CreateAssetPicker(FOnAssetSelected::CreateLambda(AssignAsset), FOnAssetEnterPressed::CreateLambda(AssignAssetEnterPressed), GetSequencer()), FText::GetEmpty(), true); };
113 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("SetAsset", "Set Asset"), LOCTEXT("SetAsset_ToolTip", "Sets the DMX Library that this track animates."), FNewMenuDelegate::CreateLambda(SubMenuCallback) )
```

<a id="sym-867078"></a>

## FDMXLibraryTrackEditor::BuildTrackContextMenu::__anonf92d57c70102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 76 · function

```
FDMXLibraryTrackEditor::BuildTrackContextMenu::__anonf92d57c70102(const FAssetData& InAssetData)
```

Лямбда AST · строки 76–98

```
75 Захват лямбды — [DMXTrack]
77 Объявляет — UDMXLibrary* DMXLibrary = Cast<UDMXLibrary>(InAssetData.GetAsset());
79 Если (DMXLibrary)
81   Если (DMXTrack->GetDMXLibrary() != DMXLibrary)
83     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetDMXAssetTransaction", "Assign DMX Library to track"));
84     Вызывает DMXTrack->Modify()
85     Перебор — for (UMovieSceneSection* Section : DMXTrack->GetAllSections())
87       Если (UMovieSceneDMXLibrarySection* DMXLibrarySection = Cast<UMovieSceneDMXLibrarySection>(Section))
89         Вызывает DMXLibrarySection->Modify()
93     Вызывает DMXTrack->SetDMXLibrary(DMXLibrary)
97 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-867079"></a>

## FDMXLibraryTrackEditor::BuildTrackContextMenu::__anonf92d57c70202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 101 · function

```
FDMXLibraryTrackEditor::BuildTrackContextMenu::__anonf92d57c70202(const TArray<FAssetData>& InAssetData)
```

Лямбда AST · строки 101–106

```
100 Захват лямбды — [AssignAsset]
102 Если (InAssetData.Num() > 0)
104   Вызывает AssignAsset(InAssetData[0].GetAsset())
```

<a id="sym-867080"></a>

## FDMXLibraryTrackEditor::BuildTrackContextMenu::__anonf92d57c70302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 109 · function

```
FDMXLibraryTrackEditor::BuildTrackContextMenu::__anonf92d57c70302(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [this, AssignAsset, AssignAssetEnterPressed]
110 Вызывает SubMenuBuilder.AddWidget(UE::DMX::CreateAssetPicker(FOnAssetSelected::CreateLambda(AssignAsset), FOnAssetEnterPressed::CreateLambda(AssignAssetEnterPressed), GetSequencer()), FText::GetEmpty(), true)
```

<a id="sym-867081"></a>

## FDMXLibraryTrackEditor::BuildAddTrackMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 120 · function

```
void FDMXLibraryTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 120–141

```
122 Объявляет — auto SubMenuCallback = [this](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddWidget( UE::DMX::CreateAssetPicker( FOnAssetSelected::CreateRaw(this, &FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequence), FOnAssetEnterPressed::CreateRaw(this, &FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequenceEnterPressed), GetSequencer() ), FText::GetEmpty(), true); };
134 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddDMXTrack", "DMX Library Track"), LOCTEXT("AddDMXTrackToolTip", "Adds a new track that controls a DMX Library's Patches functions."), FNewMenuDelegate::CreateLambda(SubMenuCallback), false, FSlateIconFinder::FindIconForClass(UDMXLibrary::StaticClass()) )
```

<a id="sym-867082"></a>

## FDMXLibraryTrackEditor::BuildAddTrackMenu::__anonf92d57c70402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 123 · function

```
FDMXLibraryTrackEditor::BuildAddTrackMenu::__anonf92d57c70402(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 123–132

```
122 Захват лямбды — [this]
124 Вызывает SubMenuBuilder.AddWidget( UE::DMX::CreateAssetPicker( FOnAssetSelected::CreateRaw(this, &FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequence), FOnAssetEnterPressed::CreateRaw(this, &FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequenceEnterPressed), GetSequencer() ), FText::GetEmpty(), true)
```

<a id="sym-867083"></a>

## FDMXLibraryTrackEditor::SupportsType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 143 · function

```
bool FDMXLibraryTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 143–146

```
145 Возвращает Type == UMovieSceneDMXLibraryTrack::StaticClass()
```

<a id="sym-867084"></a>

## FDMXLibraryTrackEditor::SupportsSequence

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 148 · function

```
bool FDMXLibraryTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 148–156

```
151 Объявляет — static UClass* LevelSequenceClass = FindObject<UClass>(nullptr, TEXT("/Script/LevelSequence.LevelSequence"), EFindObjectFlags::ExactClass);
152 Объявляет — static UClass* WidgetAnimationClass = FindObject<UClass>(nullptr, TEXT("/Script/UMG.WidgetAnimation"), EFindObjectFlags::ExactClass);
153 Возвращает InSequence != nullptr && ((LevelSequenceClass != nullptr && InSequence->GetClass()->IsChildOf(LevelSequenceClass)) || (WidgetAnimationClass != nullptr && InSequence->GetClass()->IsChildOf(WidgetAnimationClass)))
```

<a id="sym-867085"></a>

## FDMXLibraryTrackEditor::GetIconBrush

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 158 · function

```
const FSlateBrush * FDMXLibraryTrackEditor::GetIconBrush() const
```

Возвращает результат FMovieSceneTrackEditor::GetIconBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–163

```
162 Возвращает FMovieSceneTrackEditor::GetIconBrush()
```

<a id="sym-867086"></a>

## FDMXLibraryTrackEditor::BuildOutlinerEditWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 165 · function

```
TSharedPtr<SWidget> FDMXLibraryTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 165–175

```
167 Объявляет — UMovieSceneDMXLibraryTrack* DMXTrack = Cast<UMovieSceneDMXLibraryTrack>(Track);
171 Объявляет — FOnGetContent AddPatchMenuContent = FOnGetContent::CreateSP(this, &FDMXLibraryTrackEditor::OnGetAddPatchMenuContent, DMXTrack);
173 Объявляет — constexpr bool bEnabled = true;
174 Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("AddPatchButton", "Patch"), AddPatchMenuContent, Params.ViewModel)
```

<a id="sym-867087"></a>

## FDMXLibraryTrackEditor::OnGetAddPatchMenuContent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 177 · function

```
TSharedRef<SWidget> FDMXLibraryTrackEditor::OnGetAddPatchMenuContent(UMovieSceneDMXLibraryTrack * DMXTrack)
```

AST · строки 177–219

```
179 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
181 Вызывает MenuBuilder.BeginSection(NAME_None)
183 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddAllPatches", "Add all Patches"), LOCTEXT("AddAllPatchesTooltip", "Adds all Patches with at least one Fixture Function"), FSlateIcon(), FExecuteAction::CreateSP(this, &FDMXLibraryTrackEditor::HandleAddAllPatchesClicked, DMXTrack) )
190 Вызывает MenuBuilder.EndSection()
193 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("FixturePatchesHeading", "Fixture Patches"))
195 Объявляет — TArray<UDMXEntityFixturePatch*> Patches = DMXTrack->GetDMXLibrary()->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
196 Вызывает Algo::SortBy(Patches, &UDMXEntityFixturePatch::Name, [](const FString& A, const FString& B)->bool { if (A.IsNumeric() && B.IsNumeric()) { return FCString::Atof(*A) < FCString::Atof(*B); } return A < B; })
205 Перебор — for (UDMXEntityFixturePatch* Patch : Patches)
207   Объявляет — const FText PatchName = FText::FromString(Patch->GetDisplayName());
208   Вызывает MenuBuilder.AddMenuEntry( PatchName, FText::Format(LOCTEXT("AddPatchTrackTooltip", "Add track for {0}"), PatchName), FSlateIcon(), FExecuteAction::CreateSP(this, &FDMXLibraryTrackEditor::HandlePatchSelectedFromAddMenu, DMXTrack, Patch) )
216 Вызывает MenuBuilder.EndSection()
218 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-867088"></a>

## FDMXLibraryTrackEditor::OnGetAddPatchMenuContent::__anonf92d57c70502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 197 · function

```
bool FDMXLibraryTrackEditor::OnGetAddPatchMenuContent::__anonf92d57c70502(const FString& A, const FString& B)
```

Лямбда AST · строки 197–203

```
196 Захват лямбды — []
198 Если (A.IsNumeric() && B.IsNumeric())
200   Возвращает FCString::Atof(*A) < FCString::Atof(*B)
202 Возвращает A < B
```

<a id="sym-867089"></a>

## GetValidPatchMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 226 · function

```
int32 GetValidPatchMode(UDMXEntityFixturePatch * InPatch)
```

AST · строки 226–265

```
229 Если (InPatch == nullptr)
231   Возвращает INDEX_NONE
234 Объявляет — UDMXEntityFixtureType* FixtureType = InPatch->GetFixtureType();
235 Если (!IsValid(FixtureType))
237   Вызывает UE_LOGF(DMXLibraryTrackEditorLog, Warning, "%s: Fixture Patch has null parent type", __FUNCTION__)
238   Возвращает INDEX_NONE
242 Объявляет — int32 ValidActiveMode = INDEX_NONE;
244 Цикл — for (int32 ModeIndex = 0; ModeIndex < FixtureType->Modes.Num(); ++ModeIndex)
246   Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[ModeIndex];
247   Если (Mode.Functions.Num() > 0 || Mode.FixtureMatrixConfig.CellAttributes.Num() > 0)
250     Если (ModeIndex == InPatch->GetActiveModeIndex())
253       Записывает в ValidActiveMode значение ModeIndex
254       Выходит из ближайшего цикла или switch — break;
259 Если (ValidActiveMode == INDEX_NONE)
261   Вызывает UE_LOGF(DMXLibraryTrackEditorLog, Warning, "%s: No active mode set in %ls. Patch will not be recorded.", __FUNCTION__, *InPatch->Name)
264 Возвращает ValidActiveMode
```

<a id="sym-867090"></a>

## FDMXLibraryTrackEditor::HandlePatchSelectedFromAddMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 267 · function

```
void FDMXLibraryTrackEditor::HandlePatchSelectedFromAddMenu(UMovieSceneDMXLibraryTrack * Track,UDMXEntityFixturePatch * Patch)
```

AST · строки 267–320

```
269 Если (Track->GetDMXLibrary() == nullptr || Patch == nullptr || !Patch->IsValidLowLevelFast())
271   Завершает вызов без значения
274 Объявляет — UMovieScene* MovieScene = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene();
275 Если (MovieScene->IsReadOnly())
277   Завершает вызов без значения
280 Объявляет — const FName PatchFName(*Patch->GetDisplayName());
282 Объявляет — UMovieSceneSection* const* DMXLibrarySectionPtr = Track->GetAllSections().FindByPredicate([](UMovieSceneSection* Section) { return Section && Section->IsA(UMovieSceneDMXLibrarySection::StaticClass()); });
286 Если (!DMXLibrarySectionPtr)
288   Завершает вызов без значения
291 Объявляет — UMovieSceneDMXLibrarySection* DMXSection = CastChecked<UMovieSceneDMXLibrarySection>(*DMXLibrarySectionPtr);
294 Если (DMXSection->ContainsFixturePatch(Patch))
296   Завершает вызов без значения
300 Объявляет — const int32 ValidActiveMode = GetValidPatchMode(Patch);
303 Если (ValidActiveMode == INDEX_NONE)
305   Вызывает UE_LOGF(DMXLibraryTrackEditorLog, Warning, "%s: Fixture Patch has no Modes with functions in it", __FUNCTION__)
306   Завершает вызов без значения
309 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("AddPatchToTrackTransaction", "Add Patch {0} to track"), FText::FromName(PatchFName)));
310 Вызывает DMXSection->Modify()
311 Вызывает DMXSection->AddFixturePatch(Patch)
314 Если (ValidActiveMode != Patch->GetActiveModeIndex())
316   Вызывает DMXSection->SetFixturePatchActiveMode(Patch, ValidActiveMode)
319 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-867091"></a>

## FDMXLibraryTrackEditor::HandlePatchSelectedFromAddMenu::__anonf92d57c70602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 283 · function

```
FDMXLibraryTrackEditor::HandlePatchSelectedFromAddMenu::__anonf92d57c70602(UMovieSceneSection* Section)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — []
284 Возвращает Section && Section->IsA(UMovieSceneDMXLibrarySection::StaticClass())
```

<a id="sym-867092"></a>

## FDMXLibraryTrackEditor::HandleAddAllPatchesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 322 · function

```
void FDMXLibraryTrackEditor::HandleAddAllPatchesClicked(UMovieSceneDMXLibraryTrack * Track)
```

AST · строки 322–395

```
324 Если (Track->GetDMXLibrary() == nullptr)
326   Завершает вызов без значения
329 Объявляет — UMovieScene* MovieScene = GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene();
330 Если (MovieScene->IsReadOnly())
332   Завершает вызов без значения
335 Объявляет — UMovieSceneSection* const* DMXLibrarySectionPtr = Track->GetAllSections().FindByPredicate([](UMovieSceneSection* Section) { return Section && Section->IsA(UMovieSceneDMXLibrarySection::StaticClass()); });
339 Если (!DMXLibrarySectionPtr)
341   Завершает вызов без значения
344 Объявляет — UMovieSceneDMXLibrarySection* DMXSection = CastChecked<UMovieSceneDMXLibrarySection>(*DMXLibrarySectionPtr);
346 Объявляет — const TArray<UDMXEntityFixturePatch*>&& LibraryPatches = Track->GetDMXLibrary()->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
348 Объявляет — const TArray<UDMXEntityFixturePatch*>&& SectionPatches = DMXSection->GetFixturePatches();
350 Если (SectionPatches.Num() >= LibraryPatches.Num())
353   Завершает вызов без значения
356 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddAllPatchesToTrackTransaction", "Add all Patches to track"));
357 Вызывает DMXSection->Modify()
360 Перебор — for (UDMXEntityFixturePatch* Patch : LibraryPatches)
362   Если (Patch == nullptr || !Patch->IsValidLowLevelFast())
364     Переходит к следующей итерации — continue;
368   Если (SectionPatches.Contains(Patch))
370     Переходит к следующей итерации — continue;
374   Объявляет — int32 ValidActiveMode = GetValidPatchMode(Patch);
377   Если (ValidActiveMode == INDEX_NONE)
379     Вызывает UE_LOGF(DMXLibraryTrackEditorLog, Warning, "%s: Fixture Patch has no Modes with functions in it", __FUNCTION__)
380     Переходит к следующей итерации — continue;
383   Вызывает DMXSection->AddFixturePatch(Patch)
386   Если (ValidActiveMode != Patch->GetActiveModeIndex())
388     Вызывает DMXSection->SetFixturePatchActiveMode(Patch, ValidActiveMode)
392 Вызывает GetSequencer()->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
394 Завершает вызов без значения
```

<a id="sym-867093"></a>

## FDMXLibraryTrackEditor::HandleAddAllPatchesClicked::__anonf92d57c70702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 336 · function

```
FDMXLibraryTrackEditor::HandleAddAllPatchesClicked::__anonf92d57c70702(UMovieSceneSection* Section)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — []
337 Возвращает Section && Section->IsA(UMovieSceneDMXLibrarySection::StaticClass())
```

<a id="sym-867094"></a>

## FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequence

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 397 · function

```
void FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequence(const FAssetData & InAssetData)
```

AST · строки 397–440

```
399 Вызывает FSlateApplication::Get().DismissAllMenus()
401 Объявляет — UDMXLibrary* Library = Cast<UDMXLibrary>(InAssetData.GetAsset());
402 Объявляет — UMovieScene* MovieScene = GetFocusedMovieScene();
403 Если (Library == nullptr || MovieScene == nullptr)
405   Завершает вызов без значения
408 Если (MovieScene->IsReadOnly())
410   Завершает вызов без значения
414 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
416   Если (auto* DMXTrack = Cast<UMovieSceneDMXLibraryTrack>(Track))
418     Если (DMXTrack->GetDMXLibrary() == Library)
420       Завершает вызов без значения
425 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddDMXTrackTransaction", "Add DMX Library Track"));
427 Вызывает MovieScene->Modify()
428 Объявляет — UMovieSceneDMXLibraryTrack* Track = MovieScene->AddTrack<UMovieSceneDMXLibraryTrack>();
429 Вызывает check(Track)
431 Вызывает Track->SetDMXLibrary(Library)
432 Объявляет — UMovieSceneSection* DMXSection = Track->CreateNewSection();
433 Вызывает DMXSection->SetRange(MovieScene->GetPlaybackRange())
434 Вызывает Track->AddSection(*DMXSection)
436 Если (GetSequencer().IsValid())
438   Вызывает GetSequencer()->OnAddTrack(Track, FGuid())
```

<a id="sym-867095"></a>

## FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequenceEnterPressed

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 442 · function

```
void FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequenceEnterPressed(const TArray<FAssetData> & InAssetData)
```

AST · строки 442–448

```
444 Если (InAssetData.Num() > 0)
446   Вызывает AddDMXLibraryTrackToSequence(InAssetData[0].GetAsset())
```

<a id="sym-867096"></a>

## FDMXLibraryTrackEditor::HandleAssetAdded

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 450 · function

```
bool FDMXLibraryTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

AST · строки 450–458

```
452 Если (UDMXLibrary* Library = Cast<UDMXLibrary>(Asset))
454   Вызывает AddDMXLibraryTrackToSequence(FAssetData(Library))
457 Возвращает false
```

<a id="sym-867097"></a>

## FDMXLibraryTrackEditor::MakeSectionInterface

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.cpp, строка 460 · function

```
TSharedRef<ISequencerSection> FDMXLibraryTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 460–464

```
462 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
463 Возвращает MakeShared<FDMXLibrarySection>(SectionObject, GetSequencer())
```

<a id="sym-867098"></a>

## FDMXLibraryTrackEditor::FDMXLibraryTrackEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 21 · prototype

```
FDMXLibraryTrackEditor::FDMXLibraryTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0868.md#sym-867074)

Комментарий исходника

```
Constructor.
```

<a id="sym-867099"></a>

## FDMXLibraryTrackEditor::CreateTrackEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 24 · prototype

```
TSharedRef<ISequencerTrackEditor> FDMXLibraryTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0868.md#sym-867075)

Комментарий исходника

```
Factory function
```

<a id="sym-867100"></a>

## FDMXLibraryTrackEditor::BuildTrackContextMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 31 · prototype

```
void FDMXLibraryTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0868.md#sym-867077)

Комментарий исходника

```
Provides the context menu custom options when right-clicking a DMX Library track
```

<a id="sym-867101"></a>

## FDMXLibraryTrackEditor::BuildAddTrackMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 34 · prototype

```
void FDMXLibraryTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0868.md#sym-867081)

Комментарий исходника

```
Adds the DMX Library track option to Sequencer's "Add Track" menu
```

<a id="sym-867102"></a>

## FDMXLibraryTrackEditor::SupportsType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 37 · prototype

```
bool FDMXLibraryTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867083)

Комментарий исходника

```
Returns whether this track editor is suitable for the passed in type of track
```

<a id="sym-867103"></a>

## FDMXLibraryTrackEditor::SupportsSequence

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 40 · prototype

```
bool FDMXLibraryTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867084)

Комментарий исходника

```
Returns what types of Sequence the DMX Library track can be added to
```

<a id="sym-867104"></a>

## FDMXLibraryTrackEditor::GetIconBrush

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 43 · prototype

```
const FSlateBrush * FDMXLibraryTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867085)

Комментарий исходника

```
Gets the icon for the DMX Library track
```

<a id="sym-867105"></a>

## FDMXLibraryTrackEditor::BuildOutlinerEditWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 46 · prototype

```
TSharedPtr<SWidget> FDMXLibraryTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0868.md#sym-867086)

Комментарий исходника

```
Builds the widget that goes on the right of the track node. In this case, the "+ Patch" menu.
```

<a id="sym-867106"></a>

## FDMXLibraryTrackEditor::HandleAssetAdded

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 49 · prototype

```
bool FDMXLibraryTrackEditor::HandleAssetAdded(UObject * Asset,const FGuid & TargetObjectGuid)
```

[Разбор связанной реализации](symbols-0868.md#sym-867096)

Комментарий исходника

```
Handles when a DMX Library asset is dragged into the Sequence editor
```

<a id="sym-867107"></a>

## FDMXLibraryTrackEditor::MakeSectionInterface

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 52 · prototype

```
TSharedRef<ISequencerSection> FDMXLibraryTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0868.md#sym-867097)

Комментарий исходника

```
Returns editor customization of the sections
```

<a id="sym-867108"></a>

## FDMXLibraryTrackEditor::OnGetAddPatchMenuContent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 57 · prototype

```
TSharedRef<SWidget> FDMXLibraryTrackEditor::OnGetAddPatchMenuContent(UMovieSceneDMXLibraryTrack * DMXTrack)
```

[Разбор связанной реализации](symbols-0868.md#sym-867087)

Комментарий исходника

```
Provides the contents of the add Patch menu, displaying all Patches from this DMX Library.
```

<a id="sym-867109"></a>

## FDMXLibraryTrackEditor::HandlePatchSelectedFromAddMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 60 · prototype

```
void FDMXLibraryTrackEditor::HandlePatchSelectedFromAddMenu(UMovieSceneDMXLibraryTrack * Track,UDMXEntityFixturePatch * Patch)
```

[Разбор связанной реализации](symbols-0868.md#sym-867090)

Комментарий исходника

```
Creates a Patch section using the selected Fixture Patch from the "+ Patch" menu
```

<a id="sym-867110"></a>

## FDMXLibraryTrackEditor::HandleAddAllPatchesClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 63 · prototype

```
void FDMXLibraryTrackEditor::HandleAddAllPatchesClicked(UMovieSceneDMXLibraryTrack * Track)
```

[Разбор связанной реализации](symbols-0868.md#sym-867092)

Комментарий исходника

```
Adds all Library's Patches as channels of the DMX Library track
```

<a id="sym-867111"></a>

## FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequence

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 66 · prototype

```
void FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequence(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0868.md#sym-867094)

Комментарий исходника

```
Creates a new DMX Library track on the active Sequence, using the selected DMX Library asset
```

<a id="sym-867112"></a>

## FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequenceEnterPressed

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/DMXLibraryTrackEditor.h, строка 67 · prototype

```
void FDMXLibraryTrackEditor::AddDMXLibraryTrackToSequenceEnterPressed(const TArray<FAssetData> & InAssetData)
```

[Разбор связанной реализации](symbols-0868.md#sym-867095)

<a id="sym-867113"></a>

## UMovieSceneDMXLibraryTrackRecorder::CreateTrack

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.cpp, строка 36 · function

```
TWeakObjectPtr<UMovieSceneDMXLibraryTrack> UMovieSceneDMXLibraryTrackRecorder::CreateTrack(UMovieScene * InMovieScene,UDMXLibrary * Library,const TArray<FDMXEntityFixturePatchRef> & InFixturePatchRefs,bool bInDiscardSamplesBeforeStart,bool bRecordNormalizedValues)
```

AST · строки 36–94

```
38 Вызывает check(Library)
40 Записывает в FixturePatchRefs значение InFixturePatchRefs
43 Вызывает FixturePatchRefs.RemoveAll([](const FDMXEntityFixturePatchRef& Ref) { UDMXEntityFixturePatch* FixturePatch = Ref.GetFixturePatch(); return !IsValid(FixturePatch) || !IsValid(FixturePatch->GetFixtureType()); })
50 Записывает в MovieScene значение InMovieScene
51 Записывает в bDiscardSamplesBeforeStart значение bInDiscardSamplesBeforeStart
53 Записывает в DMXLibraryTrack значение MovieScene->AddTrack<UMovieSceneDMXLibraryTrack>()
54 Вызывает DMXLibraryTrack->SetDMXLibrary(Library)
56 Записывает в DMXLibrarySection значение Cast<UMovieSceneDMXLibrarySection>(DMXLibraryTrack->CreateNewSection())
57 Если (DMXLibrarySection.IsValid())
59   Вызывает DMXLibrarySection->SetIsActive(false)
60   Вызывает DMXLibraryTrack->AddSection(*DMXLibrarySection)
62   Вызывает DMXLibrarySection->AddFixturePatches(FixturePatchRefs)
64   Записывает в DMXLibrarySection->bUseNormalizedValues значение bRecordNormalizedValues
69   Перебор — for (FDMXFixturePatchChannel& FixturePatchChannel : DMXLibrarySection->GetMutableFixturePatchChannels())
71     Если (FixturePatchRefs.Contains(FixturePatchChannel.Reference.GetFixturePatch()))
73       Перебор — for (FDMXFixtureFunctionChannel& FunctionChannel : FixturePatchChannel.FunctionChannels)
75         Вызывает FunctionChannel.Channel.Reset()
81   Вызывает DMXLibrarySection->SetRange(DMXLibrarySection->GetAutoSizeRange().Get(TRange<FFrameNumber>(0, 0)))
84   Вызывает DMXLibrarySection->ExpandToFrame(0)
87   Вызывает DMXLibrarySection->SetIsRecording(true)
90   Записывает в AsyncDMXRecorder значение MakeShared<FDMXAsyncDMXRecorder>(Library, DMXLibrarySection.Get())
93 Возвращает DMXLibraryTrack
```

<a id="sym-867114"></a>

## UMovieSceneDMXLibraryTrackRecorder::CreateTrack::__anond7234c440102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.cpp, строка 43 · function

```
UMovieSceneDMXLibraryTrackRecorder::CreateTrack::__anond7234c440102(const FDMXEntityFixturePatchRef& Ref)
```

Лямбда AST · строки 43–48

```
43 Захват лямбды — []
44 Объявляет — UDMXEntityFixturePatch* FixturePatch = Ref.GetFixturePatch();
45 Возвращает !IsValid(FixturePatch) || !IsValid(FixturePatch->GetFixtureType())
```

<a id="sym-867115"></a>

## UMovieSceneDMXLibraryTrackRecorder::SetSectionStartTimecodeImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.cpp, строка 96 · function

```
void UMovieSceneDMXLibraryTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

AST · строки 96–116

```
98 Вызывает check(AsyncDMXRecorder.IsValid())
100 Если (DMXLibrarySection.IsValid() && DMXLibraryTrack.IsValid())
102   Записывает в DMXLibrarySection->TimecodeSource значение FMovieSceneTimecodeSource(InSectionStartTimecode)
104   Объявляет — FTakeRecorderParameters Parameters;
105   Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
106   Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
108   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
109   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
111   Записывает в RecordStartTime значение FApp::GetCurrentTime()
112   Записывает в RecordStartFrame значение Parameters.Project.bStartAtCurrentTimecode ? FFrameRate::TransformTime(FFrameTime(InSectionStartTimecode.ToFrameNumber(DisplayRate)), DisplayRate, TickResolution).FloorToFrame() : MovieScene->GetPlaybackRange().GetLowerBoundValue()
114   Вызывает AsyncDMXRecorder->StartRecording(RecordStartTime, RecordStartFrame, TickResolution)
```

<a id="sym-867116"></a>

## UMovieSceneDMXLibraryTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.cpp, строка 118 · function

```
UMovieSceneSection * UMovieSceneDMXLibraryTrackRecorder::GetMovieSceneSection() const
```

AST · строки 118–121

```
120 Возвращает Cast<UMovieSceneSection>(DMXLibrarySection.Get())
```

<a id="sym-867117"></a>

## UMovieSceneDMXLibraryTrackRecorder::StopRecordingImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.cpp, строка 123 · function

```
void UMovieSceneDMXLibraryTrackRecorder::StopRecordingImpl()
```

AST · строки 123–132

```
125 Вызывает check(AsyncDMXRecorder.IsValid())
128 Вызывает AsyncDMXRecorder->StopRecording()
131 Вызывает DMXLibrarySection->SetIsRecording(false)
```

<a id="sym-867118"></a>

## UMovieSceneDMXLibraryTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.cpp, строка 134 · function

```
void UMovieSceneDMXLibraryTrackRecorder::FinalizeTrackImpl()
```

AST · строки 134–192

```
136 Вызывает check(AsyncDMXRecorder.IsValid())
138 Если (UMovieSceneDMXLibrarySection* LibrarySection = DMXLibrarySection.Get())
142   Объявляет — TArray<FDMXFunctionChannelData> FunctionChannelData = AsyncDMXRecorder->GetRecordedData();
143   Объявляет — int32 TotalNumChannels = FunctionChannelData.Num();
145   Объявляет — FScopedSlowTask WriteKeyframesTask(TotalNumChannels, FText::Format(LOCTEXT("WriteRecordedDMXData", "Writing Sequencer Channels for {0} DMX Attributes"), TotalNumChannels));
146   Объявляет — const bool bShowCancelButton = true;
147   Объявляет — const bool bAllowInPie = true;
148   Вызывает WriteKeyframesTask.MakeDialog(bShowCancelButton, bAllowInPie)
150   Перебор — for (FDMXFunctionChannelData& SingleChannelData : FunctionChannelData)
152     Если (FDMXFixtureFunctionChannel* FunctionChannel = SingleChannelData.TryGetFunctionChannel(DMXLibrarySection.Get()))
155       Если (bDiscardSamplesBeforeStart)
157         Объявляет — const int32 LastDiscardSampleIndex = SingleChannelData.Times.IndexOfByPredicate([this](const FFrameNumber& FrameNumber) { return FrameNumber < DMXLibrarySection->GetInclusiveStartFrame(); });
162         Цикл — for (int32 DiscardIndex = 0; DiscardIndex < LastDiscardSampleIndex; DiscardIndex++)
164           Вызывает SingleChannelData.Times.RemoveAt(DiscardIndex)
165           Вызывает SingleChannelData.Values.RemoveAt(DiscardIndex)
169       Вызывает FunctionChannel->Channel.AddKeys(SingleChannelData.Times, SingleChannelData.Values)
172     Вызывает WriteKeyframesTask.EnterProgressFrame()
176   Если (DMXLibrarySection.IsValid())
179     Объявляет — TOptional<TRange<FFrameNumber> > DefaultSectionLength = DMXLibrarySection->GetAutoSizeRange();
180     Если (DefaultSectionLength.IsSet())
182       Вызывает DMXLibrarySection->SetRange(DefaultSectionLength.GetValue())
186     Вызывает DMXLibrarySection->RebuildPlaybackCache()
189     Вызывает DMXLibrarySection->SetIsActive(true)
```

<a id="sym-867119"></a>

## UMovieSceneDMXLibraryTrackRecorder::FinalizeTrackImpl::__anond7234c440202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.cpp, строка 158 · function

```
UMovieSceneDMXLibraryTrackRecorder::FinalizeTrackImpl::__anond7234c440202(const FFrameNumber& FrameNumber)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [this]
159 Возвращает FrameNumber < DMXLibrarySection->GetInclusiveStartFrame()
```

<a id="sym-867120"></a>

## UMovieSceneDMXLibraryTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.cpp, строка 194 · function

```
void UMovieSceneDMXLibraryTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentFrameTime)
```

AST · строки 194–204

```
196 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXTakeRecorderRecordSample)
199 Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
200 Объявляет — FFrameNumber CurrentFrame = CurrentFrameTime.ConvertTo(TickResolution).FloorToFrame();
201 Вызывает DMXLibrarySection->ExpandToFrame(CurrentFrame)
```

<a id="sym-867121"></a>

## UMovieSceneDMXLibraryTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.cpp, строка 206 · function

```
bool UMovieSceneDMXLibraryTrackRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 206–210

```
208 Вызывает UE_LOG_DMXEDITOR(Warning, TEXT("Loading recorded file for DMX Library tracks is not supported."))
209 Возвращает false
```

<a id="sym-867122"></a>

## UMovieSceneDMXLibraryTrackRecorder::RecordSampleImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.h, строка 39 · prototype

```
void UMovieSceneDMXLibraryTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentFrameTime)
```

[Разбор связанной реализации](symbols-0868.md#sym-867120)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-867123"></a>

## UMovieSceneDMXLibraryTrackRecorder::FinalizeTrackImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.h, строка 40 · prototype

```
void UMovieSceneDMXLibraryTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0868.md#sym-867118)

<a id="sym-867124"></a>

## UMovieSceneDMXLibraryTrackRecorder::SetSectionStartTimecodeImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.h, строка 41 · prototype

```
void UMovieSceneDMXLibraryTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

[Разбор связанной реализации](symbols-0868.md#sym-867115)

<a id="sym-867125"></a>

## UMovieSceneDMXLibraryTrackRecorder::GetMovieSceneSection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.h, строка 42 · prototype

```
UMovieSceneSection * UMovieSceneDMXLibraryTrackRecorder::GetMovieSceneSection() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867116)

<a id="sym-867126"></a>

## UMovieSceneDMXLibraryTrackRecorder::StopRecordingImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.h, строка 43 · prototype

```
void UMovieSceneDMXLibraryTrackRecorder::StopRecordingImpl()
```

[Разбор связанной реализации](symbols-0868.md#sym-867117)

<a id="sym-867127"></a>

## UMovieSceneDMXLibraryTrackRecorder::LoadRecordedFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.h, строка 44 · prototype

```
bool UMovieSceneDMXLibraryTrackRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

[Разбор связанной реализации](symbols-0868.md#sym-867121)

<a id="sym-867128"></a>

## UMovieSceneDMXLibraryTrackRecorder::CreateTrack

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/MovieSceneDMXLibraryTrackRecorder.h, строка 49 · prototype

```
TWeakObjectPtr<UMovieSceneDMXLibraryTrack> UMovieSceneDMXLibraryTrackRecorder::CreateTrack(UMovieScene * InMovieScene,UDMXLibrary * Library,const TArray<FDMXEntityFixturePatchRef> & InFixturePatchRefs,bool bDiscardSamplesBeforeStart,bool bRecordNormalizedValues)
```

[Разбор связанной реализации](symbols-0868.md#sym-867113)

Комментарий исходника

```
Creates a track. We don't call UMovieSceneTrackRecorder::CreateTrack or CreateTrackImpl since that expects an  ObjectToRecord and a GUID which isn't needed.
```

<a id="sym-867129"></a>

## UTakeRecorderDMXLibrarySource::UTakeRecorderDMXLibrarySource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 22 · function

```
UTakeRecorderDMXLibrarySource::UTakeRecorderDMXLibrarySource(const FObjectInitializer & ObjInit)
```

AST · строки 22–30

```
23 Инициализирует — : Super(ObjInit) , DMXLibrary(nullptr) , bRecordNormalizedValues(true) , bDiscardSamplesBeforeStart(true)
29 Записывает в TrackTint значение FColor(0.0f, 125.0f, 255.0f, 65.0f)
```

<a id="sym-867130"></a>

## UTakeRecorderDMXLibrarySource::AddAllPatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 32 · function

```
void UTakeRecorderDMXLibrarySource::AddAllPatches()
```

AST · строки 32–61

```
34 Если (DMXLibrary == nullptr || !DMXLibrary->IsValidLowLevelFast())
36   Завершает вызов без значения
39 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
42 Вызывает FixturePatches.Sort([](UDMXEntityFixturePatch& FirstPatch, UDMXEntityFixturePatch& SecondPatch) { if (FirstPatch.GetUniverseID() < SecondPatch.GetUniverseID()) { return true; } else if (FirstPatch.GetUniverseID() > SecondPatch.GetUniverseID()) { return false; } return FirstPatch.GetStartingChannel() <= SecondPatch.GetStartingChannel(); })
56 Вызывает FixturePatchRefs.Reset()
57 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
59   Вызывает FixturePatchRefs.Add(FDMXEntityFixturePatchRef(FixturePatch))
```

<a id="sym-867131"></a>

## UTakeRecorderDMXLibrarySource::AddAllPatches::__anon72a041570102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 42 · function

```
UTakeRecorderDMXLibrarySource::AddAllPatches::__anon72a041570102(UDMXEntityFixturePatch& FirstPatch, UDMXEntityFixturePatch& SecondPatch)
```

Лямбда AST · строки 42–53

```
42 Захват лямбды — []
43 Если (FirstPatch.GetUniverseID() < SecondPatch.GetUniverseID())
45   Возвращает true
47 Иначе
47   Если (FirstPatch.GetUniverseID() > SecondPatch.GetUniverseID())
49     Возвращает false
52 Возвращает FirstPatch.GetStartingChannel() <= SecondPatch.GetStartingChannel()
```

<a id="sym-867132"></a>

## UTakeRecorderDMXLibrarySource::PreRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 63 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderDMXLibrarySource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 63–77

```
65 Если (DMXLibrary)
67   Объявляет — UMovieScene* MovieScene = InRootSequence->GetMovieScene();
68   Записывает в TrackRecorder значение NewObject<UMovieSceneDMXLibraryTrackRecorder>()
69   Записывает в CachedDMXLibraryTrack значение TrackRecorder->CreateTrack(MovieScene, DMXLibrary, FixturePatchRefs, bDiscardSamplesBeforeStart, bRecordNormalizedValues)
71 Иначе
73   Вызывает UE_LOGF(LogDMXProtocol, Error, "No library specified for DMX Track Recorder.")
76 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-867133"></a>

## UTakeRecorderDMXLibrarySource::TickRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 79 · function

```
void UTakeRecorderDMXLibrarySource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 79–85

```
81 Если (TrackRecorder)
83   Вызывает TrackRecorder->RecordSample(CurrentTime)
```

<a id="sym-867134"></a>

## UTakeRecorderDMXLibrarySource::StartRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 87 · function

```
void UTakeRecorderDMXLibrarySource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

AST · строки 87–93

```
89 Если (TrackRecorder)
91   Вызывает TrackRecorder->SetSectionStartTimecode(InSectionStartTimecode, InSectionFirstFrame)
```

<a id="sym-867135"></a>

## UTakeRecorderDMXLibrarySource::StopRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 95 · function

```
void UTakeRecorderDMXLibrarySource::StopRecording(class ULevelSequence * InSequence)
```

AST · строки 95–101

```
97 Если (TrackRecorder)
99   Вызывает TrackRecorder->StopRecording()
```

<a id="sym-867136"></a>

## UTakeRecorderDMXLibrarySource::PostRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 103 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderDMXLibrarySource::PostRecording(class ULevelSequence * InSequence,ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 103–112

```
105 Если (TrackRecorder)
107   Вызывает TrackRecorder->FinalizeTrack()
110 Записывает в TrackRecorder значение nullptr
111 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-867137"></a>

## UTakeRecorderDMXLibrarySource::AddContentsToFolder

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 114 · function

```
void UTakeRecorderDMXLibrarySource::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

AST · строки 114–120

```
116 Если (CachedDMXLibraryTrack.IsValid())
118   Вызывает InFolder->AddChildTrack(CachedDMXLibraryTrack.Get())
```

<a id="sym-867138"></a>

## UTakeRecorderDMXLibrarySource::GetDisplayTextImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 122 · function

```
FText UTakeRecorderDMXLibrarySource::GetDisplayTextImpl() const
```

AST · строки 122–130

```
124 Если (DMXLibrary != nullptr && DMXLibrary->IsValidLowLevelFast())
126   Возвращает FText::FromString(DMXLibrary->GetName())
129 Возвращает LOCTEXT("Display Text", "Null DMX Library")
```

<a id="sym-867139"></a>

## UTakeRecorderDMXLibrarySource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 132 · function

```
FText UTakeRecorderDMXLibrarySource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат LOCTEXT с аргументами "TakeRecorderDisplayName", "DMX Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает LOCTEXT("TakeRecorderDisplayName", "DMX Library")
```

<a id="sym-867140"></a>

## UTakeRecorderDMXLibrarySource::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 137 · function

```
void UTakeRecorderDMXLibrarySource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 137–203

```
139 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
141 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
143 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTakeRecorderDMXLibrarySource, FixturePatchRefs))
146   Объявляет — int32 ChangedIndex = PropertyChangedEvent.GetArrayIndex(PropertyName.ToString());
147   Если (FixturePatchRefs.IsValidIndex(ChangedIndex))
149     Объявляет — UDMXEntityFixturePatch* SelectedPatch = FixturePatchRefs[ChangedIndex].GetFixturePatch();
151     Если (SelectedPatch)
153       Объявляет — const bool bIsDuplicate = [this, ChangedIndex, SelectedPatch]() -> const bool { for (int32 IdxPatchRef = 0; IdxPatchRef < FixturePatchRefs.Num(); IdxPatchRef++) { if (IdxPatchRef == ChangedIndex) { continue; } if (FixturePatchRefs[IdxPatchRef].GetFixturePatch() == SelectedPatch) { return true; } } return false; }();
171       Если (bIsDuplicate)
173         Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("SetFixturePatchTwice", "{0} already has a track."), FText::FromString(SelectedPatch->GetDisplayName())));
174         Записывает в Info.ExpireDuration значение 5.f
175         Вызывает FSlateNotificationManager::Get().AddNotification(Info)
178         Вызывает FixturePatchRefs[ChangedIndex].SetEntity(nullptr)
184   Вызывает ResetPatchesLibrary()
186 Иначе
186   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTakeRecorderDMXLibrarySource, AddAllPatchesDummy))
189     Вызывает ResetPatchesLibrary()
191   Иначе
191     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTakeRecorderDMXLibrarySource, DMXLibrary))
195       Если (FixturePatchRefs.Num() > 0)
197         Если (FixturePatchRefs[0].DMXLibrary != DMXLibrary)
199           Вызывает FixturePatchRefs.Empty()
```

<a id="sym-867141"></a>

## UTakeRecorderDMXLibrarySource::PostEditChangeProperty::__anon72a041570202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 154 · function

```
const bool UTakeRecorderDMXLibrarySource::PostEditChangeProperty::__anon72a041570202()
```

Лямбда AST · строки 154–169

```
153 Захват лямбды — [this, ChangedIndex, SelectedPatch]
155 Цикл — for (int32 IdxPatchRef = 0; IdxPatchRef < FixturePatchRefs.Num(); IdxPatchRef++)
157   Если (IdxPatchRef == ChangedIndex)
159     Переходит к следующей итерации — continue;
162   Если (FixturePatchRefs[IdxPatchRef].GetFixturePatch() == SelectedPatch)
164     Возвращает true
168 Возвращает false
```

<a id="sym-867142"></a>

## UTakeRecorderDMXLibrarySource::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 205 · function

```
void UTakeRecorderDMXLibrarySource::PostLoad()
```

AST · строки 205–211

```
207 Вызывает Super::PostLoad()
210 Вызывает ResetPatchesLibrary()
```

<a id="sym-867143"></a>

## UTakeRecorderDMXLibrarySource::ResetPatchesLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.cpp, строка 213 · function

```
void UTakeRecorderDMXLibrarySource::ResetPatchesLibrary()
```

AST · строки 213–220

```
215 Перебор — for (FDMXEntityFixturePatchRef& PatchRef : FixturePatchRefs)
217   Записывает в PatchRef.bDisplayLibraryPicker значение false
218   Записывает в PatchRef.DMXLibrary значение DMXLibrary
```

<a id="sym-867144"></a>

## UTakeRecorderDMXLibrarySource::UTakeRecorderDMXLibrarySource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 38 · prototype

```
UTakeRecorderDMXLibrarySource::UTakeRecorderDMXLibrarySource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0868.md#sym-867129)

<a id="sym-867145"></a>

## UTakeRecorderDMXLibrarySource::SupportsSubscenes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 66 · function

```
bool UTakeRecorderDMXLibrarySource::SupportsSubscenes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-867146"></a>

## UTakeRecorderDMXLibrarySource::AddAllPatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 72 · prototype

```
void UTakeRecorderDMXLibrarySource::AddAllPatches()
```

[Разбор связанной реализации](symbols-0868.md#sym-867130)

Комментарий исходника

```
Adds all Patches from the active DMX Library as recording sources
```

<a id="sym-867147"></a>

## UTakeRecorderDMXLibrarySource::PreRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 76 · prototype

```
TArray<UTakeRecorderSource * > UTakeRecorderDMXLibrarySource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0868.md#sym-867132)

Комментарий исходника

```
~Begin UTakeRecorderSource Interface
```

<a id="sym-867148"></a>

## UTakeRecorderDMXLibrarySource::StartRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 77 · prototype

```
void UTakeRecorderDMXLibrarySource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0868.md#sym-867134)

<a id="sym-867149"></a>

## UTakeRecorderDMXLibrarySource::StopRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 78 · prototype

```
void UTakeRecorderDMXLibrarySource::StopRecording(class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0868.md#sym-867135)

<a id="sym-867150"></a>

## UTakeRecorderDMXLibrarySource::TickRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 79 · prototype

```
void UTakeRecorderDMXLibrarySource::TickRecording(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0868.md#sym-867133)

<a id="sym-867151"></a>

## UTakeRecorderDMXLibrarySource::PostRecording

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 80 · prototype

```
TArray<UTakeRecorderSource * > UTakeRecorderDMXLibrarySource::PostRecording(class ULevelSequence * InSequence,ULevelSequence * InRootSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0868.md#sym-867136)

<a id="sym-867152"></a>

## UTakeRecorderDMXLibrarySource::AddContentsToFolder

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 81 · prototype

```
void UTakeRecorderDMXLibrarySource::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

[Разбор связанной реализации](symbols-0868.md#sym-867137)

<a id="sym-867153"></a>

## UTakeRecorderDMXLibrarySource::GetDisplayTextImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 82 · prototype

```
FText UTakeRecorderDMXLibrarySource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867138)

<a id="sym-867154"></a>

## UTakeRecorderDMXLibrarySource::GetAddSourceDisplayTextImpl

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 83 · prototype

```
FText UTakeRecorderDMXLibrarySource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867139)

<a id="sym-867155"></a>

## UTakeRecorderDMXLibrarySource::PostEditChangeProperty

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 87 · prototype

```
void UTakeRecorderDMXLibrarySource::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867140)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-867156"></a>

## UTakeRecorderDMXLibrarySource::PostLoad

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 88 · prototype

```
void UTakeRecorderDMXLibrarySource::PostLoad()
```

[Разбор связанной реализации](symbols-0868.md#sym-867142)

<a id="sym-867157"></a>

## UTakeRecorderDMXLibrarySource::ResetPatchesLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Sequencer/TakeRecorderDMXLibrarySource.h, строка 95 · prototype

```
void UTakeRecorderDMXLibrarySource::ResetPatchesLibrary()
```

[Разбор связанной реализации](symbols-0868.md#sym-867143)

Комментарий исходника

```
Make sure all EntityRefs don't display their Library property and
that they use this source's DMX Library as their library.
```

<a id="sym-867158"></a>

## FDMXEditorPropertyTabSummoner::SpawnTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.cpp, строка 19 · function

```
TSharedRef<SDockTab> FDMXEditorPropertyTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 19–27

```
21 Объявляет — TSharedRef<SDockTab> NewTab = FWorkflowTabFactory::SpawnTab(Info);
22 Вызывает NewTab->SetTag(GetIdentifier())
24 Объявляет — TSharedPtr<FDMXEditor> DMXEditor = StaticCastSharedPtr<FDMXEditor>(HostingApp.Pin());
26 Возвращает NewTab
```

<a id="sym-867159"></a>

## FDMXLibraryEditorTabSummoner::FDMXLibraryEditorTabSummoner

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.cpp, строка 29 · function

```
FDMXLibraryEditorTabSummoner::FDMXLibraryEditorTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

AST · строки 29–39

```
30 Инициализирует — : FDMXEditorPropertyTabSummoner(UE::DMX::FDMXEditorTabNames::DMXLibraryEditor, InHostingApp)
32 Записывает в TabLabel значение LOCTEXT("DMXLibraryEditorTabName", "Library Settings")
33 Записывает в TabIcon значение FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.DMXLibrarySettings")
35 Записывает в bIsSingleton значение true
37 Записывает в ViewMenuDescription значение LOCTEXT("DMXLibraryEditorTabView", "Library Settings")
38 Записывает в ViewMenuTooltip значение LOCTEXT("DMXLibraryEditorTabMenuTooltip", "Show the Library Settings view")
```

<a id="sym-867160"></a>

## FDMXLibraryEditorTabSummoner::CreateTabBody

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.cpp, строка 41 · function

```
TSharedRef<SWidget> FDMXLibraryEditorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 41–46

```
43 Объявляет — TSharedPtr<FDMXEditor> DMXEditor = StaticCastSharedPtr<FDMXEditor>(HostingApp.Pin());
45 Возвращает DMXEditor->GetDMXLibraryEditorTab()
```

<a id="sym-867161"></a>

## FDMXLibraryEditorTabSummoner::GetTabToolTipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.cpp, строка 48 · function

```
FText FDMXLibraryEditorTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "DMXLibraryEditorTabTooltip", "Settings specific to this Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает LOCTEXT("DMXLibraryEditorTabTooltip", "Settings specific to this Library")
```

<a id="sym-867162"></a>

## FDMXEditorFixtureTypesSummoner::FDMXEditorFixtureTypesSummoner

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.cpp, строка 53 · function

```
FDMXEditorFixtureTypesSummoner::FDMXEditorFixtureTypesSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

AST · строки 53–63

```
54 Инициализирует — : FDMXEditorPropertyTabSummoner(UE::DMX::FDMXEditorTabNames::DMXFixtureTypesEditor, InHostingApp)
56 Записывает в TabLabel значение LOCTEXT("DMXFixtureTypesTabLabel", "Fixture Types")
57 Записывает в TabIcon значение FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.FixtureType")
59 Записывает в bIsSingleton значение true
61 Записывает в ViewMenuDescription значение LOCTEXT("DMXFixtureTypesView", "Fixture Types")
62 Записывает в ViewMenuTooltip значение LOCTEXT("DMXFixtureTypesViewTooltip", "Show the fixture types view")
```

<a id="sym-867163"></a>

## FDMXEditorFixtureTypesSummoner::CreateTabBody

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.cpp, строка 65 · function

```
TSharedRef<SWidget> FDMXEditorFixtureTypesSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 65–70

```
67 Объявляет — TSharedPtr<FDMXEditor> DMXEditor = StaticCastSharedPtr<FDMXEditor>(HostingApp.Pin());
69 Возвращает DMXEditor->GetFixtureTypeEditor()
```

<a id="sym-867164"></a>

## FDMXEditorFixturePatchSummoner::FDMXEditorFixturePatchSummoner

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.cpp, строка 72 · function

```
FDMXEditorFixturePatchSummoner::FDMXEditorFixturePatchSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

AST · строки 72–82

```
73 Инициализирует — : FDMXEditorPropertyTabSummoner(UE::DMX::FDMXEditorTabNames::DMXFixturePatchEditor, InHostingApp)
75 Записывает в TabLabel значение LOCTEXT("DMXFixturePatchTabLabel", "Fixture Patch")
76 Записывает в TabIcon значение FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.FixturePatch")
78 Записывает в bIsSingleton значение true
80 Записывает в ViewMenuDescription значение LOCTEXT("DMXFixturePatchView", "Fixture Patch")
81 Записывает в ViewMenuTooltip значение LOCTEXT("DMXFixturePatchViewTooltip", "Show the fixture patch view")
```

<a id="sym-867165"></a>

## FDMXEditorFixturePatchSummoner::CreateTabBody

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.cpp, строка 84 · function

```
TSharedRef<SWidget> FDMXEditorFixturePatchSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 84–89

```
86 Объявляет — TSharedPtr<FDMXEditor> DMXEditor = StaticCastSharedPtr<FDMXEditor>(HostingApp.Pin());
88 Возвращает DMXEditor->GetFixturePatchEditor()
```

<a id="sym-867166"></a>

## FDMXEditorPropertyTabSummoner::FDMXEditorPropertyTabSummoner

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 19 · function

```
FDMXEditorPropertyTabSummoner::FDMXEditorPropertyTabSummoner(const FName & InIdentifier,TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 19–22

```
20 Инициализирует — : FWorkflowTabFactory(InIdentifier, InHostingApp)
21 Пустое тело функции.
```

<a id="sym-867167"></a>

## FDMXEditorPropertyTabSummoner::SpawnTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 24 · prototype

```
TSharedRef<SDockTab> FDMXEditorPropertyTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867158)

<a id="sym-867168"></a>

## FDMXLibraryEditorTabSummoner::FDMXLibraryEditorTabSummoner

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 30 · prototype

```
FDMXLibraryEditorTabSummoner::FDMXLibraryEditorTabSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-0868.md#sym-867159)

<a id="sym-867169"></a>

## FDMXLibraryEditorTabSummoner::CreateTabBody

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 32 · prototype

```
TSharedRef<SWidget> FDMXLibraryEditorTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867160)

<a id="sym-867170"></a>

## FDMXLibraryEditorTabSummoner::GetTabToolTipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 34 · prototype

```
FText FDMXLibraryEditorTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867161)

<a id="sym-867171"></a>

## FDMXEditorFixtureTypesSummoner::FDMXEditorFixtureTypesSummoner

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 40 · prototype

```
FDMXEditorFixtureTypesSummoner::FDMXEditorFixtureTypesSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-0868.md#sym-867162)

<a id="sym-867172"></a>

## FDMXEditorFixtureTypesSummoner::CreateTabBody

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 42 · prototype

```
TSharedRef<SWidget> FDMXEditorFixtureTypesSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867163)

<a id="sym-867173"></a>

## FDMXEditorFixtureTypesSummoner::GetTabToolTipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 44 · function

```
FText FDMXEditorFixtureTypesSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "DMXFixtureTypesTab", "Fixture Types". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает LOCTEXT("DMXFixtureTypesTab", "Fixture Types")
```

<a id="sym-867174"></a>

## FDMXEditorFixturePatchSummoner::FDMXEditorFixturePatchSummoner

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 53 · prototype

```
FDMXEditorFixturePatchSummoner::FDMXEditorFixturePatchSummoner(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-0868.md#sym-867164)

<a id="sym-867175"></a>

## FDMXEditorFixturePatchSummoner::CreateTabBody

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 55 · prototype

```
TSharedRef<SWidget> FDMXEditorFixturePatchSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867165)

<a id="sym-867176"></a>

## FDMXEditorFixturePatchSummoner::GetTabToolTipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Tabs/DMXEditorTabFactories.h, строка 57 · function

```
FText FDMXEditorFixturePatchSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат LOCTEXT с аргументами "DMXFixturePatchTab", "Fixture Patch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("DMXFixturePatchTab", "Fixture Patch")
```

<a id="sym-867177"></a>

## FDMXEditorToolbar::AddCompileToolbar

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Toolbars/DMXEditorToolbar.cpp, строка 13 · function

```
void FDMXEditorToolbar::AddCompileToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 13–22

```
15 Объявляет — TSharedPtr<FDMXEditor> DMXEditorPtr = DMXEditor.Pin();
17 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, DMXEditorPtr->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FDMXEditorToolbar::FillDMXLibraryToolbar))
```

<a id="sym-867178"></a>

## FDMXEditorToolbar::GetStatusImage

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Toolbars/DMXEditorToolbar.cpp, строка 24 · function

```
FSlateIcon FDMXEditorToolbar::GetStatusImage() const
```

AST · строки 24–27

```
26 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Status.Good")
```

<a id="sym-867179"></a>

## FDMXEditorToolbar::FillDMXLibraryToolbar

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Toolbars/DMXEditorToolbar.cpp, строка 29 · function

```
void FDMXEditorToolbar::FillDMXLibraryToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 29–48

```
31 Вызывает ToolbarBuilder.BeginSection("DMXLibraryToolbar")
33 Вызывает ToolbarBuilder.AddToolBarButton( FDMXEditorCommands::Get().ImportDMXLibrary, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.DMXLibraryToolbar.Import"))
40 Вызывает ToolbarBuilder.AddToolBarButton( FDMXEditorCommands::Get().ExportDMXLibrary, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.DMXLibraryToolbar.Export"))
47 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-867180"></a>

## FDMXEditorToolbar::FDMXEditorToolbar

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Toolbars/DMXEditorToolbar.h, строка 19 · function

```
FDMXEditorToolbar::FDMXEditorToolbar(TSharedPtr<FDMXEditor> InDMXEditor)
```

AST · строки 19–20

```
20 Инициализирует — : DMXEditor(InDMXEditor)
20 Пустое тело функции.
```

<a id="sym-867181"></a>

## FDMXEditorToolbar::AddCompileToolbar

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Toolbars/DMXEditorToolbar.h, строка 22 · prototype

```
void FDMXEditorToolbar::AddCompileToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0868.md#sym-867177)

<a id="sym-867182"></a>

## FDMXEditorToolbar::GetStatusImage

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Toolbars/DMXEditorToolbar.h, строка 25 · prototype

```
FSlateIcon FDMXEditorToolbar::GetStatusImage() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867178)

Комментарий исходника

```
Returns the current status icon for the blueprint being edited
```

<a id="sym-867183"></a>

## FDMXEditorToolbar::FillDMXLibraryToolbar

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Toolbars/DMXEditorToolbar.h, строка 28 · prototype

```
void FDMXEditorToolbar::FillDMXLibraryToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0868.md#sym-867179)

<a id="sym-867184"></a>

## FDMXEntityTreeNodeBase::FDMXEntityTreeNodeBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 11 · function

```
FDMXEntityTreeNodeBase::FDMXEntityTreeNodeBase(FDMXEntityTreeNodeBase::ENodeType InNodeType)
```

AST · строки 11–13

```
12 Инициализирует — : NodeType(InNodeType)
13 Пустое тело функции.
```

<a id="sym-867185"></a>

## FDMXEntityTreeNodeBase::GetNodeType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 15 · function

```
FDMXEntityTreeNodeBase::ENodeType FDMXEntityTreeNodeBase::GetNodeType() const
```

AST · строки 15–18

```
17 Возвращает NodeType
```

<a id="sym-867186"></a>

## FDMXEntityTreeNodeBase::AddChild

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 20 · function

```
void FDMXEntityTreeNodeBase::AddChild(TSharedPtr<FDMXEntityTreeNodeBase> InChildPtr)
```

AST · строки 20–33

```
22 Если (InChildPtr.IsValid())
25   Если (InChildPtr->GetParent().IsValid())
27     Вызывает InChildPtr->RemoveFromParent()
30   Записывает в InChildPtr->ParentNodePtr значение SharedThis(this)
31   Вызывает Children.Add(InChildPtr)
```

<a id="sym-867187"></a>

## FDMXEntityTreeNodeBase::RemoveChild

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 35 · function

```
void FDMXEntityTreeNodeBase::RemoveChild(TSharedPtr<FDMXEntityTreeNodeBase> InChildPtr)
```

AST · строки 35–45

```
37 Если (InChildPtr.IsValid())
39   Если (Children.Contains(InChildPtr))
41     Вызывает Children.Remove(InChildPtr)
42     Записывает в InChildPtr->ParentNodePtr значение nullptr
```

<a id="sym-867188"></a>

## FDMXEntityTreeNodeBase::RemoveFromParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 47 · function

```
void FDMXEntityTreeNodeBase::RemoveFromParent()
```

AST · строки 47–53

```
49 Если (GetParent().IsValid())
51   Вызывает GetParent().Pin()->RemoveChild(SharedThis(this))
```

<a id="sym-867189"></a>

## FDMXEntityTreeNodeBase::GetChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 55 · function

```
const TArray<TSharedPtr<FDMXEntityTreeNodeBase>> & FDMXEntityTreeNodeBase::GetChildren() const
```

Границы Ctags · строки 55–58

```
57 Возвращает Children
```

<a id="sym-867190"></a>

## FDMXEntityTreeNodeBase::ClearChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 60 · function

```
void FDMXEntityTreeNodeBase::ClearChildren()
```

Передаёт управление Children.Empty с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Children.Empty(0)
```

<a id="sym-867191"></a>

## FDMXEntityTreeNodeBase::SortChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 65 · function

```
void FDMXEntityTreeNodeBase::SortChildren()
```

AST · строки 65–75

```
67 Вызывает Children.HeapSort([](const TSharedPtr<FDMXEntityTreeNodeBase>& Left, const TSharedPtr<FDMXEntityTreeNodeBase>& Right)->bool { if (Left.IsValid() && Right.IsValid()) { return *Left < *Right; } return false; })
```

<a id="sym-867192"></a>

## FDMXEntityTreeNodeBase::SortChildren::__anonfbf5e4750102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 68 · function

```
bool FDMXEntityTreeNodeBase::SortChildren::__anonfbf5e4750102(const TSharedPtr<FDMXEntityTreeNodeBase>& Left, const TSharedPtr<FDMXEntityTreeNodeBase>& Right)
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — []
69 Если (Left.IsValid() && Right.IsValid())
71   Возвращает *Left < *Right
73 Возвращает false
```

<a id="sym-867193"></a>

## FDMXEntityTreeNodeBase::SortChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 77 · function

```
void FDMXEntityTreeNodeBase::SortChildren(TFunction<bool (const TSharedPtr<FDMXEntityTreeNodeBase> &,const TSharedPtr<FDMXEntityTreeNodeBase> &)> Predicate)
```

Передаёт управление Children.Sort с аргументами Predicate. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Children.Sort(Predicate)
```

<a id="sym-867194"></a>

## FDMXEntityTreeNodeBase::IsFlaggedForFiltration

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 82 · function

```
bool FDMXEntityTreeNodeBase::IsFlaggedForFiltration() const
```

AST · строки 82–88

```
85 Возвращает ensureMsgf(FilterFlags != (uint8)EFilteredState::Unknown, TEXT("Querying a bad filtration state.")) ? (FilterFlags & (uint8)EFilteredState::FilteredInMask) == 0 : false
```

<a id="sym-867195"></a>

## FDMXEntityTreeNodeBase::UpdateCachedFilterState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 90 · function

```
void FDMXEntityTreeNodeBase::UpdateCachedFilterState(bool bMatchesFilter,bool bUpdateParent)
```

AST · строки 90–119

```
92 Объявляет — bool bFlagsChanged = false;
93 Если ((FilterFlags & EFilteredState::Unknown) == EFilteredState::Unknown)
95   Записывает в FilterFlags значение EFilteredState::FilteredOut
96   Записывает в bFlagsChanged значение true
99 Если (bMatchesFilter)
101   Обновляет bFlagsChanged операцией |= с (FilterFlags & EFilteredState::MatchesFilter) == 0
102   Обновляет FilterFlags операцией |= с EFilteredState::MatchesFilter
104 Иначе
106   Обновляет bFlagsChanged операцией |= с (FilterFlags & EFilteredState::MatchesFilter) != 0
107   Обновляет FilterFlags операцией &= с ~EFilteredState::MatchesFilter
110 Объявляет — const bool bHadChildMatch = (FilterFlags & EFilteredState::ChildMatches) != 0;
112 Вызывает RefreshCachedChildFilterState(/*bUpdateParent =*/false)
114 Обновляет bFlagsChanged операцией |= с bHadChildMatch != ((FilterFlags & EFilteredState::ChildMatches) != 0)
115 Если (bUpdateParent && bFlagsChanged)
117   Вызывает ApplyFilteredStateToParent()
```

<a id="sym-867196"></a>

## FDMXEntityTreeNodeBase::SetExpansionState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 121 · function

```
void FDMXEntityTreeNodeBase::SetExpansionState(bool bNewExpansionState)
```

Выполняет присваивание bShouldBeExpanded из bNewExpansionState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в bShouldBeExpanded значение bNewExpansionState
```

<a id="sym-867197"></a>

## FDMXEntityTreeNodeBase::SetWarningStatus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 126 · function

```
void FDMXEntityTreeNodeBase::SetWarningStatus(const FText & InWarningToolTip)
```

Выполняет присваивание WarningToolTip из InWarningToolTip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в WarningToolTip значение InWarningToolTip
```

<a id="sym-867198"></a>

## FDMXEntityTreeNodeBase::SetErrorStatus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 131 · function

```
void FDMXEntityTreeNodeBase::SetErrorStatus(const FText & InErrorToolTip)
```

Выполняет присваивание ErrorToolTip из InErrorToolTip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в ErrorToolTip значение InErrorToolTip
```

<a id="sym-867199"></a>

## FDMXEntityTreeNodeBase::operator <

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 136 · function

```
bool FDMXEntityTreeNodeBase::operator <(const FDMXEntityTreeNodeBase & Other) const
```

AST · строки 136–158

```
138 Объявляет — const FString& ThisName = GetDisplayNameString();
139 Объявляет — const FString& OtherName = Other.GetDisplayNameString();
140 Если (ThisName.IsNumeric() && OtherName.IsNumeric())
142   Возвращает FCString::Atoi(*ThisName) < FCString::Atoi(*OtherName)
146 Объявляет — FString NameOnlyThis;
147 Объявляет — FString NameOnlyOther;
148 Объявляет — int32 NumberThis = 0;
149 Объявляет — int32 NumberOther = 0;
150 Если (FDMXRuntimeUtils::GetNameAndIndexFromString(ThisName, NameOnlyThis, NumberThis) && FDMXRuntimeUtils::GetNameAndIndexFromString(OtherName, NameOnlyOther, NumberOther) && NameOnlyThis.Equals(NameOnlyOther))
154   Возвращает NumberThis < NumberOther
157 Возвращает ThisName < OtherName
```

<a id="sym-867200"></a>

## FDMXEntityTreeNodeBase::RefreshCachedChildFilterState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 160 · function

```
void FDMXEntityTreeNodeBase::RefreshCachedChildFilterState(bool bUpdateParent)
```

AST · строки 160–180

```
162 Объявляет — const bool bContainedMatch = !IsFlaggedForFiltration();
164 Обновляет FilterFlags операцией &= с ~EFilteredState::ChildMatches
165 Перебор — for (TSharedPtr<FDMXEntityTreeNodeBase> Child : Children)
167   Если (!Child->IsFlaggedForFiltration())
169     Обновляет FilterFlags операцией |= с EFilteredState::ChildMatches
170     Выходит из ближайшего цикла или switch — break;
173 Объявляет — const bool bContainsMatch = !IsFlaggedForFiltration();
175 Объявляет — const bool bStateChange = bContainedMatch != bContainsMatch;
176 Если (bUpdateParent && bStateChange)
178   Вызывает ApplyFilteredStateToParent()
```

<a id="sym-867201"></a>

## FDMXEntityTreeNodeBase::ApplyFilteredStateToParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 182 · function

```
void FDMXEntityTreeNodeBase::ApplyFilteredStateToParent()
```

AST · строки 182–228

```
184 Объявляет — FDMXEntityTreeNodeBase* Child = this;
186 Цикл с условием — while (Child->ParentNodePtr.IsValid())
188   Объявляет — FDMXEntityTreeNodeBase* Parent = Child->ParentNodePtr.Pin().Get();
190   Если (!IsFlaggedForFiltration())
192     Если ((Parent->FilterFlags & EFilteredState::ChildMatches) == 0)
194       Обновляет Parent->FilterFlags операцией |= с EFilteredState::ChildMatches
196     Иначе
199       Выходит из ближайшего цикла или switch — break;
203   Иначе
203     Если (Parent->FilterFlags & EFilteredState::ChildMatches)
205       Обновляет Parent->FilterFlags операцией &= с ~EFilteredState::ChildMatches
206       Перебор — for (const TSharedPtr<FDMXEntityTreeNodeBase>& Sibling : Parent->Children)
208         Если (Sibling.Get() == Child)
210           Переходит к следующей итерации — continue;
213         Если (Sibling->FilterFlags & EFilteredState::FilteredInMask)
215           Обновляет Parent->FilterFlags операцией |= с EFilteredState::ChildMatches
216           Выходит из ближайшего цикла или switch — break;
220       Если (Parent->FilterFlags & EFilteredState::ChildMatches)
223         Выходит из ближайшего цикла или switch — break;
226   Записывает в Child значение Parent
```

<a id="sym-867202"></a>

## FDMXEntityTreeRootNode::FDMXEntityTreeRootNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 230 · function

```
FDMXEntityTreeRootNode::FDMXEntityTreeRootNode()
```

AST · строки 230–232

```
231 Инициализирует — : FDMXEntityTreeNodeBase(FDMXEntityTreeNodeBase::ENodeType::RootNode)
232 Пустое тело функции.
```

<a id="sym-867203"></a>

## FDMXEntityTreeRootNode::GetDisplayNameString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 234 · function

```
FString FDMXEntityTreeRootNode::GetDisplayNameString() const
```

AST · строки 234–237

```
236 Возвращает FString(TEXT("Root Node"))
```

<a id="sym-867204"></a>

## FDMXEntityTreeRootNode::GetDisplayNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 239 · function

```
FText FDMXEntityTreeRootNode::GetDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "RootNodeName", "Root Node". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LOCTEXT("RootNodeName", "Root Node")
```

<a id="sym-867205"></a>

## FDMXEntityTreeEntityNode::FDMXEntityTreeEntityNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 244 · function

```
FDMXEntityTreeEntityNode::FDMXEntityTreeEntityNode(UDMXEntity * InEntity)
```

AST · строки 244–248

```
245 Инициализирует — : FDMXEntityTreeNodeBase(FDMXEntityTreeNodeBase::ENodeType::EntityNode)
247 Записывает в DMXEntity значение InEntity
```

<a id="sym-867206"></a>

## FDMXEntityTreeEntityNode::GetDisplayNameString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 250 · function

```
FString FDMXEntityTreeEntityNode::GetDisplayNameString() const
```

AST · строки 250–257

```
252 Если (UDMXEntity* Entity = GetEntity())
254   Возвращает Entity->GetDisplayName()
256 Возвращает TEXT("null entity")
```

<a id="sym-867207"></a>

## FDMXEntityTreeEntityNode::GetDisplayNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 259 · function

```
FText FDMXEntityTreeEntityNode::GetDisplayNameText() const
```

AST · строки 259–267

```
261 Если (UDMXEntity* Entity = GetEntity())
263   Возвращает FText::FromString(Entity->GetDisplayName())
266 Возвращает LOCTEXT("NullEntityError", "Entity is null")
```

<a id="sym-867208"></a>

## FDMXEntityTreeEntityNode::GetEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 269 · function

```
UDMXEntity * FDMXEntityTreeEntityNode::GetEntity() const
```

Возвращает результат DMXEntity.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает DMXEntity.Get()
```

<a id="sym-867209"></a>

## FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 275 · function

```
FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode(ECategoryType InCategoryType,FText InCategoryName,const FText & InToolTip)
```

AST · строки 275–282

```
276 Инициализирует — : FDMXEntityTreeNodeBase(FDMXEntityTreeNodeBase::ENodeType::CategoryNode) , CategoryType(InCategoryType) , CategoryName(InCategoryName) , ToolTip(InToolTip) , bCanDropOntoCategory(false) , IntValue(0)
282 Пустое тело функции.
```

<a id="sym-867210"></a>

## FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 284 · function

```
FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode(ECategoryType InCategoryType,FText InCategoryName,int32 Value,const FText & InToolTip)
```

AST · строки 284–291

```
285 Инициализирует — : FDMXEntityTreeNodeBase(FDMXEntityTreeNodeBase::ENodeType::CategoryNode) , CategoryType(InCategoryType) , CategoryName(InCategoryName) , ToolTip(InToolTip) , bCanDropOntoCategory(true) , IntValue(Value)
291 Пустое тело функции.
```

<a id="sym-867211"></a>

## FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 293 · function

```
FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode(ECategoryType InCategoryType,FText InCategoryName,const FDMXFixtureCategory & Value,const FText & InToolTip)
```

AST · строки 293–301

```
294 Инициализирует — : FDMXEntityTreeNodeBase(FDMXEntityTreeNodeBase::ENodeType::CategoryNode) , CategoryType(InCategoryType) , CategoryName(InCategoryName) , ToolTip(InToolTip) , bCanDropOntoCategory(true) , IntValue(0) , CategoryValue(Value)
301 Пустое тело функции.
```

<a id="sym-867212"></a>

## FDMXEntityTreeCategoryNode::GetDisplayNameString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 303 · function

```
FString FDMXEntityTreeCategoryNode::GetDisplayNameString() const
```

Возвращает результат CategoryName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает CategoryName.ToString()
```

<a id="sym-867213"></a>

## FDMXEntityTreeCategoryNode::GetDisplayNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 308 · function

```
FText FDMXEntityTreeCategoryNode::GetDisplayNameText() const
```

AST · строки 308–311

```
310 Возвращает CategoryName
```

<a id="sym-867214"></a>

## FDMXEntityTreeCategoryNode::GetCategoryType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.cpp, строка 313 · function

```
FDMXEntityTreeCategoryNode::ECategoryType FDMXEntityTreeCategoryNode::GetCategoryType() const
```

AST · строки 313–316

```
315 Возвращает CategoryType
```

<a id="sym-867215"></a>

## FDMXEntityTreeNodeBase::DECLARE_DELEGATE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 21 · prototype

```
FDMXEntityTreeNodeBase::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-867216"></a>

## FDMXEntityTreeNodeBase::FDMXEntityTreeNodeBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 32 · prototype

```
FDMXEntityTreeNodeBase::FDMXEntityTreeNodeBase(FDMXEntityTreeNodeBase::ENodeType InNodeType)
```

[Разбор связанной реализации](symbols-0868.md#sym-867184)

Комментарий исходника

```
Constructor
```

<a id="sym-867217"></a>

## FDMXEntityTreeNodeBase::~FDMXEntityTreeNodeBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 35 · function

```
FDMXEntityTreeNodeBase::~FDMXEntityTreeNodeBase()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-867218"></a>

## FDMXEntityTreeNodeBase::CanRename

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 38 · prototype

```
bool FDMXEntityTreeNodeBase::CanRename() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-867219"></a>

## FDMXEntityTreeNodeBase::GetDisplayNameString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 41 · prototype

```
FString FDMXEntityTreeNodeBase::GetDisplayNameString() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-867220"></a>

## FDMXEntityTreeNodeBase::GetDisplayNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 44 · prototype

```
FText FDMXEntityTreeNodeBase::GetDisplayNameText() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-867221"></a>

## FDMXEntityTreeNodeBase::GetNodeType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 47 · prototype

```
ENodeType FDMXEntityTreeNodeBase::GetNodeType() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867185)

Комментарий исходника

```
@return The type of this node.
```

<a id="sym-867222"></a>

## FDMXEntityTreeNodeBase::AddChild

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 50 · prototype

```
void FDMXEntityTreeNodeBase::AddChild(TSharedPtr<FDMXEntityTreeNodeBase> InChildPtr)
```

[Разбор связанной реализации](symbols-0868.md#sym-867186)

Комментарий исходника

```
Add a child node to this node
```

<a id="sym-867223"></a>

## FDMXEntityTreeNodeBase::RemoveChild

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 53 · prototype

```
void FDMXEntityTreeNodeBase::RemoveChild(TSharedPtr<FDMXEntityTreeNodeBase> InChildPtr)
```

[Разбор связанной реализации](symbols-0868.md#sym-867187)

Комментарий исходника

```
Remove a child node from this node
```

<a id="sym-867224"></a>

## FDMXEntityTreeNodeBase::RemoveFromParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 56 · prototype

```
void FDMXEntityTreeNodeBase::RemoveFromParent()
```

[Разбор связанной реализации](symbols-0868.md#sym-867188)

Комментарий исходника

```
Remove this node from its parent one
```

<a id="sym-867225"></a>

## FDMXEntityTreeNodeBase::GetChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 59 · prototype

```
const TArray<TSharedPtr<FDMXEntityTreeNodeBase>> & FDMXEntityTreeNodeBase::GetChildren() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867189)

Комментарий исходника

```
@return Child nodes for this object.
```

<a id="sym-867226"></a>

## FDMXEntityTreeNodeBase::ClearChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 62 · prototype

```
void FDMXEntityTreeNodeBase::ClearChildren()
```

[Разбор связанной реализации](symbols-0868.md#sym-867190)

Комментарий исходника

```
Remove all child nodes from this node.
```

<a id="sym-867227"></a>

## FDMXEntityTreeNodeBase::SortChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 65 · prototype

```
void FDMXEntityTreeNodeBase::SortChildren()
```

[Разбор связанной реализации](symbols-0868.md#sym-867191)

Комментарий исходника

```
Sort children by name
```

<a id="sym-867228"></a>

## FDMXEntityTreeNodeBase::SortChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 68 · prototype

```
void FDMXEntityTreeNodeBase::SortChildren(TFunction<bool (const TSharedPtr<FDMXEntityTreeNodeBase> &,const TSharedPtr<FDMXEntityTreeNodeBase> &)> Predicate)
```

[Разбор связанной реализации](symbols-0868.md#sym-867193)

Комментарий исходника

```
Sort children using custom predicate
```

<a id="sym-867229"></a>

## FDMXEntityTreeNodeBase::GetParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 71 · function

```
TWeakPtr<FDMXEntityTreeNodeBase> FDMXEntityTreeNodeBase::GetParent() const
```

AST · строки 71–71

```
71 Возвращает ParentNodePtr
```

<a id="sym-867230"></a>

## FDMXEntityTreeNodeBase::IsFlaggedForFiltration

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 74 · prototype

```
bool FDMXEntityTreeNodeBase::IsFlaggedForFiltration() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867194)

Комментарий исходника

```
Query that determines if this item should be filtered out or not
```

<a id="sym-867231"></a>

## FDMXEntityTreeNodeBase::UpdateCachedFilterState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 77 · prototype

```
void FDMXEntityTreeNodeBase::UpdateCachedFilterState(bool bMatchesFilter,bool bUpdateParent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867195)

Комментарий исходника

```
Refreshes this item's filtration state. Use bUpdateParent to make sure the parent's EFilteredState::ChildMatches flag is properly updated based off the new state
```

<a id="sym-867232"></a>

## FDMXEntityTreeNodeBase::SetExpansionState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 80 · prototype

```
void FDMXEntityTreeNodeBase::SetExpansionState(bool bNewExpansionState)
```

[Разбор связанной реализации](symbols-0868.md#sym-867196)

Комментарий исходника

```
Update this node's desired expansion state for when there're no filters
```

<a id="sym-867233"></a>

## FDMXEntityTreeNodeBase::GetExpansionState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 83 · function

```
bool FDMXEntityTreeNodeBase::GetExpansionState() const
```

AST · строки 83–83

```
83 Возвращает bShouldBeExpanded
```

<a id="sym-867234"></a>

## FDMXEntityTreeNodeBase::SetWarningStatus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 86 · prototype

```
void FDMXEntityTreeNodeBase::SetWarningStatus(const FText & InWarningToolTip)
```

[Разбор связанной реализации](symbols-0868.md#sym-867197)

Комментарий исходника

```
If the warning tool tip is not empty, the node will display a warning icon with said tool tip.
```

<a id="sym-867235"></a>

## FDMXEntityTreeNodeBase::GetWarningStatus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 88 · function

```
const FText & FDMXEntityTreeNodeBase::GetWarningStatus() const
```

Границы Ctags · строки 88–88

```
88 Возвращает WarningToolTip
```

<a id="sym-867236"></a>

## FDMXEntityTreeNodeBase::SetErrorStatus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 91 · prototype

```
void FDMXEntityTreeNodeBase::SetErrorStatus(const FText & InErrorToolTip)
```

[Разбор связанной реализации](symbols-0868.md#sym-867198)

Комментарий исходника

```
If the error tool tip is not empty, the node will display an error icon with said tool tip.
```

<a id="sym-867237"></a>

## FDMXEntityTreeNodeBase::GetErrorStatus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 93 · function

```
const FText & FDMXEntityTreeNodeBase::GetErrorStatus() const
```

Границы Ctags · строки 93–93

```
93 Возвращает ErrorToolTip
```

<a id="sym-867238"></a>

## FDMXEntityTreeNodeBase::operator <

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 96 · prototype

```
bool FDMXEntityTreeNodeBase::operator <(const FDMXEntityTreeNodeBase & Other) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867199)

Комментарий исходника

```
Operator used when sorting categories by name/number
```

<a id="sym-867239"></a>

## FDMXEntityTreeNodeBase::RefreshCachedChildFilterState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 100 · prototype

```
void FDMXEntityTreeNodeBase::RefreshCachedChildFilterState(bool bUpdateParent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867200)

Комментарий исходника

```
Updates the EFilteredState::ChildMatches flag, based off of children's current state
```

<a id="sym-867240"></a>

## FDMXEntityTreeNodeBase::ApplyFilteredStateToParent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 103 · prototype

```
void FDMXEntityTreeNodeBase::ApplyFilteredStateToParent()
```

[Разбор связанной реализации](symbols-0868.md#sym-867201)

Комментарий исходника

```
Used to update the EFilteredState::ChildMatches flag for parent nodes, when this item's filtration state has changed
```

<a id="sym-867241"></a>

## FDMXEntityTreeRootNode::FDMXEntityTreeRootNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 142 · prototype

```
FDMXEntityTreeRootNode::FDMXEntityTreeRootNode()
```

[Разбор связанной реализации](symbols-0868.md#sym-867202)

<a id="sym-867242"></a>

## FDMXEntityTreeRootNode::CanRename

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 145 · function

```
bool FDMXEntityTreeRootNode::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–145

```
145 Возвращает false
```

<a id="sym-867243"></a>

## FDMXEntityTreeRootNode::GetDisplayNameString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 146 · prototype

```
FString FDMXEntityTreeRootNode::GetDisplayNameString() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867203)

<a id="sym-867244"></a>

## FDMXEntityTreeRootNode::GetDisplayNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 147 · prototype

```
FText FDMXEntityTreeRootNode::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867204)

<a id="sym-867245"></a>

## FDMXEntityTreeEntityNode::FDMXEntityTreeEntityNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 157 · prototype

```
FDMXEntityTreeEntityNode::FDMXEntityTreeEntityNode(UDMXEntity * InEntity)
```

[Разбор связанной реализации](symbols-0868.md#sym-867205)

<a id="sym-867246"></a>

## FDMXEntityTreeEntityNode::CanRename

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 160 · function

```
bool FDMXEntityTreeEntityNode::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–160

```
160 Возвращает true
```

<a id="sym-867247"></a>

## FDMXEntityTreeEntityNode::GetDisplayNameString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 161 · prototype

```
FString FDMXEntityTreeEntityNode::GetDisplayNameString() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867206)

<a id="sym-867248"></a>

## FDMXEntityTreeEntityNode::GetDisplayNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 162 · prototype

```
FText FDMXEntityTreeEntityNode::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867207)

<a id="sym-867249"></a>

## FDMXEntityTreeEntityNode::GetEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 166 · prototype

```
UDMXEntity * FDMXEntityTreeEntityNode::GetEntity() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867208)

Комментарий исходника

```
Returns the entity of this node
```

<a id="sym-867250"></a>

## FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 187 · prototype

```
FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode(ECategoryType InCategoryType,FText InCategoryName,const FText & ToolTip=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0868.md#sym-867209)

<a id="sym-867251"></a>

## FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 188 · prototype

```
FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode(ECategoryType InCategoryType,FText InCategoryName,int32 Value,const FText & ToolTip=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0868.md#sym-867210)

<a id="sym-867252"></a>

## FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 189 · prototype

```
FDMXEntityTreeCategoryNode::FDMXEntityTreeCategoryNode(ECategoryType InCategoryType,FText InCategoryName,const FDMXFixtureCategory & Value,const FText & ToolTip=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0868.md#sym-867211)

<a id="sym-867253"></a>

## FDMXEntityTreeCategoryNode::CanRename

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 192 · function

```
bool FDMXEntityTreeCategoryNode::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-867254"></a>

## FDMXEntityTreeCategoryNode::GetDisplayNameString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 193 · prototype

```
FString FDMXEntityTreeCategoryNode::GetDisplayNameString() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867212)

<a id="sym-867255"></a>

## FDMXEntityTreeCategoryNode::GetDisplayNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 194 · prototype

```
FText FDMXEntityTreeCategoryNode::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867213)

<a id="sym-867256"></a>

## FDMXEntityTreeCategoryNode::GetCategoryType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 195 · prototype

```
ECategoryType FDMXEntityTreeCategoryNode::GetCategoryType() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867214)

<a id="sym-867257"></a>

## FDMXEntityTreeCategoryNode::GetToolTip

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 198 · function

```
const FText & FDMXEntityTreeCategoryNode::GetToolTip() const
```

Границы Ctags · строки 198–198

```
198 Возвращает ToolTip
```

<a id="sym-867258"></a>

## FDMXEntityTreeCategoryNode::CanDropOntoCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 200 · function

```
bool FDMXEntityTreeCategoryNode::CanDropOntoCategory() const
```

AST · строки 200–200

```
200 Возвращает bCanDropOntoCategory
```

<a id="sym-867259"></a>

## FDMXEntityTreeCategoryNode::GetIntValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 201 · function

```
int32 FDMXEntityTreeCategoryNode::GetIntValue() const
```

AST · строки 201–201

```
201 Возвращает IntValue
```

<a id="sym-867260"></a>

## FDMXEntityTreeCategoryNode::GetCategoryValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/DMXEntityTreeNode.h, строка 202 · function

```
const FDMXFixtureCategory & FDMXEntityTreeCategoryNode::GetCategoryValue()
```

Границы Ctags · строки 202–202

```
202 Возвращает CategoryValue
```

<a id="sym-867261"></a>

## FDMXFixturePatchListItem::FDMXFixturePatchListItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 16 · function

```
FDMXFixturePatchListItem::FDMXFixturePatchListItem(TWeakPtr<FDMXEditor> InDMXEditor,UDMXEntityFixturePatch * InFixturePatch)
```

AST · строки 16–19

```
17 Инициализирует — : WeakFixturePatch(InFixturePatch) , WeakDMXEditor(InDMXEditor)
19 Пустое тело функции.
```

<a id="sym-867262"></a>

## FDMXFixturePatchListItem::GetMVRUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 21 · function

```
FGuid FDMXFixturePatchListItem::GetMVRUUID() const
```

AST · строки 21–24

```
23 Возвращает WeakFixturePatch.IsValid() ? WeakFixturePatch->GetMVRFixtureUUID() : FGuid()
```

<a id="sym-867263"></a>

## FDMXFixturePatchListItem::GetBackgroundColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 26 · function

```
FLinearColor FDMXFixturePatchListItem::GetBackgroundColor() const
```

AST · строки 26–39

```
28 Если (!ErrorStatusText.IsEmpty())
30   Возвращает FLinearColor::Red
33 Если (UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get())
35   Возвращает FixturePatch->EditorColor
38 Возвращает FLinearColor::Red
```

<a id="sym-867264"></a>

## FDMXFixturePatchListItem::GetFixturePatchName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 41 · function

```
FString FDMXFixturePatchListItem::GetFixturePatchName() const
```

AST · строки 41–49

```
43 Если (const UDMXEntityFixturePatch* FixturePatch = GetFixturePatch())
45   Возвращает FixturePatch->Name
48 Возвращает FString()
```

<a id="sym-867265"></a>

## FDMXFixturePatchListItem::SetFixturePatchName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 51 · function

```
void FDMXFixturePatchListItem::SetFixturePatchName(const FString & InDesiredName,FString & OutNewName)
```

AST · строки 51–74

```
53 Объявляет — const TGuardValue<bool> ChangeFixturePatchGuard(bChangingFixturePatch, true);
55 Если (UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get())
57   Если (FixturePatch->Name == InDesiredName)
59     Записывает в OutNewName значение InDesiredName
60     Завершает вызов без значения
63   Объявляет — const FScopedTransaction SetFixturePatchNameTransaction(LOCTEXT("SetFixturePatchNameTransaction", "Set Fixture Patch Name"));
64   Вызывает FixturePatch->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXEntity, Name)))
67   Объявляет — UDMXLibrary* DMXLibrary = FixturePatch->GetParentLibrary();
68   Записывает в OutNewName значение DMXLibrary ? FDMXRuntimeUtils::FindUniqueEntityName(DMXLibrary, UDMXEntityFixturePatch::StaticClass(), InDesiredName) : TEXT("Invalid Fixture Patch")
70   Вызывает FixturePatch->SetName(OutNewName)
72   Вызывает FixturePatch->PostEditChange()
```

<a id="sym-867266"></a>

## FDMXFixturePatchListItem::GetFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 76 · function

```
FString FDMXFixturePatchListItem::GetFixtureID() const
```

AST · строки 76–79

```
78 Возвращает WeakFixturePatch.IsValid() ? FString::FromInt(WeakFixturePatch->GetFixtureID()) : TEXT("Invalid")
```

<a id="sym-867267"></a>

## FDMXFixturePatchListItem::SetFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 81 · function

```
void FDMXFixturePatchListItem::SetFixtureID(int32 InFixtureID)
```

AST · строки 81–94

```
83 Объявляет — const TGuardValue<bool> ChangeFixturePatchGuard(bChangingFixturePatch, true);
85 Если (UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get())
87   Объявляет — const FScopedTransaction SetFixturePatchNameTransaction(LOCTEXT("SetFixturePatchFixtureIDTransaction", "Set Fixture ID"));
88   Вызывает FixturePatch->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(UDMXEntityFixturePatch::GetFixtureIDPropertyNameChecked()))
90   Вызывает FixturePatch->GenerateFixtureID(InFixtureID)
92   Вызывает FixturePatch->PostEditChange()
```

<a id="sym-867268"></a>

## FDMXFixturePatchListItem::GetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 96 · function

```
UDMXEntityFixtureType * FDMXFixturePatchListItem::GetFixtureType() const
```

AST · строки 96–104

```
98 Если (UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get())
100   Возвращает FixturePatch->GetFixtureType()
103 Возвращает nullptr
```

<a id="sym-867269"></a>

## FDMXFixturePatchListItem::SetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 106 · function

```
void FDMXFixturePatchListItem::SetFixtureType(UDMXEntityFixtureType * FixtureType)
```

AST · строки 106–127

```
108 Объявляет — const TGuardValue<bool> ChangeFixturePatchGuard(bChangingFixturePatch, true);
110 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
111 Объявляет — UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get();
113 Если (DMXLibrary && FixturePatch)
115   Если (FixturePatch->GetFixtureType() == FixtureType)
117     Завершает вызов без значения
120   Объявляет — const FScopedTransaction SetFixtureTypeTransaction(LOCTEXT("SetFixtureTypeTransaction", "Set Fixture Type of Patch"));
121   Вызывает FixturePatch->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(UDMXEntityFixturePatch::GetParentFixtureTypeTemplatePropertyNameChecked()))
123   Вызывает FixturePatch->SetFixtureType(FixtureType)
125   Вызывает FixturePatch->PostEditChange()
```

<a id="sym-867270"></a>

## FDMXFixturePatchListItem::GetModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 129 · function

```
int32 FDMXFixturePatchListItem::GetModeIndex() const
```

AST · строки 129–137

```
131 Если (UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get())
133   Возвращает FixturePatch->GetActiveModeIndex()
136 Возвращает INDEX_NONE
```

<a id="sym-867271"></a>

## FDMXFixturePatchListItem::SetModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 139 · function

```
void FDMXFixturePatchListItem::SetModeIndex(int32 ModeIndex)
```

AST · строки 139–167

```
142 Если (GIsTransacting)
144   Завершает вызов без значения
147 Объявляет — const TGuardValue<bool> ChangeFixturePatchGuard(bChangingFixturePatch, true);
149 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
150 Объявляет — UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get();
152 Если (DMXLibrary && FixturePatch)
154   Если (ModeIndex == FixturePatch->GetActiveModeIndex())
156     Завершает вызов без значения
160   Объявляет — const FScopedTransaction SetModeTransaction(LOCTEXT("SetModeTransaction", "Set Mode of Patch"));
161   Вызывает FixturePatch->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(UDMXEntityFixturePatch::GetParentFixtureTypeTemplatePropertyNameChecked()))
163   Вызывает FixturePatch->SetActiveModeIndex(ModeIndex)
165   Вызывает FixturePatch->PostEditChange()
```

<a id="sym-867272"></a>

## FDMXFixturePatchListItem::GetActiveModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 169 · function

```
bool FDMXFixturePatchListItem::GetActiveModeName(FString & OutModeName) const
```

AST · строки 169–181

```
171 Объявляет — const UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get();
172 Объявляет — const FDMXFixtureMode* ActiveModePtr = FixturePatch ? FixturePatch->GetActiveMode() : nullptr;
174 Если (ActiveModePtr)
176   Записывает в OutModeName значение ActiveModePtr->ModeName
177   Возвращает true
180 Возвращает false
```

<a id="sym-867273"></a>

## FDMXFixturePatchListItem::GetUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 183 · function

```
int32 FDMXFixturePatchListItem::GetUniverse() const
```

AST · строки 183–191

```
185 Если (UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get())
187   Возвращает FixturePatch->GetUniverseID()
190 Возвращает -1
```

<a id="sym-867274"></a>

## FDMXFixturePatchListItem::GetAddress

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 193 · function

```
int32 FDMXFixturePatchListItem::GetAddress() const
```

AST · строки 193–201

```
195 Если (UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get())
197   Возвращает FixturePatch->GetStartingChannel()
200 Возвращает -1
```

<a id="sym-867275"></a>

## FDMXFixturePatchListItem::SetAddresses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 203 · function

```
void FDMXFixturePatchListItem::SetAddresses(int32 Universe,int32 Address)
```

AST · строки 203–242

```
205 Объявляет — const TGuardValue<bool> ChangeFixturePatchGuard(bChangingFixturePatch, true);
207 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
208 Объявляет — UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get();
209 Объявляет — const TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin();
210 Объявляет — const TSharedPtr<FDMXFixturePatchSharedData> SharedData = DMXEditor.IsValid() ? DMXEditor->GetFixturePatchSharedData() : nullptr;
212 Если (DMXLibrary && FixturePatch && SharedData.IsValid())
214   Если (FixturePatch->GetUniverseID() == Universe && FixturePatch->GetStartingChannel() == Address)
217     Завершает вызов без значения
221   Объявляет — const FDMXFixtureMode* ModePtr = FixturePatch->GetActiveMode();
222   Объявляет — const int32 MaxAddress = ModePtr ? DMX_MAX_ADDRESS - ModePtr->ChannelSpan + 1 : DMX_MAX_ADDRESS;
223   Если (Universe < 0 || Universe > DMX_MAX_UNIVERSE || Address < 1 || Address > MaxAddress)
228     Завершает вызов без значения
231   Объявляет — const FScopedTransaction SetAddressesTransaction(LOCTEXT("SetAddressesTransaction", "Set Addresses of Patch"));
232   Вызывает FixturePatch->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(UDMXEntityFixturePatch::GetParentFixtureTypeTemplatePropertyNameChecked()))
234   Вызывает FixturePatch->SetUniverseID(Universe)
235   Вызывает FixturePatch->SetStartingChannel(Address)
237   Вызывает FixturePatch->PostEditChange()
240   Вызывает SharedData->SelectUniverse(Universe)
```

<a id="sym-867276"></a>

## FDMXFixturePatchListItem::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 244 · function

```
int32 FDMXFixturePatchListItem::GetNumChannels() const
```

AST · строки 244–252

```
246 Если (UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get())
248   Возвращает FixturePatch->GetChannelSpan()
251 Возвращает -1
```

<a id="sym-867277"></a>

## FDMXFixturePatchListItem::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 254 · function

```
UDMXEntityFixturePatch * FDMXFixturePatchListItem::GetFixturePatch() const
```

Возвращает результат WeakFixturePatch.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает WeakFixturePatch.Get()
```

<a id="sym-867278"></a>

## FDMXFixturePatchListItem::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.cpp, строка 259 · function

```
UDMXLibrary * FDMXFixturePatchListItem::GetDMXLibrary() const
```

AST · строки 259–271

```
261 Если (const TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin())
263   Объявляет — UDMXLibrary* DMXLibrary = DMXEditor->GetDMXLibrary();
264   Если (DMXLibrary)
266     Возвращает DMXLibrary
270 Возвращает nullptr
```

<a id="sym-867279"></a>

## FDMXFixturePatchListItem::FDMXFixturePatchListItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 20 · prototype

```
FDMXFixturePatchListItem::FDMXFixturePatchListItem(TWeakPtr<FDMXEditor> InDMXEditor,UDMXEntityFixturePatch * InFixturePatch)
```

[Разбор связанной реализации](symbols-0868.md#sym-867261)

Комментарий исходника

```
Constructor
```

<a id="sym-867280"></a>

## FDMXFixturePatchListItem::GetMVRUUID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 23 · prototype

```
FGuid FDMXFixturePatchListItem::GetMVRUUID() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867262)

Комментарий исходника

```
Returns the MVR UUID of the MVR Fixture
```

<a id="sym-867281"></a>

## FDMXFixturePatchListItem::GetBackgroundColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 26 · prototype

```
FLinearColor FDMXFixturePatchListItem::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867263)

Комментарий исходника

```
Returns the background color of this Item
```

<a id="sym-867282"></a>

## FDMXFixturePatchListItem::GetFixturePatchName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 29 · prototype

```
FString FDMXFixturePatchListItem::GetFixturePatchName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867264)

Комментарий исходника

```
Returns the Name of the Fixture Patch
```

<a id="sym-867283"></a>

## FDMXFixturePatchListItem::SetFixturePatchName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 32 · prototype

```
void FDMXFixturePatchListItem::SetFixturePatchName(const FString & InDesiredName,FString & OutNewName)
```

[Разбор связанной реализации](symbols-0868.md#sym-867265)

Комментарий исходника

```
Sets the Name of the Fixture Patch
```

<a id="sym-867284"></a>

## FDMXFixturePatchListItem::GetFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 35 · prototype

```
FString FDMXFixturePatchListItem::GetFixtureID() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867266)

Комментарий исходника

```
Returns the Fixture ID
```

<a id="sym-867285"></a>

## FDMXFixturePatchListItem::SetFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 38 · prototype

```
void FDMXFixturePatchListItem::SetFixtureID(int32 InFixtureID)
```

[Разбор связанной реализации](symbols-0868.md#sym-867267)

Комментарий исходника

```
Sets the Fixture ID. Note, as other hard- and software, we allow to set integer values only.
```

<a id="sym-867286"></a>

## FDMXFixturePatchListItem::GetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 41 · prototype

```
UDMXEntityFixtureType * FDMXFixturePatchListItem::GetFixtureType() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867268)

Комментарий исходника

```
Returns the Fixture Type of the MVR Fixture
```

<a id="sym-867287"></a>

## FDMXFixturePatchListItem::SetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 44 · prototype

```
void FDMXFixturePatchListItem::SetFixtureType(UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0868.md#sym-867269)

Комментарий исходника

```
Sets the fixture type of the MVR Fixture
```

<a id="sym-867288"></a>

## FDMXFixturePatchListItem::GetModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 47 · prototype

```
int32 FDMXFixturePatchListItem::GetModeIndex() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867270)

Комментарий исходника

```
Returns the Mode Index of the MVR Fixture
```

<a id="sym-867289"></a>

## FDMXFixturePatchListItem::SetModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 50 · prototype

```
void FDMXFixturePatchListItem::SetModeIndex(int32 ModeIndex)
```

[Разбор связанной реализации](symbols-0868.md#sym-867271)

Комментарий исходника

```
Sets the Mode Index for the MVR
```

<a id="sym-867290"></a>

## FDMXFixturePatchListItem::GetActiveModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 53 · prototype

```
bool FDMXFixturePatchListItem::GetActiveModeName(FString & OutModeName) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867272)

Комментарий исходника

```
Gets the name of the active mode. Returns false if there is no active mode for this patch.
```

<a id="sym-867291"></a>

## FDMXFixturePatchListItem::GetUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 56 · prototype

```
int32 FDMXFixturePatchListItem::GetUniverse() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867273)

Комментарий исходника

```
Returns the Universe the MVR Fixture resides in
```

<a id="sym-867292"></a>

## FDMXFixturePatchListItem::GetAddress

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 59 · prototype

```
int32 FDMXFixturePatchListItem::GetAddress() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867274)

Комментарий исходника

```
Returns the Address of the MVR Fixture
```

<a id="sym-867293"></a>

## FDMXFixturePatchListItem::SetAddresses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 62 · prototype

```
void FDMXFixturePatchListItem::SetAddresses(int32 Universe,int32 Address)
```

[Разбор связанной реализации](symbols-0868.md#sym-867275)

Комментарий исходника

```
Sets the Addresses of the MVR Fixture
```

<a id="sym-867294"></a>

## FDMXFixturePatchListItem::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 65 · prototype

```
int32 FDMXFixturePatchListItem::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867276)

Комментарий исходника

```
Returns Num Channels the MVR Fixture spans
```

<a id="sym-867295"></a>

## FDMXFixturePatchListItem::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 68 · prototype

```
UDMXEntityFixturePatch * FDMXFixturePatchListItem::GetFixturePatch() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867277)

Комментарий исходника

```
Returns the Fixture Patch. Const on purpose, should be edited via this class's methods
```

<a id="sym-867296"></a>

## FDMXFixturePatchListItem::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 71 · prototype

```
UDMXLibrary * FDMXFixturePatchListItem::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867278)

Комментарий исходника

```
Returns the DMX Library in which the MVR Fixture resides
```

<a id="sym-867297"></a>

## FDMXFixturePatchListItem::IsChangingFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchListItem.h, строка 74 · function

```
bool FDMXFixturePatchListItem::IsChangingFixturePatch() const
```

AST · строки 74–74

```
74 Возвращает bChangingFixturePatch
```

<a id="sym-867298"></a>

## FDMXFixturePatchFragment::CreateFragments

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 23 · function

```
void FDMXFixturePatchFragment::CreateFragments(TWeakObjectPtr<UDMXEntityFixturePatch> InFixturePatch,TArray<TSharedPtr<FDMXFixturePatchFragment>> & OutFragments)
```

AST · строки 23–91

```
25 Вызывает OutFragments.Reset()
27 Объявляет — UDMXEntityFixturePatch* FixturePatch = InFixturePatch.Get();
28 Если (!FixturePatch)
30   Завершает вызов без значения
33 Объявляет — UDMXLibrary* DMXLibrary = FixturePatch->GetParentLibrary();
34 Если (!DMXLibrary)
36   Завершает вызов без значения
39 Объявляет — TMap<TRange<int32>, int32> RangeToNumConflictsMap;
40 Вызывает BuildRangeToNumConflictsMap(*FixturePatch, RangeToNumConflictsMap)
41 Если (RangeToNumConflictsMap.IsEmpty())
43   Завершает вызов без значения
47 Объявляет — TSharedPtr<FDMXFixturePatchFragment> PrevFragment;
48 Перебор — for (const TTuple<TRange<int32>, int32>& RangeToNumConflictsPair : RangeToNumConflictsMap)
50   Объявляет — const TRange<int32>& Range = RangeToNumConflictsPair.Key;
51   Объявляет — const int32 NumConflicts = RangeToNumConflictsPair.Value;
52   Объявляет — int32 ChannelIndex = Range.GetLowerBoundValue();
53   Объявляет — int32 ChannelSpan = Range.GetUpperBoundValue() - Range.GetLowerBoundValue();
55   Тело цикла — do
57     Объявляет — const int32 Row = ChannelIndex / FDMXChannelGridSpecs::NumColumns;
58     Объявляет — const int32 Column = ChannelIndex % FDMXChannelGridSpecs::NumColumns;
59     Объявляет — int32 ColumnSpan = Column + ChannelSpan < FDMXChannelGridSpecs::NumColumns ? ChannelSpan : FDMXChannelGridSpecs::NumColumns - Column;
60     Если (ColumnSpan == 0)
63       Выходит из ближайшего цикла или switch — break;
66     Объявляет — const TSharedPtr<FDMXFixturePatchFragment> NewFragment = MakeShared<FDMXFixturePatchFragment>();
67     Записывает в NewFragment->FixturePatch значение InFixturePatch
68     Записывает в NewFragment->ChannelIndex значение ChannelIndex
69     Записывает в NewFragment->Column значение Column
70     Записывает в NewFragment->Row значение Row
71     Записывает в NewFragment->ColumnSpan значение ColumnSpan
72     Записывает в NewFragment->bIsConflict значение NumConflicts > 0
74     Вызывает OutFragments.Add(NewFragment)
77     Записывает в NewFragment->LhsFragment значение PrevFragment
80     Если (PrevFragment.IsValid())
82       Записывает в PrevFragment->RhsFragment значение NewFragment
86     Обновляет ChannelSpan операцией -= с ColumnSpan
87     Обновляет ChannelIndex операцией += с ColumnSpan
88     Записывает в PrevFragment значение NewFragment
55   Условие продолжения — (ChannelSpan > 0)
```

<a id="sym-867299"></a>

## FDMXFixturePatchFragment::IsHead

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 93 · function

```
bool FDMXFixturePatchFragment::IsHead() const
```

AST · строки 93–93

```
93 Возвращает !LhsFragment.IsValid()
```

<a id="sym-867300"></a>

## FDMXFixturePatchFragment::IsTail

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 94 · function

```
bool FDMXFixturePatchFragment::IsTail() const
```

AST · строки 94–94

```
94 Возвращает !RhsFragment.IsValid()
```

<a id="sym-867301"></a>

## FDMXFixturePatchFragment::BuildRangeToNumConflictsMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 122 · function

```
void FDMXFixturePatchFragment::BuildRangeToNumConflictsMap(const UDMXEntityFixturePatch & InFixturePatch,TMap<TRange<int32>,int32> & OutRangeToNumConflictsMap)
```

AST · строки 122–166

```
124 Объявляет — TMap<int32, int32> IndexToNumConflictsMap;
125 Вызывает IndexToNumConflictsMap.Reserve(InFixturePatch.GetChannelSpan())
127 Объявляет — const int32 StartingIndex = InFixturePatch.GetStartingChannel() - 1;
128 Объявляет — const int32 EndingIndex = InFixturePatch.GetEndingChannel() - 1;
129 Объявляет — const TArray<const UDMXEntityFixturePatch*> ConflictingFixturePatches = FindConflictingFixturePatches(InFixturePatch);
130 Перебор — for (const UDMXEntityFixturePatch* ConflictingFixturePatch : ConflictingFixturePatches)
132   Объявляет — const int32 ConflictStartingIndex = FMath::Max(StartingIndex, ConflictingFixturePatch->GetStartingChannel() - 1);
133   Объявляет — const int32 ConflictEndingIndex = FMath::Min(EndingIndex, ConflictingFixturePatch->GetEndingChannel() - 1);
134   Цикл — for (int32 ConflictIndex = ConflictStartingIndex; ConflictIndex <= ConflictEndingIndex; ConflictIndex++)
136     Операция — IndexToNumConflictsMap.FindOrAdd(ConflictIndex, 0)++
139 Цикл — for (int32 Index = StartingIndex; Index <= EndingIndex; Index++)
141   Если (!IndexToNumConflictsMap.Contains(Index))
143     Вызывает IndexToNumConflictsMap.Add(Index, 0)
146 Если (IndexToNumConflictsMap.IsEmpty())
148   Завершает вызов без значения
151 Объявляет — TRange<int32> Range(StartingIndex, StartingIndex);
152 Объявляет — int32 NumConflicts = IndexToNumConflictsMap[StartingIndex];
153 Перебор — for (const TTuple<int32, int32>& IndexToNumConflictsPair : IndexToNumConflictsMap)
155   Объявляет — const int32 NextIndex = Range.GetUpperBoundValue() + 1;
156   Вызывает Range.SetUpperBoundValue(NextIndex)
158   Объявляет — const int32 NextNumConflicts = IndexToNumConflictsMap.Contains(NextIndex) ? IndexToNumConflictsMap[NextIndex] : -1;
159   Если (NumConflicts != NextNumConflicts)
161     Вызывает OutRangeToNumConflictsMap.Add(Range, NumConflicts)
162     Записывает в Range значение TRange<int32>(Range.GetUpperBoundValue(), Range.GetUpperBoundValue())
163     Записывает в NumConflicts значение NextNumConflicts
```

<a id="sym-867302"></a>

## FDMXFixturePatchFragment::FindConflictingFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 169 · function

```
TArray<const UDMXEntityFixturePatch * > FDMXFixturePatchFragment::FindConflictingFixturePatches(const UDMXEntityFixturePatch & InFixturePatch)
```

AST · строки 169–234

```
171 Объявляет — TArray<const UDMXEntityFixturePatch*> Result;
173 Если (InFixturePatch.GetChannelSpan() == 0)
175   Возвращает Result
178 Объявляет — UDMXLibrary* DMXLibrary = InFixturePatch.GetParentLibrary();
179 Если (!DMXLibrary)
181   Возвращает Result
185 Объявляет — const UDMXEntityFixturePatch* FixturePatch = &InFixturePatch;
186 Объявляет — const TArray<const UDMXEntityFixturePatch*> OtherFixturePatches = [FixturePatch, DMXLibrary]() { TArray<const UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<const UDMXEntityFixturePatch>(); FixturePatches.Remove(FixturePatch); return FixturePatches; }();
194 Объявляет — const int32 MyChannelIndex = FixturePatch->GetStartingChannel() - 1;
195 Объявляет — const int32 MyChannelSpan = FixturePatch->GetChannelSpan();
196 Объявляет — const TRange<int32> MyRange(MyChannelIndex, MyChannelIndex + MyChannelSpan);
198 Объявляет — TArray<const UDMXEntityFixturePatch*> ConflictingFixturePatches = [FixturePatch, &OtherFixturePatches, &MyRange]() { TArray<const UDMXEntityFixturePatch*> Result; for (const UDMXEntityFixturePatch* Other : OtherFixturePatches) { if (!Other) { continue; } if (Other->GetUniverseID() != FixturePatch->GetUniverseID()) { continue; } // Equal patches are not conflicting if (Other->GetFixtureType() == FixturePatch->GetFixtureType() && Other->GetActiveModeIndex() == FixturePatch->GetActiveModeIndex() && Other->GetStartingChannel() == FixturePatch->GetStartingChannel()) { continue; } const int32 OtherChannelIndex = Other->GetStartingChannel() - 1; const int32 OtherChannelSpan = Other->GetChannelSpan(); const TRange<int32> OtherRange(OtherChannelIndex, OtherChannelIndex + OtherChannelSpan); if (OtherRange.Overlaps(MyRange)) { Result.Add(Other); } } return Result; }();
233 Возвращает ConflictingFixturePatches
```

<a id="sym-867303"></a>

## FDMXFixturePatchFragment::FindConflictingFixturePatches::__anon91c45aa50102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 187 · function

```
FDMXFixturePatchFragment::FindConflictingFixturePatches::__anon91c45aa50102()
```

Лямбда AST · строки 187–191

```
186 Захват лямбды — [FixturePatch, DMXLibrary]
188 Объявляет — TArray<const UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<const UDMXEntityFixturePatch>();
189 Вызывает FixturePatches.Remove(FixturePatch)
190 Возвращает FixturePatches
```

<a id="sym-867304"></a>

## FDMXFixturePatchFragment::FindConflictingFixturePatches::__anon91c45aa50202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 199 · function

```
FDMXFixturePatchFragment::FindConflictingFixturePatches::__anon91c45aa50202()
```

Лямбда AST · строки 199–231

```
198 Захват лямбды — [FixturePatch, &OtherFixturePatches, &MyRange]
200 Объявляет — TArray<const UDMXEntityFixturePatch*> Result;
201 Перебор — for (const UDMXEntityFixturePatch* Other : OtherFixturePatches)
203   Если (!Other)
205     Переходит к следующей итерации — continue;
208   Если (Other->GetUniverseID() != FixturePatch->GetUniverseID())
210     Переходит к следующей итерации — continue;
214   Если (Other->GetFixtureType() == FixturePatch->GetFixtureType() && Other->GetActiveModeIndex() == FixturePatch->GetActiveModeIndex() && Other->GetStartingChannel() == FixturePatch->GetStartingChannel())
218     Переходит к следующей итерации — continue;
221   Объявляет — const int32 OtherChannelIndex = Other->GetStartingChannel() - 1;
222   Объявляет — const int32 OtherChannelSpan = Other->GetChannelSpan();
223   Объявляет — const TRange<int32> OtherRange(OtherChannelIndex, OtherChannelIndex + OtherChannelSpan);
225   Если (OtherRange.Overlaps(MyRange))
227     Вызывает Result.Add(Other)
230 Возвращает Result
```

<a id="sym-867305"></a>

## FDMXFixturePatchNode::Create

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 237 · function

```
TSharedPtr<FDMXFixturePatchNode> FDMXFixturePatchNode::Create(TWeakPtr<FDMXEditor> InDMXEditor,const TWeakObjectPtr<UDMXEntityFixturePatch> & InFixturePatch)
```

AST · строки 237–262

```
239 Если (!ensureMsgf(InFixturePatch.IsValid(), TEXT("Trying to create Fixture Patch Node. But no Fixture Patch is not valid.")))
241   Возвращает nullptr
244 Объявляет — const TSharedRef<FDMXFixturePatchNode> NewNode = MakeShared<FDMXFixturePatchNode>();
245 Записывает в NewNode->WeakDMXEditor значение InDMXEditor
246 Записывает в NewNode->FixturePatch значение InFixturePatch
248 Объявляет — TSharedPtr<FDMXEditor> DMXEditor = NewNode->WeakDMXEditor.Pin();
249 Если (!DMXEditor.IsValid())
251   Возвращает nullptr
254 Объявляет — TSharedPtr<FDMXFixturePatchSharedData> SharedData = DMXEditor->GetFixturePatchSharedData();
255 Если (SharedData.IsValid())
257   Вызывает NewNode->UpdateIsSelected()
258   Вызывает SharedData->OnFixturePatchSelectionChanged.AddSP(NewNode, &FDMXFixturePatchNode::UpdateIsSelected)
261 Возвращает NewNode
```

<a id="sym-867306"></a>

## FDMXFixturePatchNode::SetAddresses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 264 · function

```
void FDMXFixturePatchNode::SetAddresses(int32 NewUniverseID,int32 NewStartingChannel,int32 NewChannelSpan)
```

AST · строки 264–273

```
266 Если (!FixturePatch.IsValid())
268   Завершает вызов без значения
271 Вызывает FixturePatch->SetUniverseID(NewUniverseID)
272 Вызывает FixturePatch->SetStartingChannel(NewStartingChannel)
```

<a id="sym-867307"></a>

## FDMXFixturePatchNode::GenerateWidgets

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 275 · function

```
TArray<TSharedRef<SDMXFixturePatchFragment>> FDMXFixturePatchNode::GenerateWidgets(const TSharedRef<SDMXPatchedUniverse> & OwningUniverse,const TArray<TSharedPtr<FDMXFixturePatchNode>> & FixturePatchNodeGroup)
```

AST · строки 275–297

```
278 Объявляет — TArray<TSharedPtr<FDMXFixturePatchFragment>> NewFragments;
279 Вызывает FDMXFixturePatchFragment::CreateFragments(FixturePatch, NewFragments)
281 Объявляет — TArray<TSharedRef<SDMXFixturePatchFragment>> Result;
282 Перебор — for (const TSharedPtr<FDMXFixturePatchFragment>& Fragment : NewFragments)
284   Вызывает Result.Add( SNew(SDMXFixturePatchFragment, SharedThis(this), FixturePatchNodeGroup) .bIsHead(Fragment->IsHead()) .bIsTail(Fragment->IsTail()) .bIsConflicting(Fragment->bIsConflict) .StartingChannel(Fragment->ChannelIndex + 1) .Column(Fragment->Column) .Row(Fragment->Row) .ColumnSpan(Fragment->ColumnSpan) )
296 Возвращает Result
```

<a id="sym-867308"></a>

## FDMXFixturePatchNode::OccupiesChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 299 · function

```
bool FDMXFixturePatchNode::OccupiesChannels(int32 Channel,int32 Span) const
```

AST · строки 299–307

```
301 Вызывает check(Span != 0)
302 Если ((Channel + Span <= GetStartingChannel()) || (Channel >= GetStartingChannel() + GetChannelSpan()))
304   Возвращает false
306 Возвращает true
```

<a id="sym-867309"></a>

## FDMXFixturePatchNode::IsSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 309 · function

```
bool FDMXFixturePatchNode::IsSelected() const
```

AST · строки 309–312

```
311 Возвращает bSelected
```

<a id="sym-867310"></a>

## FDMXFixturePatchNode::GetFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 314 · function

```
FString FDMXFixturePatchNode::GetFixtureID() const
```

AST · строки 314–317

```
316 Возвращает FixturePatch.IsValid() ? FString::FromInt(FixturePatch->GetFixtureID()) : TEXT("Invalid")
```

<a id="sym-867311"></a>

## FDMXFixturePatchNode::GetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 319 · function

```
int32 FDMXFixturePatchNode::GetUniverseID() const
```

AST · строки 319–322

```
321 Возвращает FixturePatch.IsValid() ? FixturePatch->GetUniverseID() : -1
```

<a id="sym-867312"></a>

## FDMXFixturePatchNode::GetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 324 · function

```
int32 FDMXFixturePatchNode::GetStartingChannel() const
```

AST · строки 324–327

```
326 Возвращает FixturePatch.IsValid() ? FixturePatch->GetStartingChannel() : -1
```

<a id="sym-867313"></a>

## FDMXFixturePatchNode::GetChannelSpan

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 329 · function

```
int32 FDMXFixturePatchNode::GetChannelSpan() const
```

AST · строки 329–332

```
331 Возвращает FixturePatch.IsValid() ? FixturePatch->GetChannelSpan() : -1
```

<a id="sym-867314"></a>

## FDMXFixturePatchNode::UpdateIsSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.cpp, строка 334 · function

```
void FDMXFixturePatchNode::UpdateIsSelected()
```

AST · строки 334–349

```
336 Объявляет — TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin();
337 Если (!DMXEditor.IsValid())
339   Завершает вызов без значения
342 Объявляет — const TSharedPtr<FDMXFixturePatchSharedData> SharedData = DMXEditor->GetFixturePatchSharedData();
343 Если (!SharedData.IsValid())
345   Завершает вызов без значения
348 Записывает в bSelected значение SharedData->GetSelectedFixturePatches().Contains(FixturePatch)
```

<a id="sym-867315"></a>

## FDMXFixturePatchNode::Create

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 23 · prototype

```
TSharedPtr<FDMXFixturePatchNode> FDMXFixturePatchNode::Create(TWeakPtr<FDMXEditor> InDMXEditor,const TWeakObjectPtr<UDMXEntityFixturePatch> & InFixturePatch)
```

[Разбор связанной реализации](symbols-0868.md#sym-867305)

Комментарий исходника

```
Creates a new node from Patch
```

<a id="sym-867316"></a>

## FDMXFixturePatchNode::SetAddresses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 26 · prototype

```
void FDMXFixturePatchNode::SetAddresses(int32 UniverseID,int32 NewStartingChannel,int32 NewChannelSpan)
```

[Разбор связанной реализации](symbols-0868.md#sym-867306)

Комментарий исходника

```
Sets the Addresses of the Node
```

<a id="sym-867317"></a>

## FDMXFixturePatchNode::GenerateWidgets

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 29 · prototype

```
TArray<TSharedRef<SDMXFixturePatchFragment>> FDMXFixturePatchNode::GenerateWidgets(const TSharedRef<SDMXPatchedUniverse> & OwningUniverse,const TArray<TSharedPtr<FDMXFixturePatchNode>> & FixturePatchNodeGroup)
```

[Разбор связанной реализации](symbols-0868.md#sym-867307)

Комментарий исходника

```
Generates widgets. Requires Addresses to be set via SetAddresses
```

<a id="sym-867318"></a>

## FDMXFixturePatchNode::OccupiesChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 32 · prototype

```
bool FDMXFixturePatchNode::OccupiesChannels(int32 Channel,int32 Span) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867308)

Комментарий исходника

```
Returns wether the patch uses specified channels
```

<a id="sym-867319"></a>

## FDMXFixturePatchNode::IsSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 35 · prototype

```
bool FDMXFixturePatchNode::IsSelected() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867309)

Комментарий исходника

```
Returns true if the node is selected
```

<a id="sym-867320"></a>

## FDMXFixturePatchNode::SetIsHovered

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 38 · function

```
void FDMXFixturePatchNode::SetIsHovered(bool bNewIsHovered)
```

Выполняет присваивание bHovered из bNewIsHovered. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в bHovered значение bNewIsHovered
```

<a id="sym-867321"></a>

## FDMXFixturePatchNode::IsHovered

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 41 · function

```
bool FDMXFixturePatchNode::IsHovered() const
```

AST · строки 41–41

```
41 Возвращает bHovered
```

<a id="sym-867322"></a>

## FDMXFixturePatchNode::GetFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 44 · function

```
TWeakObjectPtr<UDMXEntityFixturePatch> FDMXFixturePatchNode::GetFixturePatch() const
```

AST · строки 44–44

```
44 Возвращает FixturePatch
```

<a id="sym-867323"></a>

## FDMXFixturePatchNode::GetFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 47 · prototype

```
FString FDMXFixturePatchNode::GetFixtureID() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867310)

Комментарий исходника

```
Returns the Fixture ID of the patch
```

<a id="sym-867324"></a>

## FDMXFixturePatchNode::GetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 50 · prototype

```
int32 FDMXFixturePatchNode::GetUniverseID() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867311)

Комментарий исходника

```
Returns the Universe ID the Node currently resides in. Returns a negative Value if not assigned to a Universe.
```

<a id="sym-867325"></a>

## FDMXFixturePatchNode::GetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 53 · prototype

```
int32 FDMXFixturePatchNode::GetStartingChannel() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867312)

Комментарий исходника

```
Returns the Starting Channel of the Patch
```

<a id="sym-867326"></a>

## FDMXFixturePatchNode::GetChannelSpan

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 56 · prototype

```
int32 FDMXFixturePatchNode::GetChannelSpan() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867313)

Комментарий исходника

```
Returns the Channel Span of the Patch
```

<a id="sym-867327"></a>

## FDMXFixturePatchNode::SetZOrder

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 59 · function

```
void FDMXFixturePatchNode::SetZOrder(int32 NewZOrder)
```

Выполняет присваивание ZOrder из NewZOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в ZOrder значение NewZOrder
```

<a id="sym-867328"></a>

## FDMXFixturePatchNode::GetZOrder

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 62 · function

```
int32 FDMXFixturePatchNode::GetZOrder() const
```

AST · строки 62–62

```
62 Возвращает ZOrder
```

<a id="sym-867329"></a>

## FDMXFixturePatchNode::UpdateIsSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXFixturePatchNode.h, строка 66 · prototype

```
void FDMXFixturePatchNode::UpdateIsSelected()
```

[Разбор связанной реализации](symbols-0868.md#sym-867314)

Комментарий исходника

```
Updates if the node is selected
```

<a id="sym-867330"></a>

## FDMXReadOnlyFixturePatchListItem::FDMXReadOnlyFixturePatchListItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 11 · function

```
FDMXReadOnlyFixturePatchListItem::FDMXReadOnlyFixturePatchListItem(const FDMXEntityFixturePatchRef & FixturePatchReference)
```

AST · строки 11–14

```
13 Записывает в FixturePatch значение FixturePatchReference.GetFixturePatch()
```

<a id="sym-867331"></a>

## FDMXReadOnlyFixturePatchListItem::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 16 · function

```
UDMXLibrary * FDMXReadOnlyFixturePatchListItem::GetDMXLibrary() const
```

AST · строки 16–19

```
18 Возвращает FixturePatch ? FixturePatch->GetParentLibrary() : nullptr
```

<a id="sym-867332"></a>

## FDMXReadOnlyFixturePatchListItem::GetNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 21 · function

```
FText FDMXReadOnlyFixturePatchListItem::GetNameText() const
```

AST · строки 21–30

```
23 Если (FixturePatch)
25   Объявляет — const FString FixturePatchName = FixturePatch->Name;
26   Возвращает FText::FromString(FixturePatchName)
29 Возвращает FText::GetEmpty()
```

<a id="sym-867333"></a>

## FDMXReadOnlyFixturePatchListItem::GetUniverseChannelText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 32 · function

```
FText FDMXReadOnlyFixturePatchListItem::GetUniverseChannelText() const
```

AST · строки 32–42

```
34 Если (FixturePatch)
36   Объявляет — const int32 UniverseID = FixturePatch->GetUniverseID();
37   Объявляет — const int32 StartingAddress = FixturePatch->GetStartingChannel();
38   Возвращает FText::Format(LOCTEXT("AddressesText", "{0}.{1}"), UniverseID, StartingAddress)
41 Возвращает FText::GetEmpty()
```

<a id="sym-867334"></a>

## FDMXReadOnlyFixturePatchListItem::GetFixtureIDText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 44 · function

```
FText FDMXReadOnlyFixturePatchListItem::GetFixtureIDText() const
```

AST · строки 44–53

```
46 Если (FixturePatch)
48   Объявляет — const FString FixtureIDAsString = FString::FromInt(FixturePatch->GetFixtureID());
49   Возвращает FText::FromString(FixtureIDAsString)
52 Возвращает FText::GetEmpty()
```

<a id="sym-867335"></a>

## FDMXReadOnlyFixturePatchListItem::GetFixtureTypeText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 55 · function

```
FText FDMXReadOnlyFixturePatchListItem::GetFixtureTypeText() const
```

AST · строки 55–64

```
57 Если (FixturePatch && FixturePatch->GetFixtureType())
59   Объявляет — const FString FixtureTypeName = FixturePatch->GetFixtureType()->Name;
60   Возвращает FText::FromString(FixtureTypeName)
63 Возвращает FText::GetEmpty()
```

<a id="sym-867336"></a>

## FDMXReadOnlyFixturePatchListItem::GetModeText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 66 · function

```
FText FDMXReadOnlyFixturePatchListItem::GetModeText() const
```

AST · строки 66–75

```
68 Если (FixturePatch && FixturePatch->GetActiveMode())
70   Объявляет — const FString FixtureModeName = FixturePatch->GetActiveMode()->ModeName;
71   Возвращает FText::FromString(FixtureModeName)
74 Возвращает FText::GetEmpty()
```

<a id="sym-867337"></a>

## FDMXReadOnlyFixturePatchListItem::GetEditorColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 77 · function

```
FSlateColor FDMXReadOnlyFixturePatchListItem::GetEditorColor() const
```

AST · строки 77–82

```
79 Возвращает FixturePatch ? FixturePatch->EditorColor : FSlateColor::UseForeground()
```

<a id="sym-867338"></a>

## FDMXReadOnlyFixturePatchListItem::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 84 · function

```
void FDMXReadOnlyFixturePatchListItem::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами FixturePatch. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Collector.AddReferencedObject(FixturePatch)
```

<a id="sym-867339"></a>

## FDMXReadOnlyFixturePatchListItem::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/DMXReadOnlyFixturePatchListItem.cpp, строка 89 · function

```
FString FDMXReadOnlyFixturePatchListItem::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDMXReadOnlyFixturePatchListItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает TEXT("FDMXReadOnlyFixturePatchListItem")
```

<a id="sym-867340"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::~SDMXAddFixturePatchMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 31 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::~SDMXAddFixturePatchMenu()
```

AST · строки 31–35

```
33 Объявляет — UDMXAddFixturePatchMenuData* MenuData = GetMutableDefault<UDMXAddFixturePatchMenuData>();
34 Записывает в MenuData->SoftFixtureType значение WeakFixtureType.Get()
```

<a id="sym-867341"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 37 · function

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Construct(const FArguments & InArgs,TWeakPtr<FDMXEditor> InWeakDMXEditor)
```

AST · строки 37–49

```
39 Записывает в WeakDMXEditor значение InWeakDMXEditor
41 Записывает в SharedData значение WeakDMXEditor.IsValid() ? WeakDMXEditor.Pin()->GetFixturePatchSharedData() : nullptr
42 Если (SharedData.IsValid())
44   Вызывает UDMXLibrary::GetOnEntitiesAdded().AddSP(this, &SDMXAddFixturePatchMenu::OnEntityAddedOrRemoved)
45   Вызывает UDMXLibrary::GetOnEntitiesRemoved().AddSP(this, &SDMXAddFixturePatchMenu::OnEntityAddedOrRemoved)
47   Вызывает Refresh()
```

<a id="sym-867342"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 51 · function

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::RequestRefresh()
```

AST · строки 51–59

```
53 Вызывает RequestRefreshModeComboBoxTimerHandle.Invalidate()
55 Если (!RequestRefreshModeComboBoxTimerHandle.IsValid())
57   Записывает в RequestRefreshModeComboBoxTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXAddFixturePatchMenu::Refresh))
```

<a id="sym-867343"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 61 · function

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Refresh()
```

AST · строки 61–210

```
63 Вызывает RequestRefreshModeComboBoxTimerHandle.Invalidate()
65 Объявляет — UDMXLibrary* DMXLibrary = WeakDMXEditor.IsValid() ? WeakDMXEditor.Pin()->GetDMXLibrary() : nullptr;
66 Если (!DMXLibrary)
68   Завершает вызов без значения
72 Если (!WeakFixtureType.IsValid())
74   Объявляет — const TArray<UDMXEntityFixtureType*> FixtureTypes = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixtureType>();
75   Записывает в WeakFixtureType значение FixtureTypes.IsEmpty() ? nullptr : FixtureTypes[0]
80 Объявляет — UDMXAddFixturePatchMenuData* MenuData = GetMutableDefault<UDMXAddFixturePatchMenuData>();
81 Если (WeakFixtureType.IsValid() && !WeakFixtureType->Modes.IsValidIndex(MenuData->ActiveModeIndex))
83   Записывает в MenuData->ActiveModeIndex значение 0
84   Вызывает MenuData->SaveConfig()
89 Вызывает ModeSources.Reset()
90 Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
92   Цикл — for (int32 ModeIndex = 0; ModeIndex < FixtureType->Modes.Num(); ModeIndex++)
94     Вызывает ModeSources.Add(MakeShared<uint32>(ModeIndex))
98 Объявляет — const TArray<UDMXEntityFixtureType*> FixtureTypes = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixtureType>();
99 Объявляет — UDMXEntityFixtureType* const* SelectedFixtureTypePtr = Algo::FindByPredicate(FixtureTypes, [MenuData](const UDMXEntityFixtureType* FixtureType) { return FixtureType == MenuData->SoftFixtureType; });
103 Если (!SelectedFixtureTypePtr)
105   Записывает в SelectedFixtureTypePtr значение FixtureTypes.IsEmpty() ? nullptr : &FixtureTypes[0]
107 Записывает в WeakFixtureType значение SelectedFixtureTypePtr ? *SelectedFixtureTypePtr : nullptr
111 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SGridPanel) .FillColumn(1, 1.f) // Select Fixture Type + SGridPanel::Slot(0, 0) .Padding(4.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SelectFixtureTypeLabel", "Fixture Type")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] + SGridPanel::Slot(1, 0) .Padding(4.f) .VAlign(VAlign_Center) [ MakeFixtureTypeSelectWidget() ] // Select Mode + SGridPanel::Slot(0, 1) .Padding(4.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .IsEnabled(this, &SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode) .Text(LOCTEXT("SelectModeLabel", "Mode")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] + SGridPanel::Slot(1, 1) .Padding(4.f) [ MakeModeSelectWidget() ] // Universe label + SGridPanel::Slot(0, 2) .Padding(4.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .IsEnabled(this, &SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode) .Text(LOCTEXT("UniverseDotChannelLabel", "Universe.Channel")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] // Select universe and channel + SGridPanel::Slot(1, 2) .Padding(4.f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ MakeUniverseChannelSelectWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ MakeAutoIncrementChannelCheckBox() ] ] // Num Fixture Patches Label + SGridPanel::Slot(0, 3) .Padding(4.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .IsEnabled(this, &SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode) .Text(LOCTEXT("NumPatchesLabel", "Num Patches")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] // Num Fixture Patches editable Text Box + SGridPanel::Slot(1, 3) .Padding(4.f) [ MakeNumFixturePatchesEditableTextBox() ] // Add fixture patches button + SGridPanel::Slot(1, 4) .Padding(4.f) [ MakeAddFixturePatchesButton() ] ] ]
```

<a id="sym-867344"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Refresh::__anonab3f25500102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 100 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Refresh::__anonab3f25500102(const UDMXEntityFixtureType* FixtureType)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [MenuData]
101 Возвращает FixtureType == MenuData->SoftFixtureType
```

<a id="sym-867345"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeFixtureTypeSelectWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 212 · function

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeFixtureTypeSelectWidget()
```

AST · строки 212–223

```
214 Возвращает SNew(SBox) .MinDesiredWidth(100.f) [ SAssignNew(FixtureTypeSelector, SDMXEntityPickerButton<UDMXEntityFixtureType>) .DMXEditor(WeakDMXEditor) .CurrentEntity_Lambda([this] { return WeakFixtureType.Get(); }) .OnEntitySelected(this, &SDMXAddFixturePatchMenu::OnFixtureTypeSelected) ]
```

<a id="sym-867346"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeFixtureTypeSelectWidget::__anonab3f25500202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 220 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeFixtureTypeSelectWidget::__anonab3f25500202
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — [this]
220 Возвращает WeakFixtureType.Get()
```

<a id="sym-867347"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeModeSelectWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 225 · function

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeModeSelectWidget()
```

AST · строки 225–240

```
227 Возвращает SAssignNew(ModeComboBox, SComboBox<TSharedPtr<uint32>>) .IsEnabled(this, &SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode) .OptionsSource(&ModeSources) .OnGenerateWidget(this, &SDMXAddFixturePatchMenu::GenerateModeComboBoxEntry) .OnSelectionChanged(this, &SDMXAddFixturePatchMenu::OnModeSelected) .InitiallySelectedItem(0) [ SNew(STextBlock) .MinDesiredWidth(50.0f) .Text(this, &SDMXAddFixturePatchMenu::GetActiveModeText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ]
```

<a id="sym-867348"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeUniverseChannelSelectWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 242 · function

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeUniverseChannelSelectWidget()
```

AST · строки 242–259

```
244 Возвращает SNew(SBox) .HAlign(HAlign_Left) [ SAssignNew(UniverseChannelEditableTextBox, SEditableTextBox) .IsEnabled(this, &SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode) .MinDesiredWidth(60.f) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(true) .RevertTextOnEscape(true) .Text(this, &SDMXAddFixturePatchMenu::GetUniverseChannelText) .OnTextChanged(this, &SDMXAddFixturePatchMenu::OnUniverseChannelTextChanged) .OnTextCommitted(this, &SDMXAddFixturePatchMenu::OnUniverseChannelTextCommitted) ]
```

<a id="sym-867349"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAutoIncrementChannelCheckBox

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 261 · function

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAutoIncrementChannelCheckBox()
```

AST · строки 261–283

```
263 Возвращает SNew(SCheckBox) .IsEnabled(this, &SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode) .IsChecked_Lambda([]() { const UDMXAddFixturePatchMenuData* MenuData = GetDefault<UDMXAddFixturePatchMenuData>(); return MenuData->bIncrementChannelAfterPatching ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState NewState) { UDMXAddFixturePatchMenuData* MenuData = GetMutableDefault<UDMXAddFixturePatchMenuData>(); MenuData->bIncrementChannelAfterPatching = NewState == ECheckBoxState::Checked; MenuData->SaveConfig(); }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("AutoIncrementChannelLabel", "Increment after patching")) .ToolTipText(LOCTEXT("AutoIncrementChannelTooltip", "Automatically increments the universe/channel to the first subsequent channel after patching.")) ]
```

<a id="sym-867350"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAutoIncrementChannelCheckBox::__anonab3f25500302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 267 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAutoIncrementChannelCheckBox::__anonab3f25500302()
```

Лямбда AST · строки 267–270

```
266 Захват лямбды — []
268 Объявляет — const UDMXAddFixturePatchMenuData* MenuData = GetDefault<UDMXAddFixturePatchMenuData>();
269 Возвращает MenuData->bIncrementChannelAfterPatching ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-867351"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAutoIncrementChannelCheckBox::__anonab3f25500402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 272 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAutoIncrementChannelCheckBox::__anonab3f25500402(ECheckBoxState NewState)
```

Лямбда AST · строки 272–276

```
271 Захват лямбды — []
273 Объявляет — UDMXAddFixturePatchMenuData* MenuData = GetMutableDefault<UDMXAddFixturePatchMenuData>();
274 Записывает в MenuData->bIncrementChannelAfterPatching значение NewState == ECheckBoxState::Checked
275 Вызывает MenuData->SaveConfig()
```

<a id="sym-867352"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeNumFixturePatchesEditableTextBox

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 285 · function

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeNumFixturePatchesEditableTextBox()
```

AST · строки 285–318

```
287 Возвращает SNew(SBox) .HAlign(HAlign_Left) [ SNew(SEditableTextBox) .IsEnabled(this, &SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode) .MinDesiredWidth(60.f) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(true) .Text_Lambda([this]() { return FText::FromString(FString::FromInt(NumFixturePatchesToAdd)); }) .OnTextCommitted_Lambda([this](const FText& Text, ETextCommit::Type CommitType) { int32 Value; if (LexTryParseString<int32>(Value, *Text.ToString()) && Value > 0) { constexpr int32 MaxNumFixturePatchesToAdd = 16384; NumFixturePatchesToAdd = FMath::Clamp(Value, 1, MaxNumFixturePatchesToAdd); } // Add fixture patches if enter is pressed if (CommitType == ETextCommit::OnEnter) { OnAddFixturePatchButtonClicked(); } }) ]
```

<a id="sym-867353"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeNumFixturePatchesEditableTextBox::__anonab3f25500502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 298 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeNumFixturePatchesEditableTextBox::__anonab3f25500502()
```

Лямбда AST · строки 298–300

```
297 Захват лямбды — [this]
299 Возвращает FText::FromString(FString::FromInt(NumFixturePatchesToAdd))
```

<a id="sym-867354"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeNumFixturePatchesEditableTextBox::__anonab3f25500602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 302 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeNumFixturePatchesEditableTextBox::__anonab3f25500602(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 302–316

```
301 Захват лямбды — [this]
303 Объявляет — int32 Value;
304 Если (LexTryParseString<int32>(Value, *Text.ToString()) && Value > 0)
307   Объявляет — constexpr int32 MaxNumFixturePatchesToAdd = 16384;
308   Записывает в NumFixturePatchesToAdd значение FMath::Clamp(Value, 1, MaxNumFixturePatchesToAdd)
312 Если (CommitType == ETextCommit::OnEnter)
314   Вызывает OnAddFixturePatchButtonClicked()
```

<a id="sym-867355"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAddFixturePatchesButton

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 320 · function

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAddFixturePatchesButton()
```

AST · строки 320–342

```
322 Возвращает SNew(SBox) .HAlign(HAlign_Right) .MinDesiredWidth(120.f) [ SNew(SButton) .IsEnabled(this, &SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode) .ContentPadding(FMargin(4.0f, 4.0f)) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .OnClicked(this, &SDMXAddFixturePatchMenu::OnAddFixturePatchButtonClicked) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::Format(LOCTEXT("AddFixturePatchButtonText", "Add Fixture {0}|plural(one=Patch, other=Patches)"), NumFixturePatchesToAdd); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ] ]
```

<a id="sym-867356"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAddFixturePatchesButton::__anonab3f25500702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 336 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAddFixturePatchesButton::__anonab3f25500702()
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [this]
337 Возвращает FText::Format(LOCTEXT("AddFixturePatchButtonText", "Add Fixture {0}|plural(one=Patch, other=Patches)"), NumFixturePatchesToAdd)
```

<a id="sym-867357"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GenerateModeComboBoxEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 344 · function

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GenerateModeComboBoxEntry(const TSharedPtr<uint32> InModeIndex) const
```

AST · строки 344–370

```
346 Объявляет — UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(WeakFixtureType);
347 Если (!FixtureType)
349   Возвращает SNullWidget::NullWidget
352 Объявляет — const TArray<FDMXFixtureMode>& Modes = FixtureType->Modes;
354 Возвращает SNew(STextBlock) .MinDesiredWidth(50.0f) .Text_Lambda([&Modes, ModeIndex = *InModeIndex, this]() { const UDMXAddFixturePatchMenuData* MenuData = GetDefault<UDMXAddFixturePatchMenuData>(); if (Modes.IsValidIndex(ModeIndex)) { return FText::FromString(Modes[ModeIndex].ModeName); } else { return LOCTEXT("NoModeAvailableText", "No Mode available"); } }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-867358"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GenerateModeComboBoxEntry::__anonab3f25500802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 358 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GenerateModeComboBoxEntry::__anonab3f25500802()
```

Лямбда AST · строки 358–368

```
357 Захват лямбды — [&Modes, ModeIndex = *InModeIndex, this]
359 Объявляет — const UDMXAddFixturePatchMenuData* MenuData = GetDefault<UDMXAddFixturePatchMenuData>();
360 Если (Modes.IsValidIndex(ModeIndex))
362   Возвращает FText::FromString(Modes[ModeIndex].ModeName)
364 Иначе
366   Возвращает LOCTEXT("NoModeAvailableText", "No Mode available")
```

<a id="sym-867359"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnEntityAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 372 · function

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnEntityAddedOrRemoved(UDMXLibrary * DMXLibrary,TArray<UDMXEntity * > Entities)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает RequestRefresh()
```

<a id="sym-867360"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnFixtureTypeSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 377 · function

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnFixtureTypeSelected(UDMXEntity * InSelectedFixtureType)
```

AST · строки 377–387

```
379 Объявляет — UDMXEntityFixtureType* SelectedFixtureType = Cast<UDMXEntityFixtureType>(InSelectedFixtureType);
380 Записывает в WeakFixtureType значение SelectedFixtureType
382 Объявляет — UDMXAddFixturePatchMenuData* MenuData = GetMutableDefault<UDMXAddFixturePatchMenuData>();
383 Записывает в MenuData->SoftFixtureType значение SelectedFixtureType
384 Вызывает MenuData->SaveConfig()
386 Вызывает RequestRefresh()
```

<a id="sym-867361"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnModeSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 389 · function

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnModeSelected(TSharedPtr<uint32> InSelectedMode,ESelectInfo::Type SelectInfo)
```

AST · строки 389–394

```
391 Объявляет — UDMXAddFixturePatchMenuData* MenuData = GetMutableDefault<UDMXAddFixturePatchMenuData>();
392 Записывает в MenuData->ActiveModeIndex значение InSelectedMode.IsValid() ? *InSelectedMode : 0
393 Вызывает MenuData->SaveConfig()
```

<a id="sym-867362"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GetUniverseChannelText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 396 · function

```
FText UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GetUniverseChannelText() const
```

AST · строки 396–411

```
398 Если (!Universe.IsSet() && !Channel.IsSet())
400   Объявляет — const int32 SelectedUniverse = SharedData->GetSelectedUniverse();
401   Возвращает FText::FromString(FString::FromInt(SelectedUniverse) + TEXT(".") + FString::FromInt(1))
403 Иначе
405   Объявляет — const FString UnivereString = Universe.IsSet() ? FString::FromInt(Universe.GetValue()) : TEXT("");
406   Объявляет — const FString ChannelString = Channel.IsSet() ? FString::FromInt(Channel.GetValue()) : TEXT("");
407   Объявляет — const FString Separator = Universe.IsSet() && Channel.IsSet() ? TEXT(".") : TEXT("");
409   Возвращает FText::FromString(UnivereString + Separator + ChannelString)
```

<a id="sym-867363"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnUniverseChannelTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 413 · function

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnUniverseChannelTextChanged(const FText & Text)
```

AST · строки 413–458

```
415 Если (!UniverseChannelEditableTextBox.IsValid())
417   Завершает вызов без значения
420 Объявляет — static const TCHAR* Delimiter[] = { TEXT("."), TEXT(","), TEXT(":"), TEXT(" ") };
421 Объявляет — TArray<FString> Substrings;
422 Объявляет — constexpr bool bCullEmpty = true;
423 Вызывает Text.ToString().ParseIntoArray(Substrings, Delimiter, 4, bCullEmpty)
425 Объявляет — static const FText InvalidStringErrorMessage = LOCTEXT("InvalidUniverseString", "Must be in the form of 'Universe' or 'Universe.Channel'. E.g. '4', or '4.5'.");
427 Объявляет — FText ErrorMessage;
428 Объявляет — int32 ParsedUniverse;
429 Если (Substrings.IsValidIndex(0) && LexTryParseString(ParsedUniverse, *Substrings[0]))
432   Если (ParsedUniverse < 1 || ParsedUniverse > DMX_MAX_UNIVERSE)
434     Записывает в ErrorMessage значение FText::Format(LOCTEXT("InvalidUniverseValue", "Universe must be between 1 and {0}."), FText::FromString(FString::FromInt((int32)DMX_MAX_UNIVERSE)))
437 Иначе
437   Если (Substrings.IsValidIndex(0))
439     Записывает в ErrorMessage значение InvalidStringErrorMessage
443 Объявляет — int32 ParsedChannel;
444 Если (Substrings.IsValidIndex(1) && LexTryParseString(ParsedChannel, *Substrings[1]))
447   Если (ParsedChannel < 1 || ParsedChannel > DMX_MAX_ADDRESS)
449     Записывает в ErrorMessage значение FText::Format(LOCTEXT("InvalidChannelValue", "Channel must be between 1 and {0}."), FText::FromString(FString::FromInt((int32)DMX_MAX_ADDRESS)))
452 Иначе
452   Если (Substrings.IsValidIndex(1))
454     Записывает в ErrorMessage значение InvalidStringErrorMessage
457 Вызывает UniverseChannelEditableTextBox->SetError(ErrorMessage)
```

<a id="sym-867364"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnUniverseChannelTextCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 460 · function

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnUniverseChannelTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 460–509

```
462 Если (!UniverseChannelEditableTextBox.IsValid())
464   Завершает вызов без значения
467 Объявляет — static const TCHAR* Delimiter[] = { TEXT("."), TEXT(","), TEXT(":"), TEXT(" ") };
468 Объявляет — TArray<FString> Substrings;
469 Объявляет — constexpr bool bCullEmpty = true;
470 Вызывает Text.ToString().ParseIntoArray(Substrings, Delimiter, 4, bCullEmpty)
472 Объявляет — int32 NewUniverse;
473 Если (Substrings.IsValidIndex(0) && LexTryParseString(NewUniverse, *Substrings[0]))
476   Записывает в Universe значение FMath::Clamp(NewUniverse, 1, DMX_MAX_UNIVERSE)
477   Вызывает SharedData->SelectUniverse(NewUniverse)
479 Иначе
481   Вызывает Universe.Reset()
484 Объявляет — int32 NewChannel;
485 Если (Universe.IsSet() && // Only parse the channel if parsing universe was successful Substrings.IsValidIndex(1) && LexTryParseString(NewChannel, *Substrings[1]))
489   Записывает в Channel значение FMath::Clamp(NewChannel, 1, DMX_MAX_ADDRESS)
491 Иначе
493   Вызывает Channel.Reset()
496 Если (UniverseChannelEditableTextBox.IsValid())
498   Вызывает UniverseChannelEditableTextBox->SetError(FText::GetEmpty())
502 Если (CommitType == ETextCommit::OnEnter)
504   Вызывает OnAddFixturePatchButtonClicked()
508 Вызывает UniverseChannelEditableTextBox->SetError(FText::GetEmpty())
```

<a id="sym-867365"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnAddFixturePatchButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 511 · function

```
FReply UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnAddFixturePatchButtonClicked()
```

AST · строки 511–598

```
513 Вызывает FSlateApplication::Get().DismissAllMenus()
515 Объявляет — UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(WeakFixtureType);
516 Если (!FixtureType || FixtureType->Modes.IsEmpty())
518   Возвращает FReply::Handled()
521 Объявляет — const TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin();
522 Если (!DMXEditor.IsValid())
524   Возвращает FReply::Handled()
527 Объявляет — UDMXLibrary* DMXLibrary = DMXEditor->GetDMXLibrary();
528 Если (!DMXLibrary)
530   Возвращает FReply::Handled()
534 Объявляет — const UDMXAddFixturePatchMenuData* MenuData = GetDefault<UDMXAddFixturePatchMenuData>();
535 Если (!ensureMsgf(FixtureType->Modes.IsValidIndex(MenuData->ActiveModeIndex), TEXT("Cannot apply mode. Mode index is invalid.")))
537   Возвращает FReply::Handled()
541 Объявляет — const FScopedTransaction CreateFixturePatchTransaction(LOCTEXT("CreateFixturePatchTransaction", "Create Fixture Patch"));
542 Вызывает DMXLibrary->PreEditChange(UDMXLibrary::StaticClass()->FindPropertyByName(UDMXLibrary::GetEntitiesPropertyName()))
544 Объявляет — const int32 PatchToUniverse = Universe.IsSet() ? Universe.GetValue() : SharedData->GetSelectedUniverse();
546 Объявляет — const float NumSteps = NumFixturePatchesToAdd;
547 Объявляет — FScopedSlowTask Task(NumSteps, LOCTEXT("AddFixturePatchesSlowTask", "Adding Fixture Patches..."));
548 Вызывает Task.MakeDialogDelayed(.5f)
550 Объявляет — TArray<UDMXEntityFixturePatch*> NewFixturePatches;
551 Вызывает NewFixturePatches.Reserve(NumFixturePatchesToAdd)
552 Цикл — for (uint32 iNumFixturePatchesAdded = 0; iNumFixturePatchesAdded < NumFixturePatchesToAdd; iNumFixturePatchesAdded++)
554   Вызывает Task.EnterProgressFrame()
556   Объявляет — FDMXEntityFixturePatchConstructionParams FixturePatchConstructionParams;
557   Записывает в FixturePatchConstructionParams.FixtureTypeRef значение FDMXEntityFixtureTypeRef(FixtureType)
558   Записывает в FixturePatchConstructionParams.ActiveMode значение MenuData->ActiveModeIndex
559   Записывает в FixturePatchConstructionParams.UniverseID значение PatchToUniverse
560   Записывает в FixturePatchConstructionParams.StartingAddress значение Channel.IsSet() ? Channel.GetValue() : 1
562   Объявляет — constexpr bool bMarkLibraryDirty = false;
563   Объявляет — UDMXEntityFixturePatch* NewFixturePatch = UDMXEntityFixturePatch::CreateFixturePatchInLibrary(FixturePatchConstructionParams, FixtureType->Name, bMarkLibraryDirty);
565   Если (NewFixturePatch)
567     Вызывает NewFixturePatches.Add(NewFixturePatch)
572 Объявляет — using namespace UE::DMXEditor::AutoAssign;
573 Вызывает FAutoAssignUtility::Align(NewFixturePatches)
575 Вызывает DMXLibrary->PostEditChange()
578 Вызывает SharedData->SelectUniverse(PatchToUniverse)
580 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> NewWeakFixturePatches;
581 Вызывает NewWeakFixturePatches.Reserve(NumFixturePatchesToAdd)
582 Вызывает Algo::Copy(NewFixturePatches, NewWeakFixturePatches)
583 Вызывает SharedData->SelectFixturePatches(NewWeakFixturePatches)
586 Если (!NewFixturePatches.IsEmpty() && GetDefault<UDMXAddFixturePatchMenuData>()->bIncrementChannelAfterPatching)
588   Записывает в Channel значение NewFixturePatches.Last()->GetStartingChannel() + NewFixturePatches.Last()->GetChannelSpan()
589   Записывает в Universe значение NewFixturePatches.Last()->GetUniverseID()
590   Если (Channel.GetValue() > DMX_UNIVERSE_SIZE)
592     Записывает в Channel значение 1
593     Записывает в Universe значение Universe.GetValue() + 1
597 Возвращает FReply::Handled()
```

<a id="sym-867366"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GetActiveModeText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 600 · function

```
FText UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GetActiveModeText() const
```

AST · строки 600–622

```
602 Объявляет — UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(WeakFixtureType);
603 Если (!FixtureType)
605   Возвращает FText::GetEmpty()
608 Объявляет — const TArray<FDMXFixtureMode>& Modes = FixtureType->Modes;
609 Объявляет — const UDMXAddFixturePatchMenuData* MenuData = GetMutableDefault<UDMXAddFixturePatchMenuData>();
610 Если (Modes.Num() > 0 && Modes.IsValidIndex(MenuData->ActiveModeIndex))
612   Возвращает FText::FromString(Modes[MenuData->ActiveModeIndex].ModeName)
614 Иначе
614   Если (Modes.IsEmpty())
616     Возвращает LOCTEXT("NoModeAvailableComboButtonText", "No Modes in Fixture Type")
618   Иначе
620     Возвращает LOCTEXT("NoFixtureTypeSelectedComboButtonText", "No Fixture Type selected")
```

<a id="sym-867367"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.cpp, строка 624 · function

```
bool UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode() const
```

AST · строки 624–627

```
626 Возвращает WeakFixtureType.IsValid() && !WeakFixtureType->Modes.IsEmpty()
```

<a id="sym-867368"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 27 · function

```
UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::SLATE_BEGIN_ARGS(SDMXAddFixturePatchMenu)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-867369"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::~SDMXAddFixturePatchMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 31 · prototype

```
SLATE_END_ARGS () UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::~SDMXAddFixturePatchMenu()
```

Реализация для этой записи пока не установлена.

<a id="sym-867370"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 34 · prototype

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Construct(const FArguments & InArgs,TWeakPtr<FDMXEditor> InWeakDMXEditor)
```

[Разбор связанной реализации](symbols-0868.md#sym-867341)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-867371"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 37 · prototype

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::RequestRefresh()
```

[Разбор связанной реализации](symbols-0868.md#sym-867342)

Комментарий исходника

```
Refreshes the widget on the next tick
```

<a id="sym-867372"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 41 · prototype

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::Refresh()
```

[Разбор связанной реализации](symbols-0868.md#sym-867343)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-867373"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeFixtureTypeSelectWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 44 · prototype

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeFixtureTypeSelectWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867345)

Комментарий исходника

```
Creates a widget to select a fixture type
```

<a id="sym-867374"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeModeSelectWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 47 · prototype

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeModeSelectWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867347)

Комментарий исходника

```
Creates a widget to select a mode
```

<a id="sym-867375"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeUniverseChannelSelectWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 50 · prototype

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeUniverseChannelSelectWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867348)

Комментарий исходника

```
Creates an widget to select the Universe and Channel
```

<a id="sym-867376"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAutoIncrementChannelCheckBox

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 53 · prototype

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAutoIncrementChannelCheckBox()
```

[Разбор связанной реализации](symbols-0868.md#sym-867349)

Комментарий исходника

```
Creates a widget to toggle if the channels should be auto-incremented after patching
```

<a id="sym-867377"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeNumFixturePatchesEditableTextBox

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeNumFixturePatchesEditableTextBox()
```

[Разбор связанной реализации](symbols-0868.md#sym-867352)

Комментарий исходника

```
Creates an editable text box to specify the number of patches
```

<a id="sym-867378"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAddFixturePatchesButton

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 59 · prototype

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::MakeAddFixturePatchesButton()
```

[Разбор связанной реализации](symbols-0868.md#sym-867355)

Комментарий исходника

```
Creates a button that adds the fixture patches when clicked
```

<a id="sym-867379"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GenerateModeComboBoxEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 62 · prototype

```
TSharedRef<SWidget> UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GenerateModeComboBoxEntry(const TSharedPtr<uint32> InMode) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867357)

Комментарий исходника

```
Generates an entry in the mode combo box
```

<a id="sym-867380"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnEntityAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 65 · prototype

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnEntityAddedOrRemoved(UDMXLibrary * DMXLibrary,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0868.md#sym-867359)

Комментарий исходника

```
Called when an entity was added or removed from the DMX Library
```

<a id="sym-867381"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnFixtureTypeSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 68 · prototype

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnFixtureTypeSelected(UDMXEntity * InSelectedFixtureType)
```

[Разбор связанной реализации](symbols-0868.md#sym-867360)

Комментарий исходника

```
Called when a fixture type was selected
```

<a id="sym-867382"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnModeSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 71 · prototype

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnModeSelected(TSharedPtr<uint32> InSelectedMode,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0868.md#sym-867361)

Комментарий исходника

```
Called when a mode was selected
```

<a id="sym-867383"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GetUniverseChannelText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 74 · prototype

```
FText UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GetUniverseChannelText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867362)

Комментарий исходника

```
Returns the current universe channel text
```

<a id="sym-867384"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnUniverseChannelTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 77 · prototype

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnUniverseChannelTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0868.md#sym-867363)

Комментарий исходника

```
Called when the universe channel text changed
```

<a id="sym-867385"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnUniverseChannelTextCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 80 · prototype

```
void UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnUniverseChannelTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0868.md#sym-867364)

Комментарий исходника

```
Called when the universe channel text was committed
```

<a id="sym-867386"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnAddFixturePatchButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 83 · prototype

```
FReply UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::OnAddFixturePatchButtonClicked()
```

[Разбор связанной реализации](symbols-0868.md#sym-867365)

Комментарий исходника

```
Called when the 'Add' button was clicked
```

<a id="sym-867387"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GetActiveModeText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 86 · prototype

```
FText UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::GetActiveModeText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867366)

Комментарий исходника

```
Returns the text of the active mode
```

<a id="sym-867388"></a>

## UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXAddFixturePatchMenu.h, строка 89 · prototype

```
bool UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu::HasValidFixtureTypeAndMode() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867367)

Комментарий исходника

```
Returns if a valid fixture type with a mode is selected
```

<a id="sym-867389"></a>

## SDMXChannelConnector::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 13 · function

```
void SDMXChannelConnector::Construct(const FArguments & InArgs,TWeakPtr<FDMXEditor> InWeakDMXEditor)
```

AST · строки 13–41

```
15 Записывает в WeakDMXEditor значение InWeakDMXEditor
17 Записывает в OnHovered значение InArgs._OnHovered
18 Записывает в OnUnhovered значение InArgs._OnUnhovered
19 Записывает в OnMouseButtonDownOnChannel значение InArgs._OnMouseButtonDownOnChannel
20 Записывает в OnMouseButtonUpOnChannel значение InArgs._OnMouseButtonUpOnChannel
21 Записывает в OnDragDetectedOnChannel значение InArgs._OnDragDetectedOnChannel
22 Записывает в OnDragEnterChannel значение InArgs._OnDragEnterChannel
23 Записывает в OnDragLeaveChannel значение InArgs._OnDragLeaveChannel
24 Записывает в OnDropOntoChannel значение InArgs._OnDropOntoChannel
26 Записывает в ChannelID значение InArgs._ChannelID
27 Записывает в UniverseID значение InArgs._UniverseID
29 Операция — ChildSlot [ SAssignNew(ChannelValueWidget, SDMXChannel) .ChannelID(ChannelID) .Value(InArgs._Value) .bShowChannelIDBottom(true) .ChannelIDTextColor(FLinearColor::White.CopyWithNewOpacity(.6f)) .ValueTextColor(FLinearColor::White.CopyWithNewOpacity(.6f)) .Visibility(EVisibility::HitTestInvisible) .ChannelIDTextColor(InArgs._ChannelIDTextColor) .ValueTextColor(InArgs._ValueTextColor) ]
```

<a id="sym-867390"></a>

## SDMXChannelConnector::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 43 · function

```
void SDMXChannelConnector::SetValue(uint8 Value)
```

Передаёт управление ChannelValueWidget->SetValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает ChannelValueWidget->SetValue(Value)
```

<a id="sym-867391"></a>

## SDMXChannelConnector::OnMouseEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 48 · function

```
void SDMXChannelConnector::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Передаёт управление OnHovered.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает OnHovered.ExecuteIfBound()
```

<a id="sym-867392"></a>

## SDMXChannelConnector::OnMouseLeave

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 53 · function

```
void SDMXChannelConnector::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Передаёт управление OnUnhovered.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает OnUnhovered.ExecuteIfBound()
```

<a id="sym-867393"></a>

## SDMXChannelConnector::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 58 · function

```
FReply SDMXChannelConnector::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 58–73

```
60 Если (OnMouseButtonDownOnChannel.IsBound())
62   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
64     Возвращает OnMouseButtonDownOnChannel.Execute(ChannelValueWidget->GetChannelID(), MouseEvent).DetectDrag(AsShared(), EKeys::LeftMouseButton)
66   Иначе
68     Возвращает OnMouseButtonDownOnChannel.Execute(ChannelValueWidget->GetChannelID(), MouseEvent)
72 Возвращает FReply::Unhandled()
```

<a id="sym-867394"></a>

## SDMXChannelConnector::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 75 · function

```
FReply SDMXChannelConnector::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 75–83

```
77 Если (OnMouseButtonUpOnChannel.IsBound())
79   Возвращает OnMouseButtonUpOnChannel.Execute(ChannelValueWidget->GetChannelID(), MouseEvent)
82 Возвращает FReply::Unhandled()
```

<a id="sym-867395"></a>

## SDMXChannelConnector::OnDragDetected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 85 · function

```
FReply SDMXChannelConnector::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 85–93

```
87 Если (OnDragDetectedOnChannel.IsBound())
89   Возвращает OnDragDetectedOnChannel.Execute(ChannelValueWidget->GetChannelID(), MouseEvent)
92 Возвращает FReply::Unhandled()
```

<a id="sym-867396"></a>

## SDMXChannelConnector::OnDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 95 · function

```
void SDMXChannelConnector::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 95–98

```
97 Вызывает OnDragEnterChannel.ExecuteIfBound(ChannelValueWidget->GetChannelID(), DragDropEvent)
```

<a id="sym-867397"></a>

## SDMXChannelConnector::OnDragLeave

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 100 · function

```
void SDMXChannelConnector::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 100–103

```
102 Вызывает OnDragLeaveChannel.ExecuteIfBound(ChannelValueWidget->GetChannelID(), DragDropEvent)
```

<a id="sym-867398"></a>

## SDMXChannelConnector::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 105 · function

```
FReply SDMXChannelConnector::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 105–113

```
107 Если (OnDropOntoChannel.IsBound())
109   Возвращает OnDropOntoChannel.Execute(ChannelValueWidget->GetChannelID(), DragDropEvent)
112 Возвращает FReply::Unhandled()
```

<a id="sym-867399"></a>

## SDMXChannelConnector::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.cpp, строка 115 · function

```
UDMXLibrary * SDMXChannelConnector::GetDMXLibrary() const
```

AST · строки 115–122

```
117 Если (TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin())
119   Возвращает DMXEditor->GetDMXLibrary()
121 Возвращает nullptr
```

<a id="sym-867400"></a>

## SDMXChannelConnector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 18 · prototype

```
SDMXChannelConnector::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnMouseEventWithReply,uint32,const FPointerEvent &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnMouseEventWithReply,uint32,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-867401"></a>

## SDMXChannelConnector::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 20 · prototype

```
SDMXChannelConnector::DECLARE_DELEGATE_TwoParams(FOnDragEvent,uint32,const FDragDropEvent &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDragEvent,uint32,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-867402"></a>

## SDMXChannelConnector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 22 · prototype

```
SDMXChannelConnector::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnDragEventWithReply,uint32,const FDragDropEvent &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDragEventWithReply,uint32,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-867403"></a>

## SDMXChannelConnector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 25 · function

```
SDMXChannelConnector::SLATE_BEGIN_ARGS(SDMXChannelConnector)
```

AST · строки 25–32

```
26 Инициализирует — : _ChannelID(0) , _UniverseID(-1) , _Value(0.0f) , _OnDragEnterChannel() , _OnDragLeaveChannel() , _OnDropOntoChannel()
32 Пустое тело функции.
```

<a id="sym-867404"></a>

## SDMXChannelConnector::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 34 · prototype

```
SDMXChannelConnector::SLATE_ARGUMENT(int32,ChannelID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The channel ID this widget stands for
```

<a id="sym-867405"></a>

## SDMXChannelConnector::GetChannelID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 78 · function

```
int32 SDMXChannelConnector::GetChannelID() const
```

AST · строки 78–78

```
78 Возвращает ChannelID
```

<a id="sym-867406"></a>

## SDMXChannelConnector::GetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 81 · function

```
int32 SDMXChannelConnector::GetUniverseID() const
```

AST · строки 81–81

```
81 Возвращает UniverseID
```

<a id="sym-867407"></a>

## SDMXChannelConnector::SetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 84 · function

```
void SDMXChannelConnector::SetUniverseID(int32 InUniverseID)
```

Выполняет присваивание UniverseID из InUniverseID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в UniverseID значение InUniverseID
```

<a id="sym-867408"></a>

## SDMXChannelConnector::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 87 · prototype

```
void SDMXChannelConnector::SetValue(uint8 Value)
```

[Разбор связанной реализации](symbols-0868.md#sym-867390)

Комментарий исходника

```
Sets the displayed value
```

<a id="sym-867409"></a>

## SDMXChannelConnector::OnMouseEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 91 · prototype

```
void SDMXChannelConnector::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867391)

Комментарий исходника

```
Begin SWidget interface
```

<a id="sym-867410"></a>

## SDMXChannelConnector::OnMouseLeave

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 92 · prototype

```
void SDMXChannelConnector::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867392)

<a id="sym-867411"></a>

## SDMXChannelConnector::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 93 · prototype

```
FReply SDMXChannelConnector::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867393)

<a id="sym-867412"></a>

## SDMXChannelConnector::OnMouseButtonUp

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 94 · prototype

```
FReply SDMXChannelConnector::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867394)

<a id="sym-867413"></a>

## SDMXChannelConnector::OnDragDetected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 95 · prototype

```
FReply SDMXChannelConnector::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867395)

<a id="sym-867414"></a>

## SDMXChannelConnector::OnDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 96 · prototype

```
void SDMXChannelConnector::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867396)

<a id="sym-867415"></a>

## SDMXChannelConnector::OnDragLeave

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 97 · prototype

```
void SDMXChannelConnector::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867397)

<a id="sym-867416"></a>

## SDMXChannelConnector::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 98 · prototype

```
FReply SDMXChannelConnector::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867398)

<a id="sym-867417"></a>

## SDMXChannelConnector::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXChannelConnector.h, строка 103 · prototype

```
UDMXLibrary * SDMXChannelConnector::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867399)

Комментарий исходника

```
Returns the DMXLibrary or nullptr if not available
```

<a id="sym-867418"></a>

## SDMXFixturePatchEditor::~SDMXFixturePatchEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 24 · function

```
SDMXFixturePatchEditor::~SDMXFixturePatchEditor()
```

AST · строки 24–31

```
26 Объявляет — const float LeftSideWidth = LhsRhsSplitter->SlotAt(0).GetSizeValue();
28 Объявляет — UDMXEditorSettings* const DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
29 Записывает в DMXEditorSettings->MVRFixtureListSettings.ListWidth значение LeftSideWidth
30 Вызывает DMXEditorSettings->SaveConfig()
```

<a id="sym-867419"></a>

## SDMXFixturePatchEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 33 · function

```
void SDMXFixturePatchEditor::Construct(const FArguments & InArgs)
```

AST · строки 33–99

```
35 Вызывает SDMXEntityEditor::Construct(SDMXEntityEditor::FArguments())
37 Записывает в WeakDMXEditor значение InArgs._DMXEditor
38 Если (!WeakDMXEditor.IsValid())
40   Завершает вызов без значения
42 Записывает в FixturePatchSharedData значение WeakDMXEditor.Pin()->GetFixturePatchSharedData()
44 Вызывает SetCanTick(false)
46 Записывает в FixturePatchDetailsView значение GenerateFixturePatchDetailsView()
48 Объявляет — const UDMXEditorSettings* const DMXEditorSettings = GetDefault<UDMXEditorSettings>();
49 Объявляет — const float LeftSideWidth = FMath::Clamp(DMXEditorSettings->MVRFixtureListSettings.ListWidth, 0.1f, 0.9f);
50 Объявляет — const float RightSideWidth = FMath::Max(1.f - DMXEditorSettings->MVRFixtureListSettings.ListWidth, .1f);
52 Операция — ChildSlot .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(LhsRhsSplitter, SSplitter) .Orientation(EOrientation::Orient_Horizontal) .ResizeMode(ESplitterResizeMode::FixedPosition) // Left, MVR Fixture List + SSplitter::Slot() .Value(LeftSideWidth) [ SAssignNew(FixturePatchList, SDMXFixturePatchList, WeakDMXEditor) ] // Right, Fixture Patcher and Details + SSplitter::Slot() .Value(RightSideWidth) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) .ResizeMode(ESplitterResizeMode::FixedPosition) +SSplitter::Slot() .Value(.618f) [ SAssignNew(FixturePatcher, SDMXFixturePatcher) .DMXEditor(WeakDMXEditor) ] +SSplitter::Slot() .Value(.382f) [ FixturePatchDetailsView.ToSharedRef() ] ] ]
91 Вызывает OnFixturePatchesSelected()
94 Вызывает FixturePatchSharedData->OnFixturePatchSelectionChanged.AddSP(this, &SDMXFixturePatchEditor::OnFixturePatchesSelected)
97 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXFixturePatchEditor::OnFixtureTypeChanged)
98 Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddSP(this, &SDMXFixturePatchEditor::OnFixturePatchChanged)
```

<a id="sym-867420"></a>

## SDMXFixturePatchEditor::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 101 · function

```
FReply SDMXFixturePatchEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FixturePatchList->ProcessCommandBindings с аргументами InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FixturePatchList->ProcessCommandBindings(InKeyEvent)
```

<a id="sym-867421"></a>

## SDMXFixturePatchEditor::RequestRenameOnNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 106 · function

```
void SDMXFixturePatchEditor::RequestRenameOnNewEntity(const UDMXEntity * InEntity,ESelectInfo::Type SelectionType)
```

AST · строки 106–112

```
108 Если (FixturePatchList.IsValid())
110   Вызывает FixturePatchList->EnterFixturePatchNameEditingMode()
```

<a id="sym-867422"></a>

## SDMXFixturePatchEditor::SelectEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 114 · function

```
void SDMXFixturePatchEditor::SelectEntity(UDMXEntity * InEntity,ESelectInfo::Type InSelectionType)
```

AST · строки 114–120

```
116 Если (UDMXEntityFixturePatch* FixturePatch = Cast<UDMXEntityFixturePatch>(InEntity))
118   Вызывает FixturePatchSharedData->SelectFixturePatch(FixturePatch)
```

<a id="sym-867423"></a>

## SDMXFixturePatchEditor::SelectEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 122 · function

```
void SDMXFixturePatchEditor::SelectEntities(const TArray<UDMXEntity * > & InEntities,ESelectInfo::Type InSelectionType)
```

AST · строки 122–133

```
124 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> FixturePatches;
125 Перебор — for (UDMXEntity* Entity : InEntities)
127   Если (UDMXEntityFixturePatch* FixturePatch = Cast<UDMXEntityFixturePatch>(Entity))
129     Вызывает FixturePatches.Add(FixturePatch)
132 Вызывает FixturePatchSharedData->SelectFixturePatches(FixturePatches)
```

<a id="sym-867424"></a>

## SDMXFixturePatchEditor::GetSelectedEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 135 · function

```
TArray<UDMXEntity * > SDMXFixturePatchEditor::GetSelectedEntities() const
```

AST · строки 135–148

```
137 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> SelectedFixturePatches = FixturePatchSharedData->GetSelectedFixturePatches();
138 Объявляет — TArray<UDMXEntity*> SelectedEntities;
139 Перебор — for (TWeakObjectPtr<UDMXEntityFixturePatch> WeakSelectedFixturePatch : SelectedFixturePatches)
141   Если (UDMXEntity* Entity = WeakSelectedFixturePatch.Get())
143     Вызывает SelectedEntities.Add(Entity)
147 Возвращает SelectedEntities
```

<a id="sym-867425"></a>

## SDMXFixturePatchEditor::GenerateFixturePatchDetailsView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 150 · function

```
TSharedRef<IDetailsView> SDMXFixturePatchEditor::GenerateFixturePatchDetailsView() const
```

AST · строки 150–163

```
152 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
154 Объявляет — FDetailsViewArgs DetailsViewArgs;
155 Записывает в DetailsViewArgs.bAllowSearch значение true
156 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
157 Записывает в DetailsViewArgs.bHideSelectionTip значение true
159 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
160 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UDMXEntityFixturePatch::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FDMXEntityFixturePatchDetails::MakeInstance, WeakDMXEditor))
162 Возвращает DetailsView
```

<a id="sym-867426"></a>

## SDMXFixturePatchEditor::SelectUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 165 · function

```
void SDMXFixturePatchEditor::SelectUniverse(int32 UniverseID)
```

AST · строки 165–173

```
167 Если (!ensureMsgf(UniverseID >= 0 && UniverseID <= DMX_MAX_UNIVERSE, TEXT("Invalid Universe when trying to select Universe %i."), UniverseID))
169   Завершает вызов без значения
172 Вызывает FixturePatchSharedData->SelectUniverse(UniverseID)
```

<a id="sym-867427"></a>

## SDMXFixturePatchEditor::OnFixturePatchesSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 175 · function

```
void SDMXFixturePatchEditor::OnFixturePatchesSelected()
```

Передаёт управление RequestRefreshFixturePatchDetailsView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает RequestRefreshFixturePatchDetailsView()
```

<a id="sym-867428"></a>

## SDMXFixturePatchEditor::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 180 · function

```
void SDMXFixturePatchEditor::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

Передаёт управление RequestRefreshFixturePatchDetailsView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает RequestRefreshFixturePatchDetailsView()
```

<a id="sym-867429"></a>

## SDMXFixturePatchEditor::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 185 · function

```
void SDMXFixturePatchEditor::OnFixturePatchChanged(const UDMXEntityFixturePatch * ChangedFixturePatch)
```

Передаёт управление RequestRefreshFixturePatchDetailsView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает RequestRefreshFixturePatchDetailsView()
```

<a id="sym-867430"></a>

## SDMXFixturePatchEditor::RequestRefreshFixturePatchDetailsView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 190 · function

```
void SDMXFixturePatchEditor::RequestRefreshFixturePatchDetailsView()
```

AST · строки 190–196

```
192 Если (!RefreshFixturePatchDetailsViewTimerHandle.IsValid())
194   Записывает в RefreshFixturePatchDetailsViewTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXFixturePatchEditor::RefreshFixturePatchDetailsView))
```

<a id="sym-867431"></a>

## SDMXFixturePatchEditor::RefreshFixturePatchDetailsView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 198 · function

```
void SDMXFixturePatchEditor::RefreshFixturePatchDetailsView()
```

AST · строки 198–232

```
200 Объявляет — const TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin();
201 Объявляет — UDMXLibrary* DMXLibrary = DMXEditor.IsValid() ? DMXEditor->GetDMXLibrary() : nullptr;
203 Если (DMXLibrary && FixturePatchDetailsView.IsValid())
205   Вызывает RefreshFixturePatchDetailsViewTimerHandle.Invalidate()
207   Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> SelectedFixturePatches = FixturePatchSharedData->GetSelectedFixturePatches();
210   Если (SelectedFixturePatches.IsEmpty())
212     Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
213     Если (!FixturePatches.IsEmpty())
215       Вызывает FixturePatchSharedData->SelectFixturePatch(FixturePatches[0])
219   Объявляет — TArray<UObject*> SelectedObjects;
220   Вызывает Algo::TransformIf(SelectedFixturePatches, SelectedObjects, [](const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch) { return WeakFixturePatch.IsValid(); }, [](const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch) { return WeakFixturePatch.Get(); })
230   Вызывает FixturePatchDetailsView->SetObjects(SelectedObjects)
```

<a id="sym-867432"></a>

## SDMXFixturePatchEditor::RefreshFixturePatchDetailsView::__anona33206d90102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 222 · function

```
SDMXFixturePatchEditor::RefreshFixturePatchDetailsView::__anona33206d90102(const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — []
223 Возвращает WeakFixturePatch.IsValid()
```

<a id="sym-867433"></a>

## SDMXFixturePatchEditor::RefreshFixturePatchDetailsView::__anona33206d90202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.cpp, строка 226 · function

```
SDMXFixturePatchEditor::RefreshFixturePatchDetailsView::__anona33206d90202(const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — []
227 Возвращает WeakFixturePatch.Get()
```

<a id="sym-867434"></a>

## SDMXFixturePatchEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 24 · function

```
SDMXFixturePatchEditor::SLATE_BEGIN_ARGS(SDMXFixturePatchEditor)
```

AST · строки 24–26

```
25 Инициализирует — : _DMXEditor(nullptr)
26 Пустое тело функции.
```

<a id="sym-867435"></a>

## SDMXFixturePatchEditor::~SDMXFixturePatchEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 34 · prototype

```
SDMXFixturePatchEditor::~SDMXFixturePatchEditor()
```

[Разбор связанной реализации](symbols-0868.md#sym-867418)

Комментарий исходника

```
Destructor
```

<a id="sym-867436"></a>

## SDMXFixturePatchEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 37 · prototype

```
void SDMXFixturePatchEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0868.md#sym-867419)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-867437"></a>

## SDMXFixturePatchEditor::SupportsKeyboardFocus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 41 · function

```
bool SDMXFixturePatchEditor::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-867438"></a>

## SDMXFixturePatchEditor::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 42 · prototype

```
FReply SDMXFixturePatchEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867420)

<a id="sym-867439"></a>

## SDMXFixturePatchEditor::RequestRenameOnNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 46 · prototype

```
void SDMXFixturePatchEditor::RequestRenameOnNewEntity(const UDMXEntity * InEntity,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0868.md#sym-867421)

Комментарий исходника

```
Begin SDMXEntityEditorTab interface
```

<a id="sym-867440"></a>

## SDMXFixturePatchEditor::SelectEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 47 · prototype

```
void SDMXFixturePatchEditor::SelectEntity(UDMXEntity * InEntity,ESelectInfo::Type InSelectionType=ESelectInfo::Type::Direct)
```

[Разбор связанной реализации](symbols-0868.md#sym-867422)

<a id="sym-867441"></a>

## SDMXFixturePatchEditor::SelectEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 48 · prototype

```
void SDMXFixturePatchEditor::SelectEntities(const TArray<UDMXEntity * > & InEntities,ESelectInfo::Type SelectionType=ESelectInfo::Type::Direct)
```

[Разбор связанной реализации](symbols-0868.md#sym-867423)

<a id="sym-867442"></a>

## SDMXFixturePatchEditor::GetSelectedEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 49 · prototype

```
TArray<UDMXEntity * > SDMXFixturePatchEditor::GetSelectedEntities() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867424)

<a id="sym-867443"></a>

## SDMXFixturePatchEditor::GenerateFixturePatchDetailsView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 54 · prototype

```
TSharedRef<IDetailsView> SDMXFixturePatchEditor::GenerateFixturePatchDetailsView() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867425)

Комментарий исходника

```
Generates a Detail View for the edited Fixture Patch
```

<a id="sym-867444"></a>

## SDMXFixturePatchEditor::SelectUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 57 · prototype

```
void SDMXFixturePatchEditor::SelectUniverse(int32 UniverseID)
```

[Разбор связанной реализации](symbols-0868.md#sym-867426)

Комментарий исходника

```
Selects the patch
```

<a id="sym-867445"></a>

## SDMXFixturePatchEditor::OnFixturePatchesSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 60 · prototype

```
void SDMXFixturePatchEditor::OnFixturePatchesSelected()
```

[Разбор связанной реализации](symbols-0868.md#sym-867427)

Комментарий исходника

```
Called whewn Fixture Patches were selected in Fixture Patch Shared Data
```

<a id="sym-867446"></a>

## SDMXFixturePatchEditor::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 63 · prototype

```
void SDMXFixturePatchEditor::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

[Разбор связанной реализации](symbols-0868.md#sym-867428)

Комментарий исходника

```
Called when a Fixture Type changed
```

<a id="sym-867447"></a>

## SDMXFixturePatchEditor::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 66 · prototype

```
void SDMXFixturePatchEditor::OnFixturePatchChanged(const UDMXEntityFixturePatch * ChangedFixturePatch)
```

[Разбор связанной реализации](symbols-0868.md#sym-867429)

Комментарий исходника

```
Called when a Fixture Patch changed
```

<a id="sym-867448"></a>

## SDMXFixturePatchEditor::RequestRefreshFixturePatchDetailsView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 69 · prototype

```
void SDMXFixturePatchEditor::RequestRefreshFixturePatchDetailsView()
```

[Разбор связанной реализации](symbols-0868.md#sym-867430)

Комментарий исходника

```
Refreshes the Fixture Patch Details View on the next tick
```

<a id="sym-867449"></a>

## SDMXFixturePatchEditor::RefreshFixturePatchDetailsView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchEditor.h, строка 72 · prototype

```
void SDMXFixturePatchEditor::RefreshFixturePatchDetailsView()
```

[Разбор связанной реализации](symbols-0868.md#sym-867431)

Комментарий исходника

```
Refreshes the Fixture Patch Details View
```

<a id="sym-867450"></a>

## SDMXFixturePatchFragmentColor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 25 · function

```
SDMXFixturePatchFragmentColor::SLATE_BEGIN_ARGS(SDMXFixturePatchFragmentColor)
```

AST · строки 25–28

```
26 Инициализирует — : _bIsTopmost(false) , _bIsConflicting(false)
28 Пустое тело функции.
```

<a id="sym-867451"></a>

## SDMXFixturePatchFragmentColor::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 29 · function

```
SDMXFixturePatchFragmentColor::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 29–55

```
42 Записывает в FixturePatchNode значение InFixturePatchNode
44 Записывает в bIsTopmost значение InArgs._bIsTopmost
45 Записывает в bIsConflicting значение InArgs._bIsConflicting
46 Записывает в IsNodeHovered значение InArgs._IsNodeHovered
48 Записывает в ConflictBrush значение FDMXEditorStyle::Get().GetBrush("FixturePatchFragment.ConflictBackground")
49 Записывает в SelectedBrush значение FDMXEditorStyle::Get().GetBrush("DMXEditor.WhiteBrush")
51 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-867452"></a>

## SDMXFixturePatchFragmentColor::SetContent

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 58 · function

```
void SDMXFixturePatchFragmentColor::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 58–64

```
60 Операция — ChildSlot [ InContent ]
```

<a id="sym-867453"></a>

## SDMXFixturePatchFragmentColor::OnPaint

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 68 · function

```
int32 SDMXFixturePatchFragmentColor::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 68–127

```
70 Если (!bIsTopmost)
72   Возвращает LayerId + 1
75 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FixturePatchNode->GetFixturePatch().Get();
76 Если (!FixturePatch)
78   Возвращает LayerId + 1
81 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
82 Если (bIsConflicting)
84   Объявляет — const FLinearColor BackgroundColor = ConflictBrush->GetTint(InWidgetStyle);
86   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), ConflictBrush, ESlateDrawEffect::None, BackgroundColor)
94 Иначе
94   Если (FixturePatchNode->IsSelected())
96     Объявляет — const FLinearColor BackgroundColor = FixturePatch->EditorColor.CopyWithNewOpacity(.5f);
98     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), SelectedBrush, ESlateDrawEffect::None, BackgroundColor)
106   Иначе
108     Объявляет — const float InvertedLuminanceClamped = FMath::Clamp(FMath::Abs(1.f - FixturePatch->EditorColor.GetLuminance()), .5f, .8f);
109     Объявляет — const float Opacity = IsNodeHovered.Get() ? InvertedLuminanceClamped : InvertedLuminanceClamped / 2.f;
111     Объявляет — TArray<FSlateGradientStop> GradientStops;
112     Вызывает GradientStops.Add(FSlateGradientStop(FVector2D::ZeroVector, FixturePatch->EditorColor.CopyWithNewOpacity(Opacity)))
113     Вызывает GradientStops.Add(FSlateGradientStop(AllottedGeometry.GetLocalSize(), FixturePatch->EditorColor.CopyWithNewOpacity(Opacity / 4.f)))
114     Вызывает GradientStops.Add(FSlateGradientStop(AllottedGeometry.GetLocalSize(), FLinearColor::Transparent))
116     Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), GradientStops, EOrientation::Orient_Horizontal, ESlateDrawEffect::None | ESlateDrawEffect::NoGamma )
126 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-867454"></a>

## SDMXFixturePatchFragmentText::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 155 · function

```
SDMXFixturePatchFragmentText::SLATE_BEGIN_ARGS(SDMXFixturePatchFragmentText)
```

AST · строки 155–156

```
156 Пустое тело функции.
```

<a id="sym-867455"></a>

## SDMXFixturePatchFragmentText::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 158 · function

```
SDMXFixturePatchFragmentText::SLATE_END_ARGS()
```

Границы Ctags · строки 158–210

```
163 Записывает в FixturePatchNode значение InFixturePatchNode
164 Записывает в FixturePatchNodeGroup значение InFixturePatchNodeGroup
166 Вызывает InitializeNodeGroupText()
168 Операция — ChildSlot .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(2.f) [ SNew(SBorder) .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(FMargin(2.f, 2.f, 0.f, 2.f)) .BorderImage(FDMXEditorStyle::Get().GetBrush("DMXEditor.RoundedPropertyBorder")) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBoundsAlways) .Visibility(EVisibility::Visible) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDMXFixturePatchFragmentText::GetNameText) .TextStyle(FAppStyle::Get(), "SmallText") .ColorAndOpacity(FLinearColor::White) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoWidth() .Padding(FMargin(10.f, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .Text_Lambda([this]() { return NodeGroupText; }) .TextStyle(FAppStyle::Get(), "SmallText") .ColorAndOpacity(FLinearColor(.5f, .5f, .5f)) ] ] ]
```

<a id="sym-867456"></a>

## SDMXFixturePatchFragmentText::SLATE_END_ARGS::__anon7e4ed1c60102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 202 · function

```
SDMXFixturePatchFragmentText::SLATE_END_ARGS::__anon7e4ed1c60102()
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [this]
203 Возвращает NodeGroupText
```

<a id="sym-867457"></a>

## SDMXFixturePatchFragmentText::GetNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 214 · function

```
FText SDMXFixturePatchFragmentText::GetNameText() const
```

AST · строки 214–240

```
216 Если (UDMXEntityFixturePatch* FixturePatch = FixturePatchNode->GetFixturePatch().Get())
218   Объявляет — const UDMXEditorSettings* DMXEditorSettings = GetDefault<UDMXEditorSettings>();
220   Объявляет — const EDMXFixturePatcherNameDisplayMode NameDisplayMode = DMXEditorSettings->FixturePatcherSettings.FixturePatchNameDisplayMode;
221   Если (NameDisplayMode == EDMXFixturePatcherNameDisplayMode::FixtureIDAndFixturePatchName)
223     Возвращает FText::FromString(FString::Printf(TEXT("%s - %s"), *FixturePatchNode->GetFixtureID(), *FixturePatch->GetDisplayName()))
225   Иначе
225     Если (NameDisplayMode == EDMXFixturePatcherNameDisplayMode::FixtureID)
227       Возвращает FText::FromString(FixturePatchNode->GetFixtureID())
229     Иначе
229       Если (NameDisplayMode == EDMXFixturePatcherNameDisplayMode::FixturePatchName)
231         Возвращает FText::FromString(FixturePatch->GetDisplayName())
233       Иначе
235         Вызывает checkf(0, TEXT("Unhandled Fixture Patch Name Display Mode"))
239 Возвращает FText::GetEmpty()
```

<a id="sym-867458"></a>

## SDMXFixturePatchFragmentText::InitializeNodeGroupText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 243 · function

```
void SDMXFixturePatchFragmentText::InitializeNodeGroupText()
```

AST · строки 243–249

```
245 Записывает в NodeGroupText значение FixturePatchNodeGroup.Num() > 1 ? FText::Format(LOCTEXT("NodeGroupText", "(and {0} more)"), FixturePatchNodeGroup.Num() - 1) : FText::GetEmpty()
```

<a id="sym-867459"></a>

## SDMXFixturePatchFragment::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 262 · function

```
void SDMXFixturePatchFragment::Construct(const FArguments & InArgs,const TSharedPtr<FDMXFixturePatchNode> & InFixturePatchNode,const TArray<TSharedPtr<FDMXFixturePatchNode>> & InFixturePatchNodeGroup)
```

AST · строки 262–354

```
264 Вызывает check(InFixturePatchNode.IsValid())
265 Вызывает check(InFixturePatchNodeGroup.Contains(InFixturePatchNode))
266 Вызывает check(InArgs._StartingChannel != -1)
267 Вызывает check(InArgs._Column != -1)
268 Вызывает check(InArgs._Row != -1)
269 Вызывает check(InArgs._ColumnSpan != -1)
271 Записывает в FixturePatchNode значение InFixturePatchNode
272 Записывает в FixturePatchNodeGroup значение InFixturePatchNodeGroup
273 Записывает в StartingChannel значение InArgs._StartingChannel
274 Записывает в Column значение InArgs._Column
275 Записывает в Row значение InArgs._Row
276 Записывает в ColumnSpan значение InArgs._ColumnSpan
278 Записывает в bIsHead значение InArgs._bIsHead
279 Записывает в bIsTail значение InArgs._bIsTail
280 Записывает в bIsConflicting значение InArgs._bIsConflicting
282 Вызывает SetVisibility(EVisibility::HitTestInvisible)
284 Вызывает InitializeIsTopmost()
285 Вызывает InitializeBorderPadding()
287 Операция — ChildSlot [ SAssignNew(ContentOverlay, SOverlay) + SOverlay::Slot() [ SNew(SDMXFixturePatchFragmentColor, FixturePatchNode) .bIsTopmost(bIsTopmost) .bIsConflicting(bIsConflicting) .IsNodeHovered_Lambda([this]() { return FixturePatchNode->IsHovered(); }) ] + SOverlay::Slot() [ SNew(SBox) .Padding(BorderPadding) [ SNew(SBorder) .Padding(0.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(GetBorderBrush()) .BorderBackgroundColor(this, &SDMXFixturePatchFragment::GetBorderColor) ] ] + SOverlay::Slot() [ SAssignNew(ChannelsHorizontalBox, SHorizontalBox) ] ]
322 Если (bIsTopmost)
325   Если (bIsHead)
327     Операция — ContentOverlay->AddSlot(3) [ SNew(SBox) .MaxDesiredHeight(1.0f) // Prevents from resizing the widget to text size .MaxDesiredWidth(1.0f) // Prevents from resizing the widget to text size .Padding(BorderPadding) [ SNew(SDMXFixturePatchFragmentText, FixturePatchNode, FixturePatchNodeGroup) ] ]
340   Цикл — for (int32 Channel = StartingChannel; Channel < StartingChannel + ColumnSpan; Channel++)
342     Операция — ChannelsHorizontalBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SDMXChannelConnector, DMXEditorPtr) .ChannelID(Channel) .UniverseID(FixturePatchNode->GetUniverseID()) .ChannelIDTextColor(this, &SDMXFixturePatchFragment::GetChannelIDTextColor) .ValueTextColor(this, &SDMXFixturePatchFragment::GetValueTextColor) ]
```

<a id="sym-867460"></a>

## SDMXFixturePatchFragment::Construct::__anon7e4ed1c60202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 297 · function

```
SDMXFixturePatchFragment::Construct::__anon7e4ed1c60202()
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [this]
298 Возвращает FixturePatchNode->IsHovered()
```

<a id="sym-867461"></a>

## SDMXFixturePatchFragment::SetChannelVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 356 · function

```
void SDMXFixturePatchFragment::SetChannelVisibility(EVisibility NewVisibility)
```

Передаёт управление ChannelsHorizontalBox->SetVisibility с аргументами NewVisibility. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает ChannelsHorizontalBox->SetVisibility(NewVisibility)
```

<a id="sym-867462"></a>

## SDMXFixturePatchFragment::InitializeBorderPadding

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 361 · function

```
void SDMXFixturePatchFragment::InitializeBorderPadding()
```

AST · строки 361–384

```
363 Если (bIsHead && FixturePatchNodeGroup.Num() > 1)
366   Вызывает FixturePatchNodeGroup.StableSort([](const TSharedPtr<FDMXFixturePatchNode>& NodeA, const TSharedPtr<FDMXFixturePatchNode>& NodeB) { return NodeA->GetZOrder() < NodeB->GetZOrder(); })
372   Объявляет — const int32 IndexOfThis = FixturePatchNodeGroup.IndexOfByKey(FixturePatchNode);
374   Объявляет — constexpr int32 OffsetPerIndex = 3;
375   Объявляет — const int32 ClampedIndexOfThis = FMath::Min(IndexOfThis, 5);
376   Объявляет — const int32 OffsetLeft = ClampedIndexOfThis * OffsetPerIndex;
378   Записывает в BorderPadding значение FMargin(OffsetLeft, 0.f, 0.f, 0.f)
380 Иначе
382   Записывает в BorderPadding значение FMargin(0.f)
```

<a id="sym-867463"></a>

## SDMXFixturePatchFragment::InitializeBorderPadding::__anon7e4ed1c60302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 367 · function

```
SDMXFixturePatchFragment::InitializeBorderPadding::__anon7e4ed1c60302(const TSharedPtr<FDMXFixturePatchNode>& NodeA, const TSharedPtr<FDMXFixturePatchNode>& NodeB)
```

Лямбда AST · строки 367–370

```
366 Захват лямбды — []
368 Возвращает NodeA->GetZOrder() < NodeB->GetZOrder()
```

<a id="sym-867464"></a>

## SDMXFixturePatchFragment::InitializeIsTopmost

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 386 · function

```
void SDMXFixturePatchFragment::InitializeIsTopmost()
```

AST · строки 386–400

```
388 Если (!ensureMsgf(FixturePatchNodeGroup.Num() > 0, TEXT("Unexpected empty node group for Fixture Patch Fragment Widget.")))
390   Завершает вызов без значения
393 Записывает в bIsTopmost значение !FixturePatchNodeGroup.ContainsByPredicate([this](const TSharedPtr<FDMXFixturePatchNode>& OtherNode) { const bool bOtherHasHigherZOrder = OtherNode->GetZOrder() > FixturePatchNode->GetZOrder(); const bool bOtherNodeIntersects = OtherNode->GetStartingChannel() + OtherNode->GetChannelSpan() > StartingChannel; return bOtherHasHigherZOrder && bOtherNodeIntersects; })
```

<a id="sym-867465"></a>

## SDMXFixturePatchFragment::InitializeIsTopmost::__anon7e4ed1c60402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 394 · function

```
SDMXFixturePatchFragment::InitializeIsTopmost::__anon7e4ed1c60402(const TSharedPtr<FDMXFixturePatchNode>& OtherNode)
```

Лямбда AST · строки 394–399

```
393 Захват лямбды — [this]
395 Объявляет — const bool bOtherHasHigherZOrder = OtherNode->GetZOrder() > FixturePatchNode->GetZOrder();
396 Объявляет — const bool bOtherNodeIntersects = OtherNode->GetStartingChannel() + OtherNode->GetChannelSpan() > StartingChannel;
398 Возвращает bOtherHasHigherZOrder && bOtherNodeIntersects
```

<a id="sym-867466"></a>

## SDMXFixturePatchFragment::GetBorderBrush

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 402 · function

```
const FSlateBrush * SDMXFixturePatchFragment::GetBorderBrush() const
```

AST · строки 402–420

```
404 Если (bIsHead && bIsTail)
406   Возвращает FDMXEditorStyle::Get().GetBrush("FixturePatcher.FragmentBorder.Normal")
408 Иначе
408   Если (bIsHead)
410     Возвращает FDMXEditorStyle::Get().GetBrush("FixturePatcher.FragmentBorder.L")
412   Иначе
412     Если (bIsTail)
414       Возвращает FDMXEditorStyle::Get().GetBrush("FixturePatcher.FragmentBorder.R")
416     Иначе
418       Возвращает FDMXEditorStyle::Get().GetBrush("FixturePatcher.FragmentBorder.TB")
```

<a id="sym-867467"></a>

## SDMXFixturePatchFragment::GetBorderColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 422 · function

```
FSlateColor SDMXFixturePatchFragment::GetBorderColor() const
```

AST · строки 422–438

```
425 Если (FixturePatchNode->IsSelected())
427   Возвращает FLinearColor::White
429 Иначе
429   Если (UDMXEntityFixturePatch* Patch = FixturePatchNode->GetFixturePatch().Get())
431     Объявляет — const FLinearColor WhiteAdjustedColor = (Patch->EditorColor * 2.f + FLinearColor::White) / 3.f;
432     Возвращает WhiteAdjustedColor.CopyWithNewOpacity(0.8f)
434   Иначе
436     Возвращает FLinearColor(1.f, 0.f, 1.f)
```

<a id="sym-867468"></a>

## SDMXFixturePatchFragment::GetChannelIDTextColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 440 · function

```
FSlateColor SDMXFixturePatchFragment::GetChannelIDTextColor() const
```

AST · строки 440–454

```
442 Если (bIsConflicting)
444   Возвращает FLinearColor::Black
446 Иначе
446   Если (FixturePatchNode->IsHovered() || FixturePatchNode->IsSelected())
448     Возвращает FLinearColor::White
450   Иначе
452     Возвращает FLinearColor(.8f, .8f, .8f, 1.f)
```

<a id="sym-867469"></a>

## SDMXFixturePatchFragment::GetValueTextColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.cpp, строка 456 · function

```
FSlateColor SDMXFixturePatchFragment::GetValueTextColor() const
```

AST · строки 456–470

```
458 Если (bIsConflicting)
460   Возвращает FLinearColor::Black
462 Иначе
462   Если (FixturePatchNode->IsHovered() || FixturePatchNode->IsSelected())
464     Возвращает FLinearColor::White
466   Иначе
468     Возвращает FLinearColor(.6f, .6f, .6f, 1.f)
```

<a id="sym-867470"></a>

## SDMXFixturePatchFragment::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 18 · prototype

```
SDMXFixturePatchFragment::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnMouseEventWithReply,uint32,const FPointerEvent &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnMouseEventWithReply,uint32,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-867471"></a>

## SDMXFixturePatchFragment::DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 20 · prototype

```
SDMXFixturePatchFragment::DECLARE_DELEGATE_TwoParams(FOnDragEvent,uint32,const FDragDropEvent &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDragEvent,uint32,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-867472"></a>

## SDMXFixturePatchFragment::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 22 · prototype

```
SDMXFixturePatchFragment::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnDragEventWithReply,uint32,const FDragDropEvent &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDragEventWithReply,uint32,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-867473"></a>

## SDMXFixturePatchFragment::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 25 · function

```
SDMXFixturePatchFragment::SLATE_BEGIN_ARGS(SDMXFixturePatchFragment)
```

AST · строки 25–32

```
26 Инициализирует — : _bIsHead(true) , _bIsTail(true) , _bIsConflicting(false) , _Column(-1) , _Row(-1) , _ColumnSpan(1)
32 Пустое тело функции.
```

<a id="sym-867474"></a>

## SDMXFixturePatchFragment::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 34 · prototype

```
SDMXFixturePatchFragment::SLATE_ARGUMENT(bool,bIsHead)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
If true displays as head of a patch
```

<a id="sym-867475"></a>

## SDMXFixturePatchFragment::SetConflicting

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 60 · function

```
void SDMXFixturePatchFragment::SetConflicting(bool bConflicting)
```

Выполняет присваивание bIsConflicting из bConflicting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в bIsConflicting значение bConflicting
```

<a id="sym-867476"></a>

## SDMXFixturePatchFragment::SetChannelVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 63 · prototype

```
void SDMXFixturePatchFragment::SetChannelVisibility(EVisibility NewVisibility)
```

[Разбор связанной реализации](symbols-0868.md#sym-867461)

Комментарий исходника

```
Sets the visibility of the channels of the fragment
```

<a id="sym-867477"></a>

## SDMXFixturePatchFragment::GetFixturePatchNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 66 · function

```
const TSharedPtr<FDMXFixturePatchNode> & SDMXFixturePatchFragment::GetFixturePatchNode() const
```

Границы Ctags · строки 66–66

```
66 Возвращает FixturePatchNode
```

<a id="sym-867478"></a>

## SDMXFixturePatchFragment::InitializeBorderPadding

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 82 · prototype

```
void SDMXFixturePatchFragment::InitializeBorderPadding()
```

[Разбор связанной реализации](symbols-0868.md#sym-867462)

Комментарий исходника

```
Updates the Padding of the outermost Border
```

<a id="sym-867479"></a>

## SDMXFixturePatchFragment::InitializeIsTopmost

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 85 · prototype

```
void SDMXFixturePatchFragment::InitializeIsTopmost()
```

[Разбор связанной реализации](symbols-0868.md#sym-867464)

Комментарий исходника

```
Updates the bTopmost member from the ZOrder of the node
```

<a id="sym-867480"></a>

## SDMXFixturePatchFragment::GetBorderBrush

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 88 · prototype

```
const FSlateBrush * SDMXFixturePatchFragment::GetBorderBrush() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867466)

Комментарий исходника

```
Returns the brush for the border around the widget
```

<a id="sym-867481"></a>

## SDMXFixturePatchFragment::GetBorderColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 91 · prototype

```
FSlateColor SDMXFixturePatchFragment::GetBorderColor() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867467)

Комментарий исходника

```
Returns the border color of the border around the widget
```

<a id="sym-867482"></a>

## SDMXFixturePatchFragment::GetChannelIDTextColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 94 · prototype

```
FSlateColor SDMXFixturePatchFragment::GetChannelIDTextColor() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867468)

Комментарий исходника

```
Returns the color of the channel ID texts
```

<a id="sym-867483"></a>

## SDMXFixturePatchFragment::GetValueTextColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchFragment.h, строка 97 · prototype

```
FSlateColor SDMXFixturePatchFragment::GetValueTextColor() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867469)

Комментарий исходника

```
Returns the color of the Value texts
```

<a id="sym-867484"></a>

## UE::DMX::SDMXFixturePatchList::Private::ClipboardCopyFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 45 · function

```
void UE::DMX::SDMXFixturePatchList::Private::ClipboardCopyFixturePatches(const TArray<UDMXEntityFixturePatch * > & FixturePatches)
```

AST · строки 45–83

```
48 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
50 Объявляет — const FExportObjectInnerContext Context;
51 Объявляет — FStringOutputDevice Archive;
54 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatches)
56   Если (!FixturePatch)
58     Переходит к следующей итерации — continue;
62   Вызывает UExporter::ExportToOutputDevice(&Context, FixturePatch, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, GetTransientPackage())
66 Объявляет — FString ExportedText = Archive;
69 Объявляет — TArray<FString> ExportedTextLines;
70 Объявляет — constexpr bool bCullEmpty = false;
71 Вызывает ExportedText.ParseIntoArrayLines(ExportedTextLines, bCullEmpty)
72 Объявляет — FString ExportedTextWithoutOnFixturePatchReceivedBinding;
73 Перебор — for (const FString& String : ExportedTextLines)
75   Если (String.Contains(TEXT("OnFixturePatchReceivedDMX")))
77     Переходит к следующей итерации — continue;
79   Вызывает ExportedTextWithoutOnFixturePatchReceivedBinding.Append(String + LINE_TERMINATOR)
82 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedTextWithoutOnFixturePatchReceivedBinding)
```

<a id="sym-867485"></a>

## UE::DMX::SDMXFixturePatchList::Private::DuplicatePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 86 · function

```
UDMXEntityFixturePatch * UE::DMX::SDMXFixturePatchList::Private::DuplicatePatch(UDMXLibrary * DMXLibrary,UDMXEntityFixturePatch * FixturePatchToDuplicate)
```

AST · строки 86–125

```
88 Если (!DMXLibrary || !FixturePatchToDuplicate)
90   Возвращает nullptr
95 Вызывает DMXLibrary->PreEditChange(UDMXLibrary::StaticClass()->FindPropertyByName(UDMXLibrary::GetEntitiesPropertyName()))
96 Объявляет — UDMXEntityFixtureType* FixtureTypeOfPatchToDuplicate = FixturePatchToDuplicate->GetFixtureType();
97 Если (FixtureTypeOfPatchToDuplicate && FixtureTypeOfPatchToDuplicate->GetParentLibrary() != DMXLibrary)
99   Объявляет — FDMXEntityFixtureTypeConstructionParams FixtureTypeConstructionParams;
100   Записывает в FixtureTypeConstructionParams.DMXCategory значение FixtureTypeOfPatchToDuplicate->DMXCategory
101   Записывает в FixtureTypeConstructionParams.Modes значение FixtureTypeOfPatchToDuplicate->Modes
102   Записывает в FixtureTypeConstructionParams.ParentDMXLibrary значение DMXLibrary
104   Объявляет — constexpr bool bMarkLibraryDirty = false;
105   Вызывает UDMXEntityFixtureType::CreateFixtureTypeInLibrary(FixtureTypeConstructionParams, FixtureTypeOfPatchToDuplicate->Name, bMarkLibraryDirty)
109 Объявляет — FDMXEntityFixturePatchConstructionParams ConstructionParams;
110 Записывает в ConstructionParams.FixtureTypeRef значение FixturePatchToDuplicate->GetFixtureType()
111 Записывает в ConstructionParams.ActiveMode значение FixturePatchToDuplicate->GetActiveModeIndex()
112 Записывает в ConstructionParams.UniverseID значение FixturePatchToDuplicate->GetUniverseID()
113 Записывает в ConstructionParams.StartingAddress значение FixturePatchToDuplicate->GetStartingChannel()
114 Записывает в ConstructionParams.DefaultTransform значение FixturePatchToDuplicate->GetDefaultTransform()
116 Объявляет — constexpr bool bMarkLibraryDirty = false;
117 Объявляет — UDMXEntityFixturePatch* NewFixturePatch = UDMXEntityFixturePatch::CreateFixturePatchInLibrary(ConstructionParams, FixturePatchToDuplicate->Name, bMarkLibraryDirty);
120 Записывает в NewFixturePatch->EditorColor значение FixturePatchToDuplicate->EditorColor
122 Вызывает DMXLibrary->PostEditChange()
124 Возвращает NewFixturePatch
```

<a id="sym-867486"></a>

## UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::FDMXFixturePatchObjectTextFactory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 132 · function

```
UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::FDMXFixturePatchObjectTextFactory(UDMXLibrary * InDMXLibrary)
```

AST · строки 132–135

```
133 Инициализирует — : FCustomizableTextObjectFactory(GWarn) , WeakDMXLibrary(InDMXLibrary)
135 Пустое тело функции.
```

<a id="sym-867487"></a>

## UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::CanCreate

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 138 · function

```
bool UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::CanCreate(const FString & InTextBuffer,UDMXLibrary * InDMXLibrary)
```

AST · строки 138–144

```
140 Объявляет — TSharedRef<FDMXFixturePatchObjectTextFactory> Factory = MakeShared<FDMXFixturePatchObjectTextFactory>(InDMXLibrary);
143 Возвращает Factory->CanCreateObjectsFromText(InTextBuffer)
```

<a id="sym-867488"></a>

## UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::Create

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 150 · function

```
bool UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::Create(const FString & InTextBuffer,UDMXLibrary * InDMXLibrary,TArray<UDMXEntityFixturePatch * > & OutNewFixturePatches)
```

AST · строки 150–173

```
152 Если (!InDMXLibrary)
154   Возвращает false
157 Вызывает OutNewFixturePatches.Reset()
159 Объявляет — const TSharedRef<FDMXFixturePatchObjectTextFactory> Factory = MakeShared < FDMXFixturePatchObjectTextFactory>(InDMXLibrary);
162 Если (Factory->CanCreateObjectsFromText(InTextBuffer))
164   Записывает в Factory->WeakDMXLibrary значение InDMXLibrary
166   Объявляет — EObjectFlags ObjectFlags = RF_Transactional;
167   Вызывает Factory->ProcessBuffer(InDMXLibrary, ObjectFlags, InTextBuffer)
169   Записывает в OutNewFixturePatches значение Factory->NewFixturePatches
172 Возвращает true
```

<a id="sym-867489"></a>

## UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::CanCreateClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 177 · function

```
bool UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 177–180

```
179 Возвращает ObjectClass->IsChildOf(UDMXEntityFixturePatch::StaticClass())
```

<a id="sym-867490"></a>

## UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::ProcessConstructedObject

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 182 · function

```
void UE::DMX::SDMXFixturePatchList::Private::FDMXFixturePatchObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 182–212

```
184 Объявляет — UDMXLibrary* DMXLibrary = WeakDMXLibrary.Get();
185 Объявляет — UDMXEntityFixturePatch* NewFixturePatch = Cast<UDMXEntityFixturePatch>(NewObject);
186 Если (DMXLibrary && NewFixturePatch)
188   Объявляет — const FScopedTransaction Transaction(TransactionText);
190   Объявляет — const bool bIsDuplicating = Algo::FindBy(DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>(), NewFixturePatch->GetMVRFixtureUUID(), &UDMXEntityFixturePatch::GetMVRFixtureUUID) != nullptr;
191   Если (bIsDuplicating)
194     Объявляет — using namespace UE::DMX::SDMXFixturePatchList::Private;
195     Объявляет — UDMXEntityFixturePatch* DuplicatedFixturePatch = DuplicatePatch(DMXLibrary, NewFixturePatch);
196     Вызывает NewFixturePatches.Add(DuplicatedFixturePatch)
199     Вызывает UDMXEntityFixturePatch::RemoveFixturePatchFromLibrary(NewFixturePatch)
201   Иначе
204     Вызывает NewFixturePatch->Rename(*MakeUniqueObjectName(DMXLibrary, NewFixturePatch->GetClass()).ToString(), DMXLibrary, REN_DoNotDirty | REN_DontCreateRedirectors)
205     Вызывает NewFixturePatch->SetName(FDMXRuntimeUtils::FindUniqueEntityName(DMXLibrary, NewFixturePatch->GetClass(), NewFixturePatch->GetDisplayName()))
206     Вызывает NewFixturePatch->SetParentLibrary(DMXLibrary)
207     Вызывает NewFixturePatch->RefreshID()
209     Вызывает NewFixturePatches.Add(NewFixturePatch)
```

<a id="sym-867491"></a>

## FDMXFixturePatchListStatusTextGenerator::FDMXFixturePatchListStatusTextGenerator

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 232 · function

```
FDMXFixturePatchListStatusTextGenerator::FDMXFixturePatchListStatusTextGenerator(const TArray<TSharedPtr<FDMXFixturePatchListItem>> & InItems)
```

AST · строки 232–234

```
233 Инициализирует — : Items(InItems)
234 Пустое тело функции.
```

<a id="sym-867492"></a>

## FDMXFixturePatchListStatusTextGenerator::GenerateWarningTexts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 237 · function

```
TMap<TSharedPtr<FDMXFixturePatchListItem>,FText> FDMXFixturePatchListStatusTextGenerator::GenerateWarningTexts() const
```

AST · строки 237–257

```
239 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> AccumulatedConflicts;
241 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> FixtureTypeIssues = GetFixtureTypeIssues();
242 Вызывает AppendConflictTexts(FixtureTypeIssues, AccumulatedConflicts)
244 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> FixtureIDIssues = GetFixtureIDIssues();
245 Вызывает AppendConflictTexts(FixtureIDIssues, AccumulatedConflicts)
247 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> FixtureIDConflicts = GetFixtureIDConflicts();
248 Вызывает AppendConflictTexts(FixtureIDConflicts, AccumulatedConflicts)
250 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> ChannelExcessConflicts = GetChannelExcessConflicts();
251 Вызывает AppendConflictTexts(ChannelExcessConflicts, AccumulatedConflicts)
253 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> ChannelOverlapConflicts = GetChannelOverlapConflicts();
254 Вызывает AppendConflictTexts(ChannelOverlapConflicts, AccumulatedConflicts)
256 Возвращает AccumulatedConflicts
```

<a id="sym-867493"></a>

## FDMXFixturePatchListStatusTextGenerator::AppendConflictTexts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 260 · function

```
void FDMXFixturePatchListStatusTextGenerator::AppendConflictTexts(const TMap<TSharedPtr<FDMXFixturePatchListItem>,FText> & InItemToConflictTextMap,TMap<TSharedPtr<FDMXFixturePatchListItem>,FText> & InOutConflictTexts) const
```

AST · строки 260–275

```
262 Перебор — for (const TTuple<TSharedPtr<FDMXFixturePatchListItem>, FText>& ItemToConflictTextPair : InItemToConflictTextMap)
264   Если (InOutConflictTexts.Contains(ItemToConflictTextPair.Key))
266     Объявляет — const FText LineTerminator = FText::FromString(LINE_TERMINATOR);
267     Объявляет — const FText AccumulatedErrorText = FText::Format(FText::FromString(TEXT("{0}{1}{2}{3}")), InOutConflictTexts[ItemToConflictTextPair.Key], LineTerminator, LineTerminator, ItemToConflictTextPair.Value);
268     Записывает в InOutConflictTexts[ItemToConflictTextPair.Key] значение AccumulatedErrorText
270   Иначе
272     Вызывает InOutConflictTexts.Add(ItemToConflictTextPair)
```

<a id="sym-867494"></a>

## FDMXFixturePatchListStatusTextGenerator::FItemPatch::FItemPatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 280 · function

```
FDMXFixturePatchListStatusTextGenerator::FItemPatch::FItemPatch(const TSharedPtr<FDMXFixturePatchListItem> & InItem)
```

AST · строки 280–285

```
281 Инициализирует — : Item(InItem)
283 Записывает в Universe значение Item->GetUniverse()
284 Записывает в AddressRange значение TRange<int32>(Item->GetAddress(), Item->GetAddress() + Item->GetNumChannels())
```

<a id="sym-867495"></a>

## FDMXFixturePatchListStatusTextGenerator::FItemPatch::GetConfictsWithOther

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 288 · function

```
FText FDMXFixturePatchListStatusTextGenerator::FItemPatch::GetConfictsWithOther(const FItemPatch & Other) const
```

AST · строки 288–342

```
291 Если (Other.Item == Item)
293   Возвращает FText::GetEmpty()
297 Если (Item->GetFixturePatch() == Other.Item->GetFixturePatch())
299   Возвращает FText::GetEmpty()
303 Если (Other.Universe != Universe)
305   Возвращает FText::GetEmpty()
309 Если (!AddressRange.Overlaps(Other.AddressRange))
311   Возвращает FText::GetEmpty()
315 Если (AddressRange.GetLowerBound() == Other.AddressRange.GetLowerBound() && Item->GetFixtureType() == Other.Item->GetFixtureType() && Item->GetModeIndex() == Other.Item->GetModeIndex())
319   Возвращает FText::GetEmpty()
322 Объявляет — const FText FixtureIDText = MakeBeautifulItemText(Item);
323 Объявляет — const FText OtherFixtureIDText = MakeBeautifulItemText(Other.Item);
324 Если (AddressRange.GetLowerBound() == Other.AddressRange.GetLowerBound() && Item->GetFixtureType() == Other.Item->GetFixtureType())
328   Вызывает check(Item->GetModeIndex() != Other.Item->GetModeIndex())
329   Возвращает FText::Format(LOCTEXT("ModeConflict", "Uses same Address and Fixture Type as Fixture {1}, but Modes differ."), FixtureIDText, OtherFixtureIDText)
331 Иначе
331   Если (AddressRange.GetLowerBound() == Other.AddressRange.GetLowerBound())
334     Вызывает check(Item->GetFixtureType() != Other.Item->GetFixtureType())
335     Возвращает FText::Format(LOCTEXT("FixtureTypeConflict", "Uses same Address as Fixture {1}, but Fixture Types differ."), FixtureIDText, OtherFixtureIDText)
337   Иначе
340     Возвращает FText::Format(LOCTEXT("AddressConflict", "Overlaps Addresses with Fixture {1}"), FixtureIDText, OtherFixtureIDText)
```

<a id="sym-867496"></a>

## FDMXFixturePatchListStatusTextGenerator::FItemPatch::GetItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 344 · function

```
const TSharedPtr<FDMXFixturePatchListItem> & FDMXFixturePatchListStatusTextGenerator::FItemPatch::GetItem() const
```

Границы Ctags · строки 344–344

```
344 Возвращает Item
```

<a id="sym-867497"></a>

## FDMXFixturePatchListStatusTextGenerator::GetFixtureTypeIssues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 354 · function

```
TMap<TSharedPtr<FDMXFixturePatchListItem>,FText> FDMXFixturePatchListStatusTextGenerator::GetFixtureTypeIssues() const
```

AST · строки 354–379

```
356 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> ItemToIssueMap;
357 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : Items)
359   Если (!Item->GetFixtureType())
361     Объявляет — const FText IssueText = LOCTEXT("NoFixtureTypeIssue", "No Fixture Type selected.");
362     Вызывает ItemToIssueMap.Add(Item, IssueText)
364   Иначе
364     Если (Item->GetFixtureType()->Modes.IsEmpty())
366       Объявляет — const FText IssueText = LOCTEXT("NoModesIssue", "Fixture Type has no Modes defined.");
367       Вызывает ItemToIssueMap.Add(Item, IssueText)
369     Иначе
369       Если (Item->GetFixturePatch()->GetActiveMode() && !Item->GetFixturePatch()->GetActiveMode()->bFixtureMatrixEnabled && Item->GetFixturePatch()->GetActiveMode()->Functions.IsEmpty())
373         Объявляет — const FText IssueText = LOCTEXT("ActiveModeHasNoFunctionsIssue", "Mode does not define any Functions.");
374         Вызывает ItemToIssueMap.Add(Item, IssueText)
378 Возвращает ItemToIssueMap
```

<a id="sym-867498"></a>

## FDMXFixturePatchListStatusTextGenerator::GetChannelExcessConflicts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 382 · function

```
TMap<TSharedPtr<FDMXFixturePatchListItem>,FText> FDMXFixturePatchListStatusTextGenerator::GetChannelExcessConflicts() const
```

AST · строки 382–407

```
384 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> ItemToConflictMap;
385 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : Items)
387   Объявляет — const int32 EndingAddress = Item->GetAddress() + Item->GetNumChannels() - 1;
388   Если (Item->GetAddress() < 1 && EndingAddress > DMX_MAX_ADDRESS)
391     Объявляет — const FText ConflictText = FText::Format(LOCTEXT("ChannelExceedsMinAndMaxChannelConflict", "Exceeds available DMX Address range. Staring Address is {0} but min Address is 1. Ending Address is {1} but max Address is 512."), Item->GetAddress(), EndingAddress);
392     Вызывает ItemToConflictMap.Add(Item, ConflictText)
394   Иначе
394     Если (Item->GetAddress() < 1)
396       Объявляет — const FText ConflictText = FText::Format(LOCTEXT("ChannelExceedsMinChannelNumberConflict", "Exceeds available DMX Address range. Staring Address is {0} but min Address is 1."), Item->GetAddress());
397       Вызывает ItemToConflictMap.Add(Item, ConflictText)
399     Иначе
399       Если (EndingAddress > DMX_MAX_ADDRESS)
401         Объявляет — const FText ConflictText = FText::Format(LOCTEXT("ChannelExeedsMaxChannelNumberConflict", "Exceeds available DMX Address range. Ending Address is {0} but max Address is 512."), EndingAddress);
402         Вызывает ItemToConflictMap.Add(Item, ConflictText)
406 Возвращает ItemToConflictMap
```

<a id="sym-867499"></a>

## FDMXFixturePatchListStatusTextGenerator::GetChannelOverlapConflicts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 410 · function

```
TMap<TSharedPtr<FDMXFixturePatchListItem>,FText> FDMXFixturePatchListStatusTextGenerator::GetChannelOverlapConflicts() const
```

AST · строки 410–442

```
412 Объявляет — TArray<FItemPatch> ItemPatches;
413 Вызывает ItemPatches.Reserve(Items.Num())
414 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : Items)
416   Объявляет — FItemPatch ItemPatch(Item);
417   Вызывает ItemPatches.Add(ItemPatch)
420 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> ItemToConflictMap;
421 Перебор — for (const FItemPatch& ItemPatch : ItemPatches)
423   Перебор — for (const FItemPatch& Other : ItemPatches)
425     Объявляет — const FText ConflictWithOtherText = ItemPatch.GetConfictsWithOther(Other);
426     Если (!ConflictWithOtherText.IsEmpty())
428       Если (ItemToConflictMap.Contains(ItemPatch.GetItem()))
430         Объявляет — FText AppendConflictText = FText::Format(FText::FromString(TEXT("{0}{1}{2}")), ItemToConflictMap[ItemPatch.GetItem()], FText::FromString(FString(LINE_TERMINATOR)), ConflictWithOtherText);
431         Записывает в ItemToConflictMap[ItemPatch.GetItem()] значение AppendConflictText
433       Иначе
435         Вызывает ItemToConflictMap.Add(ItemPatch.GetItem(), ConflictWithOtherText)
441 Возвращает ItemToConflictMap
```

<a id="sym-867500"></a>

## FDMXFixturePatchListStatusTextGenerator::GetFixtureIDIssues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 445 · function

```
TMap<TSharedPtr<FDMXFixturePatchListItem>,FText> FDMXFixturePatchListStatusTextGenerator::GetFixtureIDIssues() const
```

AST · строки 445–457

```
447 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> Result;
448 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : Items)
450   Объявляет — int32 FixtureIDNumerical;
451   Если (!LexTryParseString(FixtureIDNumerical, *Item->GetFixtureID()))
453     Вызывает Result.Add(Item, LOCTEXT("FixtureIDNotNumericalIssueText", "FID has to be a number."))
456 Возвращает Result
```

<a id="sym-867501"></a>

## FDMXFixturePatchListStatusTextGenerator::GetFixtureIDConflicts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 460 · function

```
TMap<TSharedPtr<FDMXFixturePatchListItem>,FText> FDMXFixturePatchListStatusTextGenerator::GetFixtureIDConflicts() const
```

AST · строки 460–497

```
462 Объявляет — TMap<FString, TArray<TSharedPtr<FDMXFixturePatchListItem>>> FixtureIDMap;
463 Вызывает FixtureIDMap.Reserve(Items.Num())
464 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : Items)
466   Вызывает FixtureIDMap.FindOrAdd(Item->GetFixtureID()).Add(Item)
468 Объявляет — TArray<TArray<TSharedPtr<FDMXFixturePatchListItem>>> FixtureIDConflicts;
469 Вызывает FixtureIDMap.GenerateValueArray(FixtureIDConflicts)
470 Вызывает FixtureIDConflicts.RemoveAll([](const TArray<TSharedPtr<FDMXFixturePatchListItem>>& ConflictingItems) { return ConflictingItems.Num() < 2; })
475 Объявляет — TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> ItemToConflictMap;
476 Перебор — for (TArray<TSharedPtr<FDMXFixturePatchListItem>>& ConflictingItems : FixtureIDConflicts)
478   Вызывает ConflictingItems.Sort([](const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB) { return ItemA->GetFixtureID() < ItemB->GetFixtureID(); })
483   Вызывает check(ConflictingItems.Num() > 0)
484   Объявляет — FText ConflictText = FText::Format(LOCTEXT("BaseFixtureIDConflictText", "Ambiguous FIDs in {0}"), MakeBeautifulItemText(ConflictingItems[0]));
485   Цикл — for (int32 ConflictingItemIndex = 1; ConflictingItemIndex < ConflictingItems.Num(); ConflictingItemIndex++)
487     Записывает в ConflictText значение FText::Format(LOCTEXT("AppendFixtureIDConflictText", "{0}, {1}"), ConflictText, MakeBeautifulItemText(ConflictingItems[ConflictingItemIndex]))
490   Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : ConflictingItems)
492     Вызывает ItemToConflictMap.Add(Item, ConflictText)
496 Возвращает ItemToConflictMap
```

<a id="sym-867502"></a>

## FDMXFixturePatchListStatusTextGenerator::GetFixtureIDConflicts::__anonde11620e0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 471 · function

```
FDMXFixturePatchListStatusTextGenerator::GetFixtureIDConflicts::__anonde11620e0102(const TArray<TSharedPtr<FDMXFixturePatchListItem>>& ConflictingItems)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — []
472 Возвращает ConflictingItems.Num() < 2
```

<a id="sym-867503"></a>

## FDMXFixturePatchListStatusTextGenerator::GetFixtureIDConflicts::__anonde11620e0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 479 · function

```
FDMXFixturePatchListStatusTextGenerator::GetFixtureIDConflicts::__anonde11620e0202(const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — []
480 Возвращает ItemA->GetFixtureID() < ItemB->GetFixtureID()
```

<a id="sym-867504"></a>

## FDMXFixturePatchListStatusTextGenerator::MakeBeautifulItemText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 499 · function

```
FText FDMXFixturePatchListStatusTextGenerator::MakeBeautifulItemText(const TSharedPtr<FDMXFixturePatchListItem> & Item)
```

AST · строки 499–505

```
501 Объявляет — const FString AddressesString = FString::FromInt(Item->GetUniverse()) + TEXT(".") + FString::FromInt(Item->GetAddress());
502 Объявляет — const FString ItemNameString = TEXT("'") + Item->GetFixturePatchName() + TEXT("'");
503 Объявляет — const FString BeautifulItemString = ItemNameString + TEXT(" (") + AddressesString + TEXT(")");
503 Операция — ;
504 Возвращает FText::FromString(BeautifulItemString)
```

<a id="sym-867505"></a>

## SDMXFixturePatchList::SDMXFixturePatchList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 519 · function

```
SDMXFixturePatchList::SDMXFixturePatchList()
```

AST · строки 519–522

```
520 Инициализирует — : SortMode(EColumnSortMode::Ascending) , SortedByColumnID(FDMXFixturePatchListCollumnID::FixtureID)
522 Пустое тело функции.
```

<a id="sym-867506"></a>

## SDMXFixturePatchList::~SDMXFixturePatchList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 524 · function

```
SDMXFixturePatchList::~SDMXFixturePatchList()
```

AST · строки 524–551

```
526 Если (HeaderRow.IsValid())
528   Объявляет — UDMXEditorSettings* EditorSettings = GetMutableDefault<UDMXEditorSettings>();
529   Перебор — for (const SHeaderRow::FColumn& Column : HeaderRow->GetColumns())
531     Если (Column.ColumnId == FDMXFixturePatchListCollumnID::FixtureID)
533       Записывает в EditorSettings->MVRFixtureListSettings.FixtureIDColumnWidth значение Column.Width.Get()
535     Если (Column.ColumnId == FDMXFixturePatchListCollumnID::FixtureType)
537       Записывает в EditorSettings->MVRFixtureListSettings.FixtureTypeColumnWidth значение Column.Width.Get()
539     Иначе
539       Если (Column.ColumnId == FDMXFixturePatchListCollumnID::Mode)
541         Записывает в EditorSettings->MVRFixtureListSettings.ModeColumnWidth значение Column.Width.Get()
543       Иначе
543         Если (Column.ColumnId == FDMXFixturePatchListCollumnID::Patch)
545           Записывает в EditorSettings->MVRFixtureListSettings.PatchColumnWidth значение Column.Width.Get()
549   Вызывает EditorSettings->SaveConfig()
```

<a id="sym-867507"></a>

## SDMXFixturePatchList::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 553 · function

```
void SDMXFixturePatchList::PostUndo(bool bSuccess)
```

Передаёт управление RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 553–556

```
555 Вызывает RequestListRefresh()
```

<a id="sym-867508"></a>

## SDMXFixturePatchList::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 558 · function

```
void SDMXFixturePatchList::PostRedo(bool bSuccess)
```

Передаёт управление RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 558–561

```
560 Вызывает RequestListRefresh()
```

<a id="sym-867509"></a>

## SDMXFixturePatchList::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 563 · function

```
void SDMXFixturePatchList::Construct(const FArguments & InArgs,TWeakPtr<FDMXEditor> InDMXEditor)
```

AST · строки 563–610

```
565 Если (!InDMXEditor.IsValid())
567   Завершает вызов без значения
570 Записывает в WeakDMXEditor значение InDMXEditor
571 Записывает в FixturePatchSharedData значение InDMXEditor.Pin()->GetFixturePatchSharedData()
573 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
574 Записывает в SortedByColumnID значение EditorSettings->MVRFixtureListSettings.SortByCollumnID
575 Записывает в SortMode значение static_cast<EColumnSortMode::Type>(EditorSettings->MVRFixtureListSettings.SortPriorityEnumIndex)
578 Вызывает UDMXLibrary::GetOnEntitiesAdded().AddSP(this, &SDMXFixturePatchList::OnEntityAddedOrRemoved)
579 Вызывает UDMXLibrary::GetOnEntitiesRemoved().AddSP(this, &SDMXFixturePatchList::OnEntityAddedOrRemoved)
580 Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddSP(this, &SDMXFixturePatchList::OnFixturePatchChanged)
581 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXFixturePatchList::OnFixtureTypeChanged)
584 Вызывает FixturePatchSharedData->OnFixturePatchSelectionChanged.AddSP(this, &SDMXFixturePatchList::OnFixturePatchSharedDataSelectedFixturePatches)
586 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ SAssignNew(Toolbar, SDMXFixturePatchListToolbar, WeakDMXEditor) .OnSearchChanged(this, &SDMXFixturePatchList::OnSearchChanged) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .FillHeight(1.f) [ SAssignNew(ListContentBorder, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) ] ]
607 Вызывает RefreshList()
609 Вызывает RegisterCommands()
```

<a id="sym-867510"></a>

## SDMXFixturePatchList::RequestListRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 612 · function

```
void SDMXFixturePatchList::RequestListRefresh()
```

AST · строки 612–628

```
614 Если (!RequestListRefreshTimerHandle.IsValid())
617   Объявляет — const bool bAnyItemIsChangingFixturePatch = Algo::AnyOf(ListSource, [](const TSharedPtr<FDMXFixturePatchListItem>& Item) { return Item->IsChangingFixturePatch(); });
621   Если (bAnyItemIsChangingFixturePatch)
623     Завершает вызов без значения
626   Записывает в RequestListRefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXFixturePatchList::RefreshList))
```

<a id="sym-867511"></a>

## SDMXFixturePatchList::RequestListRefresh::__anonde11620e0302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 618 · function

```
SDMXFixturePatchList::RequestListRefresh::__anonde11620e0302(const TSharedPtr<FDMXFixturePatchListItem>& Item)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — []
619 Возвращает Item->IsChangingFixturePatch()
```

<a id="sym-867512"></a>

## SDMXFixturePatchList::EnterFixturePatchNameEditingMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 630 · function

```
void SDMXFixturePatchList::EnterFixturePatchNameEditingMode()
```

AST · строки 630–644

```
632 Объявляет — const TArray<TSharedPtr<FDMXFixturePatchListItem>> SelectedItems = ListView->GetSelectedItems();
633 Если (SelectedItems.Num() == 0)
635   Объявляет — const TSharedPtr<SDMXFixturePatchListRow>* SelectedRowPtr = Rows.FindByPredicate([&SelectedItems](const TSharedPtr<SDMXFixturePatchListRow>& Row) { return Row->GetItem() == SelectedItems[0]; });
639   Если (SelectedRowPtr)
641     Вызывает (*SelectedRowPtr)->EnterFixturePatchNameEditingMode()
```

<a id="sym-867513"></a>

## SDMXFixturePatchList::EnterFixturePatchNameEditingMode::__anonde11620e0402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 636 · function

```
SDMXFixturePatchList::EnterFixturePatchNameEditingMode::__anonde11620e0402(const TSharedPtr<SDMXFixturePatchListRow>& Row)
```

Лямбда AST · строки 636–638

```
635 Захват лямбды — [&SelectedItems]
637 Возвращает Row->GetItem() == SelectedItems[0]
```

<a id="sym-867514"></a>

## SDMXFixturePatchList::ProcessCommandBindings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 646 · function

```
FReply SDMXFixturePatchList::ProcessCommandBindings(const FKeyEvent & InKeyEvent)
```

AST · строки 646–654

```
648 Если (CommandList->ProcessCommandBindings(InKeyEvent))
650   Возвращает FReply::Handled()
653 Возвращает FReply::Unhandled()
```

<a id="sym-867515"></a>

## SDMXFixturePatchList::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 656 · function

```
FReply SDMXFixturePatchList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат ProcessCommandBindings с аргументами InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает ProcessCommandBindings(InKeyEvent)
```

<a id="sym-867516"></a>

## SDMXFixturePatchList::OnSearchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 661 · function

```
void SDMXFixturePatchList::OnSearchChanged()
```

Передаёт управление RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 661–664

```
663 Вызывает RequestListRefresh()
```

<a id="sym-867517"></a>

## SDMXFixturePatchList::RefreshList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 666 · function

```
void SDMXFixturePatchList::RefreshList()
```

AST · строки 666–715

```
668 Вызывает RequestListRefreshTimerHandle.Invalidate()
670 Объявляет — const TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin();
671 Объявляет — UDMXLibrary* DMXLibrary = DMXEditor.IsValid() ? DMXEditor->GetDMXLibrary() : nullptr;
672 Если (!DMXLibrary)
674   Операция — ChildSlot [ SNullWidget::NullWidget ]
679   Завершает вызов без значения
683 Вызывает Rows.Reset()
684 Вызывает ListSource.Reset()
687 Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
688 Вызывает Algo::TransformIf(FixturePatches, ListSource, [](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch != nullptr; }, [&DMXEditor](UDMXEntityFixturePatch* FixturePatch) { return MakeShared<FDMXFixturePatchListItem>(DMXEditor.ToSharedRef(), FixturePatch); })
697 Вызывает SortListSource(EColumnSortPriority::Max, SortedByColumnID, SortMode)
700 Записывает в ListSource значение Toolbar->FilterItems(ListSource)
703 Вызывает GenereateStatusText()
705 Вызывает ListContentBorder->SetContent( SAssignNew(ListView, SDMXFixturePatchListType) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("TreeView")) .HeaderRow(GenerateHeaderRow()) .ListItemsSource(&ListSource) .OnGenerateRow(this, &SDMXFixturePatchList::OnGenerateRow) .OnSelectionChanged(this, &SDMXFixturePatchList::OnSelectionChanged) .OnContextMenuOpening(this, &SDMXFixturePatchList::OnContextMenuOpening))
714 Вызывает AdoptSelectionFromFixturePatchSharedData()
```

<a id="sym-867518"></a>

## SDMXFixturePatchList::RefreshList::__anonde11620e0502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 690 · function

```
SDMXFixturePatchList::RefreshList::__anonde11620e0502(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 690–692

```
689 Захват лямбды — []
691 Возвращает FixturePatch != nullptr
```

<a id="sym-867519"></a>

## SDMXFixturePatchList::RefreshList::__anonde11620e0602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 694 · function

```
SDMXFixturePatchList::RefreshList::__anonde11620e0602(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 694–696

```
693 Захват лямбды — [&DMXEditor]
695 Возвращает MakeShared<FDMXFixturePatchListItem>(DMXEditor.ToSharedRef(), FixturePatch)
```

<a id="sym-867520"></a>

## SDMXFixturePatchList::GenereateStatusText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 717 · function

```
void SDMXFixturePatchList::GenereateStatusText()
```

AST · строки 717–732

```
719 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : ListSource)
721   Записывает в Item->WarningStatusText значение FText::GetEmpty()
722   Записывает в Item->ErrorStatusText значение FText::GetEmpty()
725 Объявляет — FDMXFixturePatchListStatusTextGenerator StatusTextGenerator(ListSource);
727 Объявляет — const TMap<TSharedPtr<FDMXFixturePatchListItem>, FText> WarningTextMap = StatusTextGenerator.GenerateWarningTexts();
728 Перебор — for (const TTuple<TSharedPtr<FDMXFixturePatchListItem>, FText>& ItemToWarningTextPair : WarningTextMap)
730   Записывает в ItemToWarningTextPair.Key->WarningStatusText значение ItemToWarningTextPair.Value
```

<a id="sym-867521"></a>

## SDMXFixturePatchList::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 734 · function

```
TSharedRef<ITableRow> SDMXFixturePatchList::OnGenerateRow(TSharedPtr<FDMXFixturePatchListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 734–748

```
736 Объявляет — const TSharedRef<SDMXFixturePatchListRow> NewRow = SNew(SDMXFixturePatchListRow, OwnerTable, InItem.ToSharedRef()) .OnRowRequestsListRefresh(this, &SDMXFixturePatchList::RequestListRefresh) .OnRowRequestsStatusRefresh(this, &SDMXFixturePatchList::GenereateStatusText) .IsSelected_Lambda([this, InItem]() { return ListView->IsItemSelected(InItem); });
745 Вызывает Rows.Add(NewRow)
747 Возвращает NewRow
```

<a id="sym-867522"></a>

## SDMXFixturePatchList::OnGenerateRow::__anonde11620e0702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 741 · function

```
SDMXFixturePatchList::OnGenerateRow::__anonde11620e0702()
```

Лямбда AST · строки 741–743

```
740 Захват лямбды — [this, InItem]
742 Возвращает ListView->IsItemSelected(InItem)
```

<a id="sym-867523"></a>

## SDMXFixturePatchList::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 750 · function

```
void SDMXFixturePatchList::OnSelectionChanged(TSharedPtr<FDMXFixturePatchListItem> InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 750–780

```
752 Если (SelectInfo == ESelectInfo::Direct)
754   Завершает вызов без значения
757 Записывает в LastSelectedItem значение InItem
759 Объявляет — const TArray<TSharedPtr<FDMXFixturePatchListItem>> SelectedItems = ListView->GetSelectedItems();
760 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> FixturePatchesToSelect;
761 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : SelectedItems)
763   Если (UDMXEntityFixturePatch* FixturePatch = Item->GetFixturePatch())
765     Вызывает FixturePatchesToSelect.AddUnique(FixturePatch)
769 Вызывает FixturePatchSharedData->SelectFixturePatches(FixturePatchesToSelect)
771 Если (FixturePatchesToSelect.Num() > 0)
773   Объявляет — const int32 SelectedUniverse = FixturePatchSharedData->GetSelectedUniverse();
774   Объявляет — const int32 UniverseOfFirstItem = FixturePatchesToSelect[0]->GetUniverseID();
775   Если (SelectedUniverse != UniverseOfFirstItem)
777     Вызывает FixturePatchSharedData->SelectUniverse(UniverseOfFirstItem)
```

<a id="sym-867524"></a>

## SDMXFixturePatchList::OnEntityAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 782 · function

```
void SDMXFixturePatchList::OnEntityAddedOrRemoved(UDMXLibrary * DMXLibrary,TArray<UDMXEntity * > Entities)
```

Передаёт управление RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 782–785

```
784 Вызывает RequestListRefresh()
```

<a id="sym-867525"></a>

## SDMXFixturePatchList::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 787 · function

```
void SDMXFixturePatchList::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 787–795

```
790 Объявляет — const UDMXLibrary* DMXLibrary = WeakDMXEditor.IsValid() ? WeakDMXEditor.Pin()->GetDMXLibrary() : nullptr;
791 Если (FixturePatch && FixturePatch->GetParentLibrary() == DMXLibrary)
793   Вызывает RequestListRefresh()
```

<a id="sym-867526"></a>

## SDMXFixturePatchList::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 797 · function

```
void SDMXFixturePatchList::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

AST · строки 797–805

```
800 Объявляет — const UDMXLibrary* DMXLibrary = WeakDMXEditor.IsValid() ? WeakDMXEditor.Pin()->GetDMXLibrary() : nullptr;
801 Если (FixtureType && FixtureType->GetParentLibrary() == DMXLibrary)
803   Вызывает RequestListRefresh()
```

<a id="sym-867527"></a>

## SDMXFixturePatchList::OnFixturePatchSharedDataSelectedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 807 · function

```
void SDMXFixturePatchList::OnFixturePatchSharedDataSelectedFixturePatches()
```

AST · строки 807–833

```
809 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> SelectedFixturePatches = FixturePatchSharedData->GetSelectedFixturePatches();
810 Вызывает SelectedFixturePatches.RemoveAll([](TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) { return !FixturePatch.IsValid(); })
815 Объявляет — TArray<TSharedPtr<FDMXFixturePatchListItem>> NewSelection;
816 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : ListSource)
818   Если (SelectedFixturePatches.Contains(Item->GetFixturePatch()))
820     Вызывает NewSelection.Add(Item)
824 Если (NewSelection.Num() > 0)
826   Вызывает ListView->ClearSelection()
827   Вызывает ListView->SetItemSelection(NewSelection, true, ESelectInfo::OnMouseClick)
829 Иначе
831   Вызывает ListView->ClearSelection()
```

<a id="sym-867528"></a>

## SDMXFixturePatchList::OnFixturePatchSharedDataSelectedFixturePatches::__anonde11620e0802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 811 · function

```
SDMXFixturePatchList::OnFixturePatchSharedDataSelectedFixturePatches::__anonde11620e0802(TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch)
```

Лямбда AST · строки 811–813

```
810 Захват лямбды — []
812 Возвращает !FixturePatch.IsValid()
```

<a id="sym-867529"></a>

## SDMXFixturePatchList::AdoptSelectionFromFixturePatchSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 835 · function

```
void SDMXFixturePatchList::AdoptSelectionFromFixturePatchSharedData()
```

AST · строки 835–866

```
837 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> SelectedFixturePatches = FixturePatchSharedData->GetSelectedFixturePatches();
839 Объявляет — TArray<TSharedPtr<FDMXFixturePatchListItem>> NewSelection;
840 Перебор — for (const TWeakObjectPtr<UDMXEntityFixturePatch> SelectedFixturePatch : SelectedFixturePatches)
842   Объявляет — const TSharedPtr<FDMXFixturePatchListItem>* SelectedItemPtr = ListSource.FindByPredicate([SelectedFixturePatch](const TSharedPtr<FDMXFixturePatchListItem>& Item) { return SelectedFixturePatch.IsValid() && Item->GetFixturePatch() == SelectedFixturePatch; });
847   Если (SelectedItemPtr)
849     Вызывает NewSelection.Add(*SelectedItemPtr)
853 Если (NewSelection.Num() > 0)
855   Вызывает ListView->ClearSelection()
857   Объявляет — constexpr bool bSelected = true;
858   Вызывает ListView->SetItemSelection(NewSelection, bSelected, ESelectInfo::OnMouseClick)
859   Вызывает ListView->RequestScrollIntoView(NewSelection[0])
861 Иначе
861   Если (ListView->GetSelectedItems().IsEmpty() && !ListSource.IsEmpty())
864     Вызывает ListView->SetSelection(ListSource[0], ESelectInfo::OnMouseClick)
```

<a id="sym-867530"></a>

## SDMXFixturePatchList::AdoptSelectionFromFixturePatchSharedData::__anonde11620e0902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 843 · function

```
SDMXFixturePatchList::AdoptSelectionFromFixturePatchSharedData::__anonde11620e0902(const TSharedPtr<FDMXFixturePatchListItem>& Item)
```

Лямбда AST · строки 843–845

```
842 Захват лямбды — [SelectedFixturePatch]
844 Возвращает SelectedFixturePatch.IsValid() && Item->GetFixturePatch() == SelectedFixturePatch
```

<a id="sym-867531"></a>

## SDMXFixturePatchList::AutoAssignFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 868 · function

```
void SDMXFixturePatchList::AutoAssignFixturePatches(UE::DMXEditor::AutoAssign::EAutoAssignMode Mode)
```

AST · строки 868–907

```
870 Если (!WeakDMXEditor.IsValid())
872   Завершает вызов без значения
875 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesToAutoAssign;
876 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> SelectedFixturePatches = FixturePatchSharedData->GetSelectedFixturePatches();
877 Перебор — for (TWeakObjectPtr<UDMXEntityFixturePatch> WeakFixturePatch : SelectedFixturePatches)
879   Если (UDMXEntityFixturePatch* FixturePatch = WeakFixturePatch.Get())
881     Вызывает FixturePatch->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(UDMXEntityFixturePatch::GetUniverseIDPropertyNameChecked()))
882     Вызывает FixturePatch->PreEditChange(UDMXEntityFixturePatch::StaticClass()->FindPropertyByName(UDMXEntityFixturePatch::GetStartingChannelPropertyNameChecked()))
883     Вызывает FixturePatchesToAutoAssign.Add(FixturePatch)
887 Если (FixturePatchesToAutoAssign.IsEmpty())
889   Завершает вызов без значения
892 Объявляет — using namespace UE::DMXEditor::AutoAssign;
894 Объявляет — const int32 DesiredUniverse = 1;
895 Объявляет — const int32 DesiredChannel = 1;
896 Вызывает FAutoAssignUtility::AutoAssign(Mode, WeakDMXEditor.Pin().ToSharedRef(), FixturePatchesToAutoAssign, DesiredUniverse, DesiredChannel)
897 Вызывает FixturePatchSharedData->SelectUniverse(FixturePatchesToAutoAssign[0]->GetUniverseID())
899 Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatchesToAutoAssign)
902   Вызывает FixturePatch->PostEditChange()
903   Вызывает FixturePatch->PostEditChange()
906 Вызывает RequestListRefresh()
```

<a id="sym-867532"></a>

## SDMXFixturePatchList::DoesDMXLibraryHaveReachableUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 909 · function

```
bool SDMXFixturePatchList::DoesDMXLibraryHaveReachableUniverses() const
```

AST · строки 909–917

```
911 Объявляет — UDMXLibrary* DMXLibrary = WeakDMXEditor.IsValid() ? WeakDMXEditor.Pin()->GetDMXLibrary() : nullptr;
912 Если (DMXLibrary)
914   Возвращает !DMXLibrary->GetInputPorts().IsEmpty() && !DMXLibrary->GetOutputPorts().IsEmpty()
916 Возвращает false
```

<a id="sym-867533"></a>

## SDMXFixturePatchList::SetKeyboardFocus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 919 · function

```
void SDMXFixturePatchList::SetKeyboardFocus()
```

AST · строки 919–922

```
921 Вызывает FSlateApplication::Get().SetKeyboardFocus(AsShared())
```

<a id="sym-867534"></a>

## SDMXFixturePatchList::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 924 · function

```
TSharedRef<SHeaderRow> SDMXFixturePatchList::GenerateHeaderRow()
```

AST · строки 924–997

```
926 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
928 Объявляет — const float StatusColumnWidth = FMath::Max(FAppStyle::GetBrush("Icons.Warning")->GetImageSize().X + 6.f, FAppStyle::GetBrush("Icons.Error")->GetImageSize().X + 6.f);
929 Объявляет — const float PatchColumnWidth = EditorSettings->MVRFixtureListSettings.PatchColumnWidth > .02f ? EditorSettings->MVRFixtureListSettings.PatchColumnWidth : .1f;
930 Объявляет — const float EditorColorColumnWidth = StatusColumnWidth;
931 Объявляет — const float FixtureIDColumnWidth = EditorSettings->MVRFixtureListSettings.FixtureIDColumnWidth > .01f ? EditorSettings->MVRFixtureListSettings.FixtureIDColumnWidth : .1f;
932 Объявляет — const float FixtureTypeColumnWidth = EditorSettings->MVRFixtureListSettings.FixtureTypeColumnWidth > .02f ? EditorSettings->MVRFixtureListSettings.FixtureTypeColumnWidth : .1f;
933 Объявляет — const float ModeColumnWidth = EditorSettings->MVRFixtureListSettings.ModeColumnWidth > .02f ? EditorSettings->MVRFixtureListSettings.ModeColumnWidth : .1f;
935 Записывает в HeaderRow значение SNew(SHeaderRow)
937 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixturePatchListCollumnID::EditorColor) .DefaultLabel(FText()) .FixedWidth(EditorColorColumnWidth) )
944 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixturePatchListCollumnID::FixturePatchName) .SortMode(this, &SDMXFixturePatchList::GetColumnSortMode, FDMXFixturePatchListCollumnID::FixturePatchName) .OnSort(this, &SDMXFixturePatchList::SortList) .DefaultLabel(LOCTEXT("FixturePatchNameColumnLabel", "Fixture Patch")) .FillWidth(PatchColumnWidth) )
953 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixturePatchListCollumnID::Status) .DefaultLabel(FText()) .FixedWidth(StatusColumnWidth) )
960 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixturePatchListCollumnID::FixtureID) .SortMode(this, &SDMXFixturePatchList::GetColumnSortMode, FDMXFixturePatchListCollumnID::FixtureID) .OnSort(this, &SDMXFixturePatchList::SortList) .DefaultLabel(LOCTEXT("FixtureIDColumnLabel", "FID")) .FillWidth(FixtureIDColumnWidth) )
969 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixturePatchListCollumnID::FixtureType) .SortMode(this, &SDMXFixturePatchList::GetColumnSortMode, FDMXFixturePatchListCollumnID::FixtureType) .OnSort(this, &SDMXFixturePatchList::SortList) .DefaultLabel(LOCTEXT("FixtureTypeColumnLabel", "FixtureType")) .FillWidth(FixtureTypeColumnWidth) )
978 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixturePatchListCollumnID::Mode) .SortMode(this, &SDMXFixturePatchList::GetColumnSortMode, FDMXFixturePatchListCollumnID::Mode) .OnSort(this, &SDMXFixturePatchList::SortList) .DefaultLabel(LOCTEXT("ModeColumnLabel", "Mode")) .FillWidth(ModeColumnWidth) )
987 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixturePatchListCollumnID::Patch) .SortMode(this, &SDMXFixturePatchList::GetColumnSortMode, FDMXFixturePatchListCollumnID::Patch) .OnSort(this, &SDMXFixturePatchList::SortList) .DefaultLabel(LOCTEXT("PatchColumnLabel", "Patch")) .FillWidth(0.1f) )
996 Возвращает HeaderRow.ToSharedRef()
```

<a id="sym-867535"></a>

## SDMXFixturePatchList::GetColumnSortMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 999 · function

```
EColumnSortMode::Type SDMXFixturePatchList::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 999–1002

```
1001 Возвращает SortMode
```

<a id="sym-867536"></a>

## SDMXFixturePatchList::SortListSource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1004 · function

```
void SDMXFixturePatchList::SortListSource(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1004–1084

```
1006 Записывает в SortedByColumnID значение ColumnId
1007 Записывает в SortMode значение InSortMode
1009 Объявляет — const bool bAscending = InSortMode == EColumnSortMode::Ascending ? true : false;
1010 Если (ColumnId == FDMXFixturePatchListCollumnID::FixturePatchName)
1012   Вызывает Algo::StableSort(ListSource, [bAscending](const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB) { const FString FixturePatchNameA = ItemA->GetFixturePatchName(); const FString FixturePatchNameB = ItemB->GetFixturePatchName(); const bool bIsGreater = FixturePatchNameA >= FixturePatchNameB; return bAscending ? !bIsGreater : bIsGreater; })
1021 Иначе
1021   Если (ColumnId == FDMXFixturePatchListCollumnID::FixtureID)
1023     Вызывает Algo::StableSort(ListSource, [bAscending](const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB) { bool bIsGreater = [ItemA, ItemB]() { const FString FixtureIDStringA = ItemA->GetFixtureID(); const FString FixtureIDStringB = ItemB->GetFixtureID(); int32 FixtureIDA = 0; int32 FixtureIDB = 0; const bool bCanParseA = LexTryParseString(FixtureIDA, *FixtureIDStringA); const bool bCanParseB = LexTryParseString(FixtureIDB, *FixtureIDStringB); const bool bIsNumeric = bCanParseA && bCanParseB; if (bIsNumeric) { return FixtureIDA >= FixtureIDB; } else { return FixtureIDStringA >= FixtureIDStringB; } }(); return bAscending ? !bIsGreater : bIsGreater; })
1050   Иначе
1050     Если (ColumnId == FDMXFixturePatchListCollumnID::FixtureType)
1052       Вызывает Algo::StableSort(ListSource, [bAscending](const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB) { const FString FixtureTypeA = ItemA->GetFixtureType()->Name; const FString FixtureTypeB = ItemB->GetFixtureType()->Name; const bool bIsGreater = FixtureTypeA >= FixtureTypeB; return bAscending ? !bIsGreater : bIsGreater; })
1061     Иначе
1061       Если (ColumnId == FDMXFixturePatchListCollumnID::Mode)
1063         Вызывает Algo::StableSort(ListSource, [bAscending](const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB) { const bool bIsGreater = ItemA->GetModeIndex() >= ItemB->GetModeIndex(); return bAscending ? !bIsGreater : bIsGreater; })
1069       Иначе
1069         Если (ColumnId == FDMXFixturePatchListCollumnID::Patch)
1071           Вызывает Algo::StableSort(ListSource, [bAscending](const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB) { const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch(); const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch(); const bool bIsUniverseIDGreater = ItemA->GetUniverse() > ItemB->GetUniverse(); const bool bIsSameUniverse = ItemA->GetUniverse() == ItemB->GetUniverse(); const bool bAreAddressesGreater = ItemA->GetAddress() > ItemB->GetAddress(); const bool bIsGreater = bIsUniverseIDGreater || (bIsSameUniverse && bAreAddressesGreater); return bAscending ? !bIsGreater : bIsGreater; })
```

<a id="sym-867537"></a>

## SDMXFixturePatchList::SortListSource::__anonde11620e0a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1013 · function

```
SDMXFixturePatchList::SortListSource::__anonde11620e0a02(const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 1013–1019

```
1012 Захват лямбды — [bAscending]
1014 Объявляет — const FString FixturePatchNameA = ItemA->GetFixturePatchName();
1015 Объявляет — const FString FixturePatchNameB = ItemB->GetFixturePatchName();
1017 Объявляет — const bool bIsGreater = FixturePatchNameA >= FixturePatchNameB;
1018 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867538"></a>

## SDMXFixturePatchList::SortListSource::__anonde11620e0b02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1024 · function

```
SDMXFixturePatchList::SortListSource::__anonde11620e0b02(const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 1024–1048

```
1023 Захват лямбды — [bAscending]
1025 Объявляет — bool bIsGreater = [ItemA, ItemB]() { const FString FixtureIDStringA = ItemA->GetFixtureID(); const FString FixtureIDStringB = ItemB->GetFixtureID(); int32 FixtureIDA = 0; int32 FixtureIDB = 0; const bool bCanParseA = LexTryParseString(FixtureIDA, *FixtureIDStringA); const bool bCanParseB = LexTryParseString(FixtureIDB, *FixtureIDStringB); const bool bIsNumeric = bCanParseA && bCanParseB; if (bIsNumeric) { return FixtureIDA >= FixtureIDB; } else { return FixtureIDStringA >= FixtureIDStringB; } }();
1047 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867539"></a>

## SDMXFixturePatchList::SortListSource::__anonde11620e0b02::__anonde11620e0c02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1026 · function

```
SDMXFixturePatchList::SortListSource::__anonde11620e0b02::__anonde11620e0c02()
```

Лямбда AST · строки 1026–1045

```
1025 Захват лямбды — [ItemA, ItemB]
1027 Объявляет — const FString FixtureIDStringA = ItemA->GetFixtureID();
1028 Объявляет — const FString FixtureIDStringB = ItemB->GetFixtureID();
1030 Объявляет — int32 FixtureIDA = 0;
1031 Объявляет — int32 FixtureIDB = 0;
1033 Объявляет — const bool bCanParseA = LexTryParseString(FixtureIDA, *FixtureIDStringA);
1034 Объявляет — const bool bCanParseB = LexTryParseString(FixtureIDB, *FixtureIDStringB);
1036 Объявляет — const bool bIsNumeric = bCanParseA && bCanParseB;
1037 Если (bIsNumeric)
1039   Возвращает FixtureIDA >= FixtureIDB
1041 Иначе
1043   Возвращает FixtureIDStringA >= FixtureIDStringB
```

<a id="sym-867540"></a>

## SDMXFixturePatchList::SortListSource::__anonde11620e0d02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1053 · function

```
SDMXFixturePatchList::SortListSource::__anonde11620e0d02(const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 1053–1059

```
1052 Захват лямбды — [bAscending]
1054 Объявляет — const FString FixtureTypeA = ItemA->GetFixtureType()->Name;
1055 Объявляет — const FString FixtureTypeB = ItemB->GetFixtureType()->Name;
1057 Объявляет — const bool bIsGreater = FixtureTypeA >= FixtureTypeB;
1058 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867541"></a>

## SDMXFixturePatchList::SortListSource::__anonde11620e0e02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1064 · function

```
SDMXFixturePatchList::SortListSource::__anonde11620e0e02(const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 1064–1067

```
1063 Захват лямбды — [bAscending]
1065 Объявляет — const bool bIsGreater = ItemA->GetModeIndex() >= ItemB->GetModeIndex();
1066 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867542"></a>

## SDMXFixturePatchList::SortListSource::__anonde11620e0f02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1072 · function

```
SDMXFixturePatchList::SortListSource::__anonde11620e0f02(const TSharedPtr<FDMXFixturePatchListItem>& ItemA, const TSharedPtr<FDMXFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 1072–1082

```
1071 Захват лямбды — [bAscending]
1073 Объявляет — const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch();
1074 Объявляет — const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch();
1076 Объявляет — const bool bIsUniverseIDGreater = ItemA->GetUniverse() > ItemB->GetUniverse();
1077 Объявляет — const bool bIsSameUniverse = ItemA->GetUniverse() == ItemB->GetUniverse();
1078 Объявляет — const bool bAreAddressesGreater = ItemA->GetAddress() > ItemB->GetAddress();
1080 Объявляет — const bool bIsGreater = bIsUniverseIDGreater || (bIsSameUniverse && bAreAddressesGreater);
1081 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867543"></a>

## SDMXFixturePatchList::SortList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1086 · function

```
void SDMXFixturePatchList::SortList(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 1086–1097

```
1088 Вызывает SortListSource(SortPriority, ColumnId, InSortMode)
1090 Вызывает ListView->RequestListRefresh()
1092 Объявляет — UDMXEditorSettings* EditorSettings = GetMutableDefault<UDMXEditorSettings>();
1093 Записывает в EditorSettings->MVRFixtureListSettings.SortByCollumnID значение SortedByColumnID
1094 Записывает в EditorSettings->MVRFixtureListSettings.SortPriorityEnumIndex значение static_cast<int32>(SortMode)
1096 Вызывает EditorSettings->SaveConfig()
```

<a id="sym-867544"></a>

## SDMXFixturePatchList::OnContextMenuOpening

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1099 · function

```
TSharedPtr<SWidget> SDMXFixturePatchList::OnContextMenuOpening()
```

AST · строки 1099–1121

```
1101 Объявляет — const bool bCloseWindowAfterMenuSelection = true;
1102 Объявляет — FMenuBuilder MenuBuilder(bCloseWindowAfterMenuSelection, CommandList);
1103 Вызывает MenuBuilder.BeginSection("BasicOperationsSection", LOCTEXT("BasicOperationsSection", "Basic Operations"))
1105 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
1106 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1107 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
1108 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
1109 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1111 Вызывает MenuBuilder.EndSection()
1113 Объявляет — using namespace UE::DMXEditor::AutoAssign;
1114 Вызывает MenuBuilder.BeginSection("AutoAssignSection", LOCTEXT("AutoAssignActionsSection", "Auto-Assign"))
1116 Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().AutoAssignSelectedUniverse)
1118 Вызывает MenuBuilder.EndSection()
1120 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-867545"></a>

## SDMXFixturePatchList::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1123 · function

```
void SDMXFixturePatchList::RegisterCommands()
```

AST · строки 1123–1169

```
1125 Если (CommandList.IsValid())
1127   Завершает вызов без значения
1130 Записывает в CommandList значение MakeShared<FUICommandList>()
1131 Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FUIAction( FExecuteAction::CreateSP(this, &SDMXFixturePatchList::OnCutSelectedItems), FCanExecuteAction::CreateSP(this, &SDMXFixturePatchList::CanCutItems) ) )
1137 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FUIAction( FExecuteAction::CreateSP(this, &SDMXFixturePatchList::OnCopySelectedItems), FCanExecuteAction::CreateSP(this, &SDMXFixturePatchList::CanCopyItems) ) )
1143 Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FUIAction( FExecuteAction::CreateSP(this, &SDMXFixturePatchList::OnPasteItems), FCanExecuteAction::CreateSP(this, &SDMXFixturePatchList::CanPasteItems) ) )
1149 Вызывает CommandList->MapAction(FGenericCommands::Get().Duplicate, FUIAction( FExecuteAction::CreateSP(this, &SDMXFixturePatchList::OnDuplicateItems), FCanExecuteAction::CreateSP(this, &SDMXFixturePatchList::CanDuplicateItems) ) )
1155 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FUIAction( FExecuteAction::CreateSP(this, &SDMXFixturePatchList::OnDeleteItems), FCanExecuteAction::CreateSP(this, &SDMXFixturePatchList::CanDeleteItems), EUIActionRepeatMode::RepeatEnabled ) )
1163 Объявляет — using namespace UE::DMXEditor::AutoAssign;
1164 Вызывает CommandList->MapAction ( FDMXEditorCommands::Get().AutoAssignSelectedUniverse, FExecuteAction::CreateSP(this, &SDMXFixturePatchList::AutoAssignFixturePatches, EAutoAssignMode::SelectedUniverse) )
```

<a id="sym-867546"></a>

## SDMXFixturePatchList::CanCutItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1171 · function

```
bool SDMXFixturePatchList::CanCutItems() const
```

AST · строки 1171–1174

```
1173 Возвращает CanCopyItems() && CanDeleteItems() && !GIsTransacting
```

<a id="sym-867547"></a>

## SDMXFixturePatchList::OnCutSelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1176 · function

```
void SDMXFixturePatchList::OnCutSelectedItems()
```

AST · строки 1176–1184

```
1178 Объявляет — const TArray<TSharedPtr<FDMXFixturePatchListItem>> SelectedItems = ListView->GetSelectedItems();
1180 Объявляет — const FScopedTransaction Transaction(SelectedItems.Num() > 1 ? LOCTEXT("CutFixturePatches", "Cut Fixtures") : LOCTEXT("CutFixturePatche", "Cut Fixture"));
1182 Вызывает OnCopySelectedItems()
1183 Вызывает OnDeleteItems()
```

<a id="sym-867548"></a>

## SDMXFixturePatchList::CanCopyItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1186 · function

```
bool SDMXFixturePatchList::CanCopyItems() const
```

AST · строки 1186–1189

```
1188 Возвращает FixturePatchSharedData->GetSelectedFixturePatches().Num() > 0 && !GIsTransacting
```

<a id="sym-867549"></a>

## SDMXFixturePatchList::OnCopySelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1191 · function

```
void SDMXFixturePatchList::OnCopySelectedItems()
```

AST · строки 1191–1202

```
1193 Объявляет — const TArray<TSharedPtr<FDMXFixturePatchListItem>> SelectedItems = ListView->GetSelectedItems();
1194 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesToCopy;
1195 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : SelectedItems)
1197   Вызывает FixturePatchesToCopy.Add(Item->GetFixturePatch())
1200 Объявляет — using namespace UE::DMX::SDMXFixturePatchList::Private;
1201 Вызывает ClipboardCopyFixturePatches(FixturePatchesToCopy)
```

<a id="sym-867550"></a>

## SDMXFixturePatchList::CanPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1204 · function

```
bool SDMXFixturePatchList::CanPasteItems() const
```

AST · строки 1204–1219

```
1206 Объявляет — using namespace UE::DMX::SDMXFixturePatchList::Private;
1208 Объявляет — UDMXLibrary* DMXLibrary = WeakDMXEditor.IsValid() ? WeakDMXEditor.Pin()->GetDMXLibrary() : nullptr;
1209 Если (!DMXLibrary)
1211   Возвращает false
1215 Объявляет — FString TextToImport;
1216 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1218 Возвращает FDMXFixturePatchObjectTextFactory::CanCreate(TextToImport, DMXLibrary) && !GIsTransacting
```

<a id="sym-867551"></a>

## SDMXFixturePatchList::OnPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1221 · function

```
void SDMXFixturePatchList::OnPasteItems()
```

AST · строки 1221–1254

```
1223 Объявляет — using namespace UE::DMX::SDMXFixturePatchList::Private;
1225 Объявляет — const TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin();
1226 Объявляет — UDMXLibrary* DMXLibrary = DMXEditor.IsValid() ? DMXEditor->GetDMXLibrary() : nullptr;
1227 Если (!DMXEditor.IsValid() || !DMXLibrary)
1229   Завершает вызов без значения
1232 Объявляет — const FText TransactionText = LOCTEXT("PasteFixturePatchesTransaction", "Paste Fixture Patches");
1233 Объявляет — const FScopedTransaction PasteTransaction(TransactionText);
1235 Объявляет — FString TextToImport;
1236 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1238 Объявляет — TArray<UDMXEntityFixturePatch*> PastedFixturePatches;
1239 Если (FDMXFixturePatchObjectTextFactory::Create(TextToImport, DMXLibrary, PastedFixturePatches))
1241   Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> WeakPastedFixturePatches;
1242   Перебор — for (UDMXEntityFixturePatch* FixturePatch : PastedFixturePatches)
1244     Вызывает WeakPastedFixturePatches.Add(FixturePatch)
1248   Объявляет — using namespace UE::DMXEditor::AutoAssign;
1249   Объявляет — int32 AssignedToUniverse = FAutoAssignUtility::AutoAssign(EAutoAssignMode::SelectedUniverse, DMXEditor.ToSharedRef(), PastedFixturePatches);
1251   Вызывает FixturePatchSharedData->SelectUniverse(AssignedToUniverse)
1252   Вызывает FixturePatchSharedData->SelectFixturePatches(WeakPastedFixturePatches)
```

<a id="sym-867552"></a>

## SDMXFixturePatchList::CanDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1256 · function

```
bool SDMXFixturePatchList::CanDuplicateItems() const
```

AST · строки 1256–1259

```
1258 Возвращает FixturePatchSharedData->GetSelectedFixturePatches().Num() > 0 && !GIsTransacting
```

<a id="sym-867553"></a>

## SDMXFixturePatchList::OnDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1261 · function

```
void SDMXFixturePatchList::OnDuplicateItems()
```

AST · строки 1261–1314

```
1263 Объявляет — const TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin();
1264 Объявляет — UDMXLibrary* DMXLibrary = DMXEditor.IsValid() ? DMXEditor->GetDMXLibrary() : nullptr;
1265 Если (!DMXEditor.IsValid() || !DMXLibrary)
1267   Завершает вызов без значения
1270 Объявляет — const FText TransactionText = LOCTEXT("DuplicateFixturePatchesTransaction", "Duplicate Fixture Patches");
1271 Объявляет — const FScopedTransaction PasteTransaction(TransactionText);
1272 Вызывает DMXLibrary->PreEditChange(nullptr)
1274 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> SelectedWeakFixturePatches = FixturePatchSharedData->GetSelectedFixturePatches();
1275 Вызывает SelectedWeakFixturePatches.Remove(nullptr)
1276 Если (SelectedWeakFixturePatches.IsEmpty())
1278   Завершает вызов без значения
1281 Объявляет — TArray<UDMXEntityFixturePatch*> SelectedFixturePatches;
1282 Вызывает Algo::TransformIf(SelectedWeakFixturePatches, SelectedFixturePatches, [](const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch) { return WeakFixturePatch.IsValid(); }, [](const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch) { return WeakFixturePatch.Get(); })
1287 Вызывает Algo::StableSortBy(SelectedFixturePatches, [this](UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel(); })
1292 Объявляет — TArray<UDMXEntityFixturePatch*> NewFixturePatches;
1293 Перебор — for (UDMXEntityFixturePatch* FixturePatch : SelectedFixturePatches)
1295   Если (!FixturePatch->GetParentLibrary())
1297     Переходит к следующей итерации — continue;
1300   Объявляет — using namespace UE::DMX::SDMXFixturePatchList::Private;
1301   Объявляет — UDMXEntityFixturePatch* NewFixturePatch = DuplicatePatch(DMXLibrary, FixturePatch);
1302   Вызывает NewFixturePatches.Add(NewFixturePatch)
1305 Объявляет — using namespace UE::DMXEditor::AutoAssign;
1306 Объявляет — const int32 AssignedToUniverse = FAutoAssignUtility::AutoAssign(EAutoAssignMode::AfterLastPatchedUniverse, DMXEditor.ToSharedRef(), NewFixturePatches);
1308 Вызывает DMXLibrary->PostEditChange()
1310 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> NewWeakFixturePatches;
1311 Вызывает Algo::Copy(NewFixturePatches, NewWeakFixturePatches)
1312 Вызывает FixturePatchSharedData->SelectFixturePatches(NewWeakFixturePatches)
1313 Вызывает FixturePatchSharedData->SelectUniverse(AssignedToUniverse)
```

<a id="sym-867554"></a>

## SDMXFixturePatchList::OnDuplicateItems::__anonde11620e1002

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1283 · function

```
SDMXFixturePatchList::OnDuplicateItems::__anonde11620e1002(const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch)
```

Лямбда AST · строки 1283–1283

```
1283 Захват лямбды — []
1283 Возвращает WeakFixturePatch.IsValid()
```

<a id="sym-867555"></a>

## SDMXFixturePatchList::OnDuplicateItems::__anonde11620e1102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1284 · function

```
SDMXFixturePatchList::OnDuplicateItems::__anonde11620e1102(const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch)
```

Лямбда AST · строки 1284–1284

```
1284 Захват лямбды — []
1284 Возвращает WeakFixturePatch.Get()
```

<a id="sym-867556"></a>

## SDMXFixturePatchList::OnDuplicateItems::__anonde11620e1202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1288 · function

```
SDMXFixturePatchList::OnDuplicateItems::__anonde11620e1202(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 1288–1290

```
1287 Захват лямбды — [this]
1289 Возвращает FixturePatch->GetUniverseID() * DMX_UNIVERSE_SIZE + FixturePatch->GetStartingChannel()
```

<a id="sym-867557"></a>

## SDMXFixturePatchList::CanDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1316 · function

```
bool SDMXFixturePatchList::CanDeleteItems() const
```

AST · строки 1316–1319

```
1318 Возвращает FixturePatchSharedData->GetSelectedFixturePatches().Num() > 0 && !GIsTransacting
```

<a id="sym-867558"></a>

## SDMXFixturePatchList::OnDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.cpp, строка 1321 · function

```
void SDMXFixturePatchList::OnDeleteItems()
```

AST · строки 1321–1371

```
1323 Объявляет — const TArray<TSharedPtr<FDMXFixturePatchListItem>> SelectedItems = ListView->GetSelectedItems();
1325 Если (SelectedItems.Num() == 0)
1327   Завершает вызов без значения
1330 Объявляет — UDMXLibrary* DMXLibrary = SelectedItems[0]->GetDMXLibrary();
1331 Если (!DMXLibrary)
1333   Завершает вызов без значения
1336 Объявляет — const FText DeleteFixturePatchesTransactionText = FText::Format(LOCTEXT("DeleteFixturePatchesTransaction", "Delete Fixture {0}|plural(one=Patch, other=Patches)"), SelectedItems.Num() > 1);
1337 Объявляет — const FScopedTransaction DeleteFixturePatchTransaction(DeleteFixturePatchesTransactionText);
1339 Вызывает DMXLibrary->PreEditChange(nullptr)
1340 Перебор — for (const TSharedPtr<FDMXFixturePatchListItem>& Item : SelectedItems)
1342   Если (UDMXEntityFixturePatch* FixturePatch = Item->GetFixturePatch())
1344     Вызывает UDMXEntityFixturePatch::RemoveFixturePatchFromLibrary(FixturePatch)
1347 Вызывает DMXLibrary->PostEditChange()
1350 Объявляет — TSharedPtr<FDMXFixturePatchListItem> NewSelection;
1351 Цикл — for (int32 ItemIndex = 0; ItemIndex < ListSource.Num(); ItemIndex++)
1353   Если (SelectedItems.Contains(ListSource[ItemIndex]))
1355     Если (ListSource.IsValidIndex(ItemIndex + 1) && !SelectedItems.Contains(ListSource[ItemIndex + 1]))
1357       Записывает в NewSelection значение ListSource[ItemIndex + 1]
1358       Выходит из ближайшего цикла или switch — break;
1360     Иначе
1360       Если (ListSource.IsValidIndex(ItemIndex - 1) && !SelectedItems.Contains(ListSource[ItemIndex - 1]))
1362         Записывает в NewSelection значение ListSource[ItemIndex - 1]
1363         Выходит из ближайшего цикла или switch — break;
1367 Если (NewSelection.IsValid())
1369   Вызывает ListView->SetSelection(NewSelection, ESelectInfo::OnMouseClick)
```

<a id="sym-867559"></a>

## SDMXFixturePatchList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 48 · function

```
SDMXFixturePatchList::SLATE_BEGIN_ARGS(SDMXFixturePatchList)
```

AST · строки 48–49

```
49 Пустое тело функции.
```

<a id="sym-867560"></a>

## SDMXFixturePatchList::SDMXFixturePatchList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 53 · prototype

```
SLATE_END_ARGS () SDMXFixturePatchList::SDMXFixturePatchList()
```

Реализация для этой записи пока не установлена.

<a id="sym-867561"></a>

## SDMXFixturePatchList::~SDMXFixturePatchList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 54 · prototype

```
SDMXFixturePatchList::~SDMXFixturePatchList()
```

[Разбор связанной реализации](symbols-0868.md#sym-867506)

<a id="sym-867562"></a>

## SDMXFixturePatchList::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 57 · prototype

```
void SDMXFixturePatchList::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0868.md#sym-867507)

Комментарий исходника

```
~Begin EditorUndoClient interface
```

<a id="sym-867563"></a>

## SDMXFixturePatchList::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 58 · prototype

```
void SDMXFixturePatchList::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0868.md#sym-867508)

<a id="sym-867564"></a>

## SDMXFixturePatchList::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 62 · prototype

```
void SDMXFixturePatchList::Construct(const FArguments & InArgs,TWeakPtr<FDMXEditor> InDMXEditor)
```

[Разбор связанной реализации](symbols-0868.md#sym-867509)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-867565"></a>

## SDMXFixturePatchList::RequestListRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 65 · prototype

```
void SDMXFixturePatchList::RequestListRefresh()
```

[Разбор связанной реализации](symbols-0868.md#sym-867510)

Комментарий исходника

```
Updates the List on the next tick
```

<a id="sym-867566"></a>

## SDMXFixturePatchList::EnterFixturePatchNameEditingMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 68 · prototype

```
void SDMXFixturePatchList::EnterFixturePatchNameEditingMode()
```

[Разбор связанной реализации](symbols-0868.md#sym-867512)

Комментарий исходника

```
If a single Row is selected, enters Editing Mode for the Fixture Patch Name of the selected Row
```

<a id="sym-867567"></a>

## SDMXFixturePatchList::ProcessCommandBindings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 71 · prototype

```
FReply SDMXFixturePatchList::ProcessCommandBindings(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867514)

Комментарий исходника

```
Processes command bindings for the Key Event
```

<a id="sym-867568"></a>

## SDMXFixturePatchList::SupportsKeyboardFocus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 75 · function

```
bool SDMXFixturePatchList::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-867569"></a>

## SDMXFixturePatchList::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 76 · prototype

```
FReply SDMXFixturePatchList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867515)

<a id="sym-867570"></a>

## SDMXFixturePatchList::OnSearchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 81 · prototype

```
void SDMXFixturePatchList::OnSearchChanged()
```

[Разбор связанной реализации](symbols-0868.md#sym-867516)

Комментарий исходника

```
Called when the search changed
```

<a id="sym-867571"></a>

## SDMXFixturePatchList::RefreshList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 84 · prototype

```
void SDMXFixturePatchList::RefreshList()
```

[Разбор связанной реализации](symbols-0868.md#sym-867517)

Комментарий исходника

```
Refreshes the List
```

<a id="sym-867572"></a>

## SDMXFixturePatchList::GenereateStatusText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 87 · prototype

```
void SDMXFixturePatchList::GenereateStatusText()
```

[Разбор связанной реализации](symbols-0868.md#sym-867520)

Комментарий исходника

```
Generates Status Text for each Item and sets it
```

<a id="sym-867573"></a>

## SDMXFixturePatchList::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 90 · prototype

```
TSharedRef<ITableRow> SDMXFixturePatchList::OnGenerateRow(TSharedPtr<FDMXFixturePatchListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0868.md#sym-867521)

Комментарий исходника

```
Called when a row in the List gets generated
```

<a id="sym-867574"></a>

## SDMXFixturePatchList::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 93 · prototype

```
void SDMXFixturePatchList::OnSelectionChanged(TSharedPtr<FDMXFixturePatchListItem> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0868.md#sym-867523)

Комментарий исходника

```
Called when the Selection in the list changed
```

<a id="sym-867575"></a>

## SDMXFixturePatchList::OnEntityAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 96 · prototype

```
void SDMXFixturePatchList::OnEntityAddedOrRemoved(UDMXLibrary * DMXLibrary,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0868.md#sym-867524)

Комментарий исходника

```
Called when entities were added or removed from the DMX Library
```

<a id="sym-867576"></a>

## SDMXFixturePatchList::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 99 · prototype

```
void SDMXFixturePatchList::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0868.md#sym-867525)

Комментарий исходника

```
Called when a Fixture Patch changed
```

<a id="sym-867577"></a>

## SDMXFixturePatchList::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 102 · prototype

```
void SDMXFixturePatchList::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0868.md#sym-867526)

Комментарий исходника

```
Called when a Fixture Type changed
```

<a id="sym-867578"></a>

## SDMXFixturePatchList::OnFixturePatchSharedDataSelectedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 105 · prototype

```
void SDMXFixturePatchList::OnFixturePatchSharedDataSelectedFixturePatches()
```

[Разбор связанной реализации](symbols-0868.md#sym-867527)

Комментарий исходника

```
Called when Fixture Patch Shared Data selected Fixture Patches
```

<a id="sym-867579"></a>

## SDMXFixturePatchList::AdoptSelectionFromFixturePatchSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 108 · prototype

```
void SDMXFixturePatchList::AdoptSelectionFromFixturePatchSharedData()
```

[Разбор связанной реализации](symbols-0868.md#sym-867529)

Комментарий исходника

```
Selects what is selected in Fixture Patch Shared Data
```

<a id="sym-867580"></a>

## SDMXFixturePatchList::AutoAssignFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 111 · prototype

```
void SDMXFixturePatchList::AutoAssignFixturePatches(UE::DMXEditor::AutoAssign::EAutoAssignMode Mode)
```

[Разбор связанной реализации](symbols-0868.md#sym-867531)

Комментарий исходника

```
Auto assigns selected Fixture Patches
```

<a id="sym-867581"></a>

## SDMXFixturePatchList::DoesDMXLibraryHaveReachableUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 114 · prototype

```
bool SDMXFixturePatchList::DoesDMXLibraryHaveReachableUniverses() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867532)

Комментарий исходника

```
Returns true if the DMX Library has reachable Universes
```

<a id="sym-867582"></a>

## SDMXFixturePatchList::SetKeyboardFocus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 117 · prototype

```
void SDMXFixturePatchList::SetKeyboardFocus()
```

[Разбор связанной реализации](symbols-0868.md#sym-867533)

Комментарий исходника

```
Sets keyboard focus on this widget
```

<a id="sym-867583"></a>

## SDMXFixturePatchList::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 120 · prototype

```
TSharedRef<SHeaderRow> SDMXFixturePatchList::GenerateHeaderRow()
```

[Разбор связанной реализации](symbols-0868.md#sym-867534)

Комментарий исходника

```
Generates the Header Row of the List
```

<a id="sym-867584"></a>

## SDMXFixturePatchList::GetColumnSortMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 123 · prototype

```
EColumnSortMode::Type SDMXFixturePatchList::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867535)

Комментарий исходника

```
Returns the column sort mode for the list
```

<a id="sym-867585"></a>

## SDMXFixturePatchList::SortListSource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 126 · prototype

```
void SDMXFixturePatchList::SortListSource(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0868.md#sym-867536)

Комментарий исходника

```
Sorts the list source
```

<a id="sym-867586"></a>

## SDMXFixturePatchList::SortList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 129 · prototype

```
void SDMXFixturePatchList::SortList(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0868.md#sym-867543)

Комментарий исходника

```
Sort the list
```

<a id="sym-867587"></a>

## SDMXFixturePatchList::OnContextMenuOpening

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 177 · prototype

```
TSharedPtr<SWidget> SDMXFixturePatchList::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0868.md#sym-867544)

<a id="sym-867588"></a>

## SDMXFixturePatchList::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 180 · prototype

```
void SDMXFixturePatchList::RegisterCommands()
```

[Разбор связанной реализации](symbols-0868.md#sym-867545)

Комментарий исходника

```
Registers the commands
```

<a id="sym-867589"></a>

## SDMXFixturePatchList::CanCutItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 182 · prototype

```
bool SDMXFixturePatchList::CanCutItems() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867546)

<a id="sym-867590"></a>

## SDMXFixturePatchList::OnCutSelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 183 · prototype

```
void SDMXFixturePatchList::OnCutSelectedItems()
```

[Разбор связанной реализации](symbols-0868.md#sym-867547)

<a id="sym-867591"></a>

## SDMXFixturePatchList::CanCopyItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 184 · prototype

```
bool SDMXFixturePatchList::CanCopyItems() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867548)

<a id="sym-867592"></a>

## SDMXFixturePatchList::OnCopySelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 185 · prototype

```
void SDMXFixturePatchList::OnCopySelectedItems()
```

[Разбор связанной реализации](symbols-0868.md#sym-867549)

<a id="sym-867593"></a>

## SDMXFixturePatchList::CanPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 186 · prototype

```
bool SDMXFixturePatchList::CanPasteItems() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867550)

<a id="sym-867594"></a>

## SDMXFixturePatchList::OnPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 187 · prototype

```
void SDMXFixturePatchList::OnPasteItems()
```

[Разбор связанной реализации](symbols-0868.md#sym-867551)

<a id="sym-867595"></a>

## SDMXFixturePatchList::CanDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 188 · prototype

```
bool SDMXFixturePatchList::CanDuplicateItems() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867552)

<a id="sym-867596"></a>

## SDMXFixturePatchList::OnDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 189 · prototype

```
void SDMXFixturePatchList::OnDuplicateItems()
```

[Разбор связанной реализации](symbols-0868.md#sym-867553)

<a id="sym-867597"></a>

## SDMXFixturePatchList::CanDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 190 · prototype

```
bool SDMXFixturePatchList::CanDeleteItems() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867557)

<a id="sym-867598"></a>

## SDMXFixturePatchList::OnDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchList.h, строка 191 · prototype

```
void SDMXFixturePatchList::OnDeleteItems()
```

[Разбор связанной реализации](symbols-0868.md#sym-867558)

<a id="sym-867599"></a>

## SDMXFixturePatchFixtureTypePicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 29 · function

```
SDMXFixturePatchFixtureTypePicker::SLATE_BEGIN_ARGS(SDMXFixturePatchFixtureTypePicker)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-867600"></a>

## SDMXFixturePatchFixtureTypePicker::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 32 · function

```
SDMXFixturePatchFixtureTypePicker::SLATE_END_ARGS()
```

Границы Ctags · строки 32–80

```
37 Если (!ensureMsgf(InItem.IsValid(), TEXT("Invalid Fixture Patch List Item, cannot draw Fixture Type Picker for patch")))
39   Завершает вызов без значения
41 Записывает в Item значение InItem
43 Объявляет — UDMXLibrary* DMXLibrary = Item->GetDMXLibrary();
44 Объявляет — const TArray<UDMXEntityFixtureType*> FixtureTypes = DMXLibrary ? DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixtureType>() : TArray<UDMXEntityFixtureType*>{};
46 Перебор — for (UDMXEntityFixtureType* FixtureType : FixtureTypes)
48   Объявляет — const TSharedPtr<FString> FixtureTypeName = MakeShared<FString>(FixtureType->Name);
50   Вызывает ComboBoxSource.Add(FixtureTypeName)
54 Объявляет — const TSharedPtr<FString>* InitialSelectionPtr = Algo::FindByPredicate(ComboBoxSource, [this](const TSharedPtr<FString>& FixtureTypeName) { if (const UDMXEntityFixtureType* FixtureType = Item->GetFixtureType()) { return *FixtureTypeName == FixtureType->Name; } return false; });
65 Объявляет — const TSharedPtr<FString> InitialSelection = InitialSelectionPtr ? *InitialSelectionPtr : nullptr;
67 Операция — ChildSlot [ SNew(SSearchableComboBox) .OptionsSource(&ComboBoxSource) .InitiallySelectedItem(InitialSelection) .OnGenerateWidget(this, &SDMXFixturePatchFixtureTypePicker::OnGenerateWidget) .OnSelectionChanged(this, &SDMXFixturePatchFixtureTypePicker::OnSelectionChanged) [ SNew(STextBlock) .Text(this, &SDMXFixturePatchFixtureTypePicker::GetSelectedItemText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
```

<a id="sym-867601"></a>

## SDMXFixturePatchFixtureTypePicker::SLATE_END_ARGS::__anon95c070860102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 56 · function

```
SDMXFixturePatchFixtureTypePicker::SLATE_END_ARGS::__anon95c070860102(const TSharedPtr<FString>& FixtureTypeName)
```

Лямбда AST · строки 56–63

```
55 Захват лямбды — [this]
57 Если (const UDMXEntityFixtureType* FixtureType = Item->GetFixtureType())
59   Возвращает *FixtureTypeName == FixtureType->Name
62 Возвращает false
```

<a id="sym-867602"></a>

## SDMXFixturePatchFixtureTypePicker::OnGenerateWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 84 · function

```
TSharedRef<SWidget> SDMXFixturePatchFixtureTypePicker::OnGenerateWidget(TSharedPtr<FString> InItem)
```

AST · строки 84–89

```
86 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem))
```

<a id="sym-867603"></a>

## SDMXFixturePatchFixtureTypePicker::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 92 · function

```
void SDMXFixturePatchFixtureTypePicker::OnSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 92–101

```
94 Объявляет — UDMXLibrary* DMXLibrary = Item->GetDMXLibrary();
95 Объявляет — const TArray<UDMXEntityFixtureType*> FixtureTypes = DMXLibrary ? DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixtureType>() : TArray<UDMXEntityFixtureType*>{};
97 Объявляет — UDMXEntityFixtureType* const* FixtureTypePtr = Algo::FindBy(FixtureTypes, *NewSelection, &UDMXEntityFixtureType::Name);
98 Объявляет — UDMXEntityFixtureType* FixtureType = FixtureTypePtr ? *FixtureTypePtr : nullptr;
100 Вызывает Item->SetFixtureType(FixtureType)
```

<a id="sym-867604"></a>

## SDMXFixturePatchFixtureTypePicker::GetSelectedItemText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 104 · function

```
FText SDMXFixturePatchFixtureTypePicker::GetSelectedItemText() const
```

AST · строки 104–112

```
106 Если (UDMXEntityFixtureType* FixtureType = Item->GetFixtureType())
108   Возвращает FText::FromString(FixtureType->Name)
111 Возвращает LOCTEXT("NoFixtureType", "None")
```

<a id="sym-867605"></a>

## SDMXFixturePatchModePicker::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 130 · function

```
SDMXFixturePatchModePicker::SLATE_BEGIN_ARGS(SDMXFixturePatchModePicker)
```

AST · строки 130–131

```
131 Пустое тело функции.
```

<a id="sym-867606"></a>

## SDMXFixturePatchModePicker::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 133 · function

```
SDMXFixturePatchModePicker::SLATE_END_ARGS()
```

Границы Ctags · строки 133–181

```
138 Если (!ensureMsgf(InItem.IsValid(), TEXT("Invalid Fixture Patch List Item, cannot draw Mode Picker for patch")))
140   Завершает вызов без значения
142 Записывает в Item значение InItem
144 Вызывает UpdateComboBoxSource()
146 Операция — ChildSlot [ SNew(SVerticalBox) .IsEnabled_Lambda([this] { return !ComboBoxSource.IsEmpty(); }) + SVerticalBox::Slot() [ SAssignNew(ComboBox, STextComboBox) .Visibility_Lambda([this]() { return Item->GetFixtureType() ? EVisibility::Visible : EVisibility::Collapsed; }) .OptionsSource(&ComboBoxSource) .OnSelectionChanged(this, &SDMXFixturePatchModePicker::OnSelectionChanged) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Visibility_Lambda([this]() { return Item->GetFixtureType() ? EVisibility::Collapsed : EVisibility::Visible; }) .Text(LOCTEXT("NoModeBecauseNoFixtureTypeSelectedInfo", "No Fixture Type Selected")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
178 Вызывает AdoptSelectionFromFixturePatch()
180 Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddSP(this, &SDMXFixturePatchModePicker::OnFixturePatchChanged)
```

<a id="sym-867607"></a>

## SDMXFixturePatchModePicker::SLATE_END_ARGS::__anon95c070860202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 150 · function

```
SDMXFixturePatchModePicker::SLATE_END_ARGS::__anon95c070860202
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [this]
151 Возвращает !ComboBoxSource.IsEmpty()
```

<a id="sym-867608"></a>

## SDMXFixturePatchModePicker::SLATE_END_ARGS::__anon95c070860302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 158 · function

```
SDMXFixturePatchModePicker::SLATE_END_ARGS::__anon95c070860302()
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [this]
159 Возвращает Item->GetFixtureType() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-867609"></a>

## SDMXFixturePatchModePicker::SLATE_END_ARGS::__anon95c070860402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 170 · function

```
SDMXFixturePatchModePicker::SLATE_END_ARGS::__anon95c070860402()
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [this]
171 Возвращает Item->GetFixtureType() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-867610"></a>

## SDMXFixturePatchModePicker::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 185 · function

```
void SDMXFixturePatchModePicker::OnSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 185–200

```
187 Если (!NewSelection.IsValid())
189   Вызывает Item->SetModeIndex(INDEX_NONE)
191 Иначе
191   Если (const UDMXEntityFixtureType* FixtureType = Item->GetFixtureType())
193     Объявляет — const int32 ModeIndex = FixtureType->Modes.IndexOfByPredicate([&NewSelection](const FDMXFixtureMode& Mode) { return Mode.ModeName == *NewSelection; });
198     Вызывает Item->SetModeIndex(ModeIndex)
```

<a id="sym-867611"></a>

## SDMXFixturePatchModePicker::OnSelectionChanged::__anon95c070860502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 194 · function

```
SDMXFixturePatchModePicker::OnSelectionChanged::__anon95c070860502(const FDMXFixtureMode& Mode)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [&NewSelection]
195 Возвращает Mode.ModeName == *NewSelection
```

<a id="sym-867612"></a>

## SDMXFixturePatchModePicker::UpdateComboBoxSource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 203 · function

```
void SDMXFixturePatchModePicker::UpdateComboBoxSource()
```

AST · строки 203–214

```
205 Если (UDMXEntityFixtureType* FixtureType = Item->GetFixtureType())
207   Цикл — for (int32 ModeIndex = 0; ModeIndex < FixtureType->Modes.Num(); ModeIndex++)
209     Объявляет — const TSharedPtr<FString> ModeName = MakeShared<FString>(FixtureType->Modes[ModeIndex].ModeName);
211     Вызывает ComboBoxSource.Add(ModeName)
```

<a id="sym-867613"></a>

## SDMXFixturePatchModePicker::AdoptSelectionFromFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 217 · function

```
void SDMXFixturePatchModePicker::AdoptSelectionFromFixturePatch()
```

AST · строки 217–242

```
219 Объявляет — FString ActiveModeName;
220 Если (Item->GetActiveModeName(ActiveModeName))
222   Объявляет — const TSharedPtr<FString>* SelectionPtr = Algo::FindByPredicate(ComboBoxSource, [this](const TSharedPtr<FString>& ModeName) { FString ActiveModeName; if (Item->GetActiveModeName(ActiveModeName)) { return *ModeName == ActiveModeName; } return false; });
234   Если (SelectionPtr)
236     Вызывает ComboBox->SetSelectedItem(*SelectionPtr)
237     Завершает вызов без значения
241 Вызывает ComboBox->ClearSelection()
```

<a id="sym-867614"></a>

## SDMXFixturePatchModePicker::AdoptSelectionFromFixturePatch::__anon95c070860602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 224 · function

```
SDMXFixturePatchModePicker::AdoptSelectionFromFixturePatch::__anon95c070860602(const TSharedPtr<FString>& ModeName)
```

Лямбда AST · строки 224–232

```
223 Захват лямбды — [this]
225 Объявляет — FString ActiveModeName;
226 Если (Item->GetActiveModeName(ActiveModeName))
228   Возвращает *ModeName == ActiveModeName
231 Возвращает false
```

<a id="sym-867615"></a>

## SDMXFixturePatchModePicker::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 245 · function

```
void SDMXFixturePatchModePicker::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 245–254

```
247 Если (Item->GetFixturePatch() == FixturePatch)
249   Вызывает UpdateComboBoxSource()
250   Вызывает ComboBox->RefreshOptions()
252   Вызывает AdoptSelectionFromFixturePatch()
```

<a id="sym-867616"></a>

## SDMXFixturePatchListRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 270 · function

```
void SDMXFixturePatchListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedRef<FDMXFixturePatchListItem> & InItem)
```

AST · строки 270–281

```
272 Записывает в Item значение InItem
273 Записывает в OnRowRequestsStatusRefresh значение InArgs._OnRowRequestsStatusRefresh
274 Записывает в OnRowRequestsListRefresh значение InArgs._OnRowRequestsListRefresh
275 Записывает в IsSelected значение InArgs._IsSelected
277 Вызывает SMultiColumnTableRow<TSharedPtr<FDMXFixturePatchListItem>>::Construct( FSuperRowType::FArguments() .Style(&FDMXEditorStyle::Get().GetWidgetStyle<FTableRowStyle>("FixturePatchList.Row")), InOwnerTable)
```

<a id="sym-867617"></a>

## SDMXFixturePatchListRow::EnterFixturePatchNameEditingMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 283 · function

```
void SDMXFixturePatchListRow::EnterFixturePatchNameEditingMode()
```

AST · строки 283–289

```
285 Если (FixturePatchNameTextBlock.IsValid())
287   Вызывает FixturePatchNameTextBlock->EnterEditingMode()
```

<a id="sym-867618"></a>

## SDMXFixturePatchListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 291 · function

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 291–323

```
293 Если (ColumnName == FDMXFixturePatchListCollumnID::EditorColor)
295   Возвращает GenerateEditorColorWidget()
297 Если (ColumnName == FDMXFixturePatchListCollumnID::FixturePatchName)
299   Возвращает GenerateFixturePatchNameWidget()
301 Иначе
301   Если (ColumnName == FDMXFixturePatchListCollumnID::Status)
303     Возвращает GenerateStatusWidget()
305   Иначе
305     Если (ColumnName == FDMXFixturePatchListCollumnID::FixtureID)
307       Возвращает GenerateFixtureIDWidget()
309     Иначе
309       Если (ColumnName == FDMXFixturePatchListCollumnID::FixtureType)
311         Возвращает GenerateFixtureTypeWidget()
313       Иначе
313         Если (ColumnName == FDMXFixturePatchListCollumnID::Mode)
315           Возвращает GenerateModeWidget()
317         Иначе
317           Если (ColumnName == FDMXFixturePatchListCollumnID::Patch)
319             Возвращает GeneratePatchWidget()
322 Возвращает SNullWidget::NullWidget
```

<a id="sym-867619"></a>

## SDMXFixturePatchListRow::GenerateEditorColorWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 325 · function

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateEditorColorWidget()
```

AST · строки 325–340

```
327 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .Padding(5.f, 2.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SImage) .Image(FDMXEditorStyle::Get().GetBrush("DMXEditor.WhiteRoundedPropertyBorder")) .ColorAndOpacity_Lambda([this]() { return Item->GetBackgroundColor(); }) ]
```

<a id="sym-867620"></a>

## SDMXFixturePatchListRow::GenerateEditorColorWidget::__anon95c070860702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 336 · function

```
SDMXFixturePatchListRow::GenerateEditorColorWidget::__anon95c070860702()
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — [this]
337 Возвращает Item->GetBackgroundColor()
```

<a id="sym-867621"></a>

## SDMXFixturePatchListRow::GenerateFixturePatchNameWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 342 · function

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateFixturePatchNameWidget()
```

AST · строки 342–368

```
344 Возвращает SAssignNew(FixturePatchNameBorder, SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) .OnMouseDoubleClick(this, &SDMXFixturePatchListRow::OnFixturePatchNameBorderDoubleClicked) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .BorderImage(FDMXEditorStyle::Get().GetBrush("DMXEditor.RoundedPropertyBorder")) [ SAssignNew(FixturePatchNameTextBlock, SInlineEditableTextBlock) .Text_Lambda([this]() { const FString FixturePatchName = Item->GetFixturePatchName(); return FText::FromString(FixturePatchName); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OnTextCommitted(this, &SDMXFixturePatchListRow::OnFixturePatchNameCommitted) .IsSelected(IsSelected) ] ]
```

<a id="sym-867622"></a>

## SDMXFixturePatchListRow::GenerateFixturePatchNameWidget::__anon95c070860802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 359 · function

```
SDMXFixturePatchListRow::GenerateFixturePatchNameWidget::__anon95c070860802()
```

Лямбда AST · строки 359–362

```
358 Захват лямбды — [this]
360 Объявляет — const FString FixturePatchName = Item->GetFixturePatchName();
361 Возвращает FText::FromString(FixturePatchName)
```

<a id="sym-867623"></a>

## SDMXFixturePatchListRow::OnFixturePatchNameBorderDoubleClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 370 · function

```
FReply SDMXFixturePatchListRow::OnFixturePatchNameBorderDoubleClicked(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 370–381

```
372 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
374   Если (FixturePatchNameTextBlock.IsValid())
376     Вызывает FixturePatchNameTextBlock->EnterEditingMode()
380 Возвращает FReply::Handled()
```

<a id="sym-867624"></a>

## SDMXFixturePatchListRow::OnFixturePatchNameCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 383 · function

```
void SDMXFixturePatchListRow::OnFixturePatchNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 383–393

```
385 Если (InNewText.IsEmpty())
387   Завершает вызов без значения
390 Объявляет — FString ResultingName;
391 Вызывает Item->SetFixturePatchName(InNewText.ToString(), ResultingName)
392 Вызывает FixturePatchNameTextBlock->SetText(FText::FromString(ResultingName))
```

<a id="sym-867625"></a>

## SDMXFixturePatchListRow::GenerateStatusWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 395 · function

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateStatusWidget()
```

AST · строки 395–427

```
397 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image_Lambda([this]() { if (!Item->ErrorStatusText.IsEmpty() || !Item->WarningStatusText.IsEmpty()) { return FDMXEditorStyle::Get().GetBrush("Icons.WarningExclamationMark"); } static const FSlateBrush EmptyBrush = FSlateNoResource(); return &EmptyBrush; }) .ToolTipText_Lambda([this]() { if (!Item->ErrorStatusText.IsEmpty()) { return Item->ErrorStatusText; } else if (!Item->WarningStatusText.IsEmpty()) { return Item->WarningStatusText; } return FText::GetEmpty(); }) ]
```

<a id="sym-867626"></a>

## SDMXFixturePatchListRow::GenerateStatusWidget::__anon95c070860902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 404 · function

```
SDMXFixturePatchListRow::GenerateStatusWidget::__anon95c070860902()
```

Лямбда AST · строки 404–412

```
403 Захват лямбды — [this]
405 Если (!Item->ErrorStatusText.IsEmpty() || !Item->WarningStatusText.IsEmpty())
407   Возвращает FDMXEditorStyle::Get().GetBrush("Icons.WarningExclamationMark")
410 Объявляет — static const FSlateBrush EmptyBrush = FSlateNoResource();
411 Возвращает &EmptyBrush
```

<a id="sym-867627"></a>

## SDMXFixturePatchListRow::GenerateStatusWidget::__anon95c070860a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 414 · function

```
SDMXFixturePatchListRow::GenerateStatusWidget::__anon95c070860a02()
```

Лямбда AST · строки 414–425

```
413 Захват лямбды — [this]
415 Если (!Item->ErrorStatusText.IsEmpty())
417   Возвращает Item->ErrorStatusText
419 Иначе
419   Если (!Item->WarningStatusText.IsEmpty())
421     Возвращает Item->WarningStatusText
424 Возвращает FText::GetEmpty()
```

<a id="sym-867628"></a>

## SDMXFixturePatchListRow::GenerateFixtureIDWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 429 · function

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateFixtureIDWidget()
```

AST · строки 429–454

```
431 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) .OnMouseDoubleClick(this, &SDMXFixturePatchListRow::OnFixtureIDBorderDoubleClicked) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .BorderImage(FDMXEditorStyle::Get().GetBrush("DMXEditor.RoundedPropertyBorder")) [ SAssignNew(FixtureIDTextBlocK, SInlineEditableTextBlock) .Text_Lambda([this]() { return FText::FromString(Item->GetFixtureID()); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OnTextCommitted(this, &SDMXFixturePatchListRow::OnFixtureIDCommitted) .IsSelected(IsSelected) ] ]
```

<a id="sym-867629"></a>

## SDMXFixturePatchListRow::GenerateFixtureIDWidget::__anon95c070860b02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 446 · function

```
SDMXFixturePatchListRow::GenerateFixtureIDWidget::__anon95c070860b02()
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [this]
447 Возвращает FText::FromString(Item->GetFixtureID())
```

<a id="sym-867630"></a>

## SDMXFixturePatchListRow::OnFixtureIDBorderDoubleClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 456 · function

```
FReply SDMXFixturePatchListRow::OnFixtureIDBorderDoubleClicked(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 456–467

```
458 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
460   Если (FixtureIDTextBlocK.IsValid())
462     Вызывает FixtureIDTextBlocK->EnterEditingMode()
466 Возвращает FReply::Handled()
```

<a id="sym-867631"></a>

## SDMXFixturePatchListRow::OnFixtureIDCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 469 · function

```
void SDMXFixturePatchListRow::OnFixtureIDCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 469–482

```
471 Объявляет — const FString StringValue = InNewText.ToString();
472 Объявляет — int32 NewFixtureID;
473 Если (LexTryParseString<int32>(NewFixtureID, *StringValue))
475   Вызывает Item->SetFixtureID(NewFixtureID)
477   Объявляет — const FString ParsedFixtureIDString = FString::FromInt(NewFixtureID);
478   Вызывает FixtureIDTextBlocK->SetText(FText::FromString(ParsedFixtureIDString))
480   Вызывает OnRowRequestsStatusRefresh.ExecuteIfBound()
```

<a id="sym-867632"></a>

## SDMXFixturePatchListRow::GenerateFixtureTypeWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 484 · function

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateFixtureTypeWidget()
```

AST · строки 484–495

```
486 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SDMXFixturePatchFixtureTypePicker, Item) ]
```

<a id="sym-867633"></a>

## SDMXFixturePatchListRow::GenerateModeWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 497 · function

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateModeWidget()
```

AST · строки 497–508

```
499 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SDMXFixturePatchModePicker, Item) ]
```

<a id="sym-867634"></a>

## SDMXFixturePatchListRow::GeneratePatchWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 510 · function

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GeneratePatchWidget()
```

AST · строки 510–544

```
512 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) .OnMouseDoubleClick(this, &SDMXFixturePatchListRow::OnPatchBorderDoubleClicked) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .BorderImage(FDMXEditorStyle::Get().GetBrush("DMXEditor.RoundedPropertyBorder")) [ SAssignNew(PatchTextBlock, SInlineEditableTextBlock) .Text_Lambda([this]() { const int32 UniverseID = Item->GetUniverse(); const int32 StartingAddress = Item->GetAddress(); if (UniverseID > 0 && StartingAddress > 0) { return FText::Format(LOCTEXT("AddressesText", "{0}.{1}"), UniverseID, StartingAddress); } else { return LOCTEXT("NotPatchedText", "Not patched"); } }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .OnTextCommitted(this, &SDMXFixturePatchListRow::OnPatchNameCommitted) .IsSelected(IsSelected) ] ]
```

<a id="sym-867635"></a>

## SDMXFixturePatchListRow::GeneratePatchWidget::__anon95c070860c02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 527 · function

```
SDMXFixturePatchListRow::GeneratePatchWidget::__anon95c070860c02()
```

Лямбда AST · строки 527–538

```
526 Захват лямбды — [this]
528 Объявляет — const int32 UniverseID = Item->GetUniverse();
529 Объявляет — const int32 StartingAddress = Item->GetAddress();
530 Если (UniverseID > 0 && StartingAddress > 0)
532   Возвращает FText::Format(LOCTEXT("AddressesText", "{0}.{1}"), UniverseID, StartingAddress)
534 Иначе
536   Возвращает LOCTEXT("NotPatchedText", "Not patched")
```

<a id="sym-867636"></a>

## SDMXFixturePatchListRow::OnPatchBorderDoubleClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 546 · function

```
FReply SDMXFixturePatchListRow::OnPatchBorderDoubleClicked(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 546–557

```
548 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
550   Если (PatchTextBlock.IsValid())
552     Вызывает PatchTextBlock->EnterEditingMode()
556 Возвращает FReply::Handled()
```

<a id="sym-867637"></a>

## SDMXFixturePatchListRow::OnPatchNameCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.cpp, строка 559 · function

```
void SDMXFixturePatchListRow::OnPatchNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 559–594

```
561 Объявляет — const FString PatchString = InNewText.ToString();
562 Объявляет — static const TCHAR* ParamDelimiters[] = { TEXT("."), TEXT(","), TEXT(":"), TEXT(";") };
570 Объявляет — TArray<FString> ValueStringArray;
571 Вызывает PatchString.ParseIntoArray(ValueStringArray, ParamDelimiters, 4)
572 Если (ValueStringArray.Num() == 2)
574   Объявляет — int32 Universe;
575   Если (!LexTryParseString(Universe, *ValueStringArray[0]))
577     Завершает вызов без значения
580   Объявляет — int32 Address;
581   Если (!LexTryParseString(Address, *ValueStringArray[1]))
583     Завершает вызов без значения
586   Вызывает Item->SetAddresses(Universe, Address)
588   Объявляет — const FString UniverseString = FString::FromInt(Universe);
589   Объявляет — const FString AddressString = FString::FromInt(Address);
590   Вызывает PatchTextBlock->SetText(FText::Format(LOCTEXT("UniverseDotAddressText", "{0}.{1}"), FText::FromString(UniverseString), FText::FromString(AddressString)))
592   Вызывает OnRowRequestsListRefresh.ExecuteIfBound()
```

<a id="sym-867638"></a>

## SDMXFixturePatchListRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 19 · function

```
SDMXFixturePatchListRow::SLATE_BEGIN_ARGS(SDMXFixturePatchListRow)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-867639"></a>

## SDMXFixturePatchListRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 22 · prototype

```
SDMXFixturePatchListRow::SLATE_EVENT(FSimpleDelegate,OnRowRequestsStatusRefresh)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate executed when the row requests to refresh the statuses
```

<a id="sym-867640"></a>

## SDMXFixturePatchListRow::EnterFixturePatchNameEditingMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 36 · prototype

```
void SDMXFixturePatchListRow::EnterFixturePatchNameEditingMode()
```

[Разбор связанной реализации](symbols-0868.md#sym-867617)

Комментарий исходника

```
Enters editing mode for the Fixture Patch Name
```

<a id="sym-867641"></a>

## SDMXFixturePatchListRow::GetItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 39 · function

```
TSharedPtr<FDMXFixturePatchListItem> SDMXFixturePatchListRow::GetItem() const
```

AST · строки 39–39

```
39 Возвращает Item
```

<a id="sym-867642"></a>

## SDMXFixturePatchListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 43 · prototype

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0868.md#sym-867618)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-867643"></a>

## SDMXFixturePatchListRow::GenerateEditorColorWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 48 · prototype

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateEditorColorWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867619)

Комментарий исходника

```
Generates the Widget that displays the Editor Color
```

<a id="sym-867644"></a>

## SDMXFixturePatchListRow::GenerateFixturePatchNameWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 51 · prototype

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateFixturePatchNameWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867621)

Комментарий исходника

```
Generates the Widget that displays the Fixture Patch Name
```

<a id="sym-867645"></a>

## SDMXFixturePatchListRow::OnFixturePatchNameBorderDoubleClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 54 · prototype

```
FReply SDMXFixturePatchListRow::OnFixturePatchNameBorderDoubleClicked(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867623)

Комментарий исходника

```
Called when the Fixture Patch Name Border was double-clicked
```

<a id="sym-867646"></a>

## SDMXFixturePatchListRow::OnFixturePatchNameCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 57 · prototype

```
void SDMXFixturePatchListRow::OnFixturePatchNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0868.md#sym-867624)

Комментарий исходника

```
Called when a Fixture Patch Name was committed
```

<a id="sym-867647"></a>

## SDMXFixturePatchListRow::GenerateStatusWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 60 · prototype

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateStatusWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867625)

Комментарий исходника

```
Generates the widget that displays the Status
```

<a id="sym-867648"></a>

## SDMXFixturePatchListRow::GenerateFixtureIDWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 63 · prototype

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateFixtureIDWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867628)

Комментарий исходника

```
Generates the Widget that displays the Fixture ID
```

<a id="sym-867649"></a>

## SDMXFixturePatchListRow::OnFixtureIDBorderDoubleClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 66 · prototype

```
FReply SDMXFixturePatchListRow::OnFixtureIDBorderDoubleClicked(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867630)

Комментарий исходника

```
Called when the Fixture ID Border was double-clicked
```

<a id="sym-867650"></a>

## SDMXFixturePatchListRow::OnFixtureIDCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 69 · prototype

```
void SDMXFixturePatchListRow::OnFixtureIDCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0868.md#sym-867631)

Комментарий исходника

```
Called when a Fixture ID was committed
```

<a id="sym-867651"></a>

## SDMXFixturePatchListRow::GenerateFixtureTypeWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 72 · prototype

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateFixtureTypeWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867632)

Комментарий исходника

```
Generates the Widget that displays the Fixture Type
```

<a id="sym-867652"></a>

## SDMXFixturePatchListRow::GenerateModeWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 75 · prototype

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GenerateModeWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867633)

Комментарий исходника

```
Generates the Widget that displays the Mode
```

<a id="sym-867653"></a>

## SDMXFixturePatchListRow::GeneratePatchWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 78 · prototype

```
TSharedRef<SWidget> SDMXFixturePatchListRow::GeneratePatchWidget()
```

[Разбор связанной реализации](symbols-0868.md#sym-867634)

Комментарий исходника

```
Generates the Widget that displays the Patch
```

<a id="sym-867654"></a>

## SDMXFixturePatchListRow::OnPatchBorderDoubleClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 81 · prototype

```
FReply SDMXFixturePatchListRow::OnPatchBorderDoubleClicked(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867636)

Комментарий исходника

```
Called when the Patch Border was double-clicked
```

<a id="sym-867655"></a>

## SDMXFixturePatchListRow::OnPatchNameCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListRow.h, строка 84 · prototype

```
void SDMXFixturePatchListRow::OnPatchNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0868.md#sym-867637)

Комментарий исходника

```
Called when a Patch was committed
```

<a id="sym-867656"></a>

## SDMXFixturePatchListToolbar::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 27 · function

```
void SDMXFixturePatchListToolbar::Construct(const FArguments & InArgs,TWeakPtr<FDMXEditor> InDMXEditor)
```

AST · строки 27–100

```
29 Записывает в WeakDMXEditor значение InDMXEditor
30 Записывает в OnSearchChanged значение InArgs._OnSearchChanged
32 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .Padding(FMargin(8.f, 8.f)) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f)) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) [ SNew(SWrapBox) .InnerSlotPadding(FVector2D(14.f, 8.f)) .UseAllottedSize(true) // Add Fixture Button + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ GenerateFixtureTypeDropdownMenu() ] + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ] // Search + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSearchBox) .MinDesiredWidth(400.f) .OnTextChanged(this, &SDMXFixturePatchListToolbar::OnSearchTextChanged) .ToolTipText(LOCTEXT("SearchBarTooltip", "Examples:\n\n* PatchName\n* FixtureTypeName\n* SomeMode\n* 1.\n* 1.1\n* Universe 1\n* Uni 1-3\n* Uni 1, 3\n* Uni 1, 4-5'.")) ] + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) ] // Show Conflicts Only option + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ShowConflictsOnlyCheckBoxLabel", "Show Conflicts only")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(false) .OnCheckStateChanged(this, &SDMXFixturePatchListToolbar::OnShowConflictsOnlyCheckStateChanged) ] ] ]
```

<a id="sym-867657"></a>

## SDMXFixturePatchListToolbar::FilterItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 102 · function

```
TArray<TSharedPtr<FDMXFixturePatchListItem>> SDMXFixturePatchListToolbar::FilterItems(const TArray<TSharedPtr<FDMXFixturePatchListItem>> & Items)
```

AST · строки 102–170

```
105 Объявляет — TArray<TSharedPtr<FDMXFixturePatchListItem>> Result = Items;
106 Если (bShowConfictsOnly)
108   Вызывает Result.RemoveAll([](const TSharedPtr<FDMXFixturePatchListItem>& Item) { return Item->ErrorStatusText.IsEmpty() && Item->WarningStatusText.IsEmpty(); })
117 Если (SearchString.IsEmpty())
119   Возвращает Result
122 Объявляет — const TArray<int32> Universes = FDMXEditorUtils::ParseUniverses(SearchString);
123 Если (!Universes.IsEmpty())
125   Вызывает Result.RemoveAll([Universes](const TSharedPtr<FDMXFixturePatchListItem>& Item) { return !Universes.Contains(Item->GetUniverse()); })
130   Возвращает Result
133 Объявляет — int32 Address;
134 Если (FDMXEditorUtils::ParseAddress(SearchString, Address))
136   Вызывает Result.RemoveAll([Address](const TSharedPtr<FDMXFixturePatchListItem>& Item) { return Item->GetAddress() != Address; })
141   Возвращает Result
144 Объявляет — const TArray<int32> FixtureIDs = FDMXEditorUtils::ParseFixtureIDs(SearchString);
145 Перебор — for (int32 FixtureID : FixtureIDs)
147   Объявляет — TArray<TSharedPtr<FDMXFixturePatchListItem>> FixtureIDsOnlyResult = Result;
148   Вызывает FixtureIDsOnlyResult.RemoveAll([FixtureID](const TSharedPtr<FDMXFixturePatchListItem>& Item) { int32 OtherFixtureIDNumerical; if (FDMXEditorUtils::ParseFixtureID(Item->GetFixtureID(), OtherFixtureIDNumerical)) { return OtherFixtureIDNumerical != FixtureID; } return true; })
158   Если (FixtureIDsOnlyResult.Num() > 0)
160     Возвращает FixtureIDsOnlyResult
164 Вызывает Result.RemoveAll([this](const TSharedPtr<FDMXFixturePatchListItem>& Item) { return !Item->GetFixturePatchName().Contains(SearchString); })
169 Возвращает Result
```

<a id="sym-867658"></a>

## SDMXFixturePatchListToolbar::FilterItems::__anon990034c10102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 109 · function

```
SDMXFixturePatchListToolbar::FilterItems::__anon990034c10102(const TSharedPtr<FDMXFixturePatchListItem>& Item)
```

Лямбда AST · строки 109–113

```
108 Захват лямбды — []
110 Возвращает Item->ErrorStatusText.IsEmpty() && Item->WarningStatusText.IsEmpty()
```

<a id="sym-867659"></a>

## SDMXFixturePatchListToolbar::FilterItems::__anon990034c10202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 126 · function

```
SDMXFixturePatchListToolbar::FilterItems::__anon990034c10202(const TSharedPtr<FDMXFixturePatchListItem>& Item)
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [Universes]
127 Возвращает !Universes.Contains(Item->GetUniverse())
```

<a id="sym-867660"></a>

## SDMXFixturePatchListToolbar::FilterItems::__anon990034c10302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 137 · function

```
SDMXFixturePatchListToolbar::FilterItems::__anon990034c10302(const TSharedPtr<FDMXFixturePatchListItem>& Item)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [Address]
138 Возвращает Item->GetAddress() != Address
```

<a id="sym-867661"></a>

## SDMXFixturePatchListToolbar::FilterItems::__anon990034c10402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 149 · function

```
SDMXFixturePatchListToolbar::FilterItems::__anon990034c10402(const TSharedPtr<FDMXFixturePatchListItem>& Item)
```

Лямбда AST · строки 149–156

```
148 Захват лямбды — [FixtureID]
150 Объявляет — int32 OtherFixtureIDNumerical;
151 Если (FDMXEditorUtils::ParseFixtureID(Item->GetFixtureID(), OtherFixtureIDNumerical))
153   Возвращает OtherFixtureIDNumerical != FixtureID
155 Возвращает true
```

<a id="sym-867662"></a>

## SDMXFixturePatchListToolbar::FilterItems::__anon990034c10502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 165 · function

```
SDMXFixturePatchListToolbar::FilterItems::__anon990034c10502(const TSharedPtr<FDMXFixturePatchListItem>& Item)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this]
166 Возвращает !Item->GetFixturePatchName().Contains(SearchString)
```

<a id="sym-867663"></a>

## SDMXFixturePatchListToolbar::GenerateFixtureTypeDropdownMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 172 · function

```
TSharedRef<SWidget> SDMXFixturePatchListToolbar::GenerateFixtureTypeDropdownMenu()
```

AST · строки 172–222

```
174 Объявляет — FText AddButtonLabel = FDMXEditorCommands::Get().AddNewEntityFixturePatch->GetLabel();
175 Объявляет — FText AddButtonToolTip = FDMXEditorCommands::Get().AddNewEntityFixturePatch->GetDescription();
177 Объявляет — TSharedRef<SComboButton> AddComboButton = SNew(SComboButton) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2, 0, 2, 0)) [ SNew(STextBlock) .Text(AddButtonLabel) ] ] .MenuContent() [ SNew(SBox) .Padding(4.f) .MinDesiredWidth(460.f) [ SAssignNew(AddFixturePatchMenu, UE::DMXEditor::FixturePatchEditor::SDMXAddFixturePatchMenu, WeakDMXEditor) ] ] .IsFocusable(true) .ContentPadding(FMargin(4.0f, 4.0f)) .ComboButtonStyle(FAppStyle::Get(), "ToolbarComboButton") .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ToolTipText(AddButtonToolTip) .OnComboBoxOpened_Lambda([this]() { if (AddFixturePatchMenu.IsValid()) { AddFixturePatchMenu->RequestRefresh(); } });
221 Возвращает AddComboButton
```

<a id="sym-867664"></a>

## SDMXFixturePatchListToolbar::GenerateFixtureTypeDropdownMenu::__anon990034c10602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 214 · function

```
SDMXFixturePatchListToolbar::GenerateFixtureTypeDropdownMenu::__anon990034c10602()
```

Лямбда AST · строки 214–219

```
213 Захват лямбды — [this]
215 Если (AddFixturePatchMenu.IsValid())
217   Вызывает AddFixturePatchMenu->RequestRefresh()
```

<a id="sym-867665"></a>

## SDMXFixturePatchListToolbar::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 224 · function

```
void SDMXFixturePatchListToolbar::OnSearchTextChanged(const FText & SearchText)
```

AST · строки 224–228

```
226 Записывает в SearchString значение SearchText.ToString()
227 Вызывает OnSearchChanged.ExecuteIfBound()
```

<a id="sym-867666"></a>

## SDMXFixturePatchListToolbar::OnShowConflictsOnlyCheckStateChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.cpp, строка 230 · function

```
void SDMXFixturePatchListToolbar::OnShowConflictsOnlyCheckStateChanged(const ECheckBoxState NewCheckState)
```

AST · строки 230–234

```
232 Записывает в bShowConfictsOnly значение NewCheckState == ECheckBoxState::Checked
233 Вызывает OnSearchChanged.ExecuteIfBound()
```

<a id="sym-867667"></a>

## SDMXFixturePatchListToolbar::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.h, строка 22 · function

```
SDMXFixturePatchListToolbar::SLATE_BEGIN_ARGS(SDMXFixturePatchListToolbar)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-867668"></a>

## SDMXFixturePatchListToolbar::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.h, строка 26 · prototype

```
SDMXFixturePatchListToolbar::SLATE_EVENT(FSimpleDelegate,OnSearchChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Executed when the search changed
```

<a id="sym-867669"></a>

## SDMXFixturePatchListToolbar::FilterItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.h, строка 34 · prototype

```
TArray<TSharedPtr<FDMXFixturePatchListItem>> SDMXFixturePatchListToolbar::FilterItems(const TArray<TSharedPtr<FDMXFixturePatchListItem>> & Items)
```

[Разбор связанной реализации](symbols-0868.md#sym-867657)

Комментарий исходника

```
Filters items according to the state of the search bar
```

<a id="sym-867670"></a>

## SDMXFixturePatchListToolbar::GenerateFixtureTypeDropdownMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.h, строка 38 · prototype

```
TSharedRef<SWidget> SDMXFixturePatchListToolbar::GenerateFixtureTypeDropdownMenu()
```

[Разбор связанной реализации](symbols-0868.md#sym-867663)

Комментарий исходника

```
Generates the 'Add MVR Fixture' Dropdown Menu
```

<a id="sym-867671"></a>

## SDMXFixturePatchListToolbar::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.h, строка 41 · prototype

```
void SDMXFixturePatchListToolbar::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0868.md#sym-867665)

Комментарий исходника

```
Called when the Search Text changed
```

<a id="sym-867672"></a>

## SDMXFixturePatchListToolbar::OnShowConflictsOnlyCheckStateChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatchListToolbar.h, строка 44 · prototype

```
void SDMXFixturePatchListToolbar::OnShowConflictsOnlyCheckStateChanged(const ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-0868.md#sym-867666)

Комментарий исходника

```
Called when the Check State of the 'Show Conflicts Only' Check Box changed
```

<a id="sym-867673"></a>

## SDMXFixturePatcher::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 34 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXFixturePatcher::Construct(const FArguments & InArgs)
```

AST · строки 34–131

```
36 Записывает в DMXEditorPtr значение InArgs._DMXEditor
37 Если (!DMXEditorPtr.IsValid())
39   Завершает вызов без значения
42 Записывает в SharedData значение DMXEditorPtr.Pin()->GetFixturePatchSharedData()
44 Объявляет — const TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal);
47 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical);
50 Объявляет — const FLinearColor BackgroundTint(0.6f, 0.6f, 0.6f, 1.0f);
51 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Left) .ToolTipText(this, &SDMXFixturePatcher::GetTooltipText) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .BorderBackgroundColor(BackgroundTint) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) [ CreateToolbar() ] ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SAssignNew(PatchedUniverseHorizontalScrollBox, SScrollBox) .Orientation(EOrientation::Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) +SScrollBox::Slot() .FillSize(1.f) [ SAssignNew(PatchedUniverseVerticalScrollBox, SScrollBox) .Orientation(EOrientation::Orient_Vertical) .ExternalScrollbar(VerticalScrollBar) ] ] + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] + SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ] ] ]
109 Вызывает SharedData->OnFixturePatchSelectionChanged.AddSP(this, &SDMXFixturePatcher::OnFixturePatchSelectionChanged)
110 Вызывает SharedData->OnUniverseSelectionChanged.AddSP(this, &SDMXFixturePatcher::OnUniverseSelectionChanged)
113 Объявляет — UDMXLibrary* Library = GetDMXLibrary();
114 Вызывает check(Library)
117 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXFixturePatcher::OnFixtureTypeChanged)
118 Вызывает Library->GetOnEntitiesAdded().AddSP(this, &SDMXFixturePatcher::OnEntitiesAddedOrRemoved)
119 Вызывает Library->GetOnEntitiesRemoved().AddSP(this, &SDMXFixturePatcher::OnEntitiesAddedOrRemoved)
121 Объявляет — TArray<UDMXEntityFixturePatch*> Patches = Library->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
122 Объявляет — UDMXEntityFixturePatch** ExistingPatchPtr = Patches.FindByPredicate([&](UDMXEntityFixturePatch* Patch) { return Patch->GetUniverseID() == SharedData->GetSelectedUniverse(); });
125 Если (!ExistingPatchPtr && Patches.Num() > 0)
127   Вызывает SharedData->SelectUniverse(Patches[0]->GetUniverseID())
130 Вызывает ShowSelectedUniverse()
```

<a id="sym-867674"></a>

## SDMXFixturePatcher::Construct::__anon14746e090102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 122 · function

```
SDMXFixturePatcher::Construct::__anon14746e090102(UDMXEntityFixturePatch* Patch)
```

Лямбда AST · строки 122–124

```
122 Захват лямбды — [&]
123 Возвращает Patch->GetUniverseID() == SharedData->GetSelectedUniverse()
```

<a id="sym-867675"></a>

## SDMXFixturePatcher::RefreshFromProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 134 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXFixturePatcher::RefreshFromProperties()
```

Выполняет присваивание RefreshFixturePatchState из EDMXRefreshFixturePatcherState::RefreshFromProperties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в RefreshFixturePatchState значение EDMXRefreshFixturePatcherState::RefreshFromProperties
```

<a id="sym-867676"></a>

## SDMXFixturePatcher::RefreshFromLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 139 · function

```
void SDMXFixturePatcher::RefreshFromLibrary()
```

Выполняет присваивание RefreshFixturePatchState из EDMXRefreshFixturePatcherState::RefreshFromLibrary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в RefreshFixturePatchState значение EDMXRefreshFixturePatcherState::RefreshFromLibrary
```

<a id="sym-867677"></a>

## SDMXFixturePatcher::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 144 · function

```
void SDMXFixturePatcher::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 144–175

```
147 Если (RefreshFixturePatchState != EDMXRefreshFixturePatcherState::NoRefreshRequested)
149   Если (IsUniverseSelectionEnabled())
151     Вызывает ShowSelectedUniverse()
153   Иначе
155     Вызывает ShowAllPatchedUniverses()
158   Записывает в RefreshFixturePatchState значение EDMXRefreshFixturePatcherState::NoRefreshRequested
162 Если (UniverseToSetNextTick != INDEX_NONE)
164   Вызывает SharedData->SelectUniverse(UniverseToSetNextTick)
165   Записывает в UniverseToSetNextTick значение INDEX_NONE
167   Перебор — for (const TTuple<int32, TSharedPtr<SDMXPatchedUniverse>>& UniverseToWidgetPair : PatchedUniversesByID)
169     Если (UniverseToWidgetPair.Value.IsValid())
171       Вызывает UniverseToWidgetPair.Value->RequestRefresh()
```

<a id="sym-867678"></a>

## SDMXFixturePatcher::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 177 · function

```
FReply SDMXFixturePatcher::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 177–191

```
179 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
180 Если (!Operation.IsValid())
182   Возвращает FReply::Unhandled()
185 Если (TSharedPtr<FDMXEntityDragDropOperation> EntityDragDropOp = DragDropEvent.GetOperationAs<FDMXEntityDragDropOperation>())
187   Возвращает FReply::Handled().EndDragDrop()
190 Возвращает FReply::Unhandled()
```

<a id="sym-867679"></a>

## SDMXFixturePatcher::CreateToolbar

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 193 · function

```
TSharedRef<SWidget> SDMXFixturePatcher::CreateToolbar()
```

AST · строки 193–295

```
195 Объявляет — TSharedPtr<FUICommandList> CommandList = nullptr;
196 Объявляет — FToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None);
198 Вызывает ToolbarBuilder.BeginSection("UniverseSelection")
200 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .Padding(4.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .MinDesiredWidth(75.0f) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .IsEnabled(this, &SDMXFixturePatcher::IsUniverseSelectionEnabled) .Text(LOCTEXT("UniverseSelectorLabel", "Local Universe")) ] )
214 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .Padding(4.f, 0.f) .MinDesiredWidth(210.0f) .MaxDesiredWidth(420.0f) [ SNew(SSpinBox<int32>) .SliderExponent(1000.0f) .MinSliderValue(0) .MaxSliderValue(DMX_MAX_UNIVERSE - 1) .MinValue(0) .MaxValue(DMX_MAX_UNIVERSE - 1) .IsEnabled(this, &SDMXFixturePatcher::IsUniverseSelectionEnabled) .Value(this, &SDMXFixturePatcher::GetSelectedUniverse) .OnValueChanged(this, &SDMXFixturePatcher::SelectUniverse) ] )
232 Вызывает ToolbarBuilder.EndSection()
234 Вызывает ToolbarBuilder.BeginSection("ExpandedSettings")
236 Вызывает ToolbarBuilder.AddWidget( SAssignNew(ShowAllUniversesCheckBox, SCheckBox) .IsChecked(false) .OnCheckStateChanged(this, &SDMXFixturePatcher::OnToggleDisplayAllUniverses) [ SNew(STextBlock) .Margin(FMargin(4.f, 0.f)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("ShowAllPatchedUniversesLabel", "Show all patched Universes")) ] )
248 Вызывает ToolbarBuilder.AddSeparator()
250 Объявляет — const UDMXEditorSettings* DMXEditorSettings = GetDefault<UDMXEditorSettings>();
251 Объявляет — const ECheckBoxState InitialDMXMonitorEnabledCheckBoxState = DMXEditorSettings->FixturePatcherSettings.bMonitorEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
253 Вызывает ToolbarBuilder.AddWidget( SAssignNew(EnableDMXMonitorCheckBox, SCheckBox) .IsChecked(InitialDMXMonitorEnabledCheckBoxState) .OnCheckStateChanged(this, &SDMXFixturePatcher::OnToggleDMXMonitorEnabled) [ SNew(STextBlock) .Margin(FMargin(4.f, 0.f)) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("EnableInputMonitorLabel", "Monitor DMX Inputs")) .ToolTipText(LOCTEXT("EnableInputMonitorTooltip", "If checked, monitors DMX Input Ports used in this DMX Library")) ] )
266 Вызывает ToolbarBuilder.EndSection()
268 Объявляет — const TSharedRef<SWidget> Toolbar = SNew(SHorizontalBox) // Toolbar menu + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ ToolbarBuilder.MakeWidget() ] // Settings button + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") // Use the tool bar item style for this button .OnGetMenuContent(this, &SDMXFixturePatcher::CreateSettingsMenu) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ];
294 Возвращает Toolbar
```

<a id="sym-867680"></a>

## SDMXFixturePatcher::CreateSettingsMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 297 · function

```
TSharedRef<SWidget> SDMXFixturePatcher::CreateSettingsMenu()
```

AST · строки 297–346

```
299 Объявляет — constexpr bool bCloseMenuWindowAfterMenuSelection = true;
300 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuWindowAfterMenuSelection, nullptr);
302 Вызывает MenuBuilder.BeginSection("PatchNameSection", LOCTEXT("PatchNameSectionLabel", "Displayed Patch Name"))
304 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FixtureID", "Fixture ID"), LOCTEXT("FixtureIDTooltip", "Displays the Fixture IDs of the Patches"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDMXFixturePatcher::SelectFixturePatchNameDisplayMode, EDMXFixturePatcherNameDisplayMode::FixtureID), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXFixturePatcher::IsUsingFixturePatchNameDisplayMode, EDMXFixturePatcherNameDisplayMode::FixtureID) ), NAME_None, EUserInterfaceActionType::RadioButton )
317 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisplayName", "Patch Name"), LOCTEXT("DisplayNameTooltip", "Displays the Names of the Patches"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDMXFixturePatcher::SelectFixturePatchNameDisplayMode, EDMXFixturePatcherNameDisplayMode::FixturePatchName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXFixturePatcher::IsUsingFixturePatchNameDisplayMode, EDMXFixturePatcherNameDisplayMode::FixturePatchName) ), NAME_None, EUserInterfaceActionType::RadioButton )
330 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FixtureIDAndName", "Fixture ID and Patch Name"), LOCTEXT("FixtureIDAndNameTooltip", "Displays the Fixture IDs and Names of the Patches"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDMXFixturePatcher::SelectFixturePatchNameDisplayMode, EDMXFixturePatcherNameDisplayMode::FixtureIDAndFixturePatchName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXFixturePatcher::IsUsingFixturePatchNameDisplayMode, EDMXFixturePatcherNameDisplayMode::FixtureIDAndFixturePatchName) ), NAME_None, EUserInterfaceActionType::RadioButton )
343 Вызывает MenuBuilder.EndSection()
345 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-867681"></a>

## SDMXFixturePatcher::SelectFixturePatchNameDisplayMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 348 · function

```
void SDMXFixturePatcher::SelectFixturePatchNameDisplayMode(EDMXFixturePatcherNameDisplayMode DisplayMode)
```

AST · строки 348–353

```
350 Объявляет — UDMXEditorSettings* EditorSettings = GetMutableDefault<UDMXEditorSettings>();
351 Записывает в EditorSettings->FixturePatcherSettings.FixturePatchNameDisplayMode значение DisplayMode
352 Вызывает EditorSettings->SaveConfig()
```

<a id="sym-867682"></a>

## SDMXFixturePatcher::IsUsingFixturePatchNameDisplayMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 355 · function

```
bool SDMXFixturePatcher::IsUsingFixturePatchNameDisplayMode(EDMXFixturePatcherNameDisplayMode DisplayMode) const
```

AST · строки 355–359

```
357 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
358 Возвращает DisplayMode == EditorSettings->FixturePatcherSettings.FixturePatchNameDisplayMode
```

<a id="sym-867683"></a>

## SDMXFixturePatcher::OnDragEnterChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 361 · function

```
void SDMXFixturePatcher::OnDragEnterChannel(int32 UniverseID,int32 ChannelID,const FDragDropEvent & DragDropEvent)
```

Передаёт управление OnDropOntoChannel с аргументами UniverseID, ChannelID, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 361–365

```
364 Вызывает OnDropOntoChannel(UniverseID, ChannelID, DragDropEvent)
```

<a id="sym-867684"></a>

## SDMXFixturePatcher::OnDropOntoChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 367 · function

```
FReply SDMXFixturePatcher::OnDropOntoChannel(int32 UniverseID,int32 ChannelID,const FDragDropEvent & DragDropEvent)
```

AST · строки 367–450

```
369 Объявляет — const TMap<TSharedRef<FDMXFixturePatchNode>, int64> DraggedNodesToAbsoluteChannelOffsetMap = GetDraggedNodesToAbsoluteChannelOffsetMap(DragDropEvent);
370 Если (DraggedNodesToAbsoluteChannelOffsetMap.IsEmpty())
372   Возвращает FReply::Handled().EndDragDrop()
375 Объявляет — int32 PadOffset = 0;
376 Перебор — for (const TTuple<TSharedRef<FDMXFixturePatchNode>, int64>& DraggedNodesToChannelOffsetPair : DraggedNodesToAbsoluteChannelOffsetMap)
378   Объявляет — const TSharedRef<FDMXFixturePatchNode>& PatchedNode = DraggedNodesToChannelOffsetPair.Key;
380   Если (UDMXEntityFixturePatch* FixturePatch = DraggedNodesToChannelOffsetPair.Key->GetFixturePatch().Get())
382     Объявляет — const int32 ChannelSpan = FixturePatch->GetChannelSpan();
383     Объявляет — const int32 AbsoluteOffset = DraggedNodesToChannelOffsetPair.Value + PadOffset;
385     Объявляет — int32 NewUniverseID = UniverseID;
386     Объявляет — int32 DesiredStartingChannel = ChannelID;
387     Если (IsUniverseSelectionEnabled())
390       Если (FixturePatch->GetUniverseID() != UniverseID)
392         Переходит к следующей итерации — continue;
395       Записывает в DesiredStartingChannel значение ChannelID - AbsoluteOffset % DMX_MAX_ADDRESS
397     Иначе
399       Объявляет — int64 AbsoluteDesiredStartingChannel = UniverseID * DMX_MAX_ADDRESS + ChannelID - AbsoluteOffset;
402       Объявляет — int32 DesiredUniverse = AbsoluteDesiredStartingChannel / DMX_MAX_ADDRESS;
403       Если (DesiredUniverse < 1)
405         Записывает в DesiredUniverse значение 1
406         Записывает в AbsoluteDesiredStartingChannel значение ChannelID - AbsoluteOffset % DMX_MAX_ADDRESS
408       Иначе
408         Если (DesiredUniverse > DMX_MAX_UNIVERSE)
410           Записывает в DesiredUniverse значение DMX_MAX_UNIVERSE
411           Записывает в AbsoluteDesiredStartingChannel значение DMX_MAX_UNIVERSE * DMX_MAX_ADDRESS - ChannelSpan + 1
413         Иначе
415           Записывает в NewUniverseID значение DesiredUniverse
419       Если (NewUniverseID != PatchedNode->GetUniverseID())
421         Объявляет — const TSharedPtr<SDMXPatchedUniverse>* OldUniverseWidgetPtr = PatchedUniversesByID.Find(PatchedNode->GetUniverseID());
422         Если (OldUniverseWidgetPtr)
424           Вызывает (*OldUniverseWidgetPtr)->Remove(PatchedNode)
425           Вызывает (*OldUniverseWidgetPtr)->RequestRefresh()
429       Записывает в DesiredStartingChannel значение AbsoluteDesiredStartingChannel % DMX_MAX_ADDRESS
432     Объявляет — const int32 NewStartingChannel = ClampStartingChannel(DesiredStartingChannel, ChannelSpan);
433     Вызывает DraggedNodesToChannelOffsetPair.Key->SetAddresses(NewUniverseID, NewStartingChannel, ChannelSpan)
435     Объявляет — const TSharedPtr<SDMXPatchedUniverse>* UniverseWidgetPtr = PatchedUniversesByID.Find(NewUniverseID);
436     Если (!UniverseWidgetPtr)
438       Вызывает AddUniverse(NewUniverseID)
439       Записывает в UniverseWidgetPtr значение &PatchedUniversesByID.FindChecked(NewUniverseID)
441     Вызывает check(UniverseWidgetPtr)
442     Вызывает (*UniverseWidgetPtr)->FindOrAdd(DraggedNodesToChannelOffsetPair.Key)
445     Записывает в PadOffset значение FMath::Min(PadOffset, DesiredStartingChannel - NewStartingChannel)
449 Возвращает FReply::Handled().EndDragDrop()
```

<a id="sym-867685"></a>

## SDMXFixturePatcher::GetDraggedNodesToAbsoluteChannelOffsetMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 452 · function

```
TMap<TSharedRef<FDMXFixturePatchNode>,int64> SDMXFixturePatcher::GetDraggedNodesToAbsoluteChannelOffsetMap(const FDragDropEvent & DragDropEvent) const
```

AST · строки 452–490

```
454 Объявляет — TMap<TSharedRef<FDMXFixturePatchNode>, int64> DraggedNodesToAbsoluteChannelOffsetMap;
456 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
457 Если (!Operation.IsValid())
459   Возвращает DraggedNodesToAbsoluteChannelOffsetMap
462 Объявляет — const TSharedPtr<FDMXEntityFixturePatchDragDropOperation> FixturePatchDragDropOp = DragDropEvent.GetOperationAs<FDMXEntityFixturePatchDragDropOperation>();
463 Если (!FixturePatchDragDropOp.IsValid())
465   Возвращает DraggedNodesToAbsoluteChannelOffsetMap
468 Объявляет — const TMap<TWeakObjectPtr<UDMXEntityFixturePatch>, int64>& FixturePatchToAbsoluteChannelOffsetMap = FixturePatchDragDropOp->GetFixturePatchToAbsoluteChannelOffsetMap();
469 Перебор — for (const TTuple<TWeakObjectPtr<UDMXEntityFixturePatch>, int64>& FixturePatchToAbsoluteChannelOffsetPair : FixturePatchToAbsoluteChannelOffsetMap)
471   Объявляет — UDMXEntityFixturePatch* FixturePatch = FixturePatchToAbsoluteChannelOffsetPair.Key.Get();
472   Если (!FixturePatch)
474     Переходит к следующей итерации — continue;
477   Объявляет — TSharedPtr<FDMXFixturePatchNode> DraggedNode = FindPatchNode(FixturePatch);
478   Если (!DraggedNode.IsValid())
480     Записывает в DraggedNode значение FDMXFixturePatchNode::Create(DMXEditorPtr, FixturePatch)
483   Если (DraggedNode.IsValid())
485     Вызывает DraggedNodesToAbsoluteChannelOffsetMap.Add(DraggedNode.ToSharedRef(), FixturePatchToAbsoluteChannelOffsetPair.Value)
489 Возвращает DraggedNodesToAbsoluteChannelOffsetMap
```

<a id="sym-867686"></a>

## SDMXFixturePatcher::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 492 · function

```
void SDMXFixturePatcher::PostUndo(bool bSuccess)
```

AST · строки 492–501

```
494 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
495 Если (DMXLibrary)
497   Вызывает DMXLibrary->Modify()
500 Вызывает RefreshFromLibrary()
```

<a id="sym-867687"></a>

## SDMXFixturePatcher::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 503 · function

```
void SDMXFixturePatcher::PostRedo(bool bSuccess)
```

Передаёт управление RefreshFromLibrary без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает RefreshFromLibrary()
```

<a id="sym-867688"></a>

## SDMXFixturePatcher::FindPatchNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 508 · function

```
TSharedPtr<FDMXFixturePatchNode> SDMXFixturePatcher::FindPatchNode(const TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) const
```

AST · строки 508–522

```
510 Объявляет — TSharedPtr<FDMXFixturePatchNode> ExistingNode;
511 Перебор — for (const TPair<int32, TSharedPtr<SDMXPatchedUniverse>>& UniverseByID : PatchedUniversesByID)
513   Записывает в ExistingNode значение UniverseByID.Value->FindPatchNode(FixturePatch)
515   Если (ExistingNode.IsValid())
517     Возвращает ExistingNode
521 Возвращает nullptr
```

<a id="sym-867689"></a>

## SDMXFixturePatcher::FindPatchNodeOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 524 · function

```
TSharedPtr<FDMXFixturePatchNode> SDMXFixturePatcher::FindPatchNodeOfType(UDMXEntityFixtureType * Type,const TSharedPtr<FDMXFixturePatchNode> & IgoredNode) const
```

AST · строки 524–534

```
526 Если (Type)
528   Если (const TPair<int32, TSharedPtr<SDMXPatchedUniverse>>* UniverseByID = PatchedUniversesByID.FindArbitraryElement())
530     Возвращает UniverseByID->Value->FindPatchNodeOfType(Type, IgoredNode)
533 Возвращает nullptr
```

<a id="sym-867690"></a>

## SDMXFixturePatcher::OnEntitiesAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 536 · function

```
void SDMXFixturePatcher::OnEntitiesAddedOrRemoved(UDMXLibrary * DMXLibrary,TArray<UDMXEntity * > Entities)
```

AST · строки 536–542

```
538 Если (DMXLibrary == GetDMXLibrary())
540   Вызывает RefreshFromLibrary()
```

<a id="sym-867691"></a>

## SDMXFixturePatcher::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 544 · function

```
void SDMXFixturePatcher::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

Передаёт управление RefreshFromLibrary без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает RefreshFromLibrary()
```

<a id="sym-867692"></a>

## SDMXFixturePatcher::OnFixturePatchSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 549 · function

```
void SDMXFixturePatcher::OnFixturePatchSelectionChanged()
```

AST · строки 549–568

```
551 Объявляет — const int32 SelectedUniverse = SharedData->GetSelectedUniverse();
552 Если (PatchedUniversesByID.Contains(SelectedUniverse))
554   Завершает вызов без значения
557 Объявляет — const TSharedPtr<SDMXPatchedUniverse>* const UniverseWidgetPtr = PatchedUniversesByID.Find(SelectedUniverse);
558 Если (IsUniverseSelectionEnabled() || !UniverseWidgetPtr)
561   Вызывает ShowSelectedUniverse()
563 Иначе
565   Вызывает PatchedUniverseHorizontalScrollBox->ScrollDescendantIntoView(*UniverseWidgetPtr)
566   Вызывает PatchedUniverseVerticalScrollBox->ScrollDescendantIntoView(*UniverseWidgetPtr)
```

<a id="sym-867693"></a>

## SDMXFixturePatcher::OnUniverseSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 570 · function

```
void SDMXFixturePatcher::OnUniverseSelectionChanged()
```

AST · строки 570–581

```
572 Если (IsUniverseSelectionEnabled())
574   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXFixturePatcher::ShowSelectedUniverse))
576 Иначе
578   Объявляет — constexpr bool bReconstructWidgets = false;
579   Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXFixturePatcher::ShowAllPatchedUniverses, bReconstructWidgets))
```

<a id="sym-867694"></a>

## SDMXFixturePatcher::SelectUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 583 · function

```
void SDMXFixturePatcher::SelectUniverse(int32 NewUniverseID)
```

AST · строки 583–586

```
585 Записывает в UniverseToSetNextTick значение FMath::Clamp(NewUniverseID, 1, DMX_MAX_UNIVERSE)
```

<a id="sym-867695"></a>

## SDMXFixturePatcher::GetSelectedUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 588 · function

```
int32 SDMXFixturePatcher::GetSelectedUniverse() const
```

AST · строки 588–592

```
590 Вызывает check(SharedData.IsValid())
591 Возвращает UniverseToSetNextTick != INDEX_NONE ? UniverseToSetNextTick : SharedData->GetSelectedUniverse()
```

<a id="sym-867696"></a>

## SDMXFixturePatcher::ShowSelectedUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 594 · function

```
void SDMXFixturePatcher::ShowSelectedUniverse()
```

AST · строки 594–618

```
596 Вызывает PatchedUniverseVerticalScrollBox->ClearChildren()
597 Вызывает PatchedUniversesByID.Reset()
599 Объявляет — const int32 SelectedUniverseID = GetSelectedUniverse();
600 Объявляет — const TSharedRef<SDMXPatchedUniverse> NewPatchedUniverse = SNew(SDMXPatchedUniverse) .DMXEditor(DMXEditorPtr) .UniverseID(SelectedUniverseID) .OnDragEnterChannel(this, &SDMXFixturePatcher::OnDragEnterChannel) .OnDropOntoChannel(this, &SDMXFixturePatcher::OnDropOntoChannel);
607 Операция — PatchedUniverseVerticalScrollBox->AddSlot() .Padding(FMargin(0.0f, 3.0f, 0.0f, 12.0f)) [ NewPatchedUniverse ]
613 Вызывает PatchedUniversesByID.Add(SelectedUniverseID, NewPatchedUniverse)
616 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
617 Вызывает SetDMXMonitorEnabled(DMXEditorSettings->FixturePatcherSettings.bMonitorEnabled)
```

<a id="sym-867697"></a>

## SDMXFixturePatcher::ShowAllPatchedUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 620 · function

```
void SDMXFixturePatcher::ShowAllPatchedUniverses(bool bForceReconstructWidget)
```

AST · строки 620–697

```
622 Вызывает check(PatchedUniverseHorizontalScrollBox.IsValid() && PatchedUniverseVerticalScrollBox.IsValid())
624 Если (bForceReconstructWidget)
626   Вызывает PatchedUniverseVerticalScrollBox->ClearChildren()
627   Вызывает PatchedUniversesByID.Reset()
630 Объявляет — UDMXLibrary* Library = GetDMXLibrary();
631 Если (Library)
633   Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches = Library->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
636   Вызывает FixturePatches.Sort([](const UDMXEntityFixturePatch& Patch, const UDMXEntityFixturePatch& Other) { return Patch.GetUniverseID() < Other.GetUniverseID(); })
641   Перебор — for(UDMXEntityFixturePatch* Patch : FixturePatches)
643     Вызывает check(Patch)
646     Если (Patch->GetUniverseID() < 0)
648       Переходит к следующей итерации — continue;
651     Если (!PatchedUniversesByID.Contains(Patch->GetUniverseID()))
653       Вызывает AddUniverse(Patch->GetUniverseID())
657   Объявляет — TMap<int32, TSharedPtr<SDMXPatchedUniverse>> CachedPatchedUniversesByID = PatchedUniversesByID;
658   Перебор — for (const TPair<int32, TSharedPtr<SDMXPatchedUniverse>>& UniverseByIDKvp : CachedPatchedUniversesByID)
660     Вызывает check(UniverseByIDKvp.Value.IsValid())
662     Если (UniverseByIDKvp.Value->GetPatchedNodes().Num() == 0)
665       Вызывает PatchedUniversesByID.Remove(UniverseByIDKvp.Key)
666       Вызывает PatchedUniverseVerticalScrollBox->RemoveSlot(UniverseByIDKvp.Value.ToSharedRef())
671   Объявляет — TArray<int32> UniverseIDs;
672   Вызывает PatchedUniversesByID.GetKeys(UniverseIDs)
673   Вызывает UniverseIDs.Sort([](int32 FirstID, int32 SecondID) { return FirstID > SecondID; })
677   Объявляет — int32 LastPatchedUniverseID = 0;
678   Если (UniverseIDs.Num() > 0)
680     Записывает в LastPatchedUniverseID значение UniverseIDs[0]
683   Объявляет — int32 FirstEmptyUniverse = LastPatchedUniverseID + 1;
684   Вызывает AddUniverse(FirstEmptyUniverse)
686   Объявляет — const int32 SelectedUniverse = SharedData->GetSelectedUniverse();
687   Если (PatchedUniversesByID.Contains(SelectedUniverse))
689     Вызывает PatchedUniverseHorizontalScrollBox->ScrollDescendantIntoView(PatchedUniversesByID[SelectedUniverse])
690     Вызывает PatchedUniverseVerticalScrollBox->ScrollDescendantIntoView(PatchedUniversesByID[SelectedUniverse])
695 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
696 Вызывает SetDMXMonitorEnabled(DMXEditorSettings->FixturePatcherSettings.bMonitorEnabled)
```

<a id="sym-867698"></a>

## SDMXFixturePatcher::ShowAllPatchedUniverses::__anon14746e090202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 636 · function

```
SDMXFixturePatcher::ShowAllPatchedUniverses::__anon14746e090202(const UDMXEntityFixturePatch& Patch, const UDMXEntityFixturePatch& Other)
```

Лямбда AST · строки 636–638

```
636 Захват лямбды — []
637 Возвращает Patch.GetUniverseID() < Other.GetUniverseID()
```

<a id="sym-867699"></a>

## SDMXFixturePatcher::ShowAllPatchedUniverses::__anon14746e090302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 673 · function

```
SDMXFixturePatcher::ShowAllPatchedUniverses::__anon14746e090302(int32 FirstID, int32 SecondID)
```

Лямбда AST · строки 673–675

```
673 Захват лямбды — []
674 Возвращает FirstID > SecondID
```

<a id="sym-867700"></a>

## SDMXFixturePatcher::AddUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 699 · function

```
void SDMXFixturePatcher::AddUniverse(int32 UniverseID)
```

AST · строки 699–715

```
701 Объявляет — TSharedRef<SDMXPatchedUniverse> PatchedUniverse = SNew(SDMXPatchedUniverse) .DMXEditor(DMXEditorPtr) .UniverseID(UniverseID) .OnDragEnterChannel(this, &SDMXFixturePatcher::OnDragEnterChannel) .OnDropOntoChannel(this, &SDMXFixturePatcher::OnDropOntoChannel);
708 Операция — PatchedUniverseVerticalScrollBox->AddSlot() .Padding(FMargin(0.0f, 3.0f, 0.0f, 12.0f)) [ PatchedUniverse ]
714 Вызывает PatchedUniversesByID.Add(UniverseID, PatchedUniverse)
```

<a id="sym-867701"></a>

## SDMXFixturePatcher::OnToggleDisplayAllUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 717 · function

```
void SDMXFixturePatcher::OnToggleDisplayAllUniverses(ECheckBoxState CheckboxState)
```

AST · строки 717–736

```
719 Объявляет — const int32 SelectedUniverse = SharedData->GetSelectedUniverse();
721 Выбор ветви — switch (ShowAllUniversesCheckBox->GetCheckedState())
723   Ветка ECheckBoxState::Checked
724     Вызывает ShowAllPatchedUniverses()
725     Завершает вызов без значения
727   Ветка ECheckBoxState::Unchecked
728     Вызывает SelectUniverse(SelectedUniverse)
729     Вызывает ShowSelectedUniverse()
730     Завершает вызов без значения
732   Ветка ECheckBoxState::Undetermined
733   Ветка default
734     Вызывает checkNoEntry()
```

<a id="sym-867702"></a>

## SDMXFixturePatcher::SetDMXMonitorEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 738 · function

```
void SDMXFixturePatcher::SetDMXMonitorEnabled(bool bEnabled)
```

AST · строки 738–748

```
740 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
741 Записывает в DMXEditorSettings->FixturePatcherSettings.bMonitorEnabled значение bEnabled
742 Вызывает DMXEditorSettings->SaveConfig()
744 Перебор — for (const TTuple<int32, TSharedPtr<SDMXPatchedUniverse>>& UniverseToWidgetPair : PatchedUniversesByID)
746   Вызывает UniverseToWidgetPair.Value->SetMonitorInputsEnabled(bEnabled)
```

<a id="sym-867703"></a>

## SDMXFixturePatcher::OnToggleDMXMonitorEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 750 · function

```
void SDMXFixturePatcher::OnToggleDMXMonitorEnabled(ECheckBoxState CheckboxState)
```

AST · строки 750–766

```
752 Выбор ветви — switch (EnableDMXMonitorCheckBox->GetCheckedState())
754   Ветка ECheckBoxState::Checked
755     Вызывает SetDMXMonitorEnabled(true)
756     Завершает вызов без значения
758   Ветка ECheckBoxState::Unchecked
759     Вызывает SetDMXMonitorEnabled(false)
760     Завершает вызов без значения
762   Ветка ECheckBoxState::Undetermined
763   Ветка default
764     Вызывает checkNoEntry()
```

<a id="sym-867704"></a>

## SDMXFixturePatcher::IsUniverseSelectionEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 768 · function

```
bool SDMXFixturePatcher::IsUniverseSelectionEnabled() const
```

AST · строки 768–786

```
770 Вызывает check(ShowAllUniversesCheckBox.IsValid())
772 Выбор ветви — switch (ShowAllUniversesCheckBox->GetCheckedState())
774   Ветка ECheckBoxState::Checked
775     Возвращает false
777   Ветка ECheckBoxState::Unchecked
778     Возвращает true
780   Ветка ECheckBoxState::Undetermined
781   Ветка default
782     Вызывает checkNoEntry()
785 Возвращает false
```

<a id="sym-867705"></a>

## SDMXFixturePatcher::HasAnyPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 788 · function

```
bool SDMXFixturePatcher::HasAnyPorts() const
```

AST · строки 788–798

```
790 Объявляет — UDMXLibrary* Library = GetDMXLibrary();
791 Если (Library)
793   Объявляет — const bool bHasAnyPorts = Library->GetInputPorts().Num() > 0 || Library->GetOutputPorts().Num() > 0;
795   Возвращает bHasAnyPorts
797 Возвращает false
```

<a id="sym-867706"></a>

## SDMXFixturePatcher::GetTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 800 · function

```
FText SDMXFixturePatcher::GetTooltipText() const
```

AST · строки 800–808

```
802 Если (!HasAnyPorts())
804   Возвращает LOCTEXT("NoPortsTooltip", "No ports available. Please create ports in Project Settings -> Plugins -> DMX.")
807 Возвращает FText::GetEmpty()
```

<a id="sym-867707"></a>

## SDMXFixturePatcher::ClampStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 810 · function

```
int32 SDMXFixturePatcher::ClampStartingChannel(int32 StartingChannel,int32 ChannelSpan) const
```

AST · строки 810–823

```
812 Если (StartingChannel < 1)
814   Записывает в StartingChannel значение 1
817 Если (StartingChannel + ChannelSpan > DMX_UNIVERSE_SIZE)
819   Записывает в StartingChannel значение DMX_UNIVERSE_SIZE - ChannelSpan + 1
822 Возвращает StartingChannel
```

<a id="sym-867708"></a>

## SDMXFixturePatcher::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.cpp, строка 825 · function

```
UDMXLibrary * SDMXFixturePatcher::GetDMXLibrary() const
```

AST · строки 825–832

```
827 Если (TSharedPtr<FDMXEditor> DMXEditor = DMXEditorPtr.Pin())
829   Возвращает DMXEditor->GetDMXLibrary()
831 Возвращает nullptr
```

<a id="sym-867709"></a>

## SDMXFixturePatcher::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 36 · function

```
SDMXFixturePatcher::SLATE_BEGIN_ARGS(SDMXFixturePatcher)
```

AST · строки 36–38

```
37 Инициализирует — : _DMXEditor(nullptr)
38 Пустое тело функции.
```

<a id="sym-867710"></a>

## SDMXFixturePatcher::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 40 · prototype

```
SDMXFixturePatcher::SLATE_ARGUMENT(TWeakPtr<FDMXEditor>,DMXEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-867711"></a>

## SDMXFixturePatcher::RefreshFromProperties

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 48 · prototype

```
void SDMXFixturePatcher::RefreshFromProperties()
```

Комментарий исходника

```
Refreshes the whole view from properties, does not consider changes in the library
```

<a id="sym-867712"></a>

## SDMXFixturePatcher::RefreshFromLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 51 · prototype

```
void SDMXFixturePatcher::RefreshFromLibrary()
```

[Разбор связанной реализации](symbols-0868.md#sym-867676)

Комментарий исходника

```
Refreshes the whole view from the library, considers library changes
```

<a id="sym-867713"></a>

## SDMXFixturePatcher::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 55 · prototype

```
void SDMXFixturePatcher::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0868.md#sym-867677)

Комментарий исходника

```
Begin SWidget Interface
```

<a id="sym-867714"></a>

## SDMXFixturePatcher::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 56 · prototype

```
FReply SDMXFixturePatcher::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867678)

<a id="sym-867715"></a>

## SDMXFixturePatcher::CreateToolbar

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 61 · prototype

```
TSharedRef<SWidget> SDMXFixturePatcher::CreateToolbar()
```

[Разбор связанной реализации](symbols-0868.md#sym-867679)

<a id="sym-867716"></a>

## SDMXFixturePatcher::CreateSettingsMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 64 · prototype

```
TSharedRef<SWidget> SDMXFixturePatcher::CreateSettingsMenu()
```

[Разбор связанной реализации](symbols-0868.md#sym-867680)

Комментарий исходника

```
Creates the settings menu
```

<a id="sym-867717"></a>

## SDMXFixturePatcher::SelectFixturePatchNameDisplayMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 67 · prototype

```
void SDMXFixturePatcher::SelectFixturePatchNameDisplayMode(EDMXFixturePatcherNameDisplayMode DisplayMode)
```

[Разбор связанной реализации](symbols-0868.md#sym-867681)

Комментарий исходника

```
Selects the fixture patch name display mode
```

<a id="sym-867718"></a>

## SDMXFixturePatcher::IsUsingFixturePatchNameDisplayMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 70 · prototype

```
bool SDMXFixturePatcher::IsUsingFixturePatchNameDisplayMode(EDMXFixturePatcherNameDisplayMode DisplayMode) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867682)

Комментарий исходника

```
Returns true if the widget is currently using specified name display mode
```

<a id="sym-867719"></a>

## SDMXFixturePatcher::OnDragEnterChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 73 · prototype

```
void SDMXFixturePatcher::OnDragEnterChannel(int32 UniverseID,int32 ChannelID,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867683)

Комментарий исходника

```
Called when drag enters a channel
```

<a id="sym-867720"></a>

## SDMXFixturePatcher::OnDropOntoChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 76 · prototype

```
FReply SDMXFixturePatcher::OnDropOntoChannel(int32 UniverseID,int32 ChannelID,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867684)

Комментарий исходника

```
Called when drag dropped onto a channel
```

<a id="sym-867721"></a>

## SDMXFixturePatcher::GetDraggedNodesToAbsoluteChannelOffsetMap

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 79 · prototype

```
TMap<TSharedRef<FDMXFixturePatchNode>,int64> SDMXFixturePatcher::GetDraggedNodesToAbsoluteChannelOffsetMap(const FDragDropEvent & DragDropEvent) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867685)

Комментарий исходника

```
Returns a map of nodes being dragged along with their absolute channel offset from the Drag Drop Event
```

<a id="sym-867722"></a>

## SDMXFixturePatcher::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 82 · prototype

```
void SDMXFixturePatcher::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0868.md#sym-867686)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-867723"></a>

## SDMXFixturePatcher::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 83 · prototype

```
void SDMXFixturePatcher::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0868.md#sym-867687)

<a id="sym-867724"></a>

## SDMXFixturePatcher::FindPatchNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 87 · prototype

```
TSharedPtr<FDMXFixturePatchNode> SDMXFixturePatcher::FindPatchNode(const TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867688)

Комментарий исходника

```
Finds specified fixture patch in all universes
```

<a id="sym-867725"></a>

## SDMXFixturePatcher::FindPatchNodeOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 90 · prototype

```
TSharedPtr<FDMXFixturePatchNode> SDMXFixturePatcher::FindPatchNodeOfType(UDMXEntityFixtureType * Type,const TSharedPtr<FDMXFixturePatchNode> & IgoredNode) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867689)

Комментарий исходника

```
Returns first node with same fixture type
```

<a id="sym-867726"></a>

## SDMXFixturePatcher::OnEntitiesAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 93 · prototype

```
void SDMXFixturePatcher::OnEntitiesAddedOrRemoved(UDMXLibrary * DMXLibrary,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0868.md#sym-867690)

Комментарий исходника

```
Called when entities were added to or removed from a DMX Library
```

<a id="sym-867727"></a>

## SDMXFixturePatcher::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 96 · prototype

```
void SDMXFixturePatcher::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0868.md#sym-867691)

Комментарий исходника

```
Called when a fixture type changed
```

<a id="sym-867728"></a>

## SDMXFixturePatcher::OnFixturePatchSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 99 · prototype

```
void SDMXFixturePatcher::OnFixturePatchSelectionChanged()
```

[Разбор связанной реализации](symbols-0868.md#sym-867692)

Комментарий исходника

```
Called when a fixture patch was selected
```

<a id="sym-867729"></a>

## SDMXFixturePatcher::OnUniverseSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 102 · prototype

```
void SDMXFixturePatcher::OnUniverseSelectionChanged()
```

[Разбор связанной реализации](symbols-0868.md#sym-867693)

Комментарий исходника

```
Called when a universe was selected
```

<a id="sym-867730"></a>

## SDMXFixturePatcher::SelectUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 105 · prototype

```
void SDMXFixturePatcher::SelectUniverse(int32 NewUniverseID)
```

[Разбор связанной реализации](symbols-0868.md#sym-867694)

Комментарий исходника

```
Selects a universe
```

<a id="sym-867731"></a>

## SDMXFixturePatcher::GetSelectedUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 108 · prototype

```
int32 SDMXFixturePatcher::GetSelectedUniverse() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867695)

Комментарий исходника

```
Returns the selected universe
```

<a id="sym-867732"></a>

## SDMXFixturePatcher::ShowSelectedUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 111 · prototype

```
void SDMXFixturePatcher::ShowSelectedUniverse()
```

[Разбор связанной реализации](symbols-0868.md#sym-867696)

Комментарий исходника

```
Shows the selected universe only
```

<a id="sym-867733"></a>

## SDMXFixturePatcher::ShowAllPatchedUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 114 · prototype

```
void SDMXFixturePatcher::ShowAllPatchedUniverses(bool bForceReconstructWidgets=false)
```

[Разбор связанной реализации](symbols-0868.md#sym-867697)

Комментарий исходника

```
Shows all universes
```

<a id="sym-867734"></a>

## SDMXFixturePatcher::AddUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 117 · prototype

```
void SDMXFixturePatcher::AddUniverse(int32 UniverseID)
```

[Разбор связанной реализации](symbols-0868.md#sym-867700)

Комментарий исходника

```
Adds a universe widget
```

<a id="sym-867735"></a>

## SDMXFixturePatcher::OnToggleDisplayAllUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 120 · prototype

```
void SDMXFixturePatcher::OnToggleDisplayAllUniverses(ECheckBoxState CheckboxState)
```

[Разбор связанной реализации](symbols-0868.md#sym-867701)

Комментарий исходника

```
Called when the display all universe option is turned on or off
```

<a id="sym-867736"></a>

## SDMXFixturePatcher::SetDMXMonitorEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 123 · prototype

```
void SDMXFixturePatcher::SetDMXMonitorEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0868.md#sym-867702)

Комментарий исходника

```
Sets if the DMX Monitor feature is enabled
```

<a id="sym-867737"></a>

## SDMXFixturePatcher::OnToggleDMXMonitorEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 126 · prototype

```
void SDMXFixturePatcher::OnToggleDMXMonitorEnabled(ECheckBoxState CheckboxState)
```

[Разбор связанной реализации](symbols-0868.md#sym-867703)

Комментарий исходника

```
Called when the monitor feature is turned on or off
```

<a id="sym-867738"></a>

## SDMXFixturePatcher::IsUniverseSelectionEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 129 · prototype

```
bool SDMXFixturePatcher::IsUniverseSelectionEnabled() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867704)

Комментарий исходника

```
Returns true if the patcher allows for the selection of a single universe and show only that
```

<a id="sym-867739"></a>

## SDMXFixturePatcher::HasAnyPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 132 · prototype

```
bool SDMXFixturePatcher::HasAnyPorts() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867705)

Комментарий исходника

```
Returns true if the library has any ports
```

<a id="sym-867740"></a>

## SDMXFixturePatcher::GetTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 150 · prototype

```
FText SDMXFixturePatcher::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867706)

Комментарий исходника

```
Returns a tooltip for the whole widget, used to hint why patching is not possible
```

<a id="sym-867741"></a>

## SDMXFixturePatcher::ClampStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 154 · prototype

```
int32 SDMXFixturePatcher::ClampStartingChannel(int32 StartingChannel,int32 ChannelSpan) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867707)

Комментарий исходника

```
Creates a valid address given Universe, Starting Channel and Channel Span. Returns false if no valid Address can be found.
```

<a id="sym-867742"></a>

## SDMXFixturePatcher::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXFixturePatcher.h, строка 157 · prototype

```
UDMXLibrary * SDMXFixturePatcher::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867708)

Комментарий исходника

```
Returns the DMXLibrary or nullptr if not available
```

<a id="sym-867743"></a>

## UE::DMXEditor::FixturePatchEditor::Private::FScopedEditChangeFixturePatches::FScopedEditChangeFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 42 · function

```
UE::DMXEditor::FixturePatchEditor::Private::FScopedEditChangeFixturePatches::FScopedEditChangeFixturePatches(TArray<UDMXEntityFixturePatch * > InFixturePatches)
```

AST · строки 42–49

```
43 Инициализирует — : FixturePatches(InFixturePatches)
45 Перебор — for (UDMXEntityFixturePatch* Patch : FixturePatches)
47   Вызывает Patch->PreEditChange(nullptr)
```

<a id="sym-867744"></a>

## UE::DMXEditor::FixturePatchEditor::Private::FScopedEditChangeFixturePatches::~FScopedEditChangeFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 51 · function

```
UE::DMXEditor::FixturePatchEditor::Private::FScopedEditChangeFixturePatches::~FScopedEditChangeFixturePatches()
```

AST · строки 51–57

```
53 Перебор — for (UDMXEntityFixturePatch* Patch : FixturePatches)
55   Вызывает Patch->PostEditChange()
```

<a id="sym-867745"></a>

## SDMXPatchedUniverse::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 65 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXPatchedUniverse::Construct(const FArguments & InArgs)
```

AST · строки 65–151

```
67 Вызывает check(InArgs._UniverseID != INDEX_NONE)
69 Вызывает SetCanTick(true)
71 Записывает в UniverseID значение InArgs._UniverseID
73 Записывает в WeakDMXEditor значение InArgs._DMXEditor
74 Записывает в OnDragEnterChannel значение InArgs._OnDragEnterChannel
75 Записывает в OnDragLeaveChannel значение InArgs._OnDragLeaveChannel
76 Записывает в OnDropOntoChannel значение InArgs._OnDropOntoChannel
78 Объявляет — const TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin();
79 Если (!DMXEditor.IsValid())
81   Завершает вызов без значения
83 Записывает в SharedData значение DMXEditor->GetFixturePatchSharedData()
84 Вызывает check(SharedData.IsValid())
86 Операция — ChildSlot [ SNew (SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(UniverseName, SBorder) .Padding(4.f, 2.f) .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 0.3f)) .ToolTipText(FText::Format(LOCTEXT("UniverseListCategoryTooltip", "Patches assigned to Universe {0}"), UniverseID)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(this, &SDMXPatchedUniverse::GetHeaderText) ] ] + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.Node.DevelopmentBanner")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Visibility(this, &SDMXPatchedUniverse::GetPatchedUniverseReachabilityBannerVisibility) ] ] + SVerticalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Center) .MinDesiredWidth(920.0f) // Avoids a slate issue, where SScaleBox ignores border size hence scales .Padding(FMargin(4.0f, 4.0f, 4.0f, 8.0f)) [ SAssignNew(Grid, SGridPanel) ] ] ]
135 Вызывает CreateChannelConnectors()
137 Вызывает SetUniverseIDInternal(UniverseID)
139 Вызывает UpdateZOrderOfNodes()
140 Вызывает UpdatePatchedUniverseReachability()
142 Вызывает RegisterCommands()
145 Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddSP(this, &SDMXPatchedUniverse::OnFixturePatchChanged)
146 Вызывает SharedData->OnFixturePatchSelectionChanged.AddSP(this, &SDMXPatchedUniverse::OnSelectionChanged)
147 Вызывает FDMXPortManager::Get().OnPortsChanged.AddSP(this, &SDMXPatchedUniverse::UpdatePatchedUniverseReachability)
149 Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
150 Вызывает ProtocolSettings->GetOnSetReceiveDMXEnabled().AddSP(this, &SDMXPatchedUniverse::OnReceiveDMXEnabledChanged)
```

<a id="sym-867746"></a>

## SDMXPatchedUniverse::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 154 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXPatchedUniverse::RequestRefresh()
```

AST · строки 154–160

```
156 Если (!RequestRefreshTimerHandle.IsValid())
158   Записывает в RequestRefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXPatchedUniverse::RefreshInternal))
```

<a id="sym-867747"></a>

## SDMXPatchedUniverse::SetMonitorInputsEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 162 · function

```
void SDMXPatchedUniverse::SetMonitorInputsEnabled(bool bEnabled)
```

AST · строки 162–184

```
164 Записывает в bMonitorInputs значение bEnabled
166 Если (bEnabled)
169   Перебор — for (const TSharedRef<SDMXFixturePatchFragment>& Fragment : FixturePatchFragmentWidgets)
171     Вызывает Fragment->SetChannelVisibility(EVisibility::Hidden)
174 Иначе
177   Перебор — for (const TSharedRef<SDMXFixturePatchFragment>& Fragment : FixturePatchFragmentWidgets)
179     Вызывает Fragment->SetChannelVisibility(EVisibility::Visible)
182   Вызывает ResetMonitor()
```

<a id="sym-867748"></a>

## SDMXPatchedUniverse::CreateChannelConnectors

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 186 · function

```
void SDMXPatchedUniverse::CreateChannelConnectors()
```

AST · строки 186–219

```
188 Вызывает check(Grid.IsValid())
190 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < DMX_UNIVERSE_SIZE; ++ChannelIndex)
192   Объявляет — int32 Column = ChannelIndex % FDMXChannelGridSpecs::NumColumns;
193   Объявляет — int32 Row = ChannelIndex / FDMXChannelGridSpecs::NumColumns;
194   Объявляет — int32 Channel = ChannelIndex + FDMXChannelGridSpecs::ChannelIDOffset;
196   Объявляет — TSharedRef<SDMXChannelConnector> ChannelPatchWidget = SNew(SDMXChannelConnector, WeakDMXEditor.Pin()) .ChannelID(Channel) .Value(0) .OnHovered(this, &SDMXPatchedUniverse::HandleOnChannelHovered, Channel) .OnUnhovered(this, &SDMXPatchedUniverse::HandleOnChannelUnhovered, Channel) .OnMouseButtonDownOnChannel(this, &SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel) .OnMouseButtonUpOnChannel(this, &SDMXPatchedUniverse::HandleOnMouseButtonUpOnChannel) .OnDragDetectedOnChannel(this, &SDMXPatchedUniverse::HandleOnDragDetectedOnChannel) .OnDragEnterChannel(this, &SDMXPatchedUniverse::HandleDragEnterChannel) .OnDragLeaveChannel(this, &SDMXPatchedUniverse::HandleDragLeaveChannel) .OnDropOntoChannel(this, &SDMXPatchedUniverse::HandleDropOntoChannel);
209   Вызывает ChannelConnectors.Add(ChannelPatchWidget)
211   Операция — Grid->AddSlot(Column, Row) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Layer(0) [ ChannelPatchWidget ]
```

<a id="sym-867749"></a>

## SDMXPatchedUniverse::FindOrAdd

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 221 · function

```
bool SDMXPatchedUniverse::FindOrAdd(const TSharedRef<FDMXFixturePatchNode> & Node)
```

AST · строки 221–234

```
223 Объявляет — UDMXEntityFixturePatch* FixturePatch = Node->GetFixturePatch().Get();
224 Если (!FixturePatch)
226   Возвращает false
229 Вызывает PatchedNodes.AddUnique(Node)
231 Вызывает RequestRefresh()
233 Возвращает true
```

<a id="sym-867750"></a>

## SDMXPatchedUniverse::Remove

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 236 · function

```
void SDMXPatchedUniverse::Remove(const TSharedRef<FDMXFixturePatchNode> & Node)
```

AST · строки 236–253

```
238 Если (PatchedNodes.Contains(Node))
240   Вызывает PatchedNodes.RemoveSingle(Node)
242   Объявляет — const TArray<TSharedRef<SDMXFixturePatchFragment>> CachedWidgets = FixturePatchFragmentWidgets;
243   Перебор — for (const TSharedRef<SDMXFixturePatchFragment>& Widget : CachedWidgets)
245     Если (Widget->GetFixturePatchNode() == Node)
247       Вызывает Grid->RemoveSlot(Widget)
248       Вызывает FixturePatchFragmentWidgets.Remove(Widget)
251   Вызывает RequestRefresh()
```

<a id="sym-867751"></a>

## SDMXPatchedUniverse::CanAssignFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 255 · function

```
bool SDMXPatchedUniverse::CanAssignFixturePatch(TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) const
```

AST · строки 255–263

```
257 Если (FixturePatch.IsValid())
259   Возвращает CanAssignFixturePatch(FixturePatch, FixturePatch->GetStartingChannel())
262 Возвращает false
```

<a id="sym-867752"></a>

## SDMXPatchedUniverse::CanAssignFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 265 · function

```
bool SDMXPatchedUniverse::CanAssignFixturePatch(TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch,int32 StartingChannel) const
```

AST · строки 265–302

```
268 Объявляет — FText InvalidReason;
269 Если (!FixturePatch.IsValid() || !FixturePatch->IsValidEntity(InvalidReason) || !FixturePatch->GetActiveMode())
273   Возвращает false
276 Объявляет — int32 ChannelSpan = FixturePatch->GetChannelSpan();
277 Если (ChannelSpan == 0 || ChannelSpan > DMX_MAX_ADDRESS)
280   Возвращает false
284 Вызывает check(StartingChannel > 0)
285 Вызывает check(StartingChannel + ChannelSpan - 1 <= DMX_UNIVERSE_SIZE)
288 Перебор — for (const TSharedRef<FDMXFixturePatchNode>& Node : PatchedNodes)
290   Если (Node->GetFixturePatch() == FixturePatch)
292     Переходит к следующей итерации — continue;
295   Если (Node->OccupiesChannels(StartingChannel, ChannelSpan))
297     Возвращает false
301 Возвращает true
```

<a id="sym-867753"></a>

## SDMXPatchedUniverse::CanAssignNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 304 · function

```
bool SDMXPatchedUniverse::CanAssignNode(const TSharedPtr<FDMXFixturePatchNode> & TestedNode,int32 StartingChannel) const
```

AST · строки 304–311

```
306 Вызывает check(TestedNode.IsValid())
308 Объявляет — UDMXEntityFixturePatch* FixturePatch = TestedNode->GetFixturePatch().Get();
310 Возвращает CanAssignFixturePatch(FixturePatch, StartingChannel)
```

<a id="sym-867754"></a>

## SDMXPatchedUniverse::FindPatchNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 313 · function

```
TSharedPtr<FDMXFixturePatchNode> SDMXPatchedUniverse::FindPatchNode(TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) const
```

AST · строки 313–330

```
315 Объявляет — const TSharedRef<FDMXFixturePatchNode>* NodePtr = PatchedNodes.FindByPredicate([&FixturePatch](const TSharedPtr<FDMXFixturePatchNode>& Node) { if (Node->GetFixturePatch() == FixturePatch) { return true; } return false; });
324 Если (NodePtr)
326   Возвращает *NodePtr
329 Возвращает nullptr
```

<a id="sym-867755"></a>

## SDMXPatchedUniverse::FindPatchNode::__anonc0f071a50102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 316 · function

```
SDMXPatchedUniverse::FindPatchNode::__anonc0f071a50102(const TSharedPtr<FDMXFixturePatchNode>& Node)
```

Лямбда AST · строки 316–322

```
315 Захват лямбды — [&FixturePatch]
317 Если (Node->GetFixturePatch() == FixturePatch)
319   Возвращает true
321 Возвращает false
```

<a id="sym-867756"></a>

## SDMXPatchedUniverse::FindPatchNodeOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 332 · function

```
TSharedPtr<FDMXFixturePatchNode> SDMXPatchedUniverse::FindPatchNodeOfType(UDMXEntityFixtureType * Type,const TSharedPtr<FDMXFixturePatchNode> & IgoredNode) const
```

AST · строки 332–354

```
334 Если (!Type)
336   Возвращает nullptr
339 Перебор — for (const TSharedRef<FDMXFixturePatchNode>& PatchNode : PatchedNodes)
341   Если (PatchNode == IgoredNode)
343     Переходит к следующей итерации — continue;
346   Если (PatchNode->GetFixturePatch().IsValid() && PatchNode->GetFixturePatch()->GetFixtureType() == Type)
349     Возвращает PatchNode
353 Возвращает nullptr
```

<a id="sym-867757"></a>

## SDMXPatchedUniverse::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 356 · function

```
void SDMXPatchedUniverse::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 356–364

```
358 Вызывает UpdateNodesHoveredState()
360 Если (bMonitorInputs)
362   Вызывает UpdateMonitor()
```

<a id="sym-867758"></a>

## SDMXPatchedUniverse::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 366 · function

```
void SDMXPatchedUniverse::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 366–387

```
368 Если (!FixturePatch || FixturePatch->GetParentLibrary() != GetDMXLibrary())
370   Завершает вызов без значения
373 Объявляет — const TSharedRef<FDMXFixturePatchNode>* NodePtr = PatchedNodes.FindByPredicate([FixturePatch](const TSharedPtr<FDMXFixturePatchNode>& Node) { return Node->GetFixturePatch() == FixturePatch; });
378 Если (NodePtr && (*NodePtr)->GetUniverseID() != UniverseID)
380   Вызывает Remove(*NodePtr)
382 Иначе
382   Если (FixturePatch->GetUniverseID() == UniverseID)
385     Вызывает SetUniverseIDInternal(UniverseID)
```

<a id="sym-867759"></a>

## SDMXPatchedUniverse::OnFixturePatchChanged::__anonc0f071a50202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 374 · function

```
SDMXPatchedUniverse::OnFixturePatchChanged::__anonc0f071a50202(const TSharedPtr<FDMXFixturePatchNode>& Node)
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [FixturePatch]
375 Возвращает Node->GetFixturePatch() == FixturePatch
```

<a id="sym-867760"></a>

## SDMXPatchedUniverse::OnReceiveDMXEnabledChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 389 · function

```
void SDMXPatchedUniverse::OnReceiveDMXEnabledChanged(bool bNewEnabled)
```

AST · строки 389–395

```
391 Если (!bNewEnabled)
393   Вызывает ResetMonitor()
```

<a id="sym-867761"></a>

## SDMXPatchedUniverse::SetUniverseIDInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 397 · function

```
void SDMXPatchedUniverse::SetUniverseIDInternal(int32 NewUniverseID)
```

AST · строки 397–460

```
399 Если (NewUniverseID < 0)
401   Завершает вызов без значения
405 Объявляет — UDMXLibrary* Library = GetDMXLibrary();
406 Если (Library)
409   Объявляет — TArray<TSharedRef<FDMXFixturePatchNode>> CachedPatchedNodes = PatchedNodes;
410   Перебор — for (const TSharedRef<FDMXFixturePatchNode>& Node : CachedPatchedNodes)
412     Вызывает Remove(Node)
414   Вызывает check(PatchedNodes.Num() == 0)
417   Записывает в UniverseID значение NewUniverseID
419   Вызывает UpdatePatchedUniverseReachability()
421   Объявляет — TArray<UDMXEntityFixturePatch*> PatchesInUniverse;
422   Вызывает Library->ForEachEntityOfType<UDMXEntityFixturePatch>([&](UDMXEntityFixturePatch* Patch) { const bool bResidesInThisUniverse = Patch->GetUniverseID() == UniverseID; const bool bHasValidChannelSpan = Patch->GetChannelSpan() > 0 && Patch->GetChannelSpan() < DMX_MAX_ADDRESS; if (bResidesInThisUniverse && bHasValidChannelSpan) { PatchesInUniverse.Add(Patch); } })
432   Вызывает PatchesInUniverse.Sort([](const UDMXEntityFixturePatch& FixturePatchA, const UDMXEntityFixturePatch& FixturePatchB) { return FixturePatchA.GetEndingChannel() <= FixturePatchB.GetEndingChannel(); })
438   Перебор — for (UDMXEntityFixturePatch* FixturePatch : PatchesInUniverse)
440     Объявляет — TSharedPtr<FDMXFixturePatchNode> Node = FindPatchNode(FixturePatch);
441     Если (!Node.IsValid() && IsValid(FixturePatch))
443       Записывает в Node значение FDMXFixturePatchNode::Create(WeakDMXEditor, FixturePatch)
446     Если (Node.IsValid())
448       Вызывает FindOrAdd(Node.ToSharedRef())
453   Перебор — for (const TSharedRef<SDMXChannelConnector>& Connector : ChannelConnectors)
455     Вызывает Connector->SetUniverseID(NewUniverseID)
458   Вызывает RequestRefresh()
```

<a id="sym-867762"></a>

## SDMXPatchedUniverse::SetUniverseIDInternal::__anonc0f071a50302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 423 · function

```
SDMXPatchedUniverse::SetUniverseIDInternal::__anonc0f071a50302(UDMXEntityFixturePatch* Patch)
```

Лямбда AST · строки 423–430

```
422 Захват лямбды — [&]
424 Объявляет — const bool bResidesInThisUniverse = Patch->GetUniverseID() == UniverseID;
425 Объявляет — const bool bHasValidChannelSpan = Patch->GetChannelSpan() > 0 && Patch->GetChannelSpan() < DMX_MAX_ADDRESS;
426 Если (bResidesInThisUniverse && bHasValidChannelSpan)
428   Вызывает PatchesInUniverse.Add(Patch)
```

<a id="sym-867763"></a>

## SDMXPatchedUniverse::SetUniverseIDInternal::__anonc0f071a50402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 433 · function

```
SDMXPatchedUniverse::SetUniverseIDInternal::__anonc0f071a50402(const UDMXEntityFixturePatch& FixturePatchA, const UDMXEntityFixturePatch& FixturePatchB)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — []
434 Возвращает FixturePatchA.GetEndingChannel() <= FixturePatchB.GetEndingChannel()
```

<a id="sym-867764"></a>

## SDMXPatchedUniverse::RefreshInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 462 · function

```
void SDMXPatchedUniverse::RefreshInternal()
```

AST · строки 462–508

```
464 Вызывает RequestRefreshTimerHandle.Invalidate()
466 Вызывает UpdateZOrderOfNodes()
469 Перебор — for (const TSharedRef<SDMXFixturePatchFragment>& OldWidget : FixturePatchFragmentWidgets)
471   Вызывает Grid->RemoveSlot(OldWidget)
473 Вызывает FixturePatchFragmentWidgets.Reset()
476 Объявляет — TMap<int32, TArray<TSharedPtr<FDMXFixturePatchNode>>> AddressToNodeGroupMap;
477 Перебор — for (const TSharedRef<FDMXFixturePatchNode>& Node : PatchedNodes)
479   Если (Node->GetChannelSpan() == 0 || Node->GetChannelSpan() > DMX_MAX_ADDRESS)
482     Переходит к следующей итерации — continue;
485   Объявляет — const int32 Address = Node->GetStartingChannel();
486   Вызывает AddressToNodeGroupMap.FindOrAdd(Address).Add(Node)
490 Перебор — for (const TSharedRef<FDMXFixturePatchNode>& Node : PatchedNodes)
492   Если (const TArray<TSharedPtr<FDMXFixturePatchNode>>* const NodeGroup = AddressToNodeGroupMap.Find(Node->GetStartingChannel()))
494     Вызывает FixturePatchFragmentWidgets.Append(Node->GenerateWidgets(StaticCastSharedRef<SDMXPatchedUniverse>(AsShared()), *NodeGroup))
499 Перебор — for (const TSharedRef<SDMXFixturePatchFragment>& NewWidget : FixturePatchFragmentWidgets)
501   Операция — Grid->AddSlot(NewWidget->Column, NewWidget->Row) .ColumnSpan(NewWidget->ColumnSpan) .Layer(1) [ NewWidget ]
```

<a id="sym-867765"></a>

## SDMXPatchedUniverse::UpdateNodesHoveredState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 510 · function

```
void SDMXPatchedUniverse::UpdateNodesHoveredState()
```

AST · строки 510–526

```
512 Объявляет — const int32 HoveredChannelID = HoveredChannel.IsValid() ? HoveredChannel->GetChannelID() + 1 : -1;
513 Перебор — for (const TSharedRef<FDMXFixturePatchNode>& Node : PatchedNodes)
515   Вызывает Node->SetIsHovered(false)
517   Если (HoveredChannelID > 0)
519     Объявляет — constexpr int32 ChannelSpan = 1;
520     Если (Node->OccupiesChannels(HoveredChannelID, ChannelSpan))
522       Вызывает Node->SetIsHovered(true)
```

<a id="sym-867766"></a>

## SDMXPatchedUniverse::UpdateMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 528 · function

```
void SDMXPatchedUniverse::UpdateMonitor()
```

AST · строки 528–553

```
530 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
531 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
532 Если (!DMXLibrary || !ProtocolSettings || !ProtocolSettings->IsReceiveDMXEnabled())
534   Завершает вызов без значения
537 Объявляет — const TSet<FDMXInputPortSharedRef>& InputPorts = DMXLibrary->GetInputPorts();
538 Перебор — for (const FDMXInputPortSharedRef& InputPort : InputPorts)
540   Объявляет — FDMXSignalSharedPtr Signal;
541   Вызывает InputPort->GameThreadGetDMXSignal(UniverseID, Signal)
542   Если (Signal.IsValid())
544     Цикл — for (int32 DataIndex = 0; DataIndex < Signal->ChannelData.Num(); DataIndex++)
546       Если (ensureMsgf(ChannelConnectors.IsValidIndex(DataIndex), TEXT("Missing Channel to display value of Channel %i"), DataIndex))
548         Вызывает ChannelConnectors[DataIndex]->SetValue(Signal->ChannelData[DataIndex])
```

<a id="sym-867767"></a>

## SDMXPatchedUniverse::ResetMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 555 · function

```
void SDMXPatchedUniverse::ResetMonitor()
```

AST · строки 555–561

```
557 Перебор — for (const TSharedRef<SDMXChannelConnector>& Channel : ChannelConnectors)
559   Вызывает Channel->SetValue(0)
```

<a id="sym-867768"></a>

## SDMXPatchedUniverse::HandleOnChannelHovered

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 564 · function

```
void SDMXPatchedUniverse::HandleOnChannelHovered(int32 Channel)
```

AST · строки 564–571

```
566 Если (ChannelConnectors.IsValidIndex(Channel - 1))
568   Записывает в HoveredChannel значение ChannelConnectors[Channel - 1]
569   Записывает в LastHoveredChannel значение Channel
```

<a id="sym-867769"></a>

## SDMXPatchedUniverse::HandleOnChannelUnhovered

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 573 · function

```
void SDMXPatchedUniverse::HandleOnChannelUnhovered(int32 Channel)
```

AST · строки 573–580

```
575 Если (ChannelConnectors.IsValidIndex(Channel - 1) && HoveredChannel == ChannelConnectors[Channel - 1])
578   Вызывает HoveredChannel.Reset()
```

<a id="sym-867770"></a>

## SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 582 · function

```
FReply SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel(uint32 Channel,const FPointerEvent & PointerEvent)
```

AST · строки 582–677

```
584 Если (PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
587   Объявляет — TArray<UDMXEntityFixturePatch*> Selection;
588   Вызывает Algo::TransformIf(SharedData->GetSelectedFixturePatches(), Selection, [](TWeakObjectPtr<UDMXEntityFixturePatch> WeakFixturePatch) { return WeakFixturePatch.IsValid(); }, [](TWeakObjectPtr<UDMXEntityFixturePatch> WeakFixturePatch) { return WeakFixturePatch.Get(); } )
592   Вызывает Algo::StableSortBy(Selection, [](UDMXEntityFixturePatch* FixturePatch) { return FixturePatch->GetUniverseID() * DMX_MAX_ADDRESS + FixturePatch->GetStartingChannel(); })
597   Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesOnChannel = GetFixturePatchesOnChannel(Channel);
598   Объявляет — UDMXEntityFixturePatch* ClickedPatch = GetTopmostFixturePatchOnChannel(Channel);
601   Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown() && !Selection.IsEmpty())
604     Записывает в ShiftSelectAnchorPatch значение ShiftSelectAnchorPatch.IsValid() ? ShiftSelectAnchorPatch : Selection[0]
606     Объявляет — UDMXLibrary* DMXLibrary = ShiftSelectAnchorPatch->GetParentLibrary();
607     Если (!DMXLibrary)
609       Возвращает FReply::Handled()
611     Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
612     Объявляет — const int64 AbsoluteClickedChannel = UniverseID * DMX_MAX_ADDRESS + Channel;
613     Объявляет — const int64 ShiftSelectAbsoluteStartingChannel = ShiftSelectAnchorPatch->GetUniverseID() * DMX_MAX_ADDRESS + ShiftSelectAnchorPatch->GetStartingChannel();
614     Объявляет — const int64 ShiftSelectAbsoluteEndingChannel = ShiftSelectAnchorPatch->GetUniverseID() * DMX_MAX_ADDRESS + ShiftSelectAnchorPatch->GetEndingChannel();
616     Объявляет — const TRange<int64> SelectedRange(FMath::Min(ShiftSelectAbsoluteStartingChannel, AbsoluteClickedChannel), FMath::Max(ShiftSelectAbsoluteStartingChannel, AbsoluteClickedChannel + 1));
618     Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> ShiftSelection;
619     Вызывает Algo::TransformIf(FixturePatches, ShiftSelection, [&SelectedRange, Channel, this](UDMXEntityFixturePatch* FixturePatch) { const int64 PatchAbsoluteStartingChannel = FixturePatch->GetUniverseID() * DMX_MAX_ADDRESS + FixturePatch->GetStartingChannel(); const int64 PatchAbsoluteEndingChannel = FixturePatch->GetUniverseID() * DMX_MAX_ADDRESS + FixturePatch->GetEndingChannel(); const TRange<int64> PatchRange(PatchAbsoluteStartingChannel, PatchAbsoluteEndingChannel + 1); return SelectedRange.Overlaps(PatchRange); }, [](UDMXEntityFixturePatch* FixturePatch) { return FixturePatch; })
633     Вызывает SharedData->SelectFixturePatches(ShiftSelection)
635     Возвращает FReply::Handled()
637   Вызывает ShiftSelectAnchorPatch.Reset()
640   Если (FSlateApplication::Get().GetModifierKeys().IsControlDown() && ClickedPatch)
643     Если (const bool bUnselect = Selection.Num() > 1 && Selection.Contains(ClickedPatch))
645       Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> WeakSelection = SharedData->GetSelectedFixturePatches();
646       Вызывает WeakSelection.Remove(ClickedPatch)
647       Вызывает SharedData->SelectFixturePatches(WeakSelection)
649     Иначе
651       Вызывает SharedData->AddFixturePatchToSelection(ClickedPatch)
654     Возвращает FReply::Handled()
658   Если (ClickedPatch && ensureMsgf(ChannelConnectors.IsValidIndex(Channel - 1), TEXT("Trying to drag Fixture Patch, but the dragged channel is not valid.")))
661     Вызывает ShiftSelectAnchorPatch.Reset()
664     Если (!Selection.Contains(ClickedPatch))
666       Вызывает SharedData->SelectFixturePatch(ClickedPatch)
669     Возвращает FReply::Handled()
674 Вызывает SharedData->SelectUniverse(UniverseID)
676 Возвращает FReply::Unhandled()
```

<a id="sym-867771"></a>

## SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 589 · function

```
SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50502(TWeakObjectPtr<UDMXEntityFixturePatch> WeakFixturePatch)
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — []
589 Возвращает WeakFixturePatch.IsValid()
```

<a id="sym-867772"></a>

## SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 590 · function

```
SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50602(TWeakObjectPtr<UDMXEntityFixturePatch> WeakFixturePatch)
```

Лямбда AST · строки 590–590

```
590 Захват лямбды — []
590 Возвращает WeakFixturePatch.Get()
```

<a id="sym-867773"></a>

## SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 593 · function

```
SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50702(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — []
594 Возвращает FixturePatch->GetUniverseID() * DMX_MAX_ADDRESS + FixturePatch->GetStartingChannel()
```

<a id="sym-867774"></a>

## SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 621 · function

```
SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50802(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 621–627

```
620 Захват лямбды — [&SelectedRange, Channel, this]
622 Объявляет — const int64 PatchAbsoluteStartingChannel = FixturePatch->GetUniverseID() * DMX_MAX_ADDRESS + FixturePatch->GetStartingChannel();
623 Объявляет — const int64 PatchAbsoluteEndingChannel = FixturePatch->GetUniverseID() * DMX_MAX_ADDRESS + FixturePatch->GetEndingChannel();
624 Объявляет — const TRange<int64> PatchRange(PatchAbsoluteStartingChannel, PatchAbsoluteEndingChannel + 1);
625 Возвращает SelectedRange.Overlaps(PatchRange)
```

<a id="sym-867775"></a>

## SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 629 · function

```
SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel::__anonc0f071a50902(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 629–631

```
628 Захват лямбды — []
630 Возвращает FixturePatch
```

<a id="sym-867776"></a>

## SDMXPatchedUniverse::HandleOnMouseButtonUpOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 679 · function

```
FReply SDMXPatchedUniverse::HandleOnMouseButtonUpOnChannel(uint32 Channel,const FPointerEvent & PointerEvent)
```

AST · строки 679–718

```
681 Если (PointerEvent.GetEffectingButton() == EKeys::LeftMouseButton)
683   Объявляет — UDMXEntityFixturePatch* Patch = GetTopmostFixturePatchOnChannel(Channel);
684   Если (!Patch)
686     Возвращает FReply::Unhandled()
690   Если (!FSlateApplication::Get().GetModifierKeys().IsControlDown() && !FSlateApplication::Get().GetModifierKeys().IsShiftDown())
692     Объявляет — UDMXEntityFixturePatch* ClickedPatch = GetTopmostFixturePatchOnChannel(Channel);
693     Если (ClickedPatch)
695       Вызывает SharedData->SelectFixturePatch(ClickedPatch)
699 Иначе
699   Если (PointerEvent.GetEffectingButton() == EKeys::RightMouseButton)
702     Объявляет — UDMXEntityFixturePatch* FixturePatchesOnChannel = GetTopmostFixturePatchOnChannel(Channel);
703     Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixturePatch>>& SelectedFixturePatches = SharedData->GetSelectedFixturePatches();
704     Если (FixturePatchesOnChannel && !SelectedFixturePatches.Contains(FixturePatchesOnChannel))
706       Вызывает SharedData->SelectFixturePatch(FixturePatchesOnChannel)
710     Объявляет — const FVector2D& ContextMenuSummonLocation = PointerEvent.GetScreenSpacePosition();
712     Объявляет — TSharedRef<SWidget> MenuContent = CreateContextMenu(Channel);
713     Объявляет — FWidgetPath WidgetPath = PointerEvent.GetEventPath() ? *PointerEvent.GetEventPath() : FWidgetPath();
714     Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent, ContextMenuSummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
717 Возвращает FReply::Unhandled()
```

<a id="sym-867777"></a>

## SDMXPatchedUniverse::HandleOnDragDetectedOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 720 · function

```
FReply SDMXPatchedUniverse::HandleOnDragDetectedOnChannel(uint32 Channel,const FPointerEvent & PointerEvent)
```

AST · строки 720–757

```
722 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> SelectedFixturePatches = SharedData->GetSelectedFixturePatches();
725 Объявляет — const int32 NumValidPatches = Algo::RemoveIf(SelectedFixturePatches, [this](TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) { return !FixturePatch.IsValid(); });
729 Вызывает SelectedFixturePatches.SetNum(NumValidPatches)
730 Вызывает Algo::StableSortBy(SelectedFixturePatches, [](TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) { return (int64)FixturePatch->GetUniverseID() * DMX_MAX_ADDRESS + FixturePatch->GetStartingChannel(); } )
736 Если (SelectedFixturePatches.IsEmpty())
738   Возвращает FReply::Unhandled()
741 Объявляет — TMap<TWeakObjectPtr<UDMXEntityFixturePatch>, int64> FixturePatchToAbsoluteChannelOffsetMap;
742 Перебор — for (TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch : SelectedFixturePatches)
744   Если (!FixturePatch.IsValid())
746     Переходит к следующей итерации — continue;
749   Вызывает FixturePatch->Modify()
751   Объявляет — const int64 AbsoluteOffset = UniverseID * DMX_MAX_ADDRESS + Channel - (FixturePatch->GetUniverseID() * DMX_MAX_ADDRESS + FixturePatch->GetStartingChannel());
752   Вызывает FixturePatchToAbsoluteChannelOffsetMap.Add(FixturePatch, AbsoluteOffset)
755 Объявляет — const TSharedRef<FDMXEntityFixturePatchDragDropOperation> DragDropOp = MakeShared<FDMXEntityFixturePatchDragDropOperation>(FixturePatchToAbsoluteChannelOffsetMap);
756 Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
```

<a id="sym-867778"></a>

## SDMXPatchedUniverse::HandleOnDragDetectedOnChannel::__anonc0f071a50a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 726 · function

```
SDMXPatchedUniverse::HandleOnDragDetectedOnChannel::__anonc0f071a50a02(TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch)
```

Лямбда AST · строки 726–728

```
725 Захват лямбды — [this]
727 Возвращает !FixturePatch.IsValid()
```

<a id="sym-867779"></a>

## SDMXPatchedUniverse::HandleOnDragDetectedOnChannel::__anonc0f071a50b02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 731 · function

```
SDMXPatchedUniverse::HandleOnDragDetectedOnChannel::__anonc0f071a50b02(TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch)
```

Лямбда AST · строки 731–733

```
730 Захват лямбды — []
732 Возвращает (int64)FixturePatch->GetUniverseID() * DMX_MAX_ADDRESS + FixturePatch->GetStartingChannel()
```

<a id="sym-867780"></a>

## SDMXPatchedUniverse::HandleDragEnterChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 759 · function

```
void SDMXPatchedUniverse::HandleDragEnterChannel(uint32 Channel,const FDragDropEvent & DragDropEvent)
```

Передаёт управление OnDragEnterChannel.ExecuteIfBound с аргументами UniverseID, Channel, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 759–762

```
761 Вызывает OnDragEnterChannel.ExecuteIfBound(UniverseID, Channel, DragDropEvent)
```

<a id="sym-867781"></a>

## SDMXPatchedUniverse::HandleDragLeaveChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 764 · function

```
void SDMXPatchedUniverse::HandleDragLeaveChannel(uint32 Channel,const FDragDropEvent & DragDropEvent)
```

Передаёт управление OnDragLeaveChannel.ExecuteIfBound с аргументами UniverseID, Channel, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 764–767

```
766 Вызывает OnDragLeaveChannel.ExecuteIfBound(UniverseID, Channel, DragDropEvent)
```

<a id="sym-867782"></a>

## SDMXPatchedUniverse::HandleDropOntoChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 769 · function

```
FReply SDMXPatchedUniverse::HandleDropOntoChannel(uint32 Channel,const FDragDropEvent & DragDropEvent)
```

Возвращает результат OnDropOntoChannel.Execute с аргументами UniverseID, Channel, DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает OnDropOntoChannel.Execute(UniverseID, Channel, DragDropEvent)
```

<a id="sym-867783"></a>

## SDMXPatchedUniverse::GetHeaderText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 774 · function

```
FText SDMXPatchedUniverse::GetHeaderText() const
```

AST · строки 774–796

```
776 Выбор ветви — switch (PatchedUniverseReachability)
778   Ветка EDMXPatchedUniverseReachability::Reachable
779     Возвращает FText::Format(LOCTEXT("UniverseIDLabel", "Universe {0}"), UniverseID)
781   Ветка EDMXPatchedUniverseReachability::UnreachableForInputPorts
782     Возвращает FText::Format(LOCTEXT("UnreachableForInputPorts", "Universe {0} - Unreachable by Input Ports"), UniverseID)
784   Ветка EDMXPatchedUniverseReachability::UnreachableForOutputPorts
785     Возвращает FText::Format(LOCTEXT("UnreachableForOutputPorts", "Universe {0} - Unreachable by Output Ports"), UniverseID)
787   Ветка EDMXPatchedUniverseReachability::UnreachableForInputAndOutputPorts
788     Возвращает FText::Format(LOCTEXT("UnreachableForInputAndOutputPorts", "Universe {0} - Unreachable by Input and Output Ports"), UniverseID)
790   Ветка default
792     Вызывает checkNoEntry()
795 Возвращает FText::GetEmpty()
```

<a id="sym-867784"></a>

## SDMXPatchedUniverse::UpdateZOrderOfNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 798 · function

```
void SDMXPatchedUniverse::UpdateZOrderOfNodes()
```

AST · строки 798–838

```
800 Если (PatchedNodes.Num() == 0)
802   Завершает вызов без значения
805 Объявляет — TArray<TSharedRef<FDMXFixturePatchNode>> Nodes = PatchedNodes;
807 Вызывает Nodes.StableSort([](const TSharedRef<FDMXFixturePatchNode>& NodeA, const TSharedRef<FDMXFixturePatchNode>& NodeB) { if (NodeA->GetStartingChannel() > NodeB->GetStartingChannel()) { return true; } else if (NodeA->GetStartingChannel() == NodeB->GetStartingChannel()) { const bool bNodeASelected = NodeA->IsSelected(); if (bNodeASelected) { return !NodeB->IsSelected() || NodeA->GetZOrder() > NodeB->GetZOrder(); } else { return !NodeB->IsSelected() && NodeA->GetZOrder() > NodeB->GetZOrder(); } } return false; })
832 Объявляет — int32 ZOrder = Nodes.Num();
833 Перебор — for (const TSharedRef<FDMXFixturePatchNode>& Node : Nodes)
835   Вызывает Node->SetZOrder(ZOrder)
836   Операция — --ZOrder
```

<a id="sym-867785"></a>

## SDMXPatchedUniverse::UpdateZOrderOfNodes::__anonc0f071a50c02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 808 · function

```
SDMXPatchedUniverse::UpdateZOrderOfNodes::__anonc0f071a50c02(const TSharedRef<FDMXFixturePatchNode>& NodeA, const TSharedRef<FDMXFixturePatchNode>& NodeB)
```

Лямбда AST · строки 808–830

```
807 Захват лямбды — []
809 Если (NodeA->GetStartingChannel() > NodeB->GetStartingChannel())
811   Возвращает true
813 Иначе
813   Если (NodeA->GetStartingChannel() == NodeB->GetStartingChannel())
815     Объявляет — const bool bNodeASelected = NodeA->IsSelected();
816     Если (bNodeASelected)
818       Возвращает !NodeB->IsSelected() || NodeA->GetZOrder() > NodeB->GetZOrder()
822     Иначе
824       Возвращает !NodeB->IsSelected() && NodeA->GetZOrder() > NodeB->GetZOrder()
829 Возвращает false
```

<a id="sym-867786"></a>

## SDMXPatchedUniverse::GetPatchedUniverseReachabilityBannerVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 840 · function

```
EVisibility SDMXPatchedUniverse::GetPatchedUniverseReachabilityBannerVisibility() const
```

AST · строки 840–848

```
842 Если (PatchedUniverseReachability == EDMXPatchedUniverseReachability::Reachable)
844   Возвращает EVisibility::Hidden
847 Возвращает EVisibility::Visible
```

<a id="sym-867787"></a>

## SDMXPatchedUniverse::UpdatePatchedUniverseReachability

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 850 · function

```
void SDMXPatchedUniverse::UpdatePatchedUniverseReachability()
```

AST · строки 850–890

```
852 Записывает в PatchedUniverseReachability значение EDMXPatchedUniverseReachability::Reachable
854 Объявляет — UDMXLibrary* Library = GetDMXLibrary();
855 Если (Library)
857   Объявляет — bool bReachableForAnyInput = false;
858   Перебор — for (const FDMXInputPortSharedRef& InputPort : Library->GetInputPorts())
860     Если (InputPort->IsLocalUniverseInPortRange(UniverseID))
862       Записывает в bReachableForAnyInput значение true
863       Выходит из ближайшего цикла или switch — break;
867   Объявляет — bool bReachableForAnyOutput = false;
868   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : Library->GetOutputPorts())
870     Если (OutputPort->IsLocalUniverseInPortRange(UniverseID))
872       Записывает в bReachableForAnyOutput значение true
873       Выходит из ближайшего цикла или switch — break;
877   Если (!bReachableForAnyInput && !bReachableForAnyOutput)
879     Записывает в PatchedUniverseReachability значение EDMXPatchedUniverseReachability::UnreachableForInputAndOutputPorts
881   Иначе
881     Если (!bReachableForAnyOutput)
883       Записывает в PatchedUniverseReachability значение EDMXPatchedUniverseReachability::UnreachableForOutputPorts
885     Иначе
885       Если (!bReachableForAnyInput)
887         Записывает в PatchedUniverseReachability значение EDMXPatchedUniverseReachability::UnreachableForInputPorts
```

<a id="sym-867788"></a>

## SDMXPatchedUniverse::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 892 · function

```
void SDMXPatchedUniverse::OnSelectionChanged()
```

AST · строки 892–910

```
894 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> FixturePatches = SharedData->GetSelectedFixturePatches();
895 Объявляет — const bool bSelectionChanged = [&FixturePatches, this]() { for (const TSharedRef<FDMXFixturePatchNode>& Node : PatchedNodes) { if (Node->IsSelected() ^ FixturePatches.Contains(Node->GetFixturePatch())) { return true; } } return false; }();
906 Если (bSelectionChanged)
908   Вызывает RequestRefresh()
```

<a id="sym-867789"></a>

## SDMXPatchedUniverse::OnSelectionChanged::__anonc0f071a50d02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 896 · function

```
SDMXPatchedUniverse::OnSelectionChanged::__anonc0f071a50d02()
```

Лямбда AST · строки 896–905

```
895 Захват лямбды — [&FixturePatches, this]
897 Перебор — for (const TSharedRef<FDMXFixturePatchNode>& Node : PatchedNodes)
899   Если (Node->IsSelected() ^ FixturePatches.Contains(Node->GetFixturePatch()))
901     Возвращает true
904 Возвращает false
```

<a id="sym-867790"></a>

## SDMXPatchedUniverse::AutoAssignFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 912 · function

```
void SDMXPatchedUniverse::AutoAssignFixturePatches(UE::DMXEditor::AutoAssign::EAutoAssignMode AutoAssignMode)
```

AST · строки 912–930

```
914 Объявляет — const TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin();
915 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesToAutoAssign;
916 Если (!DMXEditor.IsValid() || !GetSelectedFixturePatches(FixturePatchesToAutoAssign))
918   Завершает вызов без значения
921 Объявляет — const FText TransactionText = FText::Format(LOCTEXT("AutoAssignTransaction", "Auto-Assign Fixture {0}|plural(one=Patch, other=Patches)"), FixturePatchesToAutoAssign.Num());
922 Объявляет — const FScopedTransaction AutoAssignTransaction(TransactionText);
924 Объявляет — UE::DMXEditor::FixturePatchEditor::Private::FScopedEditChangeFixturePatches ScopedEditChange(FixturePatchesToAutoAssign);
925 Объявляет — const int32 AssignedToUniverse = UE::DMXEditor::AutoAssign::FAutoAssignUtility::AutoAssign(AutoAssignMode, DMXEditor.ToSharedRef(), FixturePatchesToAutoAssign, UniverseID, LastHoveredChannel);
927 Вызывает SharedData->SelectUniverse(AssignedToUniverse)
929 Вызывает RequestRefresh()
```

<a id="sym-867791"></a>

## SDMXPatchedUniverse::AssignFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 932 · function

```
void SDMXPatchedUniverse::AssignFixturePatches()
```

AST · строки 932–949

```
934 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesToAssign;
935 Если (!GetSelectedFixturePatches(FixturePatchesToAssign))
937   Завершает вызов без значения
940 Объявляет — const FText TransactionText = FText::Format(LOCTEXT("AssignTransaction", "Assign Fixture {0}|plural(one=Patch, other=Patches)"), FixturePatchesToAssign.Num());
941 Объявляет — const FScopedTransaction AssignTransaction(TransactionText);
943 Объявляет — UE::DMXEditor::FixturePatchEditor::Private::FScopedEditChangeFixturePatches ScopedEditChange(FixturePatchesToAssign);
944 Объявляет — const int32 FirstPatchedUniverse = UE::DMXEditor::AutoAssign::FAutoAssignUtility::Assign(FixturePatchesToAssign, UniverseID, LastHoveredChannel);
946 Вызывает SharedData->SelectUniverse(FirstPatchedUniverse)
948 Вызывает RequestRefresh()
```

<a id="sym-867792"></a>

## SDMXPatchedUniverse::AlignFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 951 · function

```
void SDMXPatchedUniverse::AlignFixturePatches()
```

AST · строки 951–966

```
953 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesToAlign;
954 Если (!GetSelectedFixturePatches(FixturePatchesToAlign))
956   Завершает вызов без значения
959 Объявляет — const FText TransactionText = FText::Format(LOCTEXT("AlignTransaction", "Align Fixture {0}|plural(one=Patch, other=Patches)"), FixturePatchesToAlign.Num());
960 Объявляет — const FScopedTransaction AlignTransaction(TransactionText);
962 Объявляет — UE::DMXEditor::FixturePatchEditor::Private::FScopedEditChangeFixturePatches ScopedEditChange(FixturePatchesToAlign);
963 Вызывает UE::DMXEditor::AutoAssign::FAutoAssignUtility::Align(FixturePatchesToAlign)
965 Вызывает RequestRefresh()
```

<a id="sym-867793"></a>

## SDMXPatchedUniverse::StackFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 968 · function

```
void SDMXPatchedUniverse::StackFixturePatches()
```

AST · строки 968–983

```
970 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesToStack;
971 Если (!GetSelectedFixturePatches(FixturePatchesToStack))
973   Завершает вызов без значения
976 Объявляет — const FText TransactionText = FText::Format(LOCTEXT("StackTransaction", "Stack Fixture {0}|plural(one=Patch, other=Patches)"), FixturePatchesToStack.Num());
977 Объявляет — const FScopedTransaction StackTransaction(TransactionText);
979 Объявляет — UE::DMXEditor::FixturePatchEditor::Private::FScopedEditChangeFixturePatches ScopedEditChange(FixturePatchesToStack);
980 Вызывает UE::DMXEditor::AutoAssign::FAutoAssignUtility::Stack(FixturePatchesToStack)
982 Вызывает RequestRefresh()
```

<a id="sym-867794"></a>

## SDMXPatchedUniverse::SpreadFixturePatchesOverUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 985 · function

```
void SDMXPatchedUniverse::SpreadFixturePatchesOverUniverses()
```

AST · строки 985–1000

```
987 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesToSpread;
988 Если (!GetSelectedFixturePatches(FixturePatchesToSpread))
990   Завершает вызов без значения
993 Объявляет — const FText TransactionText = FText::Format(LOCTEXT("SpreadOverUniverseTransaction", "Spread Fixture {0}|plural(one=Patch, other=Patches) over Universes"), FixturePatchesToSpread.Num());
994 Объявляет — const FScopedTransaction SpreadOverUniverseTransaction(TransactionText);
996 Объявляет — UE::DMXEditor::FixturePatchEditor::Private::FScopedEditChangeFixturePatches ScopedEditChange(FixturePatchesToSpread);
997 Вызывает UE::DMXEditor::AutoAssign::FAutoAssignUtility::SpreadOverUniverses(FixturePatchesToSpread)
999 Вызывает RequestRefresh()
```

<a id="sym-867795"></a>

## SDMXPatchedUniverse::GetSelectedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1002 · function

```
bool SDMXPatchedUniverse::GetSelectedFixturePatches(TArray<UDMXEntityFixturePatch * > & OutFixturePatchArray) const
```

AST · строки 1002–1011

```
1004 Вызывает OutFixturePatchArray.Reset()
1006 Вызывает Algo::TransformIf(SharedData->GetSelectedFixturePatches(), OutFixturePatchArray, [](const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch) { return WeakFixturePatch.IsValid(); }, [](const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch) { return WeakFixturePatch.Get(); })
1010 Возвращает !OutFixturePatchArray.IsEmpty()
```

<a id="sym-867796"></a>

## SDMXPatchedUniverse::GetSelectedFixturePatches::__anonc0f071a50e02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1007 · function

```
SDMXPatchedUniverse::GetSelectedFixturePatches::__anonc0f071a50e02(const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch)
```

Лямбда AST · строки 1007–1007

```
1007 Захват лямбды — []
1007 Возвращает WeakFixturePatch.IsValid()
```

<a id="sym-867797"></a>

## SDMXPatchedUniverse::GetSelectedFixturePatches::__anonc0f071a50f02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1008 · function

```
SDMXPatchedUniverse::GetSelectedFixturePatches::__anonc0f071a50f02(const TWeakObjectPtr<UDMXEntityFixturePatch>& WeakFixturePatch)
```

Лямбда AST · строки 1008–1008

```
1008 Захват лямбды — []
1008 Возвращает WeakFixturePatch.Get()
```

<a id="sym-867798"></a>

## SDMXPatchedUniverse::DoesDMXLibraryHaveReachableUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1013 · function

```
bool SDMXPatchedUniverse::DoesDMXLibraryHaveReachableUniverses() const
```

AST · строки 1013–1020

```
1015 Если (UDMXLibrary* DMXLibrary = GetDMXLibrary())
1017   Возвращает !DMXLibrary->GetInputPorts().IsEmpty() && !DMXLibrary->GetOutputPorts().IsEmpty()
1019 Возвращает false
```

<a id="sym-867799"></a>

## SDMXPatchedUniverse::GetTopmostFixturePatchOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1022 · function

```
UDMXEntityFixturePatch * SDMXPatchedUniverse::GetTopmostFixturePatchOnChannel(uint32 Channel) const
```

AST · строки 1022–1050

```
1024 Объявляет — TArray<TSharedPtr<FDMXFixturePatchNode>> Nodes(PatchedNodes);
1025 Вызывает Nodes.RemoveAll([Channel](const TSharedPtr<FDMXFixturePatchNode>& Node) { if (UDMXEntityFixturePatch* FixturePatch = Node->GetFixturePatch().Get()) { const uint32 PatchStartingChannel = FixturePatch->GetStartingChannel(); const TRange<uint32> FixturePatchRange(PatchStartingChannel, PatchStartingChannel + FixturePatch->GetChannelSpan()); return !FixturePatchRange.Contains(Channel); } return true; })
1037 Вызывает Nodes.Sort([](const TSharedPtr<FDMXFixturePatchNode>& NodeA, const TSharedPtr<FDMXFixturePatchNode>& NodeB) { return NodeA->GetZOrder() > NodeB->GetZOrder(); })
1042 Если (Nodes.IsEmpty())
1044   Возвращает nullptr
1046 Иначе
1048   Возвращает Nodes[0]->GetFixturePatch().Get()
```

<a id="sym-867800"></a>

## SDMXPatchedUniverse::GetTopmostFixturePatchOnChannel::__anonc0f071a51002

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1026 · function

```
SDMXPatchedUniverse::GetTopmostFixturePatchOnChannel::__anonc0f071a51002(const TSharedPtr<FDMXFixturePatchNode>& Node)
```

Лямбда AST · строки 1026–1035

```
1025 Захват лямбды — [Channel]
1027 Если (UDMXEntityFixturePatch* FixturePatch = Node->GetFixturePatch().Get())
1029   Объявляет — const uint32 PatchStartingChannel = FixturePatch->GetStartingChannel();
1030   Объявляет — const TRange<uint32> FixturePatchRange(PatchStartingChannel, PatchStartingChannel + FixturePatch->GetChannelSpan());
1032   Возвращает !FixturePatchRange.Contains(Channel)
1034 Возвращает true
```

<a id="sym-867801"></a>

## SDMXPatchedUniverse::GetTopmostFixturePatchOnChannel::__anonc0f071a51102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1038 · function

```
SDMXPatchedUniverse::GetTopmostFixturePatchOnChannel::__anonc0f071a51102(const TSharedPtr<FDMXFixturePatchNode>& NodeA, const TSharedPtr<FDMXFixturePatchNode>& NodeB)
```

Лямбда AST · строки 1038–1040

```
1037 Захват лямбды — []
1039 Возвращает NodeA->GetZOrder() > NodeB->GetZOrder()
```

<a id="sym-867802"></a>

## SDMXPatchedUniverse::GetFixturePatchesOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1052 · function

```
TArray<UDMXEntityFixturePatch * > SDMXPatchedUniverse::GetFixturePatchesOnChannel(uint32 Channel) const
```

AST · строки 1052–1077

```
1054 Объявляет — TArray<TSharedRef<FDMXFixturePatchNode>> Nodes(PatchedNodes);
1055 Вызывает Nodes.RemoveAll([Channel](const TSharedRef<FDMXFixturePatchNode>& Node) { if (UDMXEntityFixturePatch* FixturePatch = Node->GetFixturePatch().Get()) { const uint32 PatchStartingChannel = FixturePatch->GetStartingChannel(); const TRange<uint32> FixturePatchRange(PatchStartingChannel, PatchStartingChannel + FixturePatch->GetChannelSpan()); return !FixturePatchRange.Contains(Channel); } return true; })
1067 Объявляет — TArray<UDMXEntityFixturePatch*> Result;
1068 Перебор — for (const TSharedRef<FDMXFixturePatchNode>& Node : Nodes)
1070   Если (UDMXEntityFixturePatch* FixturePatch = Node->GetFixturePatch().Get())
1072     Вызывает Result.Add(FixturePatch)
1076 Возвращает Result
```

<a id="sym-867803"></a>

## SDMXPatchedUniverse::GetFixturePatchesOnChannel::__anonc0f071a51202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1056 · function

```
SDMXPatchedUniverse::GetFixturePatchesOnChannel::__anonc0f071a51202(const TSharedRef<FDMXFixturePatchNode>& Node)
```

Лямбда AST · строки 1056–1065

```
1055 Захват лямбды — [Channel]
1057 Если (UDMXEntityFixturePatch* FixturePatch = Node->GetFixturePatch().Get())
1059   Объявляет — const uint32 PatchStartingChannel = FixturePatch->GetStartingChannel();
1060   Объявляет — const TRange<uint32> FixturePatchRange(PatchStartingChannel, PatchStartingChannel + FixturePatch->GetChannelSpan());
1062   Возвращает !FixturePatchRange.Contains(Channel)
1064 Возвращает true
```

<a id="sym-867804"></a>

## SDMXPatchedUniverse::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1079 · function

```
UDMXLibrary * SDMXPatchedUniverse::GetDMXLibrary() const
```

AST · строки 1079–1086

```
1081 Если (TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin())
1083   Возвращает DMXEditor->GetDMXLibrary()
1085 Возвращает nullptr
```

<a id="sym-867805"></a>

## SDMXPatchedUniverse::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1088 · function

```
void SDMXPatchedUniverse::RegisterCommands()
```

AST · строки 1088–1114

```
1090 Если (CommandList.IsValid())
1092   Завершает вызов без значения
1096 Записывает в CommandList значение MakeShared<FUICommandList>()
1098 Объявляет — using namespace UE::DMXEditor::AutoAssign;
1099 Вызывает CommandList->MapAction ( FDMXEditorCommands::Get().AutoAssignSelectedUniverse, FExecuteAction::CreateSP(this, &SDMXPatchedUniverse::AutoAssignFixturePatches, EAutoAssignMode::SelectedUniverse) )
1104 Вызывает CommandList->MapAction ( FDMXEditorCommands::Get().Align, FExecuteAction::CreateSP(this, &SDMXPatchedUniverse::AlignFixturePatches) )
1109 Вызывает CommandList->MapAction ( FDMXEditorCommands::Get().Stack, FExecuteAction::CreateSP(this, &SDMXPatchedUniverse::StackFixturePatches) )
```

<a id="sym-867806"></a>

## SDMXPatchedUniverse::CreateContextMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1116 · function

```
TSharedRef<SWidget> SDMXPatchedUniverse::CreateContextMenu(int32 Channel)
```

AST · строки 1116–1255

```
1118 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
1119 Если (!DMXLibrary)
1121   Возвращает SNullWidget::NullWidget
1124 Объявляет — constexpr bool bCloseWindowAfterMenuSelection = true;
1125 Объявляет — FMenuBuilder MenuBuilder(bCloseWindowAfterMenuSelection, CommandList);
1127 Если (!SharedData->GetSelectedFixturePatches().IsEmpty())
1129   Объявляет — using namespace UE::DMXEditor::AutoAssign;
1132   Вызывает MenuBuilder.BeginSection("AutoAssignSection", LOCTEXT("AutoAssignActionsSection", "Auto-Assign"))
1134   Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().AutoAssignSelectedUniverse)
1136   Объявляет — const FText AutoAssignUnderMouseAssignLabel = FText::Format(LOCTEXT("AutoAssignUnderMouseAssignLabel", "Auto-Assign at {0}.{1}"), FText::FromString(FString::FromInt(UniverseID)), FText::FromString(FString::FromInt(LastHoveredChannel)));
1137   Вызывает MenuBuilder.AddMenuEntry ( AutoAssignUnderMouseAssignLabel, LOCTEXT("AutoAssignTooltip", "Auto-assigns selected patches to first consecutive range of free channels, starting from the current mouse position."), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDMXPatchedUniverse::AutoAssignFixturePatches, EAutoAssignMode::UserDefinedChannel), FCanExecuteAction::CreateLambda([this, SharedThis = AsShared()] { return !SharedData->GetSelectedFixturePatches().IsEmpty(); }) ), NAME_None, EUserInterfaceActionType::Button )
1151   Вызывает MenuBuilder.EndSection()
1154   Вызывает MenuBuilder.BeginSection("AssignSection", LOCTEXT("AssignSection", "Assign"))
1156   Объявляет — const FText AssignLabel = FText::Format(LOCTEXT("AssignMenuLabel", "Assign to {0}.{1}"), FText::FromString(FString::FromInt(UniverseID)), FText::FromString(FString::FromInt(LastHoveredChannel)));
1157   Вызывает MenuBuilder.AddMenuEntry ( AssignLabel, LOCTEXT("AssignTooltip", "Assigns selected patches to the hovered channel"), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDMXPatchedUniverse::AssignFixturePatches), FCanExecuteAction::CreateLambda([this, SharedThis = AsShared()] { return !SharedData->GetSelectedFixturePatches().IsEmpty(); }) ), NAME_None, EUserInterfaceActionType::Button )
1170   Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().Align)
1171   Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().Stack)
1172   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("SpreadOverUniversesLabel", "Spread over Universes"), LOCTEXT("SpreadOverUniversesTooltip", "Assigns each patch to its own Universe"), FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDMXPatchedUniverse::SpreadFixturePatchesOverUniverses), FCanExecuteAction::CreateLambda([this, SharedThis = AsShared()] { return SharedData->GetSelectedFixturePatches().Num() > 1; }) ), NAME_None, EUserInterfaceActionType::Button )
1186   Вызывает MenuBuilder.EndSection()
1189 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatchesOnChannel = GetFixturePatchesOnChannel(Channel);
1190 Если (FixturePatchesOnChannel.Num() > 1)
1193   Вызывает MenuBuilder.BeginSection("SelectSection", LOCTEXT("SelectSection", "Select"))
1197   Объявляет — const FUIAction Action( FExecuteAction::CreateLambda([FixturePatchesOnChannel, this]() { if (SharedData.IsValid()) { TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> WeakFixturePatchesOnChannel; for (UDMXEntityFixturePatch* FixturePatch : FixturePatchesOnChannel) { WeakFixturePatchesOnChannel.Add(FixturePatch); } SharedData->SelectFixturePatches(WeakFixturePatchesOnChannel); } }));
1211   Объявляет — const FText SelectAllText = LOCTEXT("SelectAllFixturePatchesContextMenuEntry", "Select All");
1212   Объявляет — const TSharedRef<SWidget> Widget = SNew(STextBlock) .Text(SelectAllText);
1216   Вызывает MenuBuilder.AddMenuEntry(Action, Widget)
1219   Вызывает MenuBuilder.AddSeparator()
1223   Объявляет — const TArray<UDMXEntityFixturePatch*> DMXFixturePatchesInLibrary = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
1224   Вызывает FixturePatchesOnChannel.Sort([&DMXFixturePatchesInLibrary](const UDMXEntityFixturePatch& FixturePatchA, const UDMXEntityFixturePatch& FixturePatchB) { return DMXFixturePatchesInLibrary.IndexOfByKey(&FixturePatchA) < DMXFixturePatchesInLibrary.IndexOfByKey(&FixturePatchB); })
1229   Перебор — for (TWeakObjectPtr<UDMXEntityFixturePatch> WeakFixturePatch : FixturePatchesOnChannel)
1231     Объявляет — const FUIAction Action( FExecuteAction::CreateLambda([this, WeakFixturePatch]() { if (SharedData.IsValid() && WeakFixturePatch.IsValid()) { SharedData->SelectFixturePatch(WeakFixturePatch.Get()); } }) );
1241     Объявляет — const FText FixturePatchName = FText::FromString(WeakFixturePatch->Name);
1242     Объявляет — const TSharedRef<SWidget> Widget = SNew(STextBlock) .Text(FixturePatchName);
1246     Вызывает MenuBuilder.AddMenuEntry(Action, Widget)
1251   Вызывает MenuBuilder.EndSection()
1254 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-867807"></a>

## SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1145 · function

```
SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51302
```

Лямбда AST · строки 1145–1145

```
1145 Захват лямбды — [this, SharedThis = AsShared()]
1145 Возвращает !SharedData->GetSelectedFixturePatches().IsEmpty()
```

<a id="sym-867808"></a>

## SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1165 · function

```
SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51402
```

Лямбда AST · строки 1165–1165

```
1165 Захват лямбды — [this, SharedThis = AsShared()]
1165 Возвращает !SharedData->GetSelectedFixturePatches().IsEmpty()
```

<a id="sym-867809"></a>

## SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1180 · function

```
SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51502
```

Лямбда AST · строки 1180–1180

```
1180 Захват лямбды — [this, SharedThis = AsShared()]
1180 Возвращает SharedData->GetSelectedFixturePatches().Num() > 1
```

<a id="sym-867810"></a>

## SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1199 · function

```
SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51602()
```

Лямбда AST · строки 1199–1209

```
1198 Захват лямбды — [FixturePatchesOnChannel, this]
1200 Если (SharedData.IsValid())
1202   Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> WeakFixturePatchesOnChannel;
1203   Перебор — for (UDMXEntityFixturePatch* FixturePatch : FixturePatchesOnChannel)
1205     Вызывает WeakFixturePatchesOnChannel.Add(FixturePatch)
1207   Вызывает SharedData->SelectFixturePatches(WeakFixturePatchesOnChannel)
```

<a id="sym-867811"></a>

## SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1225 · function

```
SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51702(const UDMXEntityFixturePatch& FixturePatchA, const UDMXEntityFixturePatch& FixturePatchB)
```

Лямбда AST · строки 1225–1227

```
1224 Захват лямбды — [&DMXFixturePatchesInLibrary]
1226 Возвращает DMXFixturePatchesInLibrary.IndexOfByKey(&FixturePatchA) < DMXFixturePatchesInLibrary.IndexOfByKey(&FixturePatchB)
```

<a id="sym-867812"></a>

## SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.cpp, строка 1233 · function

```
SDMXPatchedUniverse::CreateContextMenu::__anonc0f071a51802()
```

Лямбда AST · строки 1233–1238

```
1232 Захват лямбды — [this, WeakFixturePatch]
1234 Если (SharedData.IsValid() && WeakFixturePatch.IsValid())
1236   Вызывает SharedData->SelectFixturePatch(WeakFixturePatch.Get())
```

<a id="sym-867813"></a>

## SDMXPatchedUniverse::DECLARE_DELEGATE_ThreeParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 42 · prototype

```
SDMXPatchedUniverse::DECLARE_DELEGATE_ThreeParams(FOnDragOverChannel,int32,int32,const FDragDropEvent &)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDragOverChannel,int32,int32,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-867814"></a>

## SDMXPatchedUniverse::DECLARE_DELEGATE_RetVal_ThreeParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 44 · prototype

```
SDMXPatchedUniverse::DECLARE_DELEGATE_RetVal_ThreeParams(FReply,FOnDropOntoChannel,int32,int32,const FDragDropEvent &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDropOntoChannel,int32,int32,const FDragDropEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-867815"></a>

## SDMXPatchedUniverse::SDMXPatchedUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 47 · function

```
SDMXPatchedUniverse::SDMXPatchedUniverse()
```

AST · строки 47–49

```
48 Инициализирует — : PatchedUniverseReachability(EDMXPatchedUniverseReachability::UnreachableForInputAndOutputPorts)
49 Пустое тело функции.
```

<a id="sym-867816"></a>

## SDMXPatchedUniverse::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 51 · function

```
SDMXPatchedUniverse::SLATE_BEGIN_ARGS(SDMXPatchedUniverse)
```

AST · строки 51–57

```
52 Инициализирует — : _UniverseID(0) , _DMXEditor(nullptr) , _OnDragEnterChannel() , _OnDragLeaveChannel() , _OnDropOntoChannel()
57 Пустое тело функции.
```

<a id="sym-867817"></a>

## SDMXPatchedUniverse::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 58 · prototype

```
SDMXPatchedUniverse::SLATE_ARGUMENT(int32,UniverseID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-867818"></a>

## SDMXPatchedUniverse::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 77 · prototype

```
void SDMXPatchedUniverse::RequestRefresh()
```

Комментарий исходника

```
Requests to refresh the Widget on the next tick
```

<a id="sym-867819"></a>

## SDMXPatchedUniverse::SetMonitorInputsEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 80 · prototype

```
void SDMXPatchedUniverse::SetMonitorInputsEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0868.md#sym-867747)

Комментарий исходника

```
Sets if this universe should monitor inputs
```

<a id="sym-867820"></a>

## SDMXPatchedUniverse::FindOrAdd

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 83 · prototype

```
bool SDMXPatchedUniverse::FindOrAdd(const TSharedRef<FDMXFixturePatchNode> & Node)
```

[Разбор связанной реализации](symbols-0868.md#sym-867749)

Комментарий исходника

```
Finds or adds a Node to this Universe
```

<a id="sym-867821"></a>

## SDMXPatchedUniverse::Remove

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 86 · prototype

```
void SDMXPatchedUniverse::Remove(const TSharedRef<FDMXFixturePatchNode> & Node)
```

[Разбор связанной реализации](symbols-0868.md#sym-867750)

Комментарий исходника

```
Removes a Node from this Universe
```

<a id="sym-867822"></a>

## SDMXPatchedUniverse::CanAssignFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 89 · prototype

```
bool SDMXPatchedUniverse::CanAssignFixturePatch(TWeakObjectPtr<UDMXEntityFixturePatch> TestedPatch) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867751)

Комментарий исходника

```
Returns wether the patch can be patched to its current channels
```

<a id="sym-867823"></a>

## SDMXPatchedUniverse::CanAssignFixturePatch

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 92 · prototype

```
bool SDMXPatchedUniverse::CanAssignFixturePatch(TWeakObjectPtr<UDMXEntityFixturePatch> TestedPatch,int32 StartingChannel) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867752)

Комментарий исходника

```
Returns wether the patch can be patched to specified channel
```

<a id="sym-867824"></a>

## SDMXPatchedUniverse::CanAssignNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 95 · prototype

```
bool SDMXPatchedUniverse::CanAssignNode(const TSharedPtr<FDMXFixturePatchNode> & TestedNode,int32 StartingChannel) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867753)

Комментарий исходника

```
Returns wether the node can be patched to specified channel
```

<a id="sym-867825"></a>

## SDMXPatchedUniverse::FindPatchNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 98 · prototype

```
TSharedPtr<FDMXFixturePatchNode> SDMXPatchedUniverse::FindPatchNode(TWeakObjectPtr<UDMXEntityFixturePatch> FixturePatch) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867754)

Комментарий исходника

```
Returns if the node is patched in the unvierse
```

<a id="sym-867826"></a>

## SDMXPatchedUniverse::FindPatchNodeOfType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 101 · prototype

```
TSharedPtr<FDMXFixturePatchNode> SDMXPatchedUniverse::FindPatchNodeOfType(UDMXEntityFixtureType * Type,const TSharedPtr<FDMXFixturePatchNode> & IgoredNode) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867756)

Комментарий исходника

```
Returns first node with same fixture type as specified node
```

<a id="sym-867827"></a>

## SDMXPatchedUniverse::GetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 104 · function

```
int32 SDMXPatchedUniverse::GetUniverseID() const
```

AST · строки 104–104

```
104 Возвращает UniverseID
```

<a id="sym-867828"></a>

## SDMXPatchedUniverse::GetPatchedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 107 · function

```
const TArray<TSharedRef<FDMXFixturePatchNode>> & SDMXPatchedUniverse::GetPatchedNodes() const
```

Границы Ctags · строки 107–107

```
107 Возвращает PatchedNodes
```

<a id="sym-867829"></a>

## SDMXPatchedUniverse::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 111 · prototype

```
void SDMXPatchedUniverse::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0868.md#sym-867757)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-867830"></a>

## SDMXPatchedUniverse::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 116 · prototype

```
void SDMXPatchedUniverse::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

[Разбор связанной реализации](symbols-0868.md#sym-867758)

Комментарий исходника

```
Called when a Fixture Patch changed
```

<a id="sym-867831"></a>

## SDMXPatchedUniverse::OnReceiveDMXEnabledChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 119 · prototype

```
void SDMXPatchedUniverse::OnReceiveDMXEnabledChanged(bool bNewEnabled)
```

[Разбор связанной реализации](symbols-0868.md#sym-867760)

Комментарий исходника

```
Called when receive DMX was enabled or disabled
```

<a id="sym-867832"></a>

## SDMXPatchedUniverse::SetUniverseIDInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 122 · prototype

```
void SDMXPatchedUniverse::SetUniverseIDInternal(int32 NewUniverseID)
```

[Разбор связанной реализации](symbols-0868.md#sym-867761)

Комментарий исходника

```
Shows the universe directly
```

<a id="sym-867833"></a>

## SDMXPatchedUniverse::RefreshInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 125 · prototype

```
void SDMXPatchedUniverse::RefreshInternal()
```

[Разбор связанной реализации](symbols-0868.md#sym-867764)

Комментарий исходника

```
Refreshes the widget directly
```

<a id="sym-867834"></a>

## SDMXPatchedUniverse::UpdateNodesHoveredState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 128 · prototype

```
void SDMXPatchedUniverse::UpdateNodesHoveredState()
```

[Разбор связанной реализации](symbols-0868.md#sym-867765)

Комментарий исходника

```
Updates the hover state of all nodes
```

<a id="sym-867835"></a>

## SDMXPatchedUniverse::UpdateMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 131 · prototype

```
void SDMXPatchedUniverse::UpdateMonitor()
```

[Разбор связанной реализации](symbols-0868.md#sym-867766)

Комментарий исходника

```
Updates the monitor
```

<a id="sym-867836"></a>

## SDMXPatchedUniverse::ResetMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 134 · prototype

```
void SDMXPatchedUniverse::ResetMonitor()
```

[Разбор связанной реализации](symbols-0868.md#sym-867767)

Комментарий исходника

```
Resets the Monitor
```

<a id="sym-867837"></a>

## SDMXPatchedUniverse::CreateChannelConnectors

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 137 · prototype

```
void SDMXPatchedUniverse::CreateChannelConnectors()
```

[Разбор связанной реализации](symbols-0868.md#sym-867748)

Комментарий исходника

```
Creates a a new grid of channels
```

<a id="sym-867838"></a>

## SDMXPatchedUniverse::GetHeaderText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 140 · prototype

```
FText SDMXPatchedUniverse::GetHeaderText() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867783)

Комментарий исходника

```
Returns the name of the universe displayed
```

<a id="sym-867839"></a>

## SDMXPatchedUniverse::HandleOnChannelHovered

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 143 · prototype

```
void SDMXPatchedUniverse::HandleOnChannelHovered(int32 Channel)
```

[Разбор связанной реализации](symbols-0868.md#sym-867768)

Комментарий исходника

```
Called when a channel is hovered
```

<a id="sym-867840"></a>

## SDMXPatchedUniverse::HandleOnChannelUnhovered

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 146 · prototype

```
void SDMXPatchedUniverse::HandleOnChannelUnhovered(int32 Channel)
```

[Разбор связанной реализации](symbols-0868.md#sym-867769)

Комментарий исходника

```
Called when a channel is unhovered
```

<a id="sym-867841"></a>

## SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 149 · prototype

```
FReply SDMXPatchedUniverse::HandleOnMouseButtonDownOnChannel(uint32 Channel,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867770)

Комментарий исходника

```
Handles when a mouse button was pressed on a Channel
```

<a id="sym-867842"></a>

## SDMXPatchedUniverse::HandleOnMouseButtonUpOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 152 · prototype

```
FReply SDMXPatchedUniverse::HandleOnMouseButtonUpOnChannel(uint32 Channel,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867776)

Комментарий исходника

```
Handles when a mouse button was released on a Channel
```

<a id="sym-867843"></a>

## SDMXPatchedUniverse::HandleOnDragDetectedOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 155 · prototype

```
FReply SDMXPatchedUniverse::HandleOnDragDetectedOnChannel(uint32 Channel,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867777)

Комментарий исходника

```
Handles when a Channel was dragged
```

<a id="sym-867844"></a>

## SDMXPatchedUniverse::HandleDragEnterChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 158 · prototype

```
void SDMXPatchedUniverse::HandleDragEnterChannel(uint32 Channel,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867780)

Комментарий исходника

```
Handles when drag enters a channel
```

<a id="sym-867845"></a>

## SDMXPatchedUniverse::HandleDragLeaveChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 161 · prototype

```
void SDMXPatchedUniverse::HandleDragLeaveChannel(uint32 Channel,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867781)

Комментарий исходника

```
Handles when drag leaves a channel
```

<a id="sym-867846"></a>

## SDMXPatchedUniverse::HandleDropOntoChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 164 · prototype

```
FReply SDMXPatchedUniverse::HandleDropOntoChannel(uint32 Channel,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0868.md#sym-867782)

Комментарий исходника

```
Handles when drag dropped onto a channel
```

<a id="sym-867847"></a>

## SDMXPatchedUniverse::UpdateZOrderOfNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 167 · prototype

```
void SDMXPatchedUniverse::UpdateZOrderOfNodes()
```

[Разбор связанной реализации](symbols-0868.md#sym-867784)

Комментарий исходника

```
Updates the ZOrder of all Nodes
```

<a id="sym-867848"></a>

## SDMXPatchedUniverse::GetPatchedUniverseReachabilityBannerVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 170 · prototype

```
EVisibility SDMXPatchedUniverse::GetPatchedUniverseReachabilityBannerVisibility() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867786)

Комментарий исходника

```
Returns wether the out of controllers' ranges banner should be visible
```

<a id="sym-867849"></a>

## SDMXPatchedUniverse::UpdatePatchedUniverseReachability

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 173 · prototype

```
void SDMXPatchedUniverse::UpdatePatchedUniverseReachability()
```

[Разбор связанной реализации](symbols-0868.md#sym-867787)

Комментарий исходника

```
Updates bOutOfControllersRanges member
```

<a id="sym-867850"></a>

## SDMXPatchedUniverse::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 176 · prototype

```
void SDMXPatchedUniverse::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-0868.md#sym-867788)

Комментарий исходника

```
Called when selection changed
```

<a id="sym-867851"></a>

## SDMXPatchedUniverse::AutoAssignFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 179 · prototype

```
void SDMXPatchedUniverse::AutoAssignFixturePatches(UE::DMXEditor::AutoAssign::EAutoAssignMode AutoAssignMode)
```

[Разбор связанной реализации](symbols-0868.md#sym-867790)

Комментарий исходника

```
Auto assigns selected Fixture Patches
```

<a id="sym-867852"></a>

## SDMXPatchedUniverse::AssignFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 182 · prototype

```
void SDMXPatchedUniverse::AssignFixturePatches()
```

[Разбор связанной реализации](symbols-0868.md#sym-867791)

Комментарий исходника

```
Assign selected Fixture Patches
```

<a id="sym-867853"></a>

## SDMXPatchedUniverse::AlignFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 185 · prototype

```
void SDMXPatchedUniverse::AlignFixturePatches()
```

[Разбор связанной реализации](symbols-0868.md#sym-867792)

Комментарий исходника

```
Aligns selected Fixture Patches
```

<a id="sym-867854"></a>

## SDMXPatchedUniverse::StackFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 188 · prototype

```
void SDMXPatchedUniverse::StackFixturePatches()
```

[Разбор связанной реализации](symbols-0868.md#sym-867793)

Комментарий исходника

```
Stacks selected Fixture Patches
```

<a id="sym-867855"></a>

## SDMXPatchedUniverse::SpreadFixturePatchesOverUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 191 · prototype

```
void SDMXPatchedUniverse::SpreadFixturePatchesOverUniverses()
```

[Разбор связанной реализации](symbols-0868.md#sym-867794)

Комментарий исходника

```
Spreads selected Fixture Patches over Universes
```

<a id="sym-867856"></a>

## SDMXPatchedUniverse::GetSelectedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 194 · prototype

```
bool SDMXPatchedUniverse::GetSelectedFixturePatches(TArray<UDMXEntityFixturePatch * > & OutFixturePatchArray) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867795)

Комментарий исходника

```
Gets selected fixture patches. Returns false if no patches are selected
```

<a id="sym-867857"></a>

## SDMXPatchedUniverse::DoesDMXLibraryHaveReachableUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 197 · prototype

```
bool SDMXPatchedUniverse::DoesDMXLibraryHaveReachableUniverses() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867798)

Комментарий исходника

```
Returns true if the DMX Library has reachable Universes
```

<a id="sym-867858"></a>

## SDMXPatchedUniverse::GetTopmostFixturePatchOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 200 · prototype

```
UDMXEntityFixturePatch * SDMXPatchedUniverse::GetTopmostFixturePatchOnChannel(uint32 Channel) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867799)

Комментарий исходника

```
Returns the Fixture Patch that is topmost under Channel
```

<a id="sym-867859"></a>

## SDMXPatchedUniverse::GetFixturePatchesOnChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 203 · prototype

```
TArray<UDMXEntityFixturePatch * > SDMXPatchedUniverse::GetFixturePatchesOnChannel(uint32 Channel) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867802)

Комментарий исходника

```
Returns all Fixture Patches on a Channel ID
```

<a id="sym-867860"></a>

## SDMXPatchedUniverse::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 206 · prototype

```
UDMXLibrary * SDMXPatchedUniverse::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867804)

Комментарий исходника

```
Returns the DMXLibrary or nullptr if not available
```

<a id="sym-867861"></a>

## SDMXPatchedUniverse::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 264 · prototype

```
void SDMXPatchedUniverse::RegisterCommands()
```

[Разбор связанной реализации](symbols-0868.md#sym-867805)

Комментарий исходника

```
Registers commands for this widget
```

<a id="sym-867862"></a>

## SDMXPatchedUniverse::CreateContextMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXPatchedUniverse.h, строка 267 · prototype

```
TSharedRef<SWidget> SDMXPatchedUniverse::CreateContextMenu(int32 Channel)
```

[Разбор связанной реализации](symbols-0868.md#sym-867806)

Комментарий исходника

```
Creates the right click context menu
```

<a id="sym-867863"></a>

## UE::DMX::SDMXReadOnlyFixturePatchListNamespace::Private::FScopedRestoreSelection::FScopedRestoreSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 33 · function

```
UE::DMX::SDMXReadOnlyFixturePatchListNamespace::Private::FScopedRestoreSelection::FScopedRestoreSelection(const TSharedRef<SDMXReadOnlyFixturePatchList> & InFixturePatchList)
```

AST · строки 33–37

```
34 Инициализирует — : FixturePatchList(InFixturePatchList)
36 Записывает в SelectedItemsToRestore значение FixturePatchList->GetSelectedItems()
```

<a id="sym-867864"></a>

## UE::DMX::SDMXReadOnlyFixturePatchListNamespace::Private::FScopedRestoreSelection::~FScopedRestoreSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 39 · function

```
UE::DMX::SDMXReadOnlyFixturePatchListNamespace::Private::FScopedRestoreSelection::~FScopedRestoreSelection()
```

AST · строки 39–57

```
41 Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> NewListItems = FixturePatchList->GetListItems();
43 Объявляет — TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> NewSelection;
44 Перебор — for (const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemToRestore : SelectedItemsToRestore)
46   Объявляет — const TSharedPtr<FDMXReadOnlyFixturePatchListItem>* CorrespondingItemPtr = Algo::FindByPredicate(NewListItems, [ItemToRestore](const TSharedPtr<FDMXReadOnlyFixturePatchListItem> NewItem) { return NewItem.IsValid() && ItemToRestore.IsValid() && NewItem->GetFixturePatch() == ItemToRestore->GetFixturePatch(); });
50   Если (CorrespondingItemPtr)
52     Вызывает NewSelection.Add(*CorrespondingItemPtr)
56 Вызывает FixturePatchList->SelectItems(NewSelection)
```

<a id="sym-867865"></a>

## UE::DMX::SDMXReadOnlyFixturePatchListNamespace::Private::FScopedRestoreSelection::~FScopedRestoreSelection::__anon9cd29aec0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 47 · function

```
UE::DMX::SDMXReadOnlyFixturePatchListNamespace::Private::FScopedRestoreSelection::~FScopedRestoreSelection::__anon9cd29aec0102(const TSharedPtr<FDMXReadOnlyFixturePatchListItem> NewItem)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [ItemToRestore]
48 Возвращает NewItem.IsValid() && ItemToRestore.IsValid() && NewItem->GetFixturePatch() == ItemToRestore->GetFixturePatch()
```

<a id="sym-867866"></a>

## SDMXReadOnlyFixturePatchList::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 75 · function

```
void SDMXReadOnlyFixturePatchList::Construct(const FArguments & InArgs)
```

AST · строки 75–140

```
77 Записывает в WeakDMXLibrary значение InArgs._DMXLibrary
78 Записывает в OnRowDragDetectedDelegate значение InArgs._OnRowDragDetected
80 Операция — ChildSlot [ SNew(SVerticalBox) // SearchBox section + SVerticalBox::Slot() .Padding(8.f, 0.f, 8.f, 8.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(0.f, 0.f, 4.f, 0.f) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .HasDownArrow(true) .OnGetMenuContent(this, &SDMXReadOnlyFixturePatchList::GenerateHeaderRowFilterMenu) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SDMXReadOnlyFixturePatchList::OnSearchTextChanged) .ToolTipText(LOCTEXT("SearchBarTooltip", "Examples:\n\n* PatchName\n* FixtureTypeName\n* SomeMode\n* 1.\n* 1.1\n* Universe 1\n* Uni 1-3\n* Uni 1, 3\n* Uni 1, 4-5'.")) ] ] // ListView section + SVerticalBox::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<FDMXReadOnlyFixturePatchListItem>>) .HeaderRow(GenerateHeaderRow()) .ListItemsSource(&ListItems) .OnGenerateRow(this, &SDMXReadOnlyFixturePatchList::OnGenerateRow) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .OnSelectionChanged(InArgs._OnRowSelectionChanged) .OnMouseButtonClick(InArgs._OnRowClicked) .OnMouseButtonDoubleClick(InArgs._OnRowDoubleClicked) ] ]
132 Вызывает UDMXLibrary::GetOnEntitiesAdded().AddSP(this, &SDMXReadOnlyFixturePatchList::OnEntityAddedOrRemoved)
133 Вызывает UDMXLibrary::GetOnEntitiesRemoved().AddSP(this, &SDMXReadOnlyFixturePatchList::OnEntityAddedOrRemoved)
134 Вызывает UDMXEntityFixturePatch::GetOnFixturePatchChanged().AddSP(this, &SDMXReadOnlyFixturePatchList::OnFixturePatchChanged)
135 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXReadOnlyFixturePatchList::OnFixtureTypeChanged)
137 Вызывает ApplyListDescriptor(InArgs._ListDescriptor)
139 Вызывает ForceRefresh()
```

<a id="sym-867867"></a>

## SDMXReadOnlyFixturePatchList::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 142 · function

```
void SDMXReadOnlyFixturePatchList::RequestRefresh()
```

AST · строки 142–148

```
144 Если (!ListRefreshTimerHandle.IsValid())
146   Записывает в ListRefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXReadOnlyFixturePatchList::ForceRefresh))
```

<a id="sym-867868"></a>

## SDMXReadOnlyFixturePatchList::GetFixturePatchesInDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 150 · function

```
TArray<UDMXEntityFixturePatch * > SDMXReadOnlyFixturePatchList::GetFixturePatchesInDMXLibrary() const
```

AST · строки 150–158

```
152 Если (WeakDMXLibrary.IsValid())
154   Возвращает WeakDMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>()
157 Возвращает TArray<UDMXEntityFixturePatch*>()
```

<a id="sym-867869"></a>

## SDMXReadOnlyFixturePatchList::GetFixturePatchesInList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 160 · function

```
TArray<UDMXEntityFixturePatch * > SDMXReadOnlyFixturePatchList::GetFixturePatchesInList() const
```

AST · строки 160–174

```
162 Объявляет — TArray<UDMXEntityFixturePatch*> FixturePatches;
163 Вызывает Algo::TransformIf(ListItems, FixturePatches, [](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return Item.IsValid() && Item->GetFixturePatch(); }, [](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return Item->GetFixturePatch(); })
173 Возвращает FixturePatches
```

<a id="sym-867870"></a>

## SDMXReadOnlyFixturePatchList::GetFixturePatchesInList::__anon9cd29aec0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 165 · function

```
SDMXReadOnlyFixturePatchList::GetFixturePatchesInList::__anon9cd29aec0202(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — []
166 Возвращает Item.IsValid() && Item->GetFixturePatch()
```

<a id="sym-867871"></a>

## SDMXReadOnlyFixturePatchList::GetFixturePatchesInList::__anon9cd29aec0302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 169 · function

```
SDMXReadOnlyFixturePatchList::GetFixturePatchesInList::__anon9cd29aec0302(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item)
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — []
170 Возвращает Item->GetFixturePatch()
```

<a id="sym-867872"></a>

## SDMXReadOnlyFixturePatchList::GetSelectedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 176 · function

```
TArray<UDMXEntityFixturePatch * > SDMXReadOnlyFixturePatchList::GetSelectedFixturePatches() const
```

AST · строки 176–191

```
178 Объявляет — const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> SelectedItems = GetSelectedItems();
179 Объявляет — TArray<UDMXEntityFixturePatch*> Result;
180 Вызывает Algo::TransformIf(SelectedItems, Result, [](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return Item.IsValid() && Item->GetFixturePatch(); }, [](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return Item->GetFixturePatch(); })
190 Возвращает Result
```

<a id="sym-867873"></a>

## SDMXReadOnlyFixturePatchList::GetSelectedFixturePatches::__anon9cd29aec0402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 182 · function

```
SDMXReadOnlyFixturePatchList::GetSelectedFixturePatches::__anon9cd29aec0402(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — []
183 Возвращает Item.IsValid() && Item->GetFixturePatch()
```

<a id="sym-867874"></a>

## SDMXReadOnlyFixturePatchList::GetSelectedFixturePatches::__anon9cd29aec0502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 186 · function

```
SDMXReadOnlyFixturePatchList::GetSelectedFixturePatches::__anon9cd29aec0502(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — []
187 Возвращает Item->GetFixturePatch()
```

<a id="sym-867875"></a>

## SDMXReadOnlyFixturePatchList::SetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 193 · function

```
void SDMXReadOnlyFixturePatchList::SetDMXLibrary(UDMXLibrary * InDMXLibrary)
```

AST · строки 193–200

```
195 Если (WeakDMXLibrary.Get() != InDMXLibrary)
197   Записывает в WeakDMXLibrary значение InDMXLibrary
198   Вызывает RequestRefresh()
```

<a id="sym-867876"></a>

## SDMXReadOnlyFixturePatchList::SetExcludedFixturePatches

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 202 · function

```
void SDMXReadOnlyFixturePatchList::SetExcludedFixturePatches(const TArray<UDMXEntityFixturePatch * > & NewExcludedFixturePatches)
```

Выполняет присваивание ExcludedFixturePatches из NewExcludedFixturePatches. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–205

```
204 Записывает в ExcludedFixturePatches значение NewExcludedFixturePatches
```

<a id="sym-867877"></a>

## SDMXReadOnlyFixturePatchList::SelectItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 207 · function

```
void SDMXReadOnlyFixturePatchList::SelectItems(const TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> & ItemsToSelect,ESelectInfo::Type SelectInfo)
```

AST · строки 207–213

```
209 Вызывает ListView->ClearSelection()
211 Объявляет — constexpr bool bSelected = true;
212 Вызывает ListView->SetItemSelection(ItemsToSelect, bSelected, SelectInfo)
```

<a id="sym-867878"></a>

## SDMXReadOnlyFixturePatchList::SetItemSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 215 · function

```
void SDMXReadOnlyFixturePatchList::SetItemSelection(TSharedPtr<FDMXReadOnlyFixturePatchListItem> SelectedItem,bool bSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 215–221

```
217 Если (ListView.IsValid())
219   Вызывает ListView->SetItemSelection(SelectedItem, bSelected, SelectInfo)
```

<a id="sym-867879"></a>

## SDMXReadOnlyFixturePatchList::GetSelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 223 · function

```
TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> SDMXReadOnlyFixturePatchList::GetSelectedItems() const
```

AST · строки 223–226

```
225 Возвращает ListView.IsValid() ? ListView->GetSelectedItems() : TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>>()
```

<a id="sym-867880"></a>

## SDMXReadOnlyFixturePatchList::MakeListDescriptor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 228 · function

```
FDMXReadOnlyFixturePatchListDescriptor SDMXReadOnlyFixturePatchList::MakeListDescriptor() const
```

AST · строки 228–235

```
230 Объявляет — FDMXReadOnlyFixturePatchListDescriptor ListDescriptor;
231 Записывает в ListDescriptor.SortedByColumnID значение SortedByColumnID
232 Вызывает ListDescriptor.ColumnIDToShowStateMap.Append(ColumnIDToShowStateMap)
234 Возвращает ListDescriptor
```

<a id="sym-867881"></a>

## SDMXReadOnlyFixturePatchList::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 237 · function

```
void SDMXReadOnlyFixturePatchList::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами ExcludedFixturePatches. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает Collector.AddReferencedObjects(ExcludedFixturePatches)
```

<a id="sym-867882"></a>

## SDMXReadOnlyFixturePatchList::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 242 · function

```
FString SDMXReadOnlyFixturePatchList::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDMXReadOnlyFixturePatchList". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает TEXT("SDMXReadOnlyFixturePatchList")
```

<a id="sym-867883"></a>

## SDMXReadOnlyFixturePatchList::ForceRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 247 · function

```
void SDMXReadOnlyFixturePatchList::ForceRefresh()
```

AST · строки 247–283

```
249 Вызывает ListRefreshTimerHandle.Invalidate()
251 Объявляет — using namespace UE::DMX::SDMXReadOnlyFixturePatchListNamespace::Private;
252 Объявляет — const FScopedRestoreSelection ScopedRestoreSelection(StaticCastSharedRef<SDMXReadOnlyFixturePatchList>(AsShared()));
255 Вызывает ListItems.Empty()
256 Если (WeakDMXLibrary.IsValid())
258   Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatchesInLibrary = WeakDMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
259   Вызывает Algo::TransformIf(FixturePatchesInLibrary, ListItems, [](UDMXEntityFixturePatch* FixturePatch) { return FixturePatch != nullptr; }, [](UDMXEntityFixturePatch* FixturePatch) { return MakeShared<FDMXReadOnlyFixturePatchListItem>(FixturePatch);; })
269   Вызывает ListItems.RemoveAll([this](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item) { return ExcludedFixturePatches.Contains(Item->GetFixturePatch()); })
273   Записывает в ListItems значение FilterListItems(SearchBox->GetText())
277 Вызывает ListRows.Reset(ListItems.Num())
280 Вызывает SortByColumnID(EColumnSortPriority::Max, SortedByColumnID, SortMode)
282 Вызывает ListView->RequestListRefresh()
```

<a id="sym-867884"></a>

## SDMXReadOnlyFixturePatchList::ForceRefresh::__anon9cd29aec0602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 261 · function

```
SDMXReadOnlyFixturePatchList::ForceRefresh::__anon9cd29aec0602(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 261–263

```
260 Захват лямбды — []
262 Возвращает FixturePatch != nullptr
```

<a id="sym-867885"></a>

## SDMXReadOnlyFixturePatchList::ForceRefresh::__anon9cd29aec0702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 265 · function

```
SDMXReadOnlyFixturePatchList::ForceRefresh::__anon9cd29aec0702(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — []
266 Возвращает MakeShared<FDMXReadOnlyFixturePatchListItem>(FixturePatch)
266 Операция — ;
```

<a id="sym-867886"></a>

## SDMXReadOnlyFixturePatchList::ForceRefresh::__anon9cd29aec0802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 270 · function

```
SDMXReadOnlyFixturePatchList::ForceRefresh::__anon9cd29aec0802(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& Item)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — [this]
271 Возвращает ExcludedFixturePatches.Contains(Item->GetFixturePatch())
```

<a id="sym-867887"></a>

## SDMXReadOnlyFixturePatchList::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 285 · function

```
TSharedRef<SHeaderRow> SDMXReadOnlyFixturePatchList::GenerateHeaderRow()
```

AST · строки 285–372

```
287 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow);
289 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXReadOnlyFixturePatchListCollumnIDs::EditorColor) .DefaultLabel(FText()) .FixedWidth(16.f) )
296 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXReadOnlyFixturePatchListCollumnIDs::FixturePatchName) .SortMode(this, &SDMXReadOnlyFixturePatchList::GetColumnSortMode, FDMXReadOnlyFixturePatchListCollumnIDs::FixturePatchName) .OnSort(this, &SDMXReadOnlyFixturePatchList::SortByColumnID) .FillWidth(0.25f) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("FixturePatchNameColumnLabel", "Name")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
311 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXReadOnlyFixturePatchListCollumnIDs::FixtureID) .SortMode(this, &SDMXReadOnlyFixturePatchList::GetColumnSortMode, FDMXReadOnlyFixturePatchListCollumnIDs::FixtureID) .OnSort(this, &SDMXReadOnlyFixturePatchList::SortByColumnID) .FillWidth(0.1f) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("FixtureIDColumnLabel", "FID")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
326 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXReadOnlyFixturePatchListCollumnIDs::FixtureType) .SortMode(this, &SDMXReadOnlyFixturePatchList::GetColumnSortMode, FDMXReadOnlyFixturePatchListCollumnIDs::FixtureType) .OnSort(this, &SDMXReadOnlyFixturePatchList::SortByColumnID) .FillWidth(0.2f) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text((LOCTEXT("FixtureTypeColumnLabel", "Type"))) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
341 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXReadOnlyFixturePatchListCollumnIDs::Mode) .SortMode(this, &SDMXReadOnlyFixturePatchList::GetColumnSortMode, FDMXReadOnlyFixturePatchListCollumnIDs::Mode) .OnSort(this, &SDMXReadOnlyFixturePatchList::SortByColumnID) .FillWidth(0.2f) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("ModeColumnLabel", "Mode")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
356 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXReadOnlyFixturePatchListCollumnIDs::Patch) .SortMode(this, &SDMXReadOnlyFixturePatchList::GetColumnSortMode, FDMXReadOnlyFixturePatchListCollumnIDs::Patch) .OnSort(this, &SDMXReadOnlyFixturePatchList::SortByColumnID) .FillWidth(0.1f) .VAlignHeader(VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("PatchColumnLabel", "Patch")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] )
371 Возвращает HeaderRow
```

<a id="sym-867888"></a>

## SDMXReadOnlyFixturePatchList::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 374 · function

```
TSharedRef<ITableRow> SDMXReadOnlyFixturePatchList::OnGenerateRow(TSharedPtr<FDMXReadOnlyFixturePatchListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 374–381

```
376 Объявляет — const TSharedRef<SDMXReadOnlyFixturePatchListRow> NewRow = SNew(SDMXReadOnlyFixturePatchListRow, OwnerTable, InItem) .OnRowDragDetected(OnRowDragDetectedDelegate);
380 Возвращает NewRow
```

<a id="sym-867889"></a>

## SDMXReadOnlyFixturePatchList::GetHeaderRowFilterMenuName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 383 · function

```
FName SDMXReadOnlyFixturePatchList::GetHeaderRowFilterMenuName() const
```

AST · строки 383–386

```
385 Возвращает "DMXEditor.ReadOnlyFixturePatchList.HeaderRowFilterMenu"
```

<a id="sym-867890"></a>

## SDMXReadOnlyFixturePatchList::GenerateHeaderRowFilterMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 388 · function

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchList::GenerateHeaderRowFilterMenu()
```

AST · строки 388–456

```
390 Объявляет — const FName MenuName = GetHeaderRowFilterMenuName();
392 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
393 Если (!ToolMenus->IsMenuRegistered(MenuName))
395   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(MenuName);
396   Объявляет — FToolMenuSection& Section = Menu->AddSection("ShowColumnSection", LOCTEXT("ShowColumnSection", "Columns"));
398   Объявляет — auto AddMenuEntryLambda = [this, &Section](const FName& Name, const FText& Label, const FText& ToolTip, const FName& ColumnID) { Section.AddMenuEntry ( Name, Label, ToolTip, FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDMXReadOnlyFixturePatchList::ToggleColumnShowState, ColumnID), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXReadOnlyFixturePatchList::IsColumnShown, ColumnID) ), EUserInterfaceActionType::ToggleButton ); };
416   Вызывает AddMenuEntryLambda( "ShowNameColumn", LOCTEXT("FixturePatchNameColumn_Label", "Show Name"), LOCTEXT("FixturePatchLNameColumn_Tooltip", "Show/Hide Name Column"), FDMXReadOnlyFixturePatchListCollumnIDs::FixturePatchName )
423   Вызывает AddMenuEntryLambda( "ShowFIDColumn", LOCTEXT("FixturePatchFIDColumn_Label", "Show FID"), LOCTEXT("FixturePatchFIDColumn_Tooltip", "Show/Hide FID Column"), FDMXReadOnlyFixturePatchListCollumnIDs::FixtureID )
430   Вызывает AddMenuEntryLambda( "ShowTypeColumn", LOCTEXT("FixturePatchTypeColumn_Label", "Show Type"), LOCTEXT("FixturePatchTypeColumn_Tooltip", "Show/Hide Type Column"), FDMXReadOnlyFixturePatchListCollumnIDs::FixtureType )
437   Вызывает AddMenuEntryLambda( "ShowModeColumn", LOCTEXT("FixturePatchModeColumn_Label", "Show Mode"), LOCTEXT("FixturePatchModeColumn_Tooltip", "Show/Hide Mode Column"), FDMXReadOnlyFixturePatchListCollumnIDs::Mode )
444   Вызывает AddMenuEntryLambda( "ShowPatchColumn", LOCTEXT("FixturePatchyColumn_Label", "Show Patch"), LOCTEXT("FixturePatchColumn_Tooltip", "Show/Hide Patch Column"), FDMXReadOnlyFixturePatchListCollumnIDs::Patch )
452 Объявляет — FToolMenuContext Context;
453 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
455 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-867891"></a>

## SDMXReadOnlyFixturePatchList::GenerateHeaderRowFilterMenu::__anon9cd29aec0902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 399 · function

```
SDMXReadOnlyFixturePatchList::GenerateHeaderRowFilterMenu::__anon9cd29aec0902(const FName& Name, const FText& Label, const FText& ToolTip, const FName& ColumnID)
```

Лямбда AST · строки 399–414

```
398 Захват лямбды — [this, &Section]
400 Вызывает Section.AddMenuEntry ( Name, Label, ToolTip, FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDMXReadOnlyFixturePatchList::ToggleColumnShowState, ColumnID), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXReadOnlyFixturePatchList::IsColumnShown, ColumnID) ), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-867892"></a>

## SDMXReadOnlyFixturePatchList::ApplyListDescriptor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 458 · function

```
void SDMXReadOnlyFixturePatchList::ApplyListDescriptor(const FDMXReadOnlyFixturePatchListDescriptor & InListDescriptor)
```

AST · строки 458–480

```
460 Объявляет — const TSharedPtr<SHeaderRow> HeaderRow = ListView.IsValid() ? ListView->GetHeaderRow() : nullptr;
461 Если (!HeaderRow.IsValid())
463   Завершает вызов без значения
466 Записывает в ColumnIDToShowStateMap значение InListDescriptor.ColumnIDToShowStateMap
467 Записывает в SortedByColumnID значение InListDescriptor.SortedByColumnID
468 Вызывает SortByColumnID(EColumnSortPriority::None, SortedByColumnID, SortMode)
470 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRow->GetColumns())
473   Объявляет — const bool* bShowColumnPtr = ColumnIDToShowStateMap.Find(Column.ColumnId);
474   Объявляет — const bool bShowColumn = bShowColumnPtr ? *bShowColumnPtr : true;
476   Вызывает HeaderRow->SetShowGeneratedColumn(Column.ColumnId, bShowColumn)
479 Вызывает ColumnIDToShowStateMap.Append(InListDescriptor.ColumnIDToShowStateMap)
```

<a id="sym-867893"></a>

## SDMXReadOnlyFixturePatchList::FilterListItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 482 · function

```
TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> SDMXReadOnlyFixturePatchList::FilterListItems(const FText & SearchText)
```

AST · строки 482–560

```
485 Если (SearchText.IsEmpty())
487   Возвращает ListItems
490 Объявляет — TArray<TSharedPtr<FDMXReadOnlyFixturePatchListItem>> Items = ListItems;
491 Объявляет — const FString SearchString = SearchText.ToString();
493 Объявляет — const TArray<int32> Universes = FDMXEditorUtils::ParseUniverses(SearchString);
494 Если (!Universes.IsEmpty())
496   Вызывает Items.RemoveAll([Universes](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& FixturePatchRef) { const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.IsValid() ? FixturePatchRef->GetFixturePatch() : nullptr; if (FixturePatch) { return !Universes.Contains(FixturePatch->GetUniverseID()); } return true; })
507   Возвращает Items
510 Объявляет — int32 Address;
511 Если (FDMXEditorUtils::ParseAddress(SearchString, Address))
513   Вызывает Items.RemoveAll([Address](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& FixturePatchRef) { const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.IsValid() ? FixturePatchRef->GetFixturePatch() : nullptr; if (FixturePatch) { return FixturePatch->GetStartingChannel() != Address; } return true; })
524   Возвращает Items
527 Объявляет — const TArray<int32> FixtureIDs = FDMXEditorUtils::ParseFixtureIDs(SearchString);
528 Перебор — for (int32 FixtureID : FixtureIDs)
530   Вызывает Items.RemoveAll([FixtureID](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& FixturePatchRef) { const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.IsValid() ? FixturePatchRef->GetFixturePatch() : nullptr; if (FixturePatch) { const int32 FID = FixturePatch->GetFixtureID(); return FID != FixtureID; } return true; })
542   Если (ListItems.Num() > 0)
544     Возвращает Items
548 Вызывает Items.RemoveAll([SearchString](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& FixturePatchRef) { const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.IsValid() ? FixturePatchRef->GetFixturePatch() : nullptr; if (FixturePatch) { return !FixturePatch->Name.Contains(SearchString); } return true; })
559 Возвращает Items
```

<a id="sym-867894"></a>

## SDMXReadOnlyFixturePatchList::FilterListItems::__anon9cd29aec0a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 497 · function

```
SDMXReadOnlyFixturePatchList::FilterListItems::__anon9cd29aec0a02(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& FixturePatchRef)
```

Лямбда AST · строки 497–505

```
496 Захват лямбды — [Universes]
498 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.IsValid() ? FixturePatchRef->GetFixturePatch() : nullptr;
499 Если (FixturePatch)
501   Возвращает !Universes.Contains(FixturePatch->GetUniverseID())
504 Возвращает true
```

<a id="sym-867895"></a>

## SDMXReadOnlyFixturePatchList::FilterListItems::__anon9cd29aec0b02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 514 · function

```
SDMXReadOnlyFixturePatchList::FilterListItems::__anon9cd29aec0b02(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& FixturePatchRef)
```

Лямбда AST · строки 514–522

```
513 Захват лямбды — [Address]
515 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.IsValid() ? FixturePatchRef->GetFixturePatch() : nullptr;
516 Если (FixturePatch)
518   Возвращает FixturePatch->GetStartingChannel() != Address
521 Возвращает true
```

<a id="sym-867896"></a>

## SDMXReadOnlyFixturePatchList::FilterListItems::__anon9cd29aec0c02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 531 · function

```
SDMXReadOnlyFixturePatchList::FilterListItems::__anon9cd29aec0c02(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& FixturePatchRef)
```

Лямбда AST · строки 531–540

```
530 Захват лямбды — [FixtureID]
532 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.IsValid() ? FixturePatchRef->GetFixturePatch() : nullptr;
533 Если (FixturePatch)
535   Объявляет — const int32 FID = FixturePatch->GetFixtureID();
536   Возвращает FID != FixtureID
539 Возвращает true
```

<a id="sym-867897"></a>

## SDMXReadOnlyFixturePatchList::FilterListItems::__anon9cd29aec0d02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 549 · function

```
SDMXReadOnlyFixturePatchList::FilterListItems::__anon9cd29aec0d02(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& FixturePatchRef)
```

Лямбда AST · строки 549–557

```
548 Захват лямбды — [SearchString]
550 Объявляет — const UDMXEntityFixturePatch* FixturePatch = FixturePatchRef.IsValid() ? FixturePatchRef->GetFixturePatch() : nullptr;
551 Если (FixturePatch)
553   Возвращает !FixturePatch->Name.Contains(SearchString)
556 Возвращает true
```

<a id="sym-867898"></a>

## SDMXReadOnlyFixturePatchList::SortByColumnID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 562 · function

```
void SDMXReadOnlyFixturePatchList::SortByColumnID(const EColumnSortPriority::Type SortPriority,const FName & ColumnID,const EColumnSortMode::Type InSortMode)
```

AST · строки 562–663

```
564 Записывает в SortMode значение InSortMode
565 Записывает в SortedByColumnID значение ColumnID
567 Объявляет — const bool bAscending = InSortMode == EColumnSortMode::Ascending ? true : false;
569 Если (ColumnID == FDMXReadOnlyFixturePatchListCollumnIDs::FixturePatchName)
571   Вызывает Algo::StableSort(ListItems, [bAscending](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB) { const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch(); const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch(); if (!FixturePatchA || !FixturePatchB) { return false; } const FString FixturePatchNameA = FixturePatchA->Name; const FString FixturePatchNameB = FixturePatchB->Name; const bool bIsGreater = FixturePatchNameA >= FixturePatchNameB; return bAscending ? !bIsGreater : bIsGreater; })
587 Иначе
587   Если (ColumnID == FDMXReadOnlyFixturePatchListCollumnIDs::FixtureID)
589     Вызывает Algo::StableSort(ListItems, [bAscending](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB) { bool bIsGreater = [ItemA, ItemB]() { const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch(); const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch(); if (!FixturePatchA || !FixturePatchB) { return false; } const int32 FixtureIDA = FixturePatchA->GetFixtureID(); const int32 FixtureIDB = FixturePatchB->GetFixtureID(); return FixtureIDA >= FixtureIDB; }(); return bAscending ? !bIsGreater : bIsGreater; })
609   Иначе
609     Если (ColumnID == FDMXReadOnlyFixturePatchListCollumnIDs::FixtureType)
611       Вызывает Algo::StableSort(ListItems, [bAscending](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB) { const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch(); const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch(); if (!FixturePatchA || !FixturePatchB) { return false; } const FString FixtureTypeA = FixturePatchA->GetFixtureType()->Name; const FString FixtureTypeB = FixturePatchB->GetFixtureType()->Name; const bool bIsGreater = FixtureTypeA >= FixtureTypeB; return bAscending ? !bIsGreater : bIsGreater; })
627     Иначе
627       Если (ColumnID == FDMXReadOnlyFixturePatchListCollumnIDs::Mode)
629         Вызывает Algo::StableSort(ListItems, [bAscending](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB) { const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch(); const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch(); if (!FixturePatchA || !FixturePatchB) { return false; } const bool bIsGreater = FixturePatchA->GetActiveModeIndex() >= FixturePatchB->GetActiveModeIndex(); return bAscending ? !bIsGreater : bIsGreater; })
642       Иначе
642         Если (ColumnID == FDMXReadOnlyFixturePatchListCollumnIDs::Patch)
644           Вызывает Algo::StableSort(ListItems, [bAscending](const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB) { const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch(); const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch(); if (!FixturePatchA || !FixturePatchB) { return false; } const bool bIsUniverseIDGreater = FixturePatchA->GetUniverseID() > FixturePatchB->GetUniverseID(); const bool bIsSameUniverse = FixturePatchA->GetUniverseID() == FixturePatchB->GetUniverseID(); const bool bAreAddressesGreater = FixturePatchA->GetStartingChannel() > FixturePatchB->GetStartingChannel(); const bool bIsGreater = bIsUniverseIDGreater || (bIsSameUniverse && bAreAddressesGreater); return bAscending ? !bIsGreater : bIsGreater; })
662 Вызывает ListView->RequestListRefresh()
```

<a id="sym-867899"></a>

## SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec0e02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 572 · function

```
SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec0e02(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 572–585

```
571 Захват лямбды — [bAscending]
573 Объявляет — const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch();
574 Объявляет — const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch();
575 Если (!FixturePatchA || !FixturePatchB)
577   Возвращает false
580 Объявляет — const FString FixturePatchNameA = FixturePatchA->Name;
581 Объявляет — const FString FixturePatchNameB = FixturePatchB->Name;
583 Объявляет — const bool bIsGreater = FixturePatchNameA >= FixturePatchNameB;
584 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867900"></a>

## SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec0f02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 590 · function

```
SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec0f02(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 590–607

```
589 Захват лямбды — [bAscending]
591 Объявляет — bool bIsGreater = [ItemA, ItemB]() { const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch(); const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch(); if (!FixturePatchA || !FixturePatchB) { return false; } const int32 FixtureIDA = FixturePatchA->GetFixtureID(); const int32 FixtureIDB = FixturePatchB->GetFixtureID(); return FixtureIDA >= FixtureIDB; }();
606 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867901"></a>

## SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec0f02::__anon9cd29aec1002

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 592 · function

```
SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec0f02::__anon9cd29aec1002()
```

Лямбда AST · строки 592–604

```
591 Захват лямбды — [ItemA, ItemB]
593 Объявляет — const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch();
594 Объявляет — const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch();
595 Если (!FixturePatchA || !FixturePatchB)
597   Возвращает false
600 Объявляет — const int32 FixtureIDA = FixturePatchA->GetFixtureID();
601 Объявляет — const int32 FixtureIDB = FixturePatchB->GetFixtureID();
603 Возвращает FixtureIDA >= FixtureIDB
```

<a id="sym-867902"></a>

## SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec1102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 612 · function

```
SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec1102(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 612–625

```
611 Захват лямбды — [bAscending]
613 Объявляет — const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch();
614 Объявляет — const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch();
615 Если (!FixturePatchA || !FixturePatchB)
617   Возвращает false
620 Объявляет — const FString FixtureTypeA = FixturePatchA->GetFixtureType()->Name;
621 Объявляет — const FString FixtureTypeB = FixturePatchB->GetFixtureType()->Name;
623 Объявляет — const bool bIsGreater = FixtureTypeA >= FixtureTypeB;
624 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867903"></a>

## SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec1202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 630 · function

```
SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec1202(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 630–640

```
629 Захват лямбды — [bAscending]
631 Объявляет — const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch();
632 Объявляет — const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch();
633 Если (!FixturePatchA || !FixturePatchB)
635   Возвращает false
638 Объявляет — const bool bIsGreater = FixturePatchA->GetActiveModeIndex() >= FixturePatchB->GetActiveModeIndex();
639 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867904"></a>

## SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec1302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 645 · function

```
SDMXReadOnlyFixturePatchList::SortByColumnID::__anon9cd29aec1302(const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemA, const TSharedPtr<FDMXReadOnlyFixturePatchListItem>& ItemB)
```

Лямбда AST · строки 645–659

```
644 Захват лямбды — [bAscending]
646 Объявляет — const UDMXEntityFixturePatch* FixturePatchA = ItemA->GetFixturePatch();
647 Объявляет — const UDMXEntityFixturePatch* FixturePatchB = ItemB->GetFixturePatch();
648 Если (!FixturePatchA || !FixturePatchB)
650   Возвращает false
653 Объявляет — const bool bIsUniverseIDGreater = FixturePatchA->GetUniverseID() > FixturePatchB->GetUniverseID();
654 Объявляет — const bool bIsSameUniverse = FixturePatchA->GetUniverseID() == FixturePatchB->GetUniverseID();
655 Объявляет — const bool bAreAddressesGreater = FixturePatchA->GetStartingChannel() > FixturePatchB->GetStartingChannel();
657 Объявляет — const bool bIsGreater = bIsUniverseIDGreater || (bIsSameUniverse && bAreAddressesGreater);
658 Возвращает bAscending ? !bIsGreater : bIsGreater
```

<a id="sym-867905"></a>

## SDMXReadOnlyFixturePatchList::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 665 · function

```
void SDMXReadOnlyFixturePatchList::OnSearchTextChanged(const FText & SearchText)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает RequestRefresh()
```

<a id="sym-867906"></a>

## SDMXReadOnlyFixturePatchList::OnEntityAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 670 · function

```
void SDMXReadOnlyFixturePatchList::OnEntityAddedOrRemoved(UDMXLibrary * InDMXLibrary,TArray<UDMXEntity * > Entities)
```

AST · строки 670–676

```
672 Если (InDMXLibrary == WeakDMXLibrary)
674   Вызывает RequestRefresh()
```

<a id="sym-867907"></a>

## SDMXReadOnlyFixturePatchList::OnFixturePatchChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 678 · function

```
void SDMXReadOnlyFixturePatchList::OnFixturePatchChanged(const UDMXEntityFixturePatch * FixturePatch)
```

AST · строки 678–685

```
681 Если (FixturePatch && FixturePatch->GetParentLibrary() == WeakDMXLibrary)
683   Вызывает RequestRefresh()
```

<a id="sym-867908"></a>

## SDMXReadOnlyFixturePatchList::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 687 · function

```
void SDMXReadOnlyFixturePatchList::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

AST · строки 687–694

```
690 Если (FixtureType && FixtureType->GetParentLibrary() == WeakDMXLibrary)
692   Вызывает RequestRefresh()
```

<a id="sym-867909"></a>

## SDMXReadOnlyFixturePatchList::ToggleColumnShowState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 696 · function

```
void SDMXReadOnlyFixturePatchList::ToggleColumnShowState(const FName ColumnID)
```

AST · строки 696–708

```
698 Объявляет — const TSharedPtr<SHeaderRow> HeaderRow = ListView.IsValid() ? ListView->GetHeaderRow() : nullptr;
699 Если (!HeaderRow.IsValid())
701   Завершает вызов без значения
704 Объявляет — const bool bShowState = ColumnIDToShowStateMap[ColumnID];
705 Записывает в ColumnIDToShowStateMap.Add(ColumnID) значение !bShowState
707 Вызывает HeaderRow->SetShowGeneratedColumn(ColumnID, !bShowState)
```

<a id="sym-867910"></a>

## SDMXReadOnlyFixturePatchList::IsColumnShown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 710 · function

```
bool SDMXReadOnlyFixturePatchList::IsColumnShown(const FName ColumnID) const
```

Возвращает результат индексирования ColumnIDToShowStateMap значением ColumnID. Проверка допустимости индекса внутри оператора [] зависит от типа ColumnIDToShowStateMap.

AST · строки 710–713

```
712 Возвращает ColumnIDToShowStateMap[ColumnID]
```

<a id="sym-867911"></a>

## SDMXReadOnlyFixturePatchList::GetColumnSortMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchList.cpp, строка 715 · function

```
EColumnSortMode::Type SDMXReadOnlyFixturePatchList::GetColumnSortMode(const FName ColumnID) const
```

AST · строки 715–723

```
717 Если (SortedByColumnID != ColumnID)
719   Возвращает EColumnSortMode::None
722 Возвращает SortMode
```

<a id="sym-867912"></a>

## SDMXReadOnlyFixturePatchListRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchListRow.cpp, строка 17 · function

```
void SDMXReadOnlyFixturePatchListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedPtr<FDMXReadOnlyFixturePatchListItem> & InItem)
```

AST · строки 17–27

```
19 Записывает в Item значение InItem
21 Вызывает SMultiColumnTableRow<TSharedPtr<FDMXReadOnlyFixturePatchListItem>>::Construct( FSuperRowType::FArguments() .OnDragDetected(InArgs._OnRowDragDetected) .IsEnabled(InArgs._IsEnabled) .Style(&FDMXEditorStyle::Get().GetWidgetStyle<FTableRowStyle>("FixturePatchList.Row")), InOwnerTable)
```

<a id="sym-867913"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchListRow.cpp, строка 29 · function

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 29–57

```
31 Если (ColumnName == FDMXReadOnlyFixturePatchListCollumnIDs::EditorColor)
33   Возвращает GenerateEditorColorRow()
35 Иначе
35   Если (ColumnName == FDMXReadOnlyFixturePatchListCollumnIDs::FixturePatchName)
37     Возвращает GenerateFixturePatchNameRow()
39   Иначе
39     Если (ColumnName == FDMXReadOnlyFixturePatchListCollumnIDs::FixtureID)
41       Возвращает GenerateFixtureIDRow()
43     Иначе
43       Если (ColumnName == FDMXReadOnlyFixturePatchListCollumnIDs::FixtureType)
45         Возвращает GenerateFixtureTypeRow()
47       Иначе
47         Если (ColumnName == FDMXReadOnlyFixturePatchListCollumnIDs::Mode)
49           Возвращает GenerateModeRow()
51         Иначе
51           Если (ColumnName == FDMXReadOnlyFixturePatchListCollumnIDs::Patch)
53             Возвращает GeneratePatchRow()
56 Возвращает SNullWidget::NullWidget
```

<a id="sym-867914"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateEditorColorRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchListRow.cpp, строка 59 · function

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateEditorColorRow()
```

AST · строки 59–71

```
61 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .Padding(5.f, 2.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SImage) .Image(FDMXEditorStyle::Get().GetBrush("DMXEditor.WhiteRoundedPropertyBorder")) .ColorAndOpacity(Item.Get(), &FDMXReadOnlyFixturePatchListItem::GetEditorColor) ]
```

<a id="sym-867915"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateFixturePatchNameRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchListRow.cpp, строка 73 · function

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateFixturePatchNameRow()
```

AST · строки 73–87

```
75 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(Item.Get(), &FDMXReadOnlyFixturePatchListItem::GetNameText) .ColorAndOpacity(FLinearColor::White) ]
```

<a id="sym-867916"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateFixtureIDRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchListRow.cpp, строка 89 · function

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateFixtureIDRow()
```

AST · строки 89–103

```
91 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(Item.Get(), &FDMXReadOnlyFixturePatchListItem::GetFixtureIDText) .ColorAndOpacity(FLinearColor::White) ]
```

<a id="sym-867917"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateFixtureTypeRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchListRow.cpp, строка 105 · function

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateFixtureTypeRow()
```

AST · строки 105–119

```
107 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(Item.Get(), &FDMXReadOnlyFixturePatchListItem::GetFixtureTypeText) .ColorAndOpacity(FLinearColor::White) ]
```

<a id="sym-867918"></a>

## SDMXReadOnlyFixturePatchListRow::GenerateModeRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchListRow.cpp, строка 121 · function

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GenerateModeRow()
```

AST · строки 121–135

```
123 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SInlineEditableTextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(Item.Get(), &FDMXReadOnlyFixturePatchListItem::GetModeText) .ColorAndOpacity(FLinearColor::White) ]
```

<a id="sym-867919"></a>

## SDMXReadOnlyFixturePatchListRow::GeneratePatchRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixturePatch/SDMXReadOnlyFixturePatchListRow.cpp, строка 137 · function

```
TSharedRef<SWidget> SDMXReadOnlyFixturePatchListRow::GeneratePatchRow()
```

AST · строки 137–151

```
139 Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(Item.Get(), &FDMXReadOnlyFixturePatchListItem::GetUniverseChannelText) .ColorAndOpacity(FLinearColor::White) ]
```

<a id="sym-867920"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::FDMXFixtureTypeFunctionsEditorFunctionItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 15 · function

```
FDMXFixtureTypeFunctionsEditorFunctionItem::FDMXFixtureTypeFunctionsEditorFunctionItem(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex,int32 InFunctionIndex)
```

AST · строки 15–21

```
16 Инициализирует — : FDMXFixtureTypeFunctionsEditorItemBase(InDMXEditor, InFixtureType, InModeIndex) , ModeIndex(InModeIndex) , FunctionIndex(InFunctionIndex)
20 Вызывает ensureMsgf(FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex), TEXT("FDMXFixtureTypeFunctionsEditorFunctionItem is constructed with an invalid Function."))
```

<a id="sym-867921"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 23 · function

```
FText FDMXFixtureTypeFunctionsEditorFunctionItem::GetDisplayName() const
```

Возвращает результат GetFunctionName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает GetFunctionName()
```

<a id="sym-867922"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetFunctionIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 28 · function

```
int32 FDMXFixtureTypeFunctionsEditorFunctionItem::GetFunctionIndex() const
```

AST · строки 28–36

```
30 Если (ensureMsgf(FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex), TEXT("Invalid Fixture Type, Mode or Function in FDMXFixtureTypeFunctionsEditorFunctionItem.")))
32   Возвращает FunctionIndex
35 Возвращает INDEX_NONE
```

<a id="sym-867923"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::HasValidAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 38 · function

```
bool FDMXFixtureTypeFunctionsEditorFunctionItem::HasValidAttribute() const
```

AST · строки 38–48

```
41 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex))
43   Объявляет — const FDMXFixtureFunction& Function = FixtureType->Modes[ModeIndex].Functions[FunctionIndex];
44   Возвращает !Function.Attribute.IsValid()
47 Возвращает false
```

<a id="sym-867924"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetFunctionName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 50 · function

```
FText FDMXFixtureTypeFunctionsEditorFunctionItem::GetFunctionName() const
```

AST · строки 50–60

```
53 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex))
55   Объявляет — const FDMXFixtureFunction& Function = FixtureType->Modes[ModeIndex].Functions[FunctionIndex];
56   Возвращает FText::FromString(Function.FunctionName)
59 Возвращает FText(LOCTEXT("InvalidFunctionWarning", "Function is no longer valid"))
```

<a id="sym-867925"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 62 · function

```
int32 FDMXFixtureTypeFunctionsEditorFunctionItem::GetStartingChannel() const
```

AST · строки 62–72

```
65 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex))
67   Объявляет — const FDMXFixtureFunction& Function = FixtureType->Modes[ModeIndex].Functions[FunctionIndex];
68   Возвращает Function.Channel
71 Возвращает -1
```

<a id="sym-867926"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::SetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 74 · function

```
void FDMXFixtureTypeFunctionsEditorFunctionItem::SetStartingChannel(int32 NewStartingChannel)
```

AST · строки 74–89

```
76 Если (ensureMsgf(NewStartingChannel > 0 && NewStartingChannel <= DMX_MAX_ADDRESS, TEXT("Invalid Starting Channel Provided when setting a Function's Starting Channel.")))
78   Если (ensureMsgf(FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex), TEXT("Invalid Fixture Type, Mode or Function in FDMXFixtureTypeFunctionsEditorFunctionItem.")))
80     Объявляет — const FScopedTransaction ReorderFunctionTransaction(LOCTEXT("SetChannelTransaction", "Set Fixture Function Starting Channel"));
81     Вызывает FixtureType->PreEditChange(FDMXFixtureFunction::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, Channel)))
83     Объявляет — int32 ResultingStartingChannel;
84     Вызывает FixtureType->SetFunctionStartingChannel(ModeIndex, FunctionIndex, NewStartingChannel, ResultingStartingChannel)
86     Вызывает FixtureType->PostEditChange()
```

<a id="sym-867927"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 91 · function

```
int32 FDMXFixtureTypeFunctionsEditorFunctionItem::GetNumChannels() const
```

AST · строки 91–100

```
93 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex))
95   Объявляет — const FDMXFixtureFunction& Function = FixtureType->Modes[ModeIndex].Functions[FunctionIndex];
96   Возвращает Function.GetNumChannels()
99 Возвращает -1
```

<a id="sym-867928"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 102 · function

```
FDMXAttributeName FDMXFixtureTypeFunctionsEditorFunctionItem::GetAttributeName() const
```

AST · строки 102–111

```
104 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex))
106   Объявляет — const FDMXFixtureFunction& Function = FixtureType->Modes[ModeIndex].Functions[FunctionIndex];
107   Возвращает Function.Attribute
110 Возвращает FDMXAttributeName(NAME_None)
```

<a id="sym-867929"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::SetAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 113 · function

```
void FDMXFixtureTypeFunctionsEditorFunctionItem::SetAttributeName(const FDMXAttributeName & AttributeName) const
```

AST · строки 113–129

```
115 Объявляет — using namespace UE::DMX;
117 Если (ensureMsgf(FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex), TEXT("Invalid Fixture Type, Mode or Function in FDMXFixtureTypeFunctionsEditorFunctionItem.")))
119   Объявляет — const FScopedTransaction SetAttributeNamelTransaction(LOCTEXT("SetAttributeNamelTransaction", "Set Fixture Function Attribute Name"));
120   Вызывает FixtureType->PreEditChange(FDMXFixtureFunction::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, Attribute)))
122   Объявляет — FDMXFixtureFunction& Function = FixtureType->Modes[ModeIndex].Functions[FunctionIndex];
123   Записывает в Function.Attribute значение AttributeName
125   Вызывает FDMXAttributeToDefaultPhyiscalProperties::ResetToDefaultPhysicalProperties(Function)
127   Вызывает FixtureType->PostEditChange()
```

<a id="sym-867930"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::IsValidFunctionName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 131 · function

```
bool FDMXFixtureTypeFunctionsEditorFunctionItem::IsValidFunctionName(const FText & InFunctionName,FText & OutInvalidReason)
```

AST · строки 131–178

```
133 Если (ensureMsgf(FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex), TEXT("Invalid Fixture Type, Mode or Function in FDMXFixtureTypeFunctionsEditorFunctionItem.")))
135   Если (FText::TrimPrecedingAndTrailing(InFunctionName).IsEmpty())
137     Записывает в OutInvalidReason значение LOCTEXT("EmptyFunctionNameError", "The Function Name cannot be blank.")
138     Возвращает false
141   Объявляет — const FDMXFixtureMode& MyMode = FixtureType->Modes[ModeIndex];
142   Объявляет — const FDMXFixtureFunction& MyMutableFunction = FixtureType->Modes[ModeIndex].Functions[FunctionIndex];
143   Объявляет — const FString OldName = MyMutableFunction.FunctionName;
144   Объявляет — const FString& NewName = InFunctionName.ToString();
146   Если (OldName == NewName)
148     Возвращает true
151   Объявляет — const bool bUniqueName = [NewName, this]() { int32 NumFunctionWithSameName = 0; for (const FDMXFixtureFunction& Function : FixtureType->Modes[ModeIndex].Functions) { if (Function.FunctionName == NewName) { NumFunctionWithSameName++; } } return NumFunctionWithSameName < 2; }();
165   Если (bUniqueName)
167     Возвращает true
169   Иначе
171     Записывает в OutInvalidReason значение LOCTEXT("DuplicateFunctionNameError", "A Function with this name already exists.")
172     Возвращает false
176 Записывает в OutInvalidReason значение LOCTEXT("InvalidFunctionError", "Invalid Fixture Type or Mode or Function no longer exists in Fixture Type")
177 Возвращает false
```

<a id="sym-867931"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::IsValidFunctionName::__anond8d86df80102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 152 · function

```
FDMXFixtureTypeFunctionsEditorFunctionItem::IsValidFunctionName::__anond8d86df80102()
```

Лямбда AST · строки 152–163

```
151 Захват лямбды — [NewName, this]
153 Объявляет — int32 NumFunctionWithSameName = 0;
154 Перебор — for (const FDMXFixtureFunction& Function : FixtureType->Modes[ModeIndex].Functions)
156   Если (Function.FunctionName == NewName)
158     Операция — NumFunctionWithSameName++
162 Возвращает NumFunctionWithSameName < 2
```

<a id="sym-867932"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::SetFunctionName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 180 · function

```
void FDMXFixtureTypeFunctionsEditorFunctionItem::SetFunctionName(const FText & DesiredFunctionName,FText & OutUniqueFunctionName)
```

AST · строки 180–194

```
182 Если (FixtureType.IsValid())
184   Объявляет — const FScopedTransaction SetFunctionNameTransaction(LOCTEXT("SetFunctionNameTransaction", "Rename Fixture Function"));
185   Вызывает FixtureType->PreEditChange(FDMXFixtureFunction::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, FunctionName)))
187   Объявляет — FString UniqueFunctionNameString;
188   Вызывает FixtureType->SetFunctionName(ModeIndex, FunctionIndex, DesiredFunctionName.ToString(), UniqueFunctionNameString)
190   Записывает в OutUniqueFunctionName значение FText::FromString(UniqueFunctionNameString)
192   Вызывает FixtureType->PostEditChange()
```

<a id="sym-867933"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::DeleteFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 196 · function

```
void FDMXFixtureTypeFunctionsEditorFunctionItem::DeleteFunction()
```

AST · строки 196–207

```
198 Если (ensureMsgf(FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].Functions.IsValidIndex(FunctionIndex), TEXT("Invalid Fixture Type, Mode or Function in FDMXFixtureTypeFunctionsEditorFunctionItem.")))
200   Объявляет — const FScopedTransaction DeleteFunctionTransaction(LOCTEXT("DeleteFunctionTransaction", "Delete Fixture Function"));
201   Вызывает FixtureType->PreEditChange(FDMXFixtureFunction::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, Functions)))
203   Вызывает FixtureType->Modes[ModeIndex].Functions.RemoveAt(FunctionIndex)
205   Вызывает FixtureType->PostEditChange()
```

<a id="sym-867934"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetFixtureTypeSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.cpp, строка 209 · function

```
TSharedPtr<FDMXFixtureTypeSharedData> FDMXFixtureTypeFunctionsEditorFunctionItem::GetFixtureTypeSharedData() const
```

AST · строки 209–217

```
211 Если (TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin())
213   Возвращает DMXEditor->GetFixtureTypeSharedData()
216 Возвращает nullptr
```

<a id="sym-867935"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::FDMXFixtureTypeFunctionsEditorFunctionItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 17 · prototype

```
FDMXFixtureTypeFunctionsEditorFunctionItem::FDMXFixtureTypeFunctionsEditorFunctionItem(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex,int32 InFunctionIndex)
```

[Разбор связанной реализации](symbols-0868.md#sym-867920)

Комментарий исходника

```
Constructor for Normal Functions
```

<a id="sym-867936"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 20 · function

```
EItemType FDMXFixtureTypeFunctionsEditorFunctionItem::GetType() const
```

AST · строки 20–20

```
20 Возвращает EItemType::Function
```

<a id="sym-867937"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 21 · prototype

```
FText FDMXFixtureTypeFunctionsEditorFunctionItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867921)

<a id="sym-867938"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetFunctionIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 25 · prototype

```
int32 FDMXFixtureTypeFunctionsEditorFunctionItem::GetFunctionIndex() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867922)

Комментарий исходника

```
Returns the Index of the Function in the Functions array
```

<a id="sym-867939"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::HasValidAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 28 · prototype

```
bool FDMXFixtureTypeFunctionsEditorFunctionItem::HasValidAttribute() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867923)

Комментарий исходника

```
Returns true if the function has a valid Attribute
```

<a id="sym-867940"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetFunctionName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 31 · prototype

```
FText FDMXFixtureTypeFunctionsEditorFunctionItem::GetFunctionName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867924)

Комментарий исходника

```
Returns the Function Name as Text
```

<a id="sym-867941"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 34 · prototype

```
int32 FDMXFixtureTypeFunctionsEditorFunctionItem::GetStartingChannel() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867925)

Комментарий исходника

```
Returns the Starting Channel of the Function
```

<a id="sym-867942"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::SetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 37 · prototype

```
void FDMXFixtureTypeFunctionsEditorFunctionItem::SetStartingChannel(int32 NewStartingChannel)
```

[Разбор связанной реализации](symbols-0868.md#sym-867926)

Комментарий исходника

```
Sets the Starting Channel of the Function
```

<a id="sym-867943"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 40 · prototype

```
int32 FDMXFixtureTypeFunctionsEditorFunctionItem::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867927)

Комментарий исходника

```
Returns the Number of Channels of the Function
```

<a id="sym-867944"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 43 · prototype

```
FDMXAttributeName FDMXFixtureTypeFunctionsEditorFunctionItem::GetAttributeName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867928)

Комментарий исходника

```
Returns the Attribut Name
```

<a id="sym-867945"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::SetAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 46 · prototype

```
void FDMXFixtureTypeFunctionsEditorFunctionItem::SetAttributeName(const FDMXAttributeName & AttributeName) const
```

[Разбор связанной реализации](symbols-0868.md#sym-867929)

Комментарий исходника

```
Sets the Attribut Name
```

<a id="sym-867946"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::IsValidFunctionName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 49 · prototype

```
bool FDMXFixtureTypeFunctionsEditorFunctionItem::IsValidFunctionName(const FText & InFunctionName,FText & OutInvalidReason)
```

[Разбор связанной реализации](symbols-0868.md#sym-867930)

Комментарий исходника

```
Returns if the Name is valid for the Function. If the Function Name is not valid, returns a non-empty OutInvalidReason
```

<a id="sym-867947"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::SetFunctionName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 52 · prototype

```
void FDMXFixtureTypeFunctionsEditorFunctionItem::SetFunctionName(const FText & DesiredFunctionName,FText & OutUniqueFunctionName)
```

[Разбор связанной реализации](symbols-0868.md#sym-867932)

Комментарий исходника

```
Sets a Function Name, makes it unique. Returns the OutUniqueFunctionName as output argument
```

<a id="sym-867948"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::DeleteFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 55 · prototype

```
void FDMXFixtureTypeFunctionsEditorFunctionItem::DeleteFunction()
```

[Разбор связанной реализации](symbols-0868.md#sym-867933)

Комментарий исходника

```
Deletes the function this item stands for
```

<a id="sym-867949"></a>

## FDMXFixtureTypeFunctionsEditorFunctionItem::GetFixtureTypeSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorFunctionItem.h, строка 58 · prototype

```
TSharedPtr<FDMXFixtureTypeSharedData> FDMXFixtureTypeFunctionsEditorFunctionItem::GetFixtureTypeSharedData() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867934)

Комментарий исходника

```
Returns the Fixture Type Shared Data for the editor that makes use of this Item
```

<a id="sym-867950"></a>

## FDMXFixtureTypeFunctionsEditorItemBase::FDMXFixtureTypeFunctionsEditorItemBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorItemBase.cpp, строка 9 · function

```
FDMXFixtureTypeFunctionsEditorItemBase::FDMXFixtureTypeFunctionsEditorItemBase(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex)
```

AST · строки 9–16

```
10 Инициализирует — : FixtureType(InFixtureType) , ModeIndex(InModeIndex) , SharedData(InDMXEditor->GetFixtureTypeSharedData()) , WeakDMXEditor(InDMXEditor)
15 Вызывает ensureMsgf(SharedData.IsValid(), TEXT("FixtureTypeSharedData not valid when trying to create a FDMXFixtureTypeFunctionsEditorItemBase"))
```

<a id="sym-867951"></a>

## FDMXFixtureTypeFunctionsEditorItemBase::GetModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorItemBase.cpp, строка 18 · function

```
int32 FDMXFixtureTypeFunctionsEditorItemBase::GetModeIndex() const
```

AST · строки 18–26

```
20 Если (ensureMsgf(FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex), TEXT("Invalid Fixture Type, Mode or Function in FDMXFixtureTypeFunctionsEditorFunctionItem.")))
22   Возвращает ModeIndex
25 Возвращает INDEX_NONE
```

<a id="sym-867952"></a>

## FDMXFixtureTypeFunctionsEditorItemBase::FDMXFixtureTypeFunctionsEditorItemBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorItemBase.h, строка 19 · prototype

```
FDMXFixtureTypeFunctionsEditorItemBase::FDMXFixtureTypeFunctionsEditorItemBase(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex)
```

[Разбор связанной реализации](symbols-0868.md#sym-867950)

Комментарий исходника

```
Constructor
```

<a id="sym-867953"></a>

## FDMXFixtureTypeFunctionsEditorItemBase::~FDMXFixtureTypeFunctionsEditorItemBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorItemBase.h, строка 22 · function

```
FDMXFixtureTypeFunctionsEditorItemBase::~FDMXFixtureTypeFunctionsEditorItemBase()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-867954"></a>

## FDMXFixtureTypeFunctionsEditorItemBase::GetType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorItemBase.h, строка 31 · prototype

```
EItemType FDMXFixtureTypeFunctionsEditorItemBase::GetType() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-867955"></a>

## FDMXFixtureTypeFunctionsEditorItemBase::GetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorItemBase.h, строка 34 · prototype

```
FText FDMXFixtureTypeFunctionsEditorItemBase::GetDisplayName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-867956"></a>

## FDMXFixtureTypeFunctionsEditorItemBase::GetDMXEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorItemBase.h, строка 37 · function

```
TSharedPtr<FDMXEditor> FDMXFixtureTypeFunctionsEditorItemBase::GetDMXEditor() const
```

Возвращает результат WeakDMXEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает WeakDMXEditor.Pin()
```

<a id="sym-867957"></a>

## FDMXFixtureTypeFunctionsEditorItemBase::GetFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorItemBase.h, строка 40 · function

```
TWeakObjectPtr<UDMXEntityFixtureType> FDMXFixtureTypeFunctionsEditorItemBase::GetFixtureType() const
```

AST · строки 40–40

```
40 Возвращает FixtureType
```

<a id="sym-867958"></a>

## FDMXFixtureTypeFunctionsEditorItemBase::GetModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorItemBase.h, строка 43 · prototype

```
int32 FDMXFixtureTypeFunctionsEditorItemBase::GetModeIndex() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867951)

Комментарий исходника

```
Returns the Index of the Mode in the Modes array
```

<a id="sym-867959"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::FDMXFixtureTypeFunctionsEditorMatrixItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.cpp, строка 12 · function

```
FDMXFixtureTypeFunctionsEditorMatrixItem::FDMXFixtureTypeFunctionsEditorMatrixItem(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex)
```

AST · строки 12–16

```
13 Инициализирует — : FDMXFixtureTypeFunctionsEditorItemBase(InDMXEditor, InFixtureType, InModeIndex)
15 Вызывает ensureMsgf(FixtureType->Modes.IsValidIndex(InModeIndex) && FixtureType->Modes[InModeIndex].bFixtureMatrixEnabled, TEXT("Trying to construct DMXFixtureTypeFunctionsEditorMatrixItem, but mode is not valid or fixture matrix is not enabled."))
```

<a id="sym-867960"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::GetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.cpp, строка 18 · function

```
FText FDMXFixtureTypeFunctionsEditorMatrixItem::GetDisplayName() const
```

AST · строки 18–22

```
20 Объявляет — static const FText DisplayName = LOCTEXT("DisplayName", "Matrix");
21 Возвращает DisplayName
```

<a id="sym-867961"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::GetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.cpp, строка 24 · function

```
int32 FDMXFixtureTypeFunctionsEditorMatrixItem::GetStartingChannel() const
```

AST · строки 24–33

```
26 Если (FixtureType.IsValid())
28   Объявляет — const FDMXFixtureMatrix& Matrix = FixtureType->Modes[ModeIndex].FixtureMatrixConfig;
29   Возвращает Matrix.FirstCellChannel
32 Возвращает 1
```

<a id="sym-867962"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::SetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.cpp, строка 35 · function

```
void FDMXFixtureTypeFunctionsEditorMatrixItem::SetStartingChannel(int32 NewStartingChannel)
```

AST · строки 35–50

```
37 Если (ensureMsgf(NewStartingChannel > 0 && NewStartingChannel < DMX_MAX_ADDRESS, TEXT("Invalid Starting Channel Provided when setting a Function's Starting Channel.")))
39   Если (ensureMsgf(FixtureType.IsValid(), TEXT("Invalid Fixture Type in FDMXFixtureTypeFunctionsEditorFunctionItem.")))
41     Объявляет — const FScopedTransaction ReorderFunctionTransaction(LOCTEXT("SetChannelTransaction", "Set Fixture Type Matrix Starting Channel"));
42     Вызывает FixtureType->PreEditChange(FDMXFixtureMatrix::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureMatrix, FirstCellChannel)))
44     Объявляет — FDMXFixtureMatrix& Matrix = FixtureType->Modes[ModeIndex].FixtureMatrixConfig;
45     Записывает в Matrix.FirstCellChannel значение NewStartingChannel
47     Вызывает FixtureType->PostEditChange()
```

<a id="sym-867963"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.cpp, строка 52 · function

```
int32 FDMXFixtureTypeFunctionsEditorMatrixItem::GetNumChannels() const
```

AST · строки 52–61

```
54 Если (FixtureType.IsValid())
56   Объявляет — const FDMXFixtureMatrix& Matrix = FixtureType->Modes[ModeIndex].FixtureMatrixConfig;
57   Возвращает Matrix.GetNumChannels()
60 Возвращает 0
```

<a id="sym-867964"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::GetFixtureMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.cpp, строка 63 · function

```
const FDMXFixtureMatrix & FDMXFixtureTypeFunctionsEditorMatrixItem::GetFixtureMatrix() const
```

Границы Ctags · строки 63–72

```
65 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].bFixtureMatrixEnabled)
67   Возвращает FixtureType->Modes[ModeIndex].FixtureMatrixConfig
70 Объявляет — static const FDMXFixtureMatrix DummyMatrix = FDMXFixtureMatrix();
71 Возвращает DummyMatrix
```

<a id="sym-867965"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::FDMXFixtureTypeFunctionsEditorMatrixItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.h, строка 17 · prototype

```
FDMXFixtureTypeFunctionsEditorMatrixItem::FDMXFixtureTypeFunctionsEditorMatrixItem(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex)
```

[Разбор связанной реализации](symbols-0868.md#sym-867959)

Комментарий исходника

```
Constructor for Normal Functions
```

<a id="sym-867966"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::GetType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.h, строка 20 · function

```
EItemType FDMXFixtureTypeFunctionsEditorMatrixItem::GetType() const
```

AST · строки 20–20

```
20 Возвращает EItemType::Matrix
```

<a id="sym-867967"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::GetDisplayName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.h, строка 21 · prototype

```
FText FDMXFixtureTypeFunctionsEditorMatrixItem::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867960)

<a id="sym-867968"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::GetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.h, строка 25 · prototype

```
int32 FDMXFixtureTypeFunctionsEditorMatrixItem::GetStartingChannel() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867961)

Комментарий исходника

```
Returns the Starting Channel of the Matrix
```

<a id="sym-867969"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::SetStartingChannel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.h, строка 28 · prototype

```
void FDMXFixtureTypeFunctionsEditorMatrixItem::SetStartingChannel(int32 NewStartingChannel)
```

[Разбор связанной реализации](symbols-0868.md#sym-867962)

Комментарий исходника

```
Sets the Starting Channel of the Matrix
```

<a id="sym-867970"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::GetFixtureMatrix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.h, строка 31 · prototype

```
const FDMXFixtureMatrix & FDMXFixtureTypeFunctionsEditorMatrixItem::GetFixtureMatrix() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867964)

Комментарий исходника

```
Returns the FixtureMatrix
```

<a id="sym-867971"></a>

## FDMXFixtureTypeFunctionsEditorMatrixItem::GetNumChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeFunctionsEditorMatrixItem.h, строка 34 · prototype

```
int32 FDMXFixtureTypeFunctionsEditorMatrixItem::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867963)

Комментарий исходника

```
Returns the Number of Channels of the Matrix
```

<a id="sym-867972"></a>

## FDMXFixtureTypeMatrixFunctionsEditorItem::FDMXFixtureTypeMatrixFunctionsEditorItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeMatrixFunctionsEditorItem.cpp, строка 12 · function

```
FDMXFixtureTypeMatrixFunctionsEditorItem::FDMXFixtureTypeMatrixFunctionsEditorItem(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex,int32 InCellAttributeIndex)
```

AST · строки 12–20

```
13 Инициализирует — : ModeIndex(InModeIndex) , CellAttributeIndex(InCellAttributeIndex) , FixtureType(InFixtureType) , SharedData(InDMXEditor->GetFixtureTypeSharedData()) , WeakDMXEditor(InDMXEditor)
19 Вызывает ensureMsgf(FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].FixtureMatrixConfig.CellAttributes.IsValidIndex(CellAttributeIndex), TEXT("Invalid Cell Attributes for FDMXFixtureTypeMatrixFunctionsEditorItem."))
```

<a id="sym-867973"></a>

## FDMXFixtureTypeMatrixFunctionsEditorItem::GetCellAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeMatrixFunctionsEditorItem.cpp, строка 22 · function

```
FDMXAttributeName FDMXFixtureTypeMatrixFunctionsEditorItem::GetCellAttributeName() const
```

AST · строки 22–32

```
24 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].FixtureMatrixConfig.CellAttributes.IsValidIndex(CellAttributeIndex))
26   Объявляет — const FDMXFixtureCellAttribute& CellAttribute = FixtureType->Modes[ModeIndex].FixtureMatrixConfig.CellAttributes[CellAttributeIndex];
28   Возвращает CellAttribute.Attribute
31 Возвращает FDMXAttributeName()
```

<a id="sym-867974"></a>

## FDMXFixtureTypeMatrixFunctionsEditorItem::SetCellAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeMatrixFunctionsEditorItem.cpp, строка 34 · function

```
void FDMXFixtureTypeMatrixFunctionsEditorItem::SetCellAttributeName(const FDMXAttributeName & CellAtributeName)
```

AST · строки 34–47

```
36 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].FixtureMatrixConfig.CellAttributes.IsValidIndex(CellAttributeIndex))
38   Объявляет — const FScopedTransaction SetCellAttributeTransaction(NSLOCTEXT("DMXFixtureTypeMatrixFunctionsEditorItem", "SetCellAttributeTransaction", "Set Fixture Type Matrix Starting Channel"));
39   Вызывает FixtureType->PreEditChange(nullptr)
41   Объявляет — FDMXFixtureCellAttribute& MutableCellAttribute = FixtureType->Modes[ModeIndex].FixtureMatrixConfig.CellAttributes[CellAttributeIndex];
43   Записывает в MutableCellAttribute.Attribute значение CellAtributeName
45   Вызывает FixtureType->PostEditChange()
```

<a id="sym-867975"></a>

## FDMXFixtureTypeMatrixFunctionsEditorItem::RemoveFromFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeMatrixFunctionsEditorItem.cpp, строка 49 · function

```
void FDMXFixtureTypeMatrixFunctionsEditorItem::RemoveFromFixtureType()
```

AST · строки 49–60

```
51 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex) && FixtureType->Modes[ModeIndex].FixtureMatrixConfig.CellAttributes.IsValidIndex(CellAttributeIndex))
53   Объявляет — const FScopedTransaction SetCellAttributeTransaction(NSLOCTEXT("DMXFixtureTypeMatrixFunctionsEditorItem", "RemoveCellAttributeTransaction", "Remove Cell Attribute"));
54   Вызывает FixtureType->PreEditChange(nullptr)
56   Вызывает FixtureType->RemoveCellAttribute(ModeIndex, CellAttributeIndex)
58   Вызывает FixtureType->PostEditChange()
```

<a id="sym-867976"></a>

## FDMXFixtureTypeMatrixFunctionsEditorItem::FDMXFixtureTypeMatrixFunctionsEditorItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeMatrixFunctionsEditorItem.h, строка 21 · prototype

```
FDMXFixtureTypeMatrixFunctionsEditorItem::FDMXFixtureTypeMatrixFunctionsEditorItem(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex,int32 InCellAttributeIndex)
```

[Разбор связанной реализации](symbols-0868.md#sym-867972)

Комментарий исходника

```
Constructor
```

<a id="sym-867977"></a>

## FDMXFixtureTypeMatrixFunctionsEditorItem::GetCellAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeMatrixFunctionsEditorItem.h, строка 24 · prototype

```
FDMXAttributeName FDMXFixtureTypeMatrixFunctionsEditorItem::GetCellAttributeName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867973)

Комментарий исходника

```
Returns the Attribut Name
```

<a id="sym-867978"></a>

## FDMXFixtureTypeMatrixFunctionsEditorItem::SetCellAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeMatrixFunctionsEditorItem.h, строка 27 · prototype

```
void FDMXFixtureTypeMatrixFunctionsEditorItem::SetCellAttributeName(const FDMXAttributeName & CellAtributeName)
```

[Разбор связанной реализации](symbols-0868.md#sym-867974)

Комментарий исходника

```
Sets the Attribut Name
```

<a id="sym-867979"></a>

## FDMXFixtureTypeMatrixFunctionsEditorItem::RemoveFromFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeMatrixFunctionsEditorItem.h, строка 30 · prototype

```
void FDMXFixtureTypeMatrixFunctionsEditorItem::RemoveFromFixtureType()
```

[Разбор связанной реализации](symbols-0868.md#sym-867975)

Комментарий исходника

```
Removes the Cell Attribute from the Fixture type
```

<a id="sym-867980"></a>

## FDMXFixtureTypeModesEditorModeItem::FDMXFixtureTypeModesEditorModeItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.cpp, строка 15 · function

```
FDMXFixtureTypeModesEditorModeItem::FDMXFixtureTypeModesEditorModeItem(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex)
```

AST · строки 15–35

```
16 Инициализирует — : ModeIndex(InModeIndex) , FixtureType(InFixtureType) , SharedData(InDMXEditor->GetFixtureTypeSharedData()) , WeakDMXEditor(InDMXEditor)
21 Если (!ensureMsgf(FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex), TEXT("Invalid Fixture Type or Mode in FDMXFixtureTypeModesEditorModeItem.")))
23   Завершает вызов без значения
26 Если (!FixtureType->GDTFSource.IsNull())
28   Объявляет — const FRegexPattern ModeNumberRegexPattern(TEXT("mode (\\d+)"), ERegexPatternFlags::CaseInsensitive);
29   Объявляет — FRegexMatcher ModeNumberRegexMatcher(ModeNumberRegexPattern, FixtureType->Modes[ModeIndex].ModeName);
30   Если (ModeNumberRegexMatcher.FindNext())
32     Вызывает LexTryParseString(GDTFModeNumber, *ModeNumberRegexMatcher.GetCaptureGroup(1))
```

<a id="sym-867981"></a>

## FDMXFixtureTypeModesEditorModeItem::GetModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.cpp, строка 37 · function

```
int32 FDMXFixtureTypeModesEditorModeItem::GetModeIndex() const
```

AST · строки 37–45

```
39 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex))
41   Возвращает ModeIndex
44 Возвращает INDEX_NONE
```

<a id="sym-867982"></a>

## FDMXFixtureTypeModesEditorModeItem::GetModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.cpp, строка 47 · function

```
FText FDMXFixtureTypeModesEditorModeItem::GetModeName() const
```

AST · строки 47–56

```
50 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex))
52   Возвращает FText::FromString(FixtureType->Modes[ModeIndex].ModeName)
55 Возвращает FText(LOCTEXT("InvalidModeWarning", "Mode is no longer valid"))
```

<a id="sym-867983"></a>

## FDMXFixtureTypeModesEditorModeItem::IsValidModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.cpp, строка 58 · function

```
bool FDMXFixtureTypeModesEditorModeItem::IsValidModeName(const FText & InModeName,FText & OutInvalidReason)
```

AST · строки 58–104

```
60 Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex))
62   Если (FText::TrimPrecedingAndTrailing(InModeName).IsEmpty())
64     Записывает в OutInvalidReason значение LOCTEXT("EmptyModeNameError", "The Mode name cannot be blank.")
65     Возвращает false
68   Объявляет — const FDMXFixtureMode& MyMode = FixtureType->Modes[ModeIndex];
69   Объявляет — const FString OldName = MyMode.ModeName;
70   Объявляет — const FString& NewName = InModeName.ToString();
72   Если (OldName == NewName)
74     Возвращает true
77   Объявляет — const bool bUniqueName = [NewName, this]() { int32 NumModesWithSameName = 0; for (const FDMXFixtureMode& Mode : FixtureType->Modes) { if (Mode.ModeName == NewName) { NumModesWithSameName++; } } return NumModesWithSameName < 2; }();
91   Если (bUniqueName)
93     Возвращает true
95   Иначе
97     Записывает в OutInvalidReason значение LOCTEXT("DuplicateModeNameError", "A Mode with this name already exists.")
98     Возвращает false
102 Записывает в OutInvalidReason значение LOCTEXT("InvalidModeError", "Invalid Fixture Type or Mode no longer exists in Fixture Type")
103 Возвращает false
```

<a id="sym-867984"></a>

## FDMXFixtureTypeModesEditorModeItem::IsValidModeName::__anon428355960102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.cpp, строка 78 · function

```
FDMXFixtureTypeModesEditorModeItem::IsValidModeName::__anon428355960102()
```

Лямбда AST · строки 78–89

```
77 Захват лямбды — [NewName, this]
79 Объявляет — int32 NumModesWithSameName = 0;
80 Перебор — for (const FDMXFixtureMode& Mode : FixtureType->Modes)
82   Если (Mode.ModeName == NewName)
84     Операция — NumModesWithSameName++
88 Возвращает NumModesWithSameName < 2
```

<a id="sym-867985"></a>

## FDMXFixtureTypeModesEditorModeItem::SetModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.cpp, строка 106 · function

```
void FDMXFixtureTypeModesEditorModeItem::SetModeName(const FText & DesiredModeName,FText & OutUniqueModeName)
```

AST · строки 106–120

```
108 Если (FixtureType.IsValid())
110   Объявляет — const FScopedTransaction SetModeNameTransaction(LOCTEXT("SetModeNameTransaction", "Rename Fixture Mode"));
111   Вызывает FixtureType->PreEditChange(FDMXFixtureMode::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, ModeName)))
113   Объявляет — FString UniqueModeNameString;
114   Вызывает FixtureType->SetModeName(ModeIndex, DesiredModeName.ToString(), UniqueModeNameString)
116   Записывает в OutUniqueModeName значение FText::FromString(UniqueModeNameString)
118   Вызывает FixtureType->PostEditChange()
```

<a id="sym-867986"></a>

## FDMXFixtureTypeModesEditorModeItem::FDMXFixtureTypeModesEditorModeItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.h, строка 19 · prototype

```
FDMXFixtureTypeModesEditorModeItem::FDMXFixtureTypeModesEditorModeItem(const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex)
```

[Разбор связанной реализации](symbols-0868.md#sym-867980)

Комментарий исходника

```
Constructor
```

<a id="sym-867987"></a>

## FDMXFixtureTypeModesEditorModeItem::GetModeIndex

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.h, строка 22 · prototype

```
int32 FDMXFixtureTypeModesEditorModeItem::GetModeIndex() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867981)

Комментарий исходника

```
Returns the Index of the Mode in the Modes array
```

<a id="sym-867988"></a>

## FDMXFixtureTypeModesEditorModeItem::GetModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.h, строка 25 · prototype

```
FText FDMXFixtureTypeModesEditorModeItem::GetModeName() const
```

[Разбор связанной реализации](symbols-0868.md#sym-867982)

Комментарий исходника

```
Returns the Mode Name as Text
```

<a id="sym-867989"></a>

## FDMXFixtureTypeModesEditorModeItem::GetGDTFModeNumber

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.h, строка 31 · function

```
int32 FDMXFixtureTypeModesEditorModeItem::GetGDTFModeNumber() const
```

AST · строки 31–31

```
31 Возвращает GDTFModeNumber
```

<a id="sym-867990"></a>

## FDMXFixtureTypeModesEditorModeItem::IsValidModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.h, строка 34 · prototype

```
bool FDMXFixtureTypeModesEditorModeItem::IsValidModeName(const FText & InModeName,FText & OutInvalidReason)
```

[Разбор связанной реализации](symbols-0868.md#sym-867983)

Комментарий исходника

```
Returns if the Name is valid for the Mode. If the Mode Name is not valid, returns a non-empty OutInvalidReason
```

<a id="sym-867991"></a>

## FDMXFixtureTypeModesEditorModeItem::SetModeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/DMXFixtureTypeModesEditorModeItem.h, строка 37 · prototype

```
void FDMXFixtureTypeModesEditorModeItem::SetModeName(const FText & DesiredModeName,FText & OutUniqueModeName)
```

[Разбор связанной реализации](symbols-0868.md#sym-867985)

Комментарий исходника

```
Sets a Mode Name, makes it unique. Returns the OutUniqueModeName as output argument
```

<a id="sym-867992"></a>

## UE::DMX::SDMXFixtureFunctionEditor::Private::GetFixtureFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 22 · function

```
FDMXFixtureFunction * UE::DMX::SDMXFixtureFunctionEditor::Private::GetFixtureFunction(UDMXEntityFixtureType & FixtureType,int32 ModeIndex,int32 FunctionIndex)
```

AST · строки 22–36

```
24 Если (!ensureMsgf(FixtureType.Modes.IsValidIndex(ModeIndex), TEXT("Trying to clamp Function Default Value, but Mode Index is not valid.")))
26   Возвращает nullptr
29 Объявляет — FDMXFixtureMode& Mode = FixtureType.Modes[ModeIndex];
30 Если (!ensureMsgf(Mode.Functions.IsValidIndex(FunctionIndex), TEXT("Trying to clamp Function Default Value, but Function Index is not valid.")))
32   Возвращает nullptr
35 Возвращает &Mode.Functions[FunctionIndex]
```

<a id="sym-867993"></a>

## UE::DMX::SDMXFixtureFunctionEditor::Private::ClampFunctionDefautValueByDataType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 44 · function

```
void UE::DMX::SDMXFixtureFunctionEditor::Private::ClampFunctionDefautValueByDataType(UDMXEntityFixtureType & FixtureType,int32 ModeIndex,int32 FunctionIndex)
```

AST · строки 44–54

```
46 Если (FDMXFixtureFunction* FunctionPtr = GetFixtureFunction(FixtureType, ModeIndex, FunctionIndex))
48   Объявляет — const uint32 SafeDefaultValue = FMath::Min(static_cast<int64>(TNumericLimits<uint32>::Max()), FunctionPtr->DefaultValue);
49   Объявляет — const uint32 ClampedDefaultValue = FDMXConversions::ClampValueBySignalFormat(SafeDefaultValue, FunctionPtr->DataType);
51   Записывает в FunctionPtr->DefaultValue значение ClampedDefaultValue
52   Вызывает FunctionPtr->UpdatePhysicalDefaultValue()
```

<a id="sym-867994"></a>

## UE::DMX::SDMXFixtureFunctionEditor::Private::ClampFunctionPhysicalDefautValueByPhysicalUnit

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 62 · function

```
void UE::DMX::SDMXFixtureFunctionEditor::Private::ClampFunctionPhysicalDefautValueByPhysicalUnit(UDMXEntityFixtureType & FixtureType,int32 ModeIndex,int32 FunctionIndex)
```

AST · строки 62–72

```
64 Если (FDMXFixtureFunction* FunctionPtr = GetFixtureFunction(FixtureType, ModeIndex, FunctionIndex))
66   Объявляет — const double PhysicalMin = FMath::Min(FunctionPtr->GetPhysicalFrom(), FunctionPtr->GetPhysicalTo());
67   Объявляет — const double PhysicalMax = FMath::Max(FunctionPtr->GetPhysicalFrom(), FunctionPtr->GetPhysicalTo());
69   Объявляет — const double ClampedPhysicalDefaultValue = FMath::Clamp(FunctionPtr->GetPhysicalDefaultValue(), PhysicalMin, PhysicalMax);
70   Вызывает FunctionPtr->SetPhysicalDefaultValue(ClampedPhysicalDefaultValue)
```

<a id="sym-867995"></a>

## UE::DMX::SDMXFixtureFunctionEditor::Private::UpdateFunctionDefaultValueFromPhysicalUnit

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 80 · function

```
void UE::DMX::SDMXFixtureFunctionEditor::Private::UpdateFunctionDefaultValueFromPhysicalUnit(UDMXEntityFixtureType & FixtureType,int32 ModeIndex,int32 FunctionIndex)
```

AST · строки 80–88

```
82 Если (FDMXFixtureFunction* FunctionPtr = GetFixtureFunction(FixtureType, ModeIndex, FunctionIndex))
84   Объявляет — const TPair<double, double>& PhysicalUnitValueRange = FDMXPhysicalUnitToDefaultValueRange::GetValueRange(FunctionPtr->GetPhysicalUnit());
86   Вызывает FunctionPtr->SetPhysicalValueRange(PhysicalUnitValueRange.Key, PhysicalUnitValueRange.Value)
```

<a id="sym-867996"></a>

## UE::DMX::SDMXFixtureFunctionEditor::Private::UpdateFunctionPhysicalUnitFromAttribute

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 90 · function

```
void UE::DMX::SDMXFixtureFunctionEditor::Private::UpdateFunctionPhysicalUnitFromAttribute(UDMXEntityFixtureType & FixtureType,int32 ModeIndex,int32 FunctionIndex)
```

AST · строки 90–96

```
92 Если (FDMXFixtureFunction* FunctionPtr = GetFixtureFunction(FixtureType, ModeIndex, FunctionIndex))
94   Вызывает FDMXAttributeToDefaultPhyiscalProperties::ResetToDefaultPhysicalProperties(*FunctionPtr)
```

<a id="sym-867997"></a>

## SDMXFixtureFunctionEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 99 · function

```
void SDMXFixtureFunctionEditor::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

AST · строки 99–155

```
101 Записывает в WeakDMXEditor значение InDMXEditor
102 Записывает в FixtureTypeSharedData значение InDMXEditor->GetFixtureTypeSharedData()
104 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXFixtureFunctionEditor::OnFixtureTypePropertiesChanged)
105 Вызывает FixtureTypeSharedData->OnFixtureTypesSelected.AddSP(this, &SDMXFixtureFunctionEditor::Refresh)
106 Вызывает FixtureTypeSharedData->OnModesSelected.AddSP(this, &SDMXFixtureFunctionEditor::Refresh)
107 Вызывает FixtureTypeSharedData->OnFunctionsSelected.AddSP(this, &SDMXFixtureFunctionEditor::Refresh)
111 Объявляет — FDetailsViewArgs DetailsViewArgs;
112 Записывает в DetailsViewArgs.bAllowSearch значение true
113 Записывает в DetailsViewArgs.bHideSelectionTip значение false
114 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
115 Записывает в DetailsViewArgs.bShowOptions значение false
116 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
117 Записывает в DetailsViewArgs.bShowObjectLabel значение false
118 Записывает в DetailsViewArgs.bForceHiddenPropertyVisibility значение false
119 Записывает в DetailsViewArgs.bShowScrollBar значение false
120 Записывает в DetailsViewArgs.NotifyHook значение this
122 Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
124 Объявляет — using namespace UE::DMX;
126 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
127 Записывает в StructDetailsView значение PropertyModule.CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, nullptr)
128 Вызывает StructDetailsView->GetDetailsView()->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SDMXFixtureFunctionEditor::IsPropertyVisible))
130 Записывает в StructDetailsViewWidget значение StructDetailsView->GetWidget()
132 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ StructDetailsViewWidget.ToSharedRef() ] + SVerticalBox::Slot() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(InfoTextBlock, STextBlock) .Visibility(EVisibility::Collapsed) ] ] ]
154 Вызывает Refresh()
```

<a id="sym-867998"></a>

## SDMXFixtureFunctionEditor::NotifyPreChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 157 · function

```
void SDMXFixtureFunctionEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 157–197

```
159 Объявляет — UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get();
160 Если (PropertyAboutToChange && FixtureType)
162   Объявляет — const FName PropertyName = PropertyAboutToChange->GetFName();
164   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, FunctionName))
166     Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetFunctionNameTransaction", "Set Fixture Function Name"))
168   Иначе
168     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, Channel))
170       Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetChannelTransaction", "Set Fixture Function Starting Channel"))
172     Иначе
172       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, DataType))
174         Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetDataTypeTransaction", "Set Data Type of Function"))
176       Иначе
176         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, DefaultValue))
178           Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetDefaultValueTransaction", "Set Default Value of Function"))
180         Иначе
180           Если (PropertyName == FDMXFixtureFunction::GetPhysicalDefaultValuePropertyName())
182             Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetPhysicalValueTransaction", "Set Physical Default Value of Function"))
184           Иначе
184             Если (PropertyName == FDMXFixtureFunction::GetPhysicalFromPropertyName() || PropertyName == FDMXFixtureFunction::GetPhysicalToPropertyName())
187               Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetPhysicalRangeTransaction", "Set Physical Range of Function"))
189             Иначе
189               Если (PropertyName == FDMXFixtureFunction::GetPhysicalUnitPropertyName())
191                 Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetPhysicalUnitTransaction", "Set Physical Unit of Function"))
194   Вызывает FixtureType->Modify()
195   Вызывает FixtureType->PreEditChange(PropertyAboutToChange)
```

<a id="sym-867999"></a>

## SDMXFixtureFunctionEditor::NotifyPostChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 199 · function

```
void SDMXFixtureFunctionEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 199–249

```
201 Объявляет — using namespace UE::DMX::SDMXFixtureFunctionEditor::Private;
203 Объявляет — UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get();
204 Объявляет — FDMXFixtureFunction* FunctionBeingEditedPtr = GetFunctionBeingEdited();
206 Если (PropertyThatChanged && FixtureType && FunctionBeingEditedPtr)
208   Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
210   Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
212     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, FunctionName))
215       Объявляет — FString OutUniqueFunctionName;
216       Вызывает FixtureType->SetFunctionName(ModeIndex, FunctionIndex, FunctionBeingEditedPtr->FunctionName, OutUniqueFunctionName)
218     Иначе
218       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, Channel))
220         Объявляет — int32 ResultingStartingChannel;
221         Вызывает FixtureType->SetFunctionStartingChannel(ModeIndex, FunctionIndex, FunctionBeingEditedPtr->Channel, ResultingStartingChannel)
223       Иначе
223         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, DataType))
225           Вызывает FixtureType->AlignFunctionChannels(ModeIndex)
226           Вызывает UpdateFunctionDefaultValueFromPhysicalUnit(*FixtureType, ModeIndex, FunctionIndex)
228         Иначе
228           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, DefaultValue))
230             Вызывает ClampFunctionDefautValueByDataType(*FixtureType, ModeIndex, FunctionIndex)
232           Иначе
232             Если (PropertyName == FDMXFixtureFunction::GetPhysicalDefaultValuePropertyName() || PropertyName == FDMXFixtureFunction::GetPhysicalFromPropertyName() || PropertyName == FDMXFixtureFunction::GetPhysicalToPropertyName())
236               Вызывает ClampFunctionPhysicalDefautValueByPhysicalUnit(*FixtureType, ModeIndex, FunctionIndex)
238             Иначе
238               Если (PropertyName == FDMXFixtureFunction::GetPhysicalUnitPropertyName())
240                 Вызывает UpdateFunctionDefaultValueFromPhysicalUnit(*FixtureType, ModeIndex, FunctionIndex)
243     Объявляет — FPropertyChangedEvent ObjectPropertyChangedEvent(PropertyChangedEvent);
244     Вызывает FixtureType->PostEditChangeProperty(ObjectPropertyChangedEvent)
248 Вызывает Transaction.Reset()
```

<a id="sym-868000"></a>

## SDMXFixtureFunctionEditor::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 251 · function

```
void SDMXFixtureFunctionEditor::Refresh()
```

AST · строки 251–290

```
253 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
254 Объявляет — const TArray<int32>& SelectedModeIndices = FixtureTypeSharedData->GetSelectedModeIndices();
255 Объявляет — const TArray<int32>& SelectedFunctionIndices = FixtureTypeSharedData->GetSelectedFunctionIndices();
257 Объявляет — bool bValidSelection = false;
258 Если (SelectedFixtureTypes.Num() == 1 && SelectedModeIndices.Num() == 1 && SelectedFunctionIndices.Num() == 1)
260   Если (UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes[0].Get())
262     Если (FixtureType->Modes.IsValidIndex(SelectedModeIndices[0]))
264       Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[SelectedModeIndices[0]];
265       Если (Mode.Functions.IsValidIndex(SelectedFunctionIndices[0]))
267         Вызывает SetFunction(FixtureType, SelectedModeIndices[0], SelectedFunctionIndices[0])
268         Записывает в bValidSelection значение true
274 Если (!bValidSelection)
276   Объявляет — const FText ErrorText = [SelectedFunctionIndices]() { if (SelectedFunctionIndices.Num() > 1) { return LOCTEXT("MultiEditingNotSupportedWarning", "Multi editing Functions is not supported"); } return LOCTEXT("NoFunctionSelectedWarning", "No Function selected"); }();
286   Вызывает InfoTextBlock->SetText(ErrorText)
287   Вызывает InfoTextBlock->SetVisibility(EVisibility::Visible)
288   Вызывает StructDetailsViewWidget->SetVisibility(EVisibility::Collapsed)
```

