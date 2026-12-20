# Записи 347001–348000

[По модулям](README.md) · [Предыдущий том](symbols-0347.md) · [Следующий том](symbols-0349.md)

<a id="sym-347001"></a>

## FUAFAnimNodeProvider::EndEdit

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 115 · function

```
void FUAFAnimNodeProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами TraceServices::GUAFAnimNodeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Lock.EndWrite(TraceServices::GUAFAnimNodeProviderLockState)
```

<a id="sym-347002"></a>

## FUAFAnimNodeProvider::EditAccessCheck

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 120 · function

```
void FUAFAnimNodeProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами TraceServices::GUAFAnimNodeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает Lock.WriteAccessCheck(TraceServices::GUAFAnimNodeProviderLockState)
```

<a id="sym-347003"></a>

## FUAFAnimNodeProvider::GetAnimOpData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 125 · prototype

```
const FAnimOpData * FUAFAnimNodeProvider::GetAnimOpData(uint64 GraphInstanceId) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346989)

<a id="sym-347004"></a>

## FUAFAnimNodeProvider::GetAnimNodeTimelineData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 126 · prototype

```
const FAnimNodeUpdateTimelineData * FUAFAnimNodeProvider::GetAnimNodeTimelineData(uint64 GraphInstanceId) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346990)

<a id="sym-347005"></a>

## FUAFAnimNodeProvider::GetAnimNodeValueTimelineData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 127 · prototype

```
const FAnimNodeValueTimelineData * FUAFAnimNodeProvider::GetAnimNodeValueTimelineData(uint64 GraphInstanceId) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346991)

<a id="sym-347006"></a>

## FUAFAnimNodeProvider::AppendAnimOpList

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 129 · prototype

```
void FUAFAnimNodeProvider::AppendAnimOpList(double ProfileTime,double RecordingTime,uint64 ObjectInstanceId,uint64 GraphInstanceId,const TArrayView<const uint8> & ListData)
```

[Разбор связанной реализации](symbols-0347.md#sym-346986)

<a id="sym-347007"></a>

## FUAFAnimNodeProvider::AppendAnimNodeUpdate

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 130 · prototype

```
void FUAFAnimNodeProvider::AppendAnimNodeUpdate(double ProfileTime,double RecordingTime,uint64 RootGraphId,uint64 NodeId,uint64 ParentNodeId,float TotalWeight)
```

[Разбор связанной реализации](symbols-0347.md#sym-346987)

<a id="sym-347008"></a>

## FUAFAnimNodeProvider::AppendAnimNodeValue

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 131 · prototype

```
void FUAFAnimNodeProvider::AppendAnimNodeValue(double ProfileTime,double RecordingTime,uint64 RootGraphId,uint64 NodeId,uint8 TypeId,uint64 StructType,uint32 NameId,TConstArrayView<uint8> Value)
```

[Разбор связанной реализации](symbols-0347.md#sym-346988)

<a id="sym-347009"></a>

## FUAFAnimNodeProvider::EnumerateEvaluationGraphs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeProvider.h, строка 133 · prototype

```
void FUAFAnimNodeProvider::EnumerateEvaluationGraphs(uint64 OuterObjectId,TFunctionRef<void (uint64 GraphInstanceId)> Callback) const
```

[Разбор связанной реализации](symbols-0347.md#sym-346992)

<a id="sym-347010"></a>

## FUAFAnimNodeTraceModule::GetModuleInfo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTraceModule.cpp, строка 9 · function

```
void FUAFAnimNodeTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 9–13

```
11 Записывает в OutModuleInfo.Name значение ModuleName
12 Записывает в OutModuleInfo.DisplayName значение TEXT("UAFAnimNode")
```

<a id="sym-347011"></a>

## FUAFAnimNodeTraceModule::OnAnalysisBegin

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTraceModule.cpp, строка 15 · function

```
void FUAFAnimNodeTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 15–21

```
17 Объявляет — TSharedPtr<FUAFAnimNodeProvider> Provider = MakeShared<FUAFAnimNodeProvider>(InSession);
18 Вызывает InSession.AddProvider(FUAFAnimNodeProvider::ProviderName, Provider)
20 Вызывает InSession.AddAnalyzer(new FUAFAnimNodeAnalyzer(InSession, *Provider))
```

<a id="sym-347012"></a>

## FUAFAnimNodeTraceModule::GetLoggers

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTraceModule.cpp, строка 23 · function

```
void FUAFAnimNodeTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 23–26

```
25 Вызывает OutLoggers.Add(TEXT("UAFAnimNode"))
```

<a id="sym-347013"></a>

## FUAFAnimNodeTraceModule::GenerateReports

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTraceModule.cpp, строка 28 · function

```
void FUAFAnimNodeTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-347014"></a>

## FUAFAnimNodeTraceModule::GetModuleInfo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTraceModule.h, строка 14 · prototype

```
void FUAFAnimNodeTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0348.md#sym-347010)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-347015"></a>

## FUAFAnimNodeTraceModule::OnAnalysisBegin

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTraceModule.h, строка 15 · prototype

```
void FUAFAnimNodeTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0348.md#sym-347011)

<a id="sym-347016"></a>

## FUAFAnimNodeTraceModule::GetLoggers

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTraceModule.h, строка 16 · prototype

```
void FUAFAnimNodeTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0348.md#sym-347012)

<a id="sym-347017"></a>

## FUAFAnimNodeTraceModule::GenerateReports

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTraceModule.h, строка 17 · prototype

```
void FUAFAnimNodeTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0348.md#sym-347013)

<a id="sym-347018"></a>

## FUAFAnimNodeTraceModule::GetCommandLineArgument

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTraceModule.h, строка 18 · function

```
const TCHAR * FUAFAnimNodeTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "animnode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("animnode")
```

<a id="sym-347019"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 29 · function

```
FName UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 29–32

```
31 Возвращает FUAFAnimNodeData::StaticStruct()->GetFName()
```

<a id="sym-347020"></a>

## UE::UAF::Editor::FUAFTransitionTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 34 · function

```
FName UE::UAF::Editor::FUAFTransitionTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 34–37

```
36 Возвращает FUAFTransitionNodeData::StaticStruct()->GetFName()
```

<a id="sym-347021"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 39 · function

```
FText UE::UAF::Editor::FUAFAnimNodeTrack::GetDisplayNameInternal() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–43

```
42 Возвращает FText()
```

<a id="sym-347022"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 45 · function

```
void UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 45–48

```
47 Вызывает Types.Add({ FUAFAnimNodeTrack::TrackName, LOCTEXT("UAFAnimNode", "UAF Anim Node")})
```

<a id="sym-347023"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 50 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FUAFAnimNodeTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 50–53

```
52 Возвращает MakeShared<FUAFAnimNodeTrack>(InObjectId.GetMainId())
```

<a id="sym-347024"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::FUAFAnimNodeTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 55 · function

```
UE::UAF::Editor::FUAFAnimNodeTrack::FUAFAnimNodeTrack(uint64 InObjectId)
```

AST · строки 55–58

```
56 Инициализирует — : NodeId(InObjectId)
57 Пустое тело функции.
```

<a id="sym-347025"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::~FUAFAnimNodeTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 60 · function

```
UE::UAF::Editor::FUAFAnimNodeTrack::~FUAFAnimNodeTrack()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-347026"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetCurveData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 64 · function

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> UE::UAF::Editor::FUAFAnimNodeTrack::GetCurveData() const
```

AST · строки 64–74

```
66 Если (!CurveData.IsValid())
68   Записывает в CurveData значение MakeShared<SCurveTimelineView::FTimelineCurveData>()
71 Операция — CurvesUpdateRequested++
73 Возвращает CurveData
```

<a id="sym-347027"></a>

## UE::UAF::Editor::MakeBlendWeightCurveColor

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 76 · function

```
FLinearColor UE::UAF::Editor::MakeBlendWeightCurveColor(uint32 InSeed,bool bInLine=false)
```

AST · строки 76–82

```
78 Объявляет — FRandomStream Stream(InSeed);
79 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
80 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
81 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-347028"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetTimelineViewInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 84 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FUAFAnimNodeTrack::GetTimelineViewInternal()
```

AST · строки 84–109

```
86 Объявляет — FLinearColor FillColor;
87 Объявляет — FLinearColor CurveColor;
88 Объявляет — FLinearColor SelectedColor;
90 Записывает в FillColor значение MakeBlendWeightCurveColor(CityHash32(reinterpret_cast<char*>(&NodeId), 8))
91 Записывает в FillColor.A значение 0.5f
92 Записывает в CurveColor значение FillColor
93 Обновляет CurveColor.R операцией *= с 0.5
94 Обновляет CurveColor.G операцией *= с 0.5
95 Обновляет CurveColor.B операцией *= с 0.5
96 Записывает в SelectedColor значение CurveColor
98 Объявляет — TSharedPtr<SCurveTimelineView> CurveTimelineView = SNew(SCurveTimelineView) .TrackName(GetDisplayNameInternal()) .FillColor(FillColor) .CurveColor_Lambda([CurveColor, SelectedColor, this]() { return GetIsSelected() ? SelectedColor : CurveColor; }) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .RenderFill(true) .CurveData_Raw(this, &FUAFAnimNodeTrack::GetCurveData);
106 Вызывает CurveTimelineView->SetFixedRange(0, 1)
108 Возвращает CurveTimelineView
```

<a id="sym-347029"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetTimelineViewInternal::__anonf8aeaf650102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 101 · function

```
UE::UAF::Editor::FUAFAnimNodeTrack::GetTimelineViewInternal::__anonf8aeaf650102()
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [CurveColor, SelectedColor, this]
101 Возвращает GetIsSelected() ? SelectedColor : CurveColor
```

<a id="sym-347030"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetTimelineViewInternal::__anonf8aeaf650202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 102 · function

```
UE::UAF::Editor::FUAFAnimNodeTrack::GetTimelineViewInternal::__anonf8aeaf650202()
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-347031"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetDetailsViewInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 111 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FUAFAnimNodeTrack::GetDetailsViewInternal()
```

AST · строки 111–128

```
113 Если (!DetailsObject)
115   Записывает в DetailsObject значение TStrongObjectPtr(NewObject<UUAFAnimNodeTrackDetailsObject>())
118 Если (!DetailsView)
120   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
121   Объявляет — FDetailsViewArgs DetailsViewArgs;
122   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
123   Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
124   Вызывает DetailsView->SetObject(DetailsObject.Get())
127 Возвращает DetailsView
```

<a id="sym-347032"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 130 · function

```
bool UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal()
```

AST · строки 130–311

```
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUAFAnimNodeTrack::UpdateInternal)
134 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
135 Вызывает check(RewindDebugger)
136 Объявляет — const TraceServices::IAnalysisSession* Session = RewindDebugger->GetAnalysisSession();
137 Если (Session == nullptr)
139   Возвращает false
142 Объявляет — const IGameplayProvider* GameplayProvider = Session->ReadProvider<IGameplayProvider>("GameplayProvider");
143 Объявляет — const IAnimationProvider* AnimationProvider = Session->ReadProvider<IAnimationProvider>("AnimationProvider");
144 Объявляет — const FUAFAnimNodeProvider* UAFAnimNodeProvider = Session->ReadProvider<FUAFAnimNodeProvider>("UAFAnimNodeProvider");
145 Если (GameplayProvider == nullptr || AnimationProvider == nullptr || UAFAnimNodeProvider == nullptr)
149   Возвращает false
152 Объявляет — const double CurrentScrubTime = RewindDebugger->CurrentTraceTime();
154 Объявляет — TraceServices::FFrame MarkerFrame;
156 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*RewindDebugger->GetAnalysisSession());
157 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session);
158 Если (!FrameProvider.GetFrameFromTime(ETraceFrameType::TraceFrameType_Game, CurrentScrubTime, MarkerFrame))
160   Возвращает false
164 Если (GraphId == 0)
166   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
167   Объявляет — const FObjectInfo& Info = GameplayProvider->GetObjectInfo(NodeId);
168   Записывает в GraphId значение Info.GetOuterId().GetMainId()
169   Если (GraphId == 0)
171     Возвращает false
175 Объявляет — TraceServices::FProviderReadScopeLock UAFAnimNodeProviderReadScope(*UAFAnimNodeProvider);
176 Если (const FAnimNodeUpdateTimelineData* Data = UAFAnimNodeProvider->GetAnimNodeTimelineData(GraphId))
178   Если (PreviousScrubTime != CurrentScrubTime && DetailsObject)
180     Записывает в PreviousScrubTime значение CurrentScrubTime
183     Вызывает DetailsObject->Properties.Reset()
185     Вызывает Data->NodeUpdateTimeline.EnumerateEvents(MarkerFrame.StartTime, MarkerFrame.EndTime, [this](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeUpdateData& NodeUpdateData) { if (NodeUpdateData.NodeId == NodeId) { static FName PropertyName("TotalWeight"); FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Float); DetailsObject->Properties.AddProperties({ PropertyDesc }); DetailsObject->Properties.SetValueFloat(PropertyName, NodeUpdateData.TotalWeight); return TraceServices::EEventEnumerate::Stop; } return TraceServices::EEventEnumerate::Continue; })
199     Если (auto ValueData = UAFAnimNodeProvider->GetAnimNodeValueTimelineData(GraphId))
201       Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
202       Объявляет — TraceServices::FProviderReadScopeLock AnimationProviderReadScope(*AnimationProvider);
204       Вызывает ValueData->NodeValueTimeline.EnumerateEvents(MarkerFrame.StartTime, MarkerFrame.EndTime, [GameplayProvider, AnimationProvider, this](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueData& NodeValueData) { if (NodeValueData.NodeId == NodeId) { FName PropertyName = AnimationProvider->GetName(NodeValueData.NameId); FPropertyBagPropertyDesc PropertyDesc(PropertyName, static_cast<EPropertyBagPropertyType>(NodeValueData.Type), UObject::StaticClass()); if (NodeValueData.StructType) { PropertyDesc.ValueTypeObject = NodeValueData.StructType; } DetailsObject->Properties.AddProperties({ PropertyDesc }); switch (static_cast<EPropertyBagPropertyType>(NodeValueData.Type)) { case EPropertyBagPropertyType::Bool: if (ensure(NodeValueData.Value.Num() == sizeof(bool))) { DetailsObject->Properties.SetValueBool(PropertyName, *reinterpret_cast<const bool*>(NodeValueData.Value.GetData())); } break; case EPropertyBagPropertyType::Double: if (ensure(NodeValueData.Value.Num() == sizeof(double))) { DetailsObject->Properties.SetValueDouble(PropertyName, *reinterpret_cast<const double*>(NodeValueData.Value.GetData())); } break; case EPropertyBagPropertyType::Object: { if (ensure(NodeValueData.Value.Num() == sizeof(uint64))) { UObject* Asset = nullptr; const uint64 ObjectId = *reinterpret_cast<const uint64*>(NodeValueData.Value.GetData()); const FObjectInfo& AssetInfo = GameplayProvider->GetObjectInfo(ObjectId); const FString PackagePathString = FPackageName::ObjectPathToPackageName(FString(AssetInfo.PathName)); UPackage* Package = LoadPackage(nullptr, ToCStr(PackagePathString), LOAD_NoRedirects); if (Package) { Package->FullyLoad(); FString AssetName = FPaths::GetBaseFilename(AssetInfo.PathName); Asset = FindObject<UObject>(Package, *AssetName); } else { // fallback for unsaved assets Asset = FindObject<UObject>(nullptr, AssetInfo.PathName); } DetailsObject->Properties.SetValueObject(PropertyName, Asset); } break; } case EPropertyBagPropertyType::Struct: { if (NodeValueData.StructType) { TArray<uint8> DeserializedStruct; DeserializedStruct.SetNum(NodeValueData.StructType->GetStructureSize()); NodeValueData.StructType->InitializeStruct(DeserializedStruct.GetData()); TArray<uint8> ValueArray(NodeValueData.Value.GetData(), NodeValueData.Value.Num()); FMemoryReader StructReader(ValueArray); FObjectAsTraceIdProxyArchiveReader Reader(StructReader, GameplayProvider); NodeValueData.StructType->SerializeBin(Reader, DeserializedStruct.GetData()); DetailsObject->Properties.SetValueStruct(PropertyName,FConstStructView(NodeValueData.StructType, DeserializedStruct.GetData())); NodeValueData.StructType->DestroyStruct(DeserializedStruct.GetData()); } break; } default: break; }; } return TraceServices::EEventEnumerate::Continue; })
287   Если (CurvesUpdateRequested > 10)
289     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUAFAnimNodeTrack::UpdateCurvePointsInternal)
290     Вызывает CurveData->Points.SetNum(0, EAllowShrinking::No)
292     Объявляет — const TRange<double> TraceTimeRange = RewindDebugger->GetCurrentTraceRange();
293     Объявляет — const double StartTime = TraceTimeRange.GetLowerBoundValue();
294     Объявляет — const double EndTime = TraceTimeRange.GetUpperBoundValue();
296     Вызывает Data->NodeUpdateTimeline.EnumerateEvents(StartTime, EndTime, [this](double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeUpdateData& NodeUpdateData) { if (NodeUpdateData.NodeId == NodeId) { CurveData->Points.Add({ NodeUpdateData.RecordingTime, NodeUpdateData.TotalWeight }); } return TraceServices::EEventEnumerate::Continue; })
306     Записывает в CurvesUpdateRequested значение 0
310 Возвращает false
```

<a id="sym-347033"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal::__anonf8aeaf650302

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 187 · function

```
UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal::__anonf8aeaf650302(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeUpdateData& NodeUpdateData)
```

Лямбда AST · строки 187–197

```
186 Захват лямбды — [this]
188 Если (NodeUpdateData.NodeId == NodeId)
190   Объявляет — static FName PropertyName("TotalWeight");
191   Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Float);
192   Вызывает DetailsObject->Properties.AddProperties({ PropertyDesc })
193   Вызывает DetailsObject->Properties.SetValueFloat(PropertyName, NodeUpdateData.TotalWeight)
194   Возвращает TraceServices::EEventEnumerate::Stop
196 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-347034"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal::__anonf8aeaf650402

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 206 · function

```
UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal::__anonf8aeaf650402(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeValueData& NodeValueData)
```

Лямбда AST · строки 206–283

```
205 Захват лямбды — [GameplayProvider, AnimationProvider, this]
207 Если (NodeValueData.NodeId == NodeId)
209   Объявляет — FName PropertyName = AnimationProvider->GetName(NodeValueData.NameId);
211   Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, static_cast<EPropertyBagPropertyType>(NodeValueData.Type), UObject::StaticClass());
212   Если (NodeValueData.StructType)
214     Записывает в PropertyDesc.ValueTypeObject значение NodeValueData.StructType
217   Вызывает DetailsObject->Properties.AddProperties({ PropertyDesc })
219   Выбор ветви — switch (static_cast<EPropertyBagPropertyType>(NodeValueData.Type))
221     Ветка EPropertyBagPropertyType::Bool
222       Если (ensure(NodeValueData.Value.Num() == sizeof(bool)))
224         Вызывает DetailsObject->Properties.SetValueBool(PropertyName, *reinterpret_cast<const bool*>(NodeValueData.Value.GetData()))
226       Выходит из ближайшего цикла или switch — break;
227     Ветка EPropertyBagPropertyType::Double
228       Если (ensure(NodeValueData.Value.Num() == sizeof(double)))
230         Вызывает DetailsObject->Properties.SetValueDouble(PropertyName, *reinterpret_cast<const double*>(NodeValueData.Value.GetData()))
232       Выходит из ближайшего цикла или switch — break;
233     Ветка EPropertyBagPropertyType::Object
235       Если (ensure(NodeValueData.Value.Num() == sizeof(uint64)))
237         Объявляет — UObject* Asset = nullptr;
238         Объявляет — const uint64 ObjectId = *reinterpret_cast<const uint64*>(NodeValueData.Value.GetData());
239         Объявляет — const FObjectInfo& AssetInfo = GameplayProvider->GetObjectInfo(ObjectId);
240         Объявляет — const FString PackagePathString = FPackageName::ObjectPathToPackageName(FString(AssetInfo.PathName));
242         Объявляет — UPackage* Package = LoadPackage(nullptr, ToCStr(PackagePathString), LOAD_NoRedirects);
243         Если (Package)
245           Вызывает Package->FullyLoad()
247           Объявляет — FString AssetName = FPaths::GetBaseFilename(AssetInfo.PathName);
248           Записывает в Asset значение FindObject<UObject>(Package, *AssetName)
250         Иначе
253           Записывает в Asset значение FindObject<UObject>(nullptr, AssetInfo.PathName)
256         Вызывает DetailsObject->Properties.SetValueObject(PropertyName, Asset)
258       Выходит из ближайшего цикла или switch — break;
260     Ветка EPropertyBagPropertyType::Struct
262       Если (NodeValueData.StructType)
264         Объявляет — TArray<uint8> DeserializedStruct;
265         Вызывает DeserializedStruct.SetNum(NodeValueData.StructType->GetStructureSize())
266         Вызывает NodeValueData.StructType->InitializeStruct(DeserializedStruct.GetData())
267         Объявляет — TArray<uint8> ValueArray(NodeValueData.Value.GetData(), NodeValueData.Value.Num());
268         Объявляет — FMemoryReader StructReader(ValueArray);
269         Объявляет — FObjectAsTraceIdProxyArchiveReader Reader(StructReader, GameplayProvider);
270         Вызывает NodeValueData.StructType->SerializeBin(Reader, DeserializedStruct.GetData())
272         Вызывает DetailsObject->Properties.SetValueStruct(PropertyName,FConstStructView(NodeValueData.StructType, DeserializedStruct.GetData()))
274         Вызывает NodeValueData.StructType->DestroyStruct(DeserializedStruct.GetData())
276       Выходит из ближайшего цикла или switch — break;
278     Ветка default
279       Выходит из ближайшего цикла или switch — break;
280   Операция — ;
282 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-347035"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal::__anonf8aeaf650502

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 297 · function

```
UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal::__anonf8aeaf650502(double InStartTime, double InEndTime, uint32 InDepth, const FAnimNodeUpdateData& NodeUpdateData)
```

Лямбда AST · строки 297–304

```
296 Захват лямбды — [this]
298 Если (NodeUpdateData.NodeId == NodeId)
300   Вызывает CurveData->Points.Add({ NodeUpdateData.RecordingTime, NodeUpdateData.TotalWeight })
303 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-347036"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.cpp, строка 313 · function

```
bool UE::UAF::Editor::FUAFAnimNodeTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 313–316

```
315 Возвращает true
```

<a id="sym-347037"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::FUAFAnimNodeTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 32 · prototype

```
UE::UAF::Editor::FUAFAnimNodeTrack::FUAFAnimNodeTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0348.md#sym-347024)

<a id="sym-347038"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::~FUAFAnimNodeTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 33 · prototype

```
UE::UAF::Editor::FUAFAnimNodeTrack::~FUAFAnimNodeTrack()
```

[Разбор связанной реализации](symbols-0348.md#sym-347025)

<a id="sym-347039"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 38 · prototype

```
bool UE::UAF::Editor::FUAFAnimNodeTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0348.md#sym-347032)

<a id="sym-347040"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetTimelineViewInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 39 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FUAFAnimNodeTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0348.md#sym-347028)

<a id="sym-347041"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetDetailsViewInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 40 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FUAFAnimNodeTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0348.md#sym-347031)

<a id="sym-347042"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetIconInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 42 · function

```
FSlateIcon UE::UAF::Editor::FUAFAnimNodeTrack::GetIconInternal()
```

AST · строки 42–42

```
42 Возвращает Icon
```

<a id="sym-347043"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 43 · function

```
FName UE::UAF::Editor::FUAFAnimNodeTrack::GetNameInternal() const
```

AST · строки 43–43

```
43 Возвращает TrackName
```

<a id="sym-347044"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 44 · prototype

```
FText UE::UAF::Editor::FUAFAnimNodeTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347021)

<a id="sym-347045"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetObjectIdInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 45 · function

```
uint64 UE::UAF::Editor::FUAFAnimNodeTrack::GetObjectIdInternal() const
```

AST · строки 45–45

```
45 Возвращает NodeId
```

<a id="sym-347046"></a>

## UE::UAF::Editor::FUAFAnimNodeTrack::GetCurveData

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 54 · prototype

```
TSharedPtr<SCurveTimelineView::FTimelineCurveData> UE::UAF::Editor::FUAFAnimNodeTrack::GetCurveData() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347026)

<a id="sym-347047"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 62 · prototype

```
FName UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347019)

<a id="sym-347048"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 63 · function

```
FName UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetNameInternal() const
```

AST · строки 63–63

```
63 Возвращает FUAFAnimNodeTrack::TrackName
```

<a id="sym-347049"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 64 · prototype

```
void UE::UAF::Editor::FUAFAnimNodeTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347022)

<a id="sym-347050"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 65 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FUAFAnimNodeTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347023)

<a id="sym-347051"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 66 · prototype

```
bool UE::UAF::Editor::FUAFAnimNodeTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347036)

<a id="sym-347052"></a>

## UE::UAF::Editor::FUAFAnimNodeTrackCreator::IsCreatingPrimaryChildTrackInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 67 · function

```
bool UE::UAF::Editor::FUAFAnimNodeTrackCreator::IsCreatingPrimaryChildTrackInternal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-347053"></a>

## UE::UAF::Editor::FUAFTransitionTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimNodeTrack.h, строка 73 · prototype

```
FName UE::UAF::Editor::FUAFTransitionTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347020)

<a id="sym-347054"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 28 · function

```
FName UE::UAF::Editor::FUAFAnimOpTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 28–31

```
30 Возвращает UUAFComponent::StaticClass()->GetFName()
```

<a id="sym-347055"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 33 · function

```
FText UE::UAF::Editor::FUAFAnimOpTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "UAFAnimOpTrackName", "AnimOps". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает NSLOCTEXT("RewindDebugger", "UAFAnimOpTrackName", "AnimOps")
```

<a id="sym-347056"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 38 · function

```
void UE::UAF::Editor::FUAFAnimOpTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 38–41

```
40 Вызывает Types.Add({ UAFModulesName, LOCTEXT("UAFSystems", "UAF Systems")})
```

<a id="sym-347057"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 43 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FUAFAnimOpTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 43–46

```
45 Возвращает MakeShared<FUAFAnimOpTrack>(InObjectId.GetMainId())
```

<a id="sym-347058"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::FUAFAnimOpTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 49 · function

```
UE::UAF::Editor::FUAFAnimOpTrack::FUAFAnimOpTrack(uint64 InObjectId)
```

AST · строки 49–53

```
49 Инициализирует — : ObjectId(InObjectId)
52 Вызывает Initialize()
```

<a id="sym-347059"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::FUAFAnimOpTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 55 · function

```
UE::UAF::Editor::FUAFAnimOpTrack::FUAFAnimOpTrack(uint64 InObjectId,uint64 InInstanceId)
```

AST · строки 55–60

```
55 Инициализирует — : ObjectId(InObjectId), InstanceId(InInstanceId)
59 Вызывает Initialize()
```

<a id="sym-347060"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::~FUAFAnimOpTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 63 · function

```
UE::UAF::Editor::FUAFAnimOpTrack::~FUAFAnimOpTrack()
```

AST · строки 63–69

```
65 Если (UAnimOpListDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get())
67   Вызывает DetailsObject->ClearFlags(RF_Standalone)
```

<a id="sym-347061"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::Initialize

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 71 · function

```
void UE::UAF::Editor::FUAFAnimOpTrack::Initialize()
```

AST · строки 71–82

```
73 Записывает в ExistenceRange значение MakeShared<SEventTimelineView::FTimelineEventData>()
74 Вызывает ExistenceRange->EventWindows.Add({0,0, GetDisplayNameInternal(), GetDisplayNameInternal(), FLinearColor(0.1f,0.15f,0.11f)})
76 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
77 Объявляет — FDetailsViewArgs DetailsViewArgs;
78 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
79 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
81 Вызывает InitializeDetailsObject()
```

<a id="sym-347062"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 84 · function

```
UAnimOpListDetailsObject * UE::UAF::Editor::FUAFAnimOpTrack::InitializeDetailsObject()
```

AST · строки 84–91

```
86 Объявляет — UAnimOpListDetailsObject* DetailsObject = NewObject<UAnimOpListDetailsObject>();
87 Вызывает DetailsObject->SetFlags(RF_Standalone)
88 Записывает в DetailsObjectWeakPtr значение MakeWeakObjectPtr(DetailsObject)
89 Вызывает DetailsView->SetObject(DetailsObject)
90 Возвращает DetailsObject
```

<a id="sym-347063"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 93 · function

```
bool UE::UAF::Editor::FUAFAnimOpTrack::UpdateInternal()
```

AST · строки 93–189

```
95 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUAFAnimOpTrack::UpdateInternal)
97 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
98 Объявляет — const TRange<double> ViewRange = RewindDebugger->GetCurrentViewRange();
100 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
102 Объявляет — constexpr bool bChanged = false;
104 Если (const FUAFAnimNodeProvider* UAFAnimNodeProvider = AnalysisSession->ReadProvider<FUAFAnimNodeProvider>("UAFAnimNodeProvider"))
106   Объявляет — const double CurrentScrubTime = IRewindDebugger::Instance()->CurrentTraceTime();
108   Объявляет — UAnimOpListDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get();
109   Если (DetailsObject == nullptr)
112     Вызывает Initialize()
115   Если (InstanceId == 0)
117     Объявляет — TraceServices::FProviderReadScopeLock UAFProviderReadScope(*UAFAnimNodeProvider);
118     Вызывает UAFAnimNodeProvider->EnumerateEvaluationGraphs(ObjectId, [this](uint64 GraphId) { InstanceId = GraphId; })
124   Если (InstanceId != 0 && PreviousScrubTime != CurrentScrubTime)
127     Записывает в PreviousScrubTime значение CurrentScrubTime
129     Объявляет — bool bFrameFound;
130     Объявляет — TraceServices::FFrame MarkerFrame;
132     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
133     Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
134     Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentScrubTime, MarkerFrame)
137     Если (bFrameFound)
139       Объявляет — TraceServices::FProviderReadScopeLock UAFProviderReadScope(*UAFAnimNodeProvider);
140       Если (const FAnimOpData* Data = UAFAnimNodeProvider->GetAnimOpData(InstanceId))
142         Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
143         Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
145         Вызывает Data->AnimOpTimeline.EnumerateEvents(MarkerFrame.StartTime, MarkerFrame.EndTime, [DetailsObject, GameplayProvider](double InStartTime, double InEndTime, uint32 InDepth, const TArray<uint8>& VariableData) { FMemoryReader Reader(VariableData); FObjectAsTraceIdProxyArchiveReader Archive(Reader, GameplayProvider); static const FUAFInstancedAnimOpList Defaults; FUAFInstancedAnimOpList::StaticStruct()->SerializeItem(Archive, &DetailsObject->AnimOps, &Defaults); return TraceServices::EEventEnumerate::Stop; })
188 Возвращает bChanged
```

<a id="sym-347064"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::UpdateInternal::__anon705a40de0102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 119 · function

```
UE::UAF::Editor::FUAFAnimOpTrack::UpdateInternal::__anon705a40de0102(uint64 GraphId)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this]
120 Записывает в InstanceId значение GraphId
```

<a id="sym-347065"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::UpdateInternal::__anon705a40de0202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 147 · function

```
UE::UAF::Editor::FUAFAnimOpTrack::UpdateInternal::__anon705a40de0202(double InStartTime, double InEndTime, uint32 InDepth, const TArray<uint8>& VariableData)
```

Лямбда AST · строки 147–155

```
146 Захват лямбды — [DetailsObject, GameplayProvider]
148 Объявляет — FMemoryReader Reader(VariableData);
149 Объявляет — FObjectAsTraceIdProxyArchiveReader Archive(Reader, GameplayProvider);
151 Объявляет — static const FUAFInstancedAnimOpList Defaults;
152 Вызывает FUAFInstancedAnimOpList::StaticStruct()->SerializeItem(Archive, &DetailsObject->AnimOps, &Defaults)
154 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-347066"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 191 · function

```
bool UE::UAF::Editor::FUAFAnimOpTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 191–216

```
195 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
196 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
198   Если (const FUAFAnimNodeProvider* UAFAnimNodeProvider = AnalysisSession->ReadProvider<FUAFAnimNodeProvider>("UAFAnimNodeProvider"))
200     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*UAFAnimNodeProvider);
201     Объявляет — uint64 InstanceId = 0;
202     Вызывает UAFAnimNodeProvider->EnumerateEvaluationGraphs(InObjectId.GetMainId(), [&InstanceId](uint64 GraphId) { InstanceId = GraphId; })
207     Если (const FAnimOpData* Data = UAFAnimNodeProvider->GetAnimOpData(InstanceId))
209       Возвращает Data->AnimOpTimeline.GetEventCount() != 0
215 Возвращает false
```

<a id="sym-347067"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::HasDebugInfoInternal::__anon705a40de0302

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.cpp, строка 203 · function

```
UE::UAF::Editor::FUAFAnimOpTrackCreator::HasDebugInfoInternal::__anon705a40de0302(uint64 GraphId)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [&InstanceId]
204 Записывает в InstanceId значение GraphId
```

<a id="sym-347068"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::FUAFAnimOpTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 30 · prototype

```
UE::UAF::Editor::FUAFAnimOpTrack::FUAFAnimOpTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0348.md#sym-347058)

<a id="sym-347069"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::FUAFAnimOpTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 31 · prototype

```
UE::UAF::Editor::FUAFAnimOpTrack::FUAFAnimOpTrack(uint64 InObjectId,uint64 InstanceId)
```

[Разбор связанной реализации](symbols-0348.md#sym-347059)

<a id="sym-347070"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::~FUAFAnimOpTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 32 · prototype

```
UE::UAF::Editor::FUAFAnimOpTrack::~FUAFAnimOpTrack()
```

[Разбор связанной реализации](symbols-0348.md#sym-347060)

<a id="sym-347071"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::GetExistenceRange

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 34 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::UAF::Editor::FUAFAnimOpTrack::GetExistenceRange() const
```

AST · строки 34–34

```
34 Возвращает ExistenceRange
```

<a id="sym-347072"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 36 · prototype

```
bool UE::UAF::Editor::FUAFAnimOpTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0348.md#sym-347063)

<a id="sym-347073"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::GetDetailsViewInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 37 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FUAFAnimOpTrack::GetDetailsViewInternal()
```

AST · строки 37–37

```
37 Возвращает DetailsView
```

<a id="sym-347074"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::GetIconInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 39 · function

```
FSlateIcon UE::UAF::Editor::FUAFAnimOpTrack::GetIconInternal()
```

AST · строки 39–39

```
39 Возвращает Icon
```

<a id="sym-347075"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::GetNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 40 · function

```
FName UE::UAF::Editor::FUAFAnimOpTrack::GetNameInternal() const
```

AST · строки 40–40

```
40 Возвращает "UAFModule"
```

<a id="sym-347076"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 41 · prototype

```
FText UE::UAF::Editor::FUAFAnimOpTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347055)

<a id="sym-347077"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::GetObjectIdInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 42 · function

```
uint64 UE::UAF::Editor::FUAFAnimOpTrack::GetObjectIdInternal() const
```

AST · строки 42–42

```
42 Возвращает ObjectId
```

<a id="sym-347078"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::Initialize

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 44 · prototype

```
void UE::UAF::Editor::FUAFAnimOpTrack::Initialize()
```

[Разбор связанной реализации](symbols-0348.md#sym-347061)

<a id="sym-347079"></a>

## UE::UAF::Editor::FUAFAnimOpTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 45 · prototype

```
UAnimOpListDetailsObject * UE::UAF::Editor::FUAFAnimOpTrack::InitializeDetailsObject()
```

[Разбор связанной реализации](symbols-0348.md#sym-347062)

<a id="sym-347080"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 60 · prototype

```
FName UE::UAF::Editor::FUAFAnimOpTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347054)

<a id="sym-347081"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::GetNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 61 · function

```
FName UE::UAF::Editor::FUAFAnimOpTrackCreator::GetNameInternal() const
```

AST · строки 61–61

```
61 Возвращает "UAFModule"
```

<a id="sym-347082"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 62 · prototype

```
void UE::UAF::Editor::FUAFAnimOpTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347056)

<a id="sym-347083"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 63 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FUAFAnimOpTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347057)

<a id="sym-347084"></a>

## UE::UAF::Editor::FUAFAnimOpTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFAnimOpTrack.h, строка 64 · prototype

```
bool UE::UAF::Editor::FUAFAnimOpTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347066)

<a id="sym-347085"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 28 · function

```
FName UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 28–31

```
30 Возвращает UUAFComponent::StaticClass()->GetFName()
```

<a id="sym-347086"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 34 · function

```
FText UE::UAF::Editor::FUAFSequenceInfoTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "UAFSequenceInfoTrackName", "SequenceInfo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает NSLOCTEXT("RewindDebugger", "UAFSequenceInfoTrackName", "SequenceInfo")
```

<a id="sym-347087"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 39 · function

```
void UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 39–42

```
41 Вызывает Types.Add({ FUAFSequenceInfoTrack::TrackName, LOCTEXT("UAFSequenceInfo", "SequenceInfo")})
```

<a id="sym-347088"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 44 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FUAFSequenceInfoTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 44–47

```
46 Возвращает MakeShared<FUAFSequenceInfoTrack>(InObjectId.GetMainId())
```

<a id="sym-347089"></a>

## UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 50 · function

```
void UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 50–53

```
52 Пустое тело функции.
```

<a id="sym-347090"></a>

## UE::UAF::Editor::GenerateColorFromName

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 57 · function

```
FLinearColor UE::UAF::Editor::GenerateColorFromName(FName Name)
```

AST · строки 57–63

```
59 Объявляет — constexpr uint8 Saturation = 255;
60 Объявляет — constexpr uint8 Luminosity = 255;
61 Объявляет — const uint8 Hue = static_cast<uint8>(GetTypeHash(Name.ToString())) * 157;
62 Возвращает FLinearColor::MakeFromHSV8(Hue, Saturation, Luminosity)
```

<a id="sym-347091"></a>

## UE::UAF::Editor::ExtractSequenceTraceInfo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 66 · function

```
const FUAFSequenceTraceInfo * UE::UAF::Editor::ExtractSequenceTraceInfo(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 66–75

```
68 Объявляет — void* StructData = nullptr;
69 Объявляет — FPropertyAccess::Result Result = StructPropertyHandle->GetValueData(StructData);
70 Если (Result != FPropertyAccess::Success)
71   Возвращает nullptr
73 Объявляет — const FUAFSequenceTraceInfo* SequenceInfo = static_cast<FUAFSequenceTraceInfo*>(StructData);
74 Возвращает SequenceInfo
```

<a id="sym-347092"></a>

## UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 77 · function

```
void UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 77–205

```
81 Если (FStructProperty* StructProperty = CastField<FStructProperty>(StructPropertyHandle->GetProperty()))
83   Если (StructProperty->Struct == FUAFSequenceTraceInfo::StaticStruct())
85     Объявляет — static const FColor TimelineBackground(0xFF575761);
86     Объявляет — static const FColor TimelineForeground(0xFFF59F00);
87     Объявляет — constexpr float TimelineWidth = 300.f;
88     Объявляет — constexpr float TimelineHeight = 20.f;
90     Объявляет — const FUAFSequenceTraceInfo* SequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
91     Если (SequenceInfo == nullptr)
92       Завершает вызов без значения
94     Объявляет — FString SequenceName = SequenceInfo->AnimSequence.IsValid() ? SequenceInfo->AnimSequence->GetName() : TEXT("NULL");
96     Объявляет — TSharedRef<SCanvas> TimelineCanvas = SNew(SCanvas) // Before playhead block + SCanvas::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Position(FVector2D::ZeroVector) .Size_Lambda( [=]() { const FUAFSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle); if (UpdatedSequenceInfo == nullptr) return FVector2D::ZeroVector; return FVector2D(TimelineWidth * UpdatedSequenceInfo->CalcAnimTimeRatio(), TimelineHeight); } ) [ SNew(SColorBlock) .Color(TimelineForeground) ] // After playhead block + SCanvas::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Position_Lambda([=]() { const FUAFSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle); if (UpdatedSequenceInfo == nullptr) return FVector2D::ZeroVector; return FVector2D(UpdatedSequenceInfo->CalcAnimTimeRatio() * TimelineWidth, 0.f); }) .Size_Lambda([=]() { const FUAFSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle); if (UpdatedSequenceInfo == nullptr) return FVector2D::ZeroVector; return FVector2D(TimelineWidth * (1.0f - UpdatedSequenceInfo->CalcAnimTimeRatio()), TimelineHeight); }) [ SNew(SColorBlock) .Color(TimelineBackground) ] // Time info + SCanvas::Slot() .Position(FVector2D(TimelineWidth, 0.f)) .Size(FVector2D(TimelineWidth, TimelineHeight)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([=]() { const FUAFSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle); if (UpdatedSequenceInfo == nullptr) return FText::FromString("NULL"); return FText::FromString( FString::Printf(TEXT("%.2fs (%.0f%%)"), UpdatedSequenceInfo->CurrentTimeSeconds, UpdatedSequenceInfo->CalcAnimTimeRatio() * 100.0f)); }) .Margin(FMargin(2.0f)) .Justification(ETextJustify::Left) ];
163     Если (SequenceInfo->DurationSeconds > 0.0f)
165       Перебор — for (auto Marker : SequenceInfo->SyncMarkers)
167         Объявляет — constexpr float MarkerHeight = 8.f;
168         Объявляет — constexpr float MarkerWidth = 4.0f;
169         Объявляет — float MarkerTimeRatio = Marker.Time / SequenceInfo->DurationSeconds;
171         Операция — TimelineCanvas->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Position(FVector2D((MarkerTimeRatio * TimelineWidth) - 0.5f * MarkerWidth, (0.5f * (TimelineHeight) + MarkerHeight))) .Size(FVector2D(MarkerWidth, MarkerHeight)) [ SNew(SColorBlock) .Color(GenerateColorFromName(Marker.Name)) .ToolTipText(FText::FromString(Marker.Name.ToString())) ]
185     Объявляет — TSharedPtr<IPropertyHandle> SequenceProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FUAFSequenceTraceInfo, AnimSequence));
188     Операция — StructBuilder.AddCustomRow(LOCTEXT("FUAFSequenceTraceInfoRow", "FUAFSequenceTraceInfo")) .NameContent() [ SequenceProperty->CreatePropertyValueWidget() ] .ValueContent() [ TimelineCanvas ]
200 Вызывает StructPropertyHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateLambda([] { UE_LOGF(LogTemp, Display, "PropertyChange"); }))
```

<a id="sym-347093"></a>

## UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 105 · function

```
UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0102()
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [=]
106 Объявляет — const FUAFSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
107 Если (UpdatedSequenceInfo == nullptr)
108   Возвращает FVector2D::ZeroVector
109 Возвращает FVector2D(TimelineWidth * UpdatedSequenceInfo->CalcAnimTimeRatio(), TimelineHeight)
```

<a id="sym-347094"></a>

## UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 121 · function

```
UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0202()
```

Лямбда AST · строки 121–127

```
120 Захват лямбды — [=]
122 Объявляет — const FUAFSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
123 Если (UpdatedSequenceInfo == nullptr)
124   Возвращает FVector2D::ZeroVector
126 Возвращает FVector2D(UpdatedSequenceInfo->CalcAnimTimeRatio() * TimelineWidth, 0.f)
```

<a id="sym-347095"></a>

## UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0302

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 129 · function

```
UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0302()
```

Лямбда AST · строки 129–135

```
128 Захват лямбды — [=]
130 Объявляет — const FUAFSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
131 Если (UpdatedSequenceInfo == nullptr)
132   Возвращает FVector2D::ZeroVector
134 Возвращает FVector2D(TimelineWidth * (1.0f - UpdatedSequenceInfo->CalcAnimTimeRatio()), TimelineHeight)
```

<a id="sym-347096"></a>

## UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0402

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 150 · function

```
UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0402()
```

Лямбда AST · строки 150–156

```
149 Захват лямбды — [=]
151 Объявляет — const FUAFSequenceTraceInfo* UpdatedSequenceInfo = ExtractSequenceTraceInfo(StructPropertyHandle);
152 Если (UpdatedSequenceInfo == nullptr)
153   Возвращает FText::FromString("NULL")
154 Возвращает FText::FromString( FString::Printf(TEXT("%.2fs (%.0f%%)"), UpdatedSequenceInfo->CurrentTimeSeconds, UpdatedSequenceInfo->CalcAnimTimeRatio() * 100.0f))
```

<a id="sym-347097"></a>

## UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0502

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 202 · function

```
UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren::__anon34e89abf0502
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — []
203 Вызывает UE_LOGF(LogTemp, Display, "PropertyChange")
```

<a id="sym-347098"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::FUAFSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 207 · function

```
UE::UAF::Editor::FUAFSequenceInfoTrack::FUAFSequenceInfoTrack(uint64 InObjectId)
```

AST · строки 207–211

```
208 Инициализирует — : ObjectId(InObjectId)
210 Вызывает Initialize()
```

<a id="sym-347099"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::FUAFSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 213 · function

```
UE::UAF::Editor::FUAFSequenceInfoTrack::FUAFSequenceInfoTrack(uint64 InObjectId,uint64 InInstanceId)
```

AST · строки 213–218

```
214 Инициализирует — : ObjectId(InObjectId) , InstanceId(InInstanceId)
217 Вызывает Initialize()
```

<a id="sym-347100"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::~FUAFSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 221 · function

```
UE::UAF::Editor::FUAFSequenceInfoTrack::~FUAFSequenceInfoTrack()
```

AST · строки 221–227

```
223 Если (UUAFSequenceInfoDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get())
225   Вызывает DetailsObject->ClearFlags(RF_Standalone)
```

<a id="sym-347101"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::Initialize

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 229 · function

```
void UE::UAF::Editor::FUAFSequenceInfoTrack::Initialize()
```

AST · строки 229–240

```
231 Записывает в ExistenceRange значение MakeShared<SEventTimelineView::FTimelineEventData>()
232 Вызывает ExistenceRange->EventWindows.Add({0, 0, GetDisplayNameInternal(), GetDisplayNameInternal(), FLinearColor(0.1f, 0.15f, 0.11f)})
234 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
235 Объявляет — FDetailsViewArgs DetailsViewArgs;
236 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
237 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
239 Вызывает InitializeDetailsObject()
```

<a id="sym-347102"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 242 · function

```
UUAFSequenceInfoDetailsObject * UE::UAF::Editor::FUAFSequenceInfoTrack::InitializeDetailsObject()
```

AST · строки 242–249

```
244 Объявляет — UUAFSequenceInfoDetailsObject* DetailsObject = NewObject<UUAFSequenceInfoDetailsObject>();
245 Вызывает DetailsObject->SetFlags(RF_Standalone)
246 Записывает в DetailsObjectWeakPtr значение MakeWeakObjectPtr(DetailsObject)
247 Вызывает DetailsView->SetObject(DetailsObject)
248 Возвращает DetailsObject
```

<a id="sym-347103"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::RefreshSequenceInfoFromAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 251 · function

```
void UE::UAF::Editor::FUAFSequenceInfoTrack::RefreshSequenceInfoFromAnimOps(TArray<FUAFSequenceTraceInfo> & OutSequenceInfo,const FUAFInstancedAnimOpList & AnimOps)
```

AST · строки 251–277

```
254 Вызывает OutSequenceInfo.Reset()
255 Перебор — for (const FInstancedStruct& Task : AnimOps.AnimOps)
257   Если (Task.GetScriptStruct() == FUAFDecompressAnimSequenceAnimOp::StaticStruct())
259     Объявляет — const FUAFDecompressAnimSequenceAnimOp* SequenceTask = Task.GetPtr<FUAFDecompressAnimSequenceAnimOp>();
260     Объявляет — FUAFSequenceTraceInfo& TraceInfo = OutSequenceInfo.Emplace_GetRef();
261     Записывает в TraceInfo.AnimSequence значение SequenceTask->GetAnimSequence()
262     Записывает в TraceInfo.CurrentTimeSeconds значение SequenceTask->GetCurrentTime()
264     Если (const UAnimSequence* AnimSequence = SequenceTask->GetAnimSequence())
266       Записывает в TraceInfo.DurationSeconds значение AnimSequence->GetPlayLength()
269       Вызывает TraceInfo.SyncMarkers.Reserve(AnimSequence->AuthoredSyncMarkers.Num())
270       Перебор — for (auto Marker : AnimSequence->AuthoredSyncMarkers)
272         Вызывает TraceInfo.SyncMarkers.Emplace(Marker.Time, Marker.MarkerName)
```

<a id="sym-347104"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 279 · function

```
bool UE::UAF::Editor::FUAFSequenceInfoTrack::UpdateInternal()
```

AST · строки 279–351

```
281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUAFSequenceInfoTrack::UpdateInternal)
283 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
284 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
286 Объявляет — constexpr bool bChanged = false;
288 Если (const FUAFAnimNodeProvider* UAFAnimNodeProvider = AnalysisSession->ReadProvider<FUAFAnimNodeProvider>("UAFAnimNodeProvider"))
290   Объявляет — const double CurrentScrubTime = IRewindDebugger::Instance()->CurrentTraceTime();
292   Объявляет — UUAFSequenceInfoDetailsObject* DetailsObject = DetailsObjectWeakPtr.Get();
293   Если (DetailsObject == nullptr)
296     Вызывает Initialize()
297     Записывает в DetailsObject значение DetailsObjectWeakPtr.Get()
300   Если (InstanceId == 0)
302     Объявляет — TraceServices::FProviderReadScopeLock UAFProviderReadScope(*UAFAnimNodeProvider);
303     Вызывает UAFAnimNodeProvider->EnumerateEvaluationGraphs(ObjectId, [this](uint64 GraphId) { InstanceId = GraphId; })
309   Если (InstanceId != 0 && PreviousScrubTime != CurrentScrubTime)
312     Записывает в PreviousScrubTime значение CurrentScrubTime
314     Объявляет — bool bFrameFound;
315     Объявляет — TraceServices::FFrame MarkerFrame;
317     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
318     Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
319     Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentScrubTime, MarkerFrame)
322     Если (bFrameFound)
324       Объявляет — TraceServices::FProviderReadScopeLock UAFProviderReadScope(*UAFAnimNodeProvider);
325       Если (const FAnimOpData* Data = UAFAnimNodeProvider->GetAnimOpData(InstanceId))
327         Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
328         Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
330         Вызывает Data->AnimOpTimeline.EnumerateEvents(MarkerFrame.StartTime, MarkerFrame.EndTime, [DetailsObject, GameplayProvider, this](double InStartTime, double InEndTime, uint32 InDepth, const TArray<uint8>& VariableData) { // Why do this if panel is not selected? FMemoryReader Reader(VariableData); FObjectAsTraceIdProxyArchiveReader Archive(Reader, GameplayProvider); static const FUAFInstancedAnimOpList Defaults; FUAFInstancedAnimOpList Program; FUAFInstancedAnimOpList::StaticStruct()->SerializeItem(Archive, &Program, &Defaults); RefreshSequenceInfoFromAnimOps(DetailsObject->SequenceTraceInfo, Program); DetailsView->ForceRefresh(); // We need to force refresh to get the sync markers to refresh. todo: how to handle without recreating UI? return TraceServices::EEventEnumerate::Stop; })
350 Возвращает bChanged
```

<a id="sym-347105"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::UpdateInternal::__anon34e89abf0602

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 304 · function

```
UE::UAF::Editor::FUAFSequenceInfoTrack::UpdateInternal::__anon34e89abf0602(uint64 GraphId)
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [this]
305 Записывает в InstanceId значение GraphId
```

<a id="sym-347106"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::UpdateInternal::__anon34e89abf0702

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 332 · function

```
UE::UAF::Editor::FUAFSequenceInfoTrack::UpdateInternal::__anon34e89abf0702(double InStartTime, double InEndTime, uint32 InDepth, const TArray<uint8>& VariableData)
```

Лямбда AST · строки 332–344

```
331 Захват лямбды — [DetailsObject, GameplayProvider, this]
334 Объявляет — FMemoryReader Reader(VariableData);
335 Объявляет — FObjectAsTraceIdProxyArchiveReader Archive(Reader, GameplayProvider);
337 Объявляет — static const FUAFInstancedAnimOpList Defaults;
338 Объявляет — FUAFInstancedAnimOpList Program;
339 Вызывает FUAFInstancedAnimOpList::StaticStruct()->SerializeItem(Archive, &Program, &Defaults)
341 Вызывает RefreshSequenceInfoFromAnimOps(DetailsObject->SequenceTraceInfo, Program)
342 Вызывает DetailsView->ForceRefresh()
343 Возвращает TraceServices::EEventEnumerate::Stop
```

<a id="sym-347107"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 353 · function

```
bool UE::UAF::Editor::FUAFSequenceInfoTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 353–376

```
355 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
356 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
358   Если (const FUAFAnimNodeProvider* UAFAnimNodeProvider = IRewindDebugger::Instance()->GetAnalysisSession()->ReadProvider<FUAFAnimNodeProvider>("UAFAnimNodeProvider"))
360     Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*UAFAnimNodeProvider);
361     Объявляет — uint64 InstanceId = 0;
362     Вызывает UAFAnimNodeProvider->EnumerateEvaluationGraphs(InObjectId.GetMainId(), [&InstanceId](uint64 GraphId) { InstanceId = GraphId; })
367     Если (const FAnimOpData* Data = UAFAnimNodeProvider->GetAnimOpData(InstanceId))
369       Возвращает Data->AnimOpTimeline.GetEventCount() != 0
375 Возвращает false
```

<a id="sym-347108"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::HasDebugInfoInternal::__anon34e89abf0802

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.cpp, строка 363 · function

```
UE::UAF::Editor::FUAFSequenceInfoTrackCreator::HasDebugInfoInternal::__anon34e89abf0802(uint64 GraphId)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [&InstanceId]
364 Записывает в InstanceId значение GraphId
```

<a id="sym-347109"></a>

## FUAFSequenceTraceInfo::CalcAnimTimeRatio

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 33 · function

```
float FUAFSequenceTraceInfo::CalcAnimTimeRatio() const
```

AST · строки 33–36

```
35 Возвращает DurationSeconds > 0.0f ? CurrentTimeSeconds / DurationSeconds : 0.0f
```

<a id="sym-347110"></a>

## UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 66 · prototype

```
void UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0348.md#sym-347089)

<a id="sym-347111"></a>

## UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 69 · prototype

```
void UE::UAF::Editor::FUAFSequenceTraceInfoCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0348.md#sym-347092)

<a id="sym-347112"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::FUAFSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 77 · prototype

```
UE::UAF::Editor::FUAFSequenceInfoTrack::FUAFSequenceInfoTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0348.md#sym-347098)

<a id="sym-347113"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::FUAFSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 78 · prototype

```
UE::UAF::Editor::FUAFSequenceInfoTrack::FUAFSequenceInfoTrack(uint64 InObjectId,uint64 InstanceId)
```

[Разбор связанной реализации](symbols-0348.md#sym-347099)

<a id="sym-347114"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::~FUAFSequenceInfoTrack

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 79 · prototype

```
UE::UAF::Editor::FUAFSequenceInfoTrack::~FUAFSequenceInfoTrack()
```

[Разбор связанной реализации](symbols-0348.md#sym-347100)

<a id="sym-347115"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::GetExistenceRange

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 81 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::UAF::Editor::FUAFSequenceInfoTrack::GetExistenceRange() const
```

AST · строки 81–81

```
81 Возвращает ExistenceRange
```

<a id="sym-347116"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::UpdateInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 86 · prototype

```
bool UE::UAF::Editor::FUAFSequenceInfoTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0348.md#sym-347104)

<a id="sym-347117"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::GetDetailsViewInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 87 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FUAFSequenceInfoTrack::GetDetailsViewInternal()
```

AST · строки 87–87

```
87 Возвращает DetailsView
```

<a id="sym-347118"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::GetIconInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 89 · function

```
FSlateIcon UE::UAF::Editor::FUAFSequenceInfoTrack::GetIconInternal()
```

AST · строки 89–89

```
89 Возвращает Icon
```

<a id="sym-347119"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::GetNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 90 · function

```
FName UE::UAF::Editor::FUAFSequenceInfoTrack::GetNameInternal() const
```

AST · строки 90–90

```
90 Возвращает TrackName
```

<a id="sym-347120"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::GetDisplayNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 91 · prototype

```
FText UE::UAF::Editor::FUAFSequenceInfoTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347086)

<a id="sym-347121"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::GetObjectIdInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 92 · function

```
uint64 UE::UAF::Editor::FUAFSequenceInfoTrack::GetObjectIdInternal() const
```

AST · строки 92–92

```
92 Возвращает ObjectId
```

<a id="sym-347122"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::Initialize

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 94 · prototype

```
void UE::UAF::Editor::FUAFSequenceInfoTrack::Initialize()
```

[Разбор связанной реализации](symbols-0348.md#sym-347101)

<a id="sym-347123"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::InitializeDetailsObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 95 · prototype

```
UUAFSequenceInfoDetailsObject * UE::UAF::Editor::FUAFSequenceInfoTrack::InitializeDetailsObject()
```

[Разбор связанной реализации](symbols-0348.md#sym-347102)

<a id="sym-347124"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrack::RefreshSequenceInfoFromAnimOps

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 97 · prototype

```
void UE::UAF::Editor::FUAFSequenceInfoTrack::RefreshSequenceInfoFromAnimOps(TArray<FUAFSequenceTraceInfo> & OutSequenceInfo,const FUAFInstancedAnimOpList & AnimOps)
```

[Разбор связанной реализации](symbols-0348.md#sym-347103)

<a id="sym-347125"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetTargetTypeNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 112 · prototype

```
FName UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347085)

<a id="sym-347126"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetNameInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 113 · function

```
FName UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetNameInternal() const
```

AST · строки 113–113

```
113 Возвращает FUAFSequenceInfoTrack::TrackName
```

<a id="sym-347127"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetTrackTypesInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 114 · prototype

```
void UE::UAF::Editor::FUAFSequenceInfoTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347087)

<a id="sym-347128"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::CreateTrackInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 115 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::UAF::Editor::FUAFSequenceInfoTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347088)

<a id="sym-347129"></a>

## UE::UAF::Editor::FUAFSequenceInfoTrackCreator::HasDebugInfoInternal

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/RewindDebugger/UAFSequenceInfoTrack.h, строка 116 · prototype

```
bool UE::UAF::Editor::FUAFSequenceInfoTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347107)

<a id="sym-347130"></a>

## UE::UAF::AnimNodeEditor::GetBaseNodeAllowedStructs

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.cpp, строка 16 · function

```
const TArray<TSoftObjectPtr<const UScriptStruct>> & UE::UAF::AnimNodeEditor::GetBaseNodeAllowedStructs()
```

Границы Ctags · строки 16–46

```
19 Объявляет — static TArray<TSoftObjectPtr<const UScriptStruct>> CachedAllowedStructs;
21 Если (CachedAllowedStructs.IsEmpty())
23   Цикл — for (TObjectIterator<UScriptStruct> StructIt; StructIt; ++StructIt)
25     Если (*StructIt != FUAFAnimNodeData::StaticStruct() && StructIt->IsChildOf<FUAFAnimNodeData>())
27       Объявляет — uint32 NumChildren = 0;
29       Цикл — for (const FProperty* Property = StructIt->PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext)
31         Если (Property->GetCPPType() == TEXT("FInstancedStruct") && Property->GetMetaData(TEXT("BaseStruct")) == TEXT("/Script/UAFAnimNode.UAFAnimNodeData"))
33           Операция — NumChildren++
37       Если (NumChildren != 1)
39         Вызывает CachedAllowedStructs.Add(*StructIt)
45 Возвращает CachedAllowedStructs
```

<a id="sym-347131"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.cpp, строка 48 · function

```
void UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 48–64

```
50 Записывает в CachedUtils значение StructCustomizationUtils.GetPropertyUtilities()
51 Записывает в DataListHandle значение InStructPropertyHandle
53 Вызывает InStructPropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FUAFAnimNodeDataExDetails::OnNodeDataChanged))
55 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InStructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-347132"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.cpp, строка 66 · function

```
void UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 66–115

```
68 Вызывает check(InStructPropertyHandle->IsValidHandle())
76 Объявляет — TSharedPtr<IPropertyHandle> BakedNodeHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FUAFAnimNodeDataEx, BakedNode));
77 Объявляет — TSharedPtr<IPropertyHandle> BaseNodeHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FUAFAnimNodeDataEx, BaseNode));
78 Объявляет — TSharedPtr<IPropertyHandle> ModifierNodesHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FUAFAnimNodeDataEx, ModifierNodes));
81 Вызывает StructBuilder.AddProperty(BakedNodeHandle.ToSharedRef())
85 Объявляет — IDetailPropertyRow& Row = StructBuilder.AddProperty(BaseNodeHandle.ToSharedRef());
87 Объявляет — TSharedPtr<SWidget> NameWidget;
88 Объявляет — TSharedPtr<SWidget> ValueWidget;
89 Вызывает Row.GetDefaultWidgets(NameWidget, ValueWidget)
91 Операция — Row.CustomWidget(true) .NameContent() .HAlign(HAlign_Fill) [ NameWidget.ToSharedRef() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SInstancedStructPicker, BaseNodeHandle, StructCustomizationUtils.GetPropertyUtilities()) .OnStructPicked_Lambda([this](const UScriptStruct* InStruct) { OnNodeDataChanged(); }) .AllowedStructs(GetBaseNodeAllowedStructs()) ]
111 Объявляет — TSharedRef<FDetailArrayBuilder> ArrayBuilder = MakeShared<FDetailArrayBuilder>(ModifierNodesHandle.ToSharedRef());
112 Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FUAFAnimNodeDataExDetails::GenerateNodeDataWidget))
113 Вызывает StructBuilder.AddCustomBuilder(ArrayBuilder)
```

<a id="sym-347133"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeChildren::__anonf9db47de0102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.cpp, строка 102 · function

```
UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeChildren::__anonf9db47de0102(const UScriptStruct* InStruct)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Вызывает OnNodeDataChanged()
```

<a id="sym-347134"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::GenerateNodeDataWidget

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.cpp, строка 117 · function

```
void UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::GenerateNodeDataWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 117–142

```
119 Вызывает check(CachedUtils)
121 Объявляет — IDetailPropertyRow& Row = ChildrenBuilder.AddProperty(PropertyHandle);
123 Объявляет — TSharedPtr<SWidget> NameWidget;
124 Объявляет — TSharedPtr<SWidget> ValueWidget;
125 Вызывает Row.GetDefaultWidgets(NameWidget, ValueWidget)
127 Операция — Row.CustomWidget(true) .NameContent() .HAlign(HAlign_Fill) [ NameWidget.ToSharedRef() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SInstancedStructPicker, PropertyHandle, CachedUtils) .OnStructPicked_Lambda([this](const UScriptStruct* InStruct) { OnNodeDataChanged(); }) ]
```

<a id="sym-347135"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::GenerateNodeDataWidget::__anonf9db47de0202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.cpp, строка 138 · function

```
UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::GenerateNodeDataWidget::__anonf9db47de0202(const UScriptStruct* InStruct)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [this]
139 Вызывает OnNodeDataChanged()
```

<a id="sym-347136"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::OnNodeDataChanged

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.cpp, строка 144 · function

```
void UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::OnNodeDataChanged()
```

AST · строки 144–160

```
146 Вызывает check(DataListHandle)
148 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("UAFRefreshNodeData", "Refresh Node Data"));
149 Вызывает DataListHandle->NotifyPreChange()
150 Вызывает DataListHandle->EnumerateRawData([](void* RawData, const int32 DataIndex, const int32 NumDatas) { FUAFAnimNodeDataEx* DataList = static_cast<FUAFAnimNodeDataEx*>(RawData); DataList->Refresh(); return true; })
157 Вызывает DataListHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
158 Вызывает DataListHandle->NotifyFinishedChangingProperties()
```

<a id="sym-347137"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::OnNodeDataChanged::__anonf9db47de0302

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.cpp, строка 151 · function

```
UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::OnNodeDataChanged::__anonf9db47de0302(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 151–156

```
150 Захват лямбды — []
152 Объявляет — FUAFAnimNodeDataEx* DataList = static_cast<FUAFAnimNodeDataEx*>(RawData);
153 Вызывает DataList->Refresh()
155 Возвращает true
```

<a id="sym-347138"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::MakeInstance

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShareable(new FUAFAnimNodeDataExDetails())
```

<a id="sym-347139"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeHeader

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.h, строка 19 · prototype

```
void UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0348.md#sym-347131)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-347140"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeChildren

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.h, строка 20 · prototype

```
void UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0348.md#sym-347132)

<a id="sym-347141"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::GenerateNodeDataWidget

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.h, строка 23 · prototype

```
void UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::GenerateNodeDataWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0348.md#sym-347134)

<a id="sym-347142"></a>

## UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::OnNodeDataChanged

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAF/AnimNodeCore/UAFAnimNodeDataExDetails.h, строка 24 · prototype

```
void UE::UAF::AnimNodeEditor::FUAFAnimNodeDataExDetails::OnNodeDataChanged()
```

[Разбор связанной реализации](symbols-0348.md#sym-347136)

<a id="sym-347143"></a>

## UE::UAF::FUAFAnimNodeDataFactory::FindAssetInitializer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeDataFactory.cpp, строка 13 · function

```
const FUAFAnimNodeDataFactory::FInitializerInfo * UE::UAF::FUAFAnimNodeDataFactory::FindAssetInitializer(const UClass * Class)
```

AST · строки 13–25

```
15 Вызывает check(Class != nullptr)
16 Объявляет — FInitializerInfo* InitializerInfo;
17 Объявляет — const UClass* SearchClass = Class;
18 Тело цикла — do
20   Записывает в InitializerInfo значение AssetInitializers.Find(SearchClass->GetClassPathName())
21   Записывает в SearchClass значение SearchClass->GetSuperClass()
18 Условие продолжения — (InitializerInfo == nullptr && SearchClass != nullptr)
24 Возвращает InitializerInfo
```

<a id="sym-347144"></a>

## UE::UAF::FUAFAnimNodeDataFactory::RegisterAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeDataFactory.cpp, строка 27 · function

```
FTopLevelAssetPath UE::UAF::FUAFAnimNodeDataFactory::RegisterAsset(TSubScriptStructOf<FUAFAnimNodeData> AnimNodeDataType,UClass * ObjectClass,FAssetInitializer && Initializer)
```

AST · строки 27–37

```
29 Объявляет — const FTopLevelAssetPath ClassPathName = ObjectClass->GetClassPathName();
32 Вызывает checkf(AssetInitializers.Contains(ClassPathName) == false, TEXT("Attempting to register type %s in UAF::FUAFAnimNodeDataFactory twice"), *ObjectClass->GetFullName())
34 Вызывает AssetInitializers.Add(ClassPathName, FInitializerInfo(AnimNodeDataType, Initializer))
35 Вызывает AllSupportedObjectClassPaths.Add(ClassPathName)
36 Возвращает ClassPathName
```

<a id="sym-347145"></a>

## UE::UAF::FUAFAnimNodeDataFactory::CreateUAFAnimNodeDataFromObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeDataFactory.cpp, строка 39 · function

```
TInstancedStruct<FUAFAnimNodeData> UE::UAF::FUAFAnimNodeDataFactory::CreateUAFAnimNodeDataFromObject(UObject * Object)
```

AST · строки 39–50

```
41 Вызывает check(Object != nullptr)
43 Объявляет — const FInitializerInfo* InitializerInfo = FindAssetInitializer(Object->GetClass());
44 Если (ensureMsgf(InitializerInfo != nullptr, TEXT("Unsupported object type (%s) passed to UAF::FAnimNodeFactory"), *Object->GetClass()->GetFullName()))
46   Возвращает InitializerInfo->Initializer(Object)
49 Возвращает TInstancedStruct<FUAFAnimNodeData>()
```

<a id="sym-347146"></a>

## UE::UAF::FUAFAnimNodeDataFactory::UnregisterAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeDataFactory.cpp, строка 52 · function

```
void UE::UAF::FUAFAnimNodeDataFactory::UnregisterAsset(const FTopLevelAssetPath & InObjectClassPath)
```

AST · строки 52–60

```
54 Вызывает check(InObjectClassPath.IsValid())
56 Объявляет — int Removed = AssetInitializers.Remove(InObjectClassPath);
57 Вызывает ensure(Removed > 0)
58 Записывает в Removed значение AllSupportedObjectClassPaths.Remove(InObjectClassPath)
59 Вызывает ensure(Removed > 0)
```

<a id="sym-347147"></a>

## UE::UAF::FUAFAnimNodeDataFactory::IsAssetRegistered

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeDataFactory.cpp, строка 62 · function

```
bool UE::UAF::FUAFAnimNodeDataFactory::IsAssetRegistered(const UClass * AssetClass)
```

AST · строки 62–65

```
64 Возвращает FindAssetInitializer(AssetClass) != nullptr
```

<a id="sym-347148"></a>

## UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeDataFactory.cpp, строка 67 · function

```
TArray<UClass * > UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses()
```

AST · строки 67–79

```
69 Объявляет — TArray<UClass*> AllSupportedObjectClasses;
70 Вызывает AllSupportedObjectClasses.Reserve(AllSupportedObjectClassPaths.Num())
71 Перебор — for (const FTopLevelAssetPath& ClassName : AllSupportedObjectClassPaths)
73   Если (UClass* Class = FindObject<UClass>(nullptr, ClassName.ToString()))
75     Вызывает AllSupportedObjectClasses.Add(Class)
78 Возвращает AllSupportedObjectClasses
```

<a id="sym-347149"></a>

## UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeDataFactory.cpp, строка 81 · function

```
TArray<UClass * > UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses(TSubScriptStructOf<FUAFAnimNodeData> BaseAssetType)
```

AST · строки 81–98

```
83 Объявляет — TArray<UClass*> CompatibleClasses;
84 Вызывает CompatibleClasses.Reserve(AllSupportedObjectClassPaths.Num())
86 Перебор — for (auto Info : AssetInitializers)
88   Если (Info.Value.AnimNodeDataType->IsChildOf(BaseAssetType.Get()))
90     Если (UClass* Class = FindObject<UClass>(nullptr, Info.Key.ToString()))
92       Вызывает CompatibleClasses.Add(Class)
97 Возвращает CompatibleClasses
```

<a id="sym-347150"></a>

## UE::UAF::AnimNodeEditor::FModule::StartupModule

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeEditorModule.cpp, строка 34 · function

```
void UE::UAF::AnimNodeEditor::FModule::StartupModule()
```

AST · строки 34–59

```
36 Записывает в AnimSequenceClassPath значение FUAFAnimNodeDataFactory::RegisterAsset<FUAFSequencePlayerData, UAnimSequence>( [](UAnimSequence* AnimSequence) { FUAFSequencePlayerData SequencePlayer; SequencePlayer.Sequence = AnimSequence; return SequencePlayer; })
44 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
46 Вызывает PropertiesToUnregisterOnShutdown.Add(FUAFSequenceTraceInfo::StaticStruct()->GetFName())
47 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( PropertiesToUnregisterOnShutdown.Last(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<UE::UAF::Editor::FUAFSequenceTraceInfoCustomization>(); }))
51 Вызывает PropertiesToUnregisterOnShutdown.Add(FUAFAnimNodeDataEx::StaticStruct()->GetFName())
52 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(PropertiesToUnregisterOnShutdown.Last(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FUAFAnimNodeDataExDetails::MakeInstance))
54 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &GUAFAnimNodeTraceModule)
55 Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GUAFModulesTrackCreator)
56 Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GUAFSequenceInfoTrackCreator)
57 Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GUAFAnimNodeTrackCreator)
58 Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GUAFTransitionTrackCreator)
```

<a id="sym-347151"></a>

## UE::UAF::AnimNodeEditor::FModule::StartupModule::__anona093dd200202

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeEditorModule.cpp, строка 38 · function

```
UE::UAF::AnimNodeEditor::FModule::StartupModule::__anona093dd200202(UAnimSequence* AnimSequence)
```

Лямбда AST · строки 38–42

```
37 Захват лямбды — []
39 Объявляет — FUAFSequencePlayerData SequencePlayer;
40 Записывает в SequencePlayer.Sequence значение AnimSequence
41 Возвращает SequencePlayer
```

<a id="sym-347152"></a>

## UE::UAF::AnimNodeEditor::FModule::StartupModule::__anona093dd200302

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeEditorModule.cpp, строка 49 · function

```
UE::UAF::AnimNodeEditor::FModule::StartupModule::__anona093dd200302
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Возвращает MakeShared<UE::UAF::Editor::FUAFSequenceTraceInfoCustomization>()
```

<a id="sym-347153"></a>

## UE::UAF::AnimNodeEditor::FModule::ShutdownModule

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeEditorModule.cpp, строка 61 · function

```
void UE::UAF::AnimNodeEditor::FModule::ShutdownModule()
```

AST · строки 61–78

```
63 Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GUAFSequenceInfoTrackCreator)
64 Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GUAFModulesTrackCreator)
65 Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GUAFAnimNodeTrackCreator)
66 Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GUAFTransitionTrackCreator)
67 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &GUAFAnimNodeTraceModule)
69 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
71   Перебор — for (const FName& PropertyName : PropertiesToUnregisterOnShutdown)
73     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(PropertyName)
77 Вызывает FUAFAnimNodeDataFactory::UnregisterAsset(AnimSequenceClassPath)
```

<a id="sym-347154"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeEditorModule.cpp, строка 82 · prototype

```
IMPLEMENT_MODULE(UE::UAF::AnimNodeEditor::FModule,UAFAnimNodeEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-347155"></a>

## UE::UAF::AnimNodeEditor::FModule::StartupModule

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeEditorModule.h, строка 15 · prototype

```
void UE::UAF::AnimNodeEditor::FModule::StartupModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347150)

<a id="sym-347156"></a>

## UE::UAF::AnimNodeEditor::FModule::ShutdownModule

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Private/UAFAnimNodeEditorModule.h, строка 16 · prototype

```
void UE::UAF::AnimNodeEditor::FModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347153)

<a id="sym-347157"></a>

## UE::UAF::FUAFAnimNodeDataFactory::CreateUAFAnimNodeDataFromObject

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 28 · prototype

```
TInstancedStruct<FUAFAnimNodeData> UE::UAF::FUAFAnimNodeDataFactory::CreateUAFAnimNodeDataFromObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0348.md#sym-347145)

Комментарий исходника

```
Create a UAFAnimNodeData object from the supplied Object
```

<a id="sym-347158"></a>

## UE::UAF::FUAFAnimNodeDataFactory::RegisterAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 38 · function

```
FTopLevelAssetPath UE::UAF::FUAFAnimNodeDataFactory::RegisterAsset(TAnimNodeDataInitializer<TAnimNodeDataType,TObjectType> && Initializer)
```

AST · строки 38–45

```
40 Операция — static_assert(std::is_base_of_v<FUAFAnimNodeData, TAnimNodeDataType>);
41 Возвращает RegisterAsset(TAnimNodeDataType::StaticStruct(), TObjectType::StaticClass(), [Initializer](UObject* ObjectIn)->TInstancedStruct<FUAFAnimNodeData> { return TInstancedStruct<TAnimNodeDataType>::Make(Initializer(Cast<TObjectType>(ObjectIn))); })
```

<a id="sym-347159"></a>

## UE::UAF::FUAFAnimNodeDataFactory::RegisterAsset::__anone7201dee0102

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 42 · function

```
TInstancedStruct<FUAFAnimNodeData> UE::UAF::FUAFAnimNodeDataFactory::RegisterAsset::__anone7201dee0102(UObject* ObjectIn)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [Initializer]
43 Возвращает TInstancedStruct<TAnimNodeDataType>::Make(Initializer(Cast<TObjectType>(ObjectIn)))
```

<a id="sym-347160"></a>

## UE::UAF::FUAFAnimNodeDataFactory::UnregisterAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 48 · prototype

```
void UE::UAF::FUAFAnimNodeDataFactory::UnregisterAsset(const FTopLevelAssetPath & InObjectClassPath)
```

[Разбор связанной реализации](symbols-0348.md#sym-347146)

Комментарий исходника

```
Unregister an UAF asset with the factory
```

<a id="sym-347161"></a>

## UE::UAF::FUAFAnimNodeDataFactory::IsAssetRegistered

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 51 · prototype

```
bool UE::UAF::FUAFAnimNodeDataFactory::IsAssetRegistered(const UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0348.md#sym-347147)

Комментарий исходника

```
Checks if an asset type is registered with the factory
```

<a id="sym-347162"></a>

## UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 54 · prototype

```
TArray<UClass * > UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses()
```

[Разбор связанной реализации](symbols-0348.md#sym-347148)

Комментарий исходника

```
Get all registered UClass types
```

<a id="sym-347163"></a>

## UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 57 · prototype

```
TArray<UClass * > UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses(TSubScriptStructOf<FUAFAnimNodeData> BaseAssetType)
```

[Разбор связанной реализации](symbols-0348.md#sym-347149)

Комментарий исходника

```
Get registered UClass types that correspond to a specific baseclass of FUAFAnimNodeData
```

<a id="sym-347164"></a>

## UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 60 · function

```
TArray<UClass * > UE::UAF::FUAFAnimNodeDataFactory::GetRegisteredObjectClasses()
```

AST · строки 60–64

```
62 Операция — static_assert(std::is_base_of_v<FUAFAnimNodeData, TAnimNodeDataType>);
63 Возвращает GetRegisteredObjectClasses(TAnimNodeDataType::StaticStruct())
```

<a id="sym-347165"></a>

## UE::UAF::FUAFAnimNodeDataFactory::FInitializerInfo::FInitializerInfo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 72 · function

```
UE::UAF::FUAFAnimNodeDataFactory::FInitializerInfo::FInitializerInfo(TSubScriptStructOf<FUAFAnimNodeData> Type,FAssetInitializer Initializer)
```

AST · строки 72–73

```
73 Инициализирует — : AnimNodeDataType(Type), Initializer(Initializer)
73 Пустое тело функции.
```

<a id="sym-347166"></a>

## UE::UAF::FUAFAnimNodeDataFactory::FInitializerInfo::FInitializerInfo

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 75 · prototype

```
UE::UAF::FUAFAnimNodeDataFactory::FInitializerInfo::FInitializerInfo()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347167"></a>

## UE::UAF::FUAFAnimNodeDataFactory::RegisterAsset

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 83 · prototype

```
FTopLevelAssetPath UE::UAF::FUAFAnimNodeDataFactory::RegisterAsset(TSubScriptStructOf<FUAFAnimNodeData> AnimNodeDataType,UClass * ObjectClass,FAssetInitializer && Initializer)
```

[Разбор связанной реализации](symbols-0348.md#sym-347144)

Комментарий исходника

```
Register how to create a FUAFAnimNodeData from a ObjectClass
```

<a id="sym-347168"></a>

## UE::UAF::FUAFAnimNodeDataFactory::FindAssetInitializer

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeEditor/Public/UAFAnimNodeDataFactory.h, строка 84 · prototype

```
const FInitializerInfo * UE::UAF::FUAFAnimNodeDataFactory::FindAssetInitializer(const UClass * Class)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 64](symbols-0348.md#sym-347147)

<a id="sym-347169"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/UAF/UAFAnimNode/Source/UAFAnimNodeUncookedOnly/Private/UAFAnimNodeUncookedOnlyModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,UAFAnimNodeUncookedOnly)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-347170"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::FUAFChooserPlayerNode

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 36 · prototype

```
UE::UAF::Chooser::FUAFChooserPlayerNode::FUAFChooserPlayerNode(FUAFAnimGraphUpdateContext & Context,const UUAFAnimChooserTable * Chooser,EChooserEvaluationFrequency EvaluationFrequency=EChooserEvaluationFrequency::OnBecomeRelevant,const TInstancedStruct<FUAFTransitionNodeData> * TransitionData=nullptr)
```

[Разбор связанной реализации](symbols-0348.md#sym-347216)

<a id="sym-347171"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::FUAFChooserPlayerNode

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 37 · prototype

```
UE::UAF::Chooser::FUAFChooserPlayerNode::FUAFChooserPlayerNode(FUAFAnimGraphUpdateContext & Context,const FUAFChooserPlayerNodeData * InData)
```

[Разбор связанной реализации](symbols-0348.md#sym-347217)

<a id="sym-347172"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::PreUpdate

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 39 · prototype

```
void UE::UAF::Chooser::FUAFChooserPlayerNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

[Разбор связанной реализации](symbols-0348.md#sym-347220)

<a id="sym-347173"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::GetInterface

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 40 · prototype

```
void * UE::UAF::Chooser::FUAFChooserPlayerNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

[Разбор связанной реализации](symbols-0348.md#sym-347221)

<a id="sym-347174"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::AddReferencedObjects

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 41 · prototype

```
void UE::UAF::Chooser::FUAFChooserPlayerNode::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0348.md#sym-347222)

<a id="sym-347175"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::CreateInstance

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 45 · prototype

```
FUAFAnimNodePtr UE::UAF::Chooser::FUAFChooserPlayerNode::CreateInstance(FUAFAnimGraphUpdateContext & Context,TObjectPtr<const UUAFAnimChooserTable> Chooser,EChooserEvaluationFrequency EvaluationFrequency=EChooserEvaluationFrequency::OnInitialUpdate,const TInstancedStruct<FUAFTransitionNodeData> * Transition=nullptr)
```

[Разбор связанной реализации](symbols-0348.md#sym-347225)

Комментарий исходника

```
helper function for creating an instance from a Chooser.
if EvaluationFrequency is not set to OnLoop or OnUpdate, this functuin will evaluate the chooser immediately, and create an instance for the selected result
```

<a id="sym-347176"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::GetDebugName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 51 · prototype

```
FString UE::UAF::Chooser::FUAFChooserPlayerNode::GetDebugName() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347223)

<a id="sym-347177"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::GetDebugStruct

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 52 · prototype

```
UStruct * UE::UAF::Chooser::FUAFChooserPlayerNode::GetDebugStruct() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347224)

<a id="sym-347178"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::ChooseNewAnimation

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 56 · prototype

```
void UE::UAF::Chooser::FUAFChooserPlayerNode::ChooseNewAnimation(FUAFAnimGraphUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0348.md#sym-347218)

<a id="sym-347179"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNodeData::GetAsset

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 93 · function

```
UObject * UE::UAF::Chooser::FUAFChooserPlayerNodeData::GetAsset() const
```

AST · строки 93–93

```
93 Возвращает Chooser
```

<a id="sym-347180"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNodeData::CreateInstance

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 95 · prototype

```
FUAFAnimNodePtr UE::UAF::Chooser::FUAFChooserPlayerNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347227)

<a id="sym-347181"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNodeData::GetInterface

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 96 · prototype

```
void * UE::UAF::Chooser::FUAFChooserPlayerNodeData::GetInterface(FUAFAnimNodeDataInterfaceId InterfaceId)
```

[Разбор связанной реализации](symbols-0348.md#sym-347228)

<a id="sym-347182"></a>

## UE::UAF::Chooser::FAnimNodeResult::ChooseObject

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 108 · prototype

```
UObject * UE::UAF::Chooser::FAnimNodeResult::ChooseObject(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347229)

Комментарий исходника

```
FObjectChooserBase interface
```

<a id="sym-347183"></a>

## UE::UAF::Chooser::FAnimNodeResult::IterateObjects

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 109 · prototype

```
EIteratorStatus UE::UAF::Chooser::FAnimNodeResult::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347230)

<a id="sym-347184"></a>

## UE::UAF::Chooser::FAnimNodeResult::GetReferencedObject

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/AnimNode/UAFChooserPlayerNode.h, строка 112 · function

```
UObject * UE::UAF::Chooser::FAnimNodeResult::GetReferencedObject() const
```

AST · строки 112–122

```
114 Если (NodeData.IsValid())
116   Если (const IUAFAnimNodeDataHasAsset* HasAsset = NodeData.Get()->GetInterface<IUAFAnimNodeDataHasAsset>())
118     Возвращает HasAsset->GetAsset()
121 Возвращает nullptr
```

<a id="sym-347185"></a>

## FBoolAnimProperty::GetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 27 · prototype

```
bool FBoolAnimProperty::GetValue(FChooserEvaluationContext & Context,bool & OutResult) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347234)

<a id="sym-347186"></a>

## FBoolAnimProperty::SetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 28 · prototype

```
bool FBoolAnimProperty::SetValue(FChooserEvaluationContext & Context,bool InValue) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347235)

<a id="sym-347187"></a>

## FBoolAnimProperty::GetDisplayName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 29 · prototype

```
void FBoolAnimProperty::GetDisplayName(FText & OutName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347236)

<a id="sym-347188"></a>

## FBoolAnimProperty::Serialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 32 · prototype

```
bool FBoolAnimProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347237)

<a id="sym-347189"></a>

## FBoolAnimProperty::PostSerialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 33 · prototype

```
void FBoolAnimProperty::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347238)

<a id="sym-347190"></a>

## FFloatAnimProperty::GetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 63 · prototype

```
bool FFloatAnimProperty::GetValue(FChooserEvaluationContext & Context,double & OutResult) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347239)

<a id="sym-347191"></a>

## FFloatAnimProperty::SetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 64 · prototype

```
bool FFloatAnimProperty::SetValue(FChooserEvaluationContext & Context,double InValue) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347240)

<a id="sym-347192"></a>

## FFloatAnimProperty::GetDisplayName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 65 · prototype

```
void FFloatAnimProperty::GetDisplayName(FText & OutName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347241)

<a id="sym-347193"></a>

## FFloatAnimProperty::Serialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 68 · prototype

```
bool FFloatAnimProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347242)

<a id="sym-347194"></a>

## FFloatAnimProperty::PostSerialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 69 · prototype

```
void FFloatAnimProperty::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347243)

<a id="sym-347195"></a>

## FEnumAnimProperty::GetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 100 · prototype

```
bool FEnumAnimProperty::GetValue(FChooserEvaluationContext & Context,uint8 & OutResult) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347244)

<a id="sym-347196"></a>

## FEnumAnimProperty::SetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 101 · prototype

```
bool FEnumAnimProperty::SetValue(FChooserEvaluationContext & Context,uint8 InValue) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347245)

<a id="sym-347197"></a>

## FEnumAnimProperty::GetDisplayName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 103 · prototype

```
void FEnumAnimProperty::GetDisplayName(FText & OutName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347246)

<a id="sym-347198"></a>

## FEnumAnimProperty::Serialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 106 · prototype

```
bool FEnumAnimProperty::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347247)

<a id="sym-347199"></a>

## FEnumAnimProperty::PostSerialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 107 · prototype

```
void FEnumAnimProperty::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347248)

<a id="sym-347200"></a>

## FEnumAnimProperty::GetEnum

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 111 · function

```
const UEnum * FEnumAnimProperty::GetEnum() const
```

AST · строки 111–131

```
113 Если (const UUAFSharedVariables* SharedVariables = Cast<UUAFSharedVariables>(Variable.GetObject()))
115   Если (const UPropertyBag* PropertyBag = SharedVariables->GetVariableDefaults().GetPropertyBagStruct())
117     Если (const FProperty* Property = PropertyBag->FindPropertyByName(Variable.GetName()))
119       Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
121         Возвращает EnumProperty->GetEnum()
123       Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
125         Возвращает ByteProperty->Enum
130 Возвращает nullptr
```

<a id="sym-347201"></a>

## FNameAnimProperty::GetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 156 · prototype

```
bool FNameAnimProperty::GetValue(FChooserEvaluationContext & Context,FName & OutResult) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347249)

<a id="sym-347202"></a>

## FNameAnimProperty::SetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 157 · prototype

```
bool FNameAnimProperty::SetValue(FChooserEvaluationContext & Context,const FName & InValue) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347250)

<a id="sym-347203"></a>

## FNameAnimProperty::GetDisplayName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ChooserParameters.h, строка 158 · prototype

```
void FNameAnimProperty::GetDisplayName(FText & OutName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347251)

<a id="sym-347204"></a>

## FUAFGraphChooser::FUAFGraphChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 19 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FUAFGraphChooser::FUAFGraphChooser()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347205"></a>

## FUAFGraphChooser::~FUAFGraphChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 20 · prototype

```
FUAFGraphChooser::~FUAFGraphChooser()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347206"></a>

## FUAFGraphChooser::FUAFGraphChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 21 · prototype

```
FUAFGraphChooser::FUAFGraphChooser(const FUAFGraphChooser &)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347207"></a>

## FUAFGraphChooser::FUAFGraphChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 22 · prototype

```
FUAFGraphChooser::FUAFGraphChooser(FUAFGraphChooser &&)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347208"></a>

## FUAFGraphChooser::operator =

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 23 · prototype

```
FUAFGraphChooser & FUAFGraphChooser::operator =(const FUAFGraphChooser &)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-347209"></a>

## FUAFGraphChooser::operator =

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 24 · prototype

```
FUAFGraphChooser & FUAFGraphChooser::operator =(FUAFGraphChooser &&)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-347210"></a>

## FUAFGraphChooser::Serialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 28 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FUAFGraphChooser::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347274)

<a id="sym-347211"></a>

## FUAFGraphChooser::PostSerialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 29 · prototype

```
void FUAFGraphChooser::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347275)

<a id="sym-347212"></a>

## FUAFGraphChooser::ChooseObject

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 33 · prototype

```
UObject * FUAFGraphChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347276)

Комментарий исходника

```
FObjectChooserBase interface
```

<a id="sym-347213"></a>

## FUAFGraphChooser::IterateObjects

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 34 · prototype

```
EIteratorStatus FUAFGraphChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347277)

<a id="sym-347214"></a>

## FUAFGraphChooser::GetReferencedObject

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 37 · prototype

```
UObject * FUAFGraphChooser::GetReferencedObject() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347279)

<a id="sym-347215"></a>

## FUAFGraphChooser::GetObjectFromAssetData

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Internal/ObjectChooser_UAFGraph.h, строка 40 · prototype

```
UObject * FUAFGraphChooser::GetObjectFromAssetData() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347278)

<a id="sym-347216"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::FUAFChooserPlayerNode

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 17 · function

```
UE::UAF::Chooser::FUAFChooserPlayerNode::FUAFChooserPlayerNode(FUAFAnimGraphUpdateContext & Context,const UUAFAnimChooserTable * InChooser,EChooserEvaluationFrequency InEvaluationFrequency,const TInstancedStruct<FUAFTransitionNodeData> * TransitionData)
```

AST · строки 17–32

```
18 Инициализирует — : FUAFAnimNode(Context), BlendStack(Context)
20 Вызывает InitializeAs<FUAFChooserPlayerNode>(Context)
22 Записывает в EvaluationFrequency значение InEvaluationFrequency
23 Записывает в Chooser значение InChooser
26 Если (TransitionData)
28   Записывает в Transition значение *TransitionData
31 Вызывает AddChild(BlendStack.Get())
```

<a id="sym-347217"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::FUAFChooserPlayerNode

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 34 · function

```
UE::UAF::Chooser::FUAFChooserPlayerNode::FUAFChooserPlayerNode(FUAFAnimGraphUpdateContext & Context,const FUAFChooserPlayerNodeData * InData)
```

AST · строки 34–44

```
35 Инициализирует — : FUAFAnimNode(Context), BlendStack(Context)
37 Вызывает InitializeAs<FUAFChooserPlayerNode>(Context)
39 Записывает в EvaluationFrequency значение InData->EvaluationFrequency
40 Записывает в Chooser значение InData->Chooser
41 Записывает в Transition значение InData->Transition
43 Вызывает AddChild(BlendStack.Get())
```

<a id="sym-347218"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::ChooseNewAnimation

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 46 · function

```
void UE::UAF::Chooser::FUAFChooserPlayerNode::ChooseNewAnimation(FUAFAnimGraphUpdateContext & Context)
```

AST · строки 46–129

```
48 Объявляет — FChooserEvaluationContext ChooserContext;
49 Вызывает ChooserContext.AddStructViewParam(FStructView::Make(*Context.GetVariablesOwner()))
51 Объявляет — FUAFChooserPlayerNodeSettings Settings;
52 Вызывает ChooserContext.AddStructViewParam(FStructView::Make(Settings))
55 Вызывает ChooserContext.AddObjectParam(const_cast<UObject*>(Context.GetHostObject()))
57 Если (CurrentSelectionObject)
59   Записывает в Settings.PlayingAsset значение CurrentSelectionObject
61 Иначе
61   Если (CurrentSelectionNodeData)
63     Если (const IUAFAnimNodeDataHasAsset* HasAsset = CurrentSelectionNodeData->GetInterface<IUAFAnimNodeDataHasAsset>())
65       Записывает в Settings.PlayingAsset значение HasAsset->GetAsset()
69 Если (const IUAFAnimNodeTimeline* Timeline = BlendStack->FUAFAnimNode::GetInterface<IUAFAnimNodeTimeline>())
72   Записывает в Settings.PlayingAssetAccumulatedTime значение Timeline->GetCurrentTime()
75 Объявляет — UObject* Result = nullptr;
76 Вызывает UChooserTable::EvaluateChooser(ChooserContext, Chooser, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([&Result](UObject* InResult) { if (InResult) { Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; } return FObjectChooserBase::EIteratorStatus::Failed; }))
87 Если (Settings.AnimNodeData || Settings.AssetData.IsValid() || Result)
90   Если (Settings.bForceBlendTo || Result != CurrentSelectionObject || Settings.AnimNodeData != CurrentSelectionNodeData || Settings.AssetData.GetPtr() != CurrentSelectionAssetData || CurrentMirror != Settings.bMirror || (!FMath::IsNearlyEqual(CurrentStartTime, Settings.StartTime, Settings.MinDeltaTimeToForceBlendTo) && Settings.PlaybackRate == 0.0f) || CurrentCurveOverridesHash != Settings.CurveOverrides.Hash)
95     Объявляет — FUAFAnimNodePtr TargetChild;
96     Если (Settings.AnimNodeData)
98       Записывает в TargetChild значение Settings.AnimNodeData->CreateInstance(Context)
100     Иначе
100       Если (Settings.AssetData.IsValid())
102         Записывает в TargetChild значение FUAFGraphFactoryAssetAnimNodeFactory::CreateUAFAnimNodeFromObject(Settings.AssetData, Context)
104       Иначе
106         Записывает в TargetChild значение FUAFAnimNodeFactory::CreateUAFAnimNodeFromObject(Result, Context)
109     Если (ensure(TargetChild))
111       Если (IUAFAnimNodeTimeline* Timeline = TargetChild->GetInterface<IUAFAnimNodeTimeline>())
114         Вызывает Timeline->SetCurrentTime(Settings.StartTime)
117       Вызывает BlendStack->TransitionTo(Context, TargetChild, Transition.GetPtr())
119       Записывает в CurrentSelectionObject значение Result
120       Записывает в CurrentSelectionNodeData значение Settings.AnimNodeData
121       Записывает в CurrentSelectionAssetData значение Settings.AssetData.GetPtr()
122       Записывает в CurrentStartTime значение Settings.StartTime
123       Записывает в CurrentMirror значение Settings.bMirror
124       Записывает в CurrentStartTime значение Settings.StartTime
125       Записывает в CurrentCurveOverridesHash значение Settings.CurveOverrides.Hash
```

<a id="sym-347219"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::ChooseNewAnimation::__anon95f2ee310102

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 77 · function

```
UE::UAF::Chooser::FUAFChooserPlayerNode::ChooseNewAnimation::__anon95f2ee310102(UObject* InResult)
```

Лямбда AST · строки 77–84

```
76 Захват лямбды — [&Result]
78 Если (InResult)
80   Записывает в Result значение InResult
81   Возвращает FObjectChooserBase::EIteratorStatus::Stop
83 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-347220"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::PreUpdate

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 131 · function

```
void UE::UAF::Chooser::FUAFChooserPlayerNode::PreUpdate(FUAFAnimGraphUpdateContext & GraphContext)
```

AST · строки 131–155

```
133 Вызывает SCOPED_NAMED_EVENT(AnimNode_ChooserPlayer_Update, FColor::Red)
135 Вызывает UAF_TRACE_ANIMNODE_VALUE(GraphContext, this, "Asset", Chooser)
137 Если (Chooser)
139   Если (!BlendStack->HasValidChild() || EvaluationFrequency == EChooserEvaluationFrequency::OnUpdate)
141     Вызывает ChooseNewAnimation(GraphContext)
143   Иначе
143     Если (EvaluationFrequency == EChooserEvaluationFrequency::OnLoop)
145       Если (const IUAFAnimNodeTimeline* Timeline = BlendStack->FUAFAnimNode::GetInterface<IUAFAnimNodeTimeline>())
147         Объявляет — ETypeAdvanceAnim AdvanceResult = Timeline->GetTimeAdvanceResult();
148         Если (AdvanceResult == ETAA_Looped || AdvanceResult == ETAA_Finished)
150           Вызывает ChooseNewAnimation(GraphContext)
```

<a id="sym-347221"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::GetInterface

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 157 · function

```
void * UE::UAF::Chooser::FUAFChooserPlayerNode::GetInterface(FUAFAnimNodeInterfaceId Id)
```

Возвращает результат BlendStack->GetInterface с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает BlendStack->GetInterface(Id)
```

<a id="sym-347222"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::AddReferencedObjects

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 162 · function

```
void UE::UAF::Chooser::FUAFChooserPlayerNode::AddReferencedObjects(FUAFAnimNode * This,FReferenceCollector & Collector)
```

AST · строки 162–169

```
164 Объявляет — FUAFChooserPlayerNode* That = static_cast<FUAFChooserPlayerNode*>(This);
165 Если (That->Chooser)
167   Вызывает Collector.AddReferencedObject(That->Chooser)
```

<a id="sym-347223"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::GetDebugName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 172 · function

```
FString UE::UAF::Chooser::FUAFChooserPlayerNode::GetDebugName() const
```

AST · строки 172–182

```
174 Если (Chooser)
176   Возвращает Chooser->GetName()
178 Иначе
180   Возвращает "Chooser Player"
```

<a id="sym-347224"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::GetDebugStruct

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 184 · function

```
UStruct * UE::UAF::Chooser::FUAFChooserPlayerNode::GetDebugStruct() const
```

Возвращает результат FUAFChooserPlayerNodeData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает FUAFChooserPlayerNodeData::StaticStruct()
```

<a id="sym-347225"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::CreateInstance

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 190 · function

```
FUAFAnimNodePtr UE::UAF::Chooser::FUAFChooserPlayerNode::CreateInstance(FUAFAnimGraphUpdateContext & Context,TObjectPtr<const UUAFAnimChooserTable> Chooser,EChooserEvaluationFrequency EvaluationFrequency,const TInstancedStruct<FUAFTransitionNodeData> * Transition)
```

AST · строки 190–246

```
195 Если (EvaluationFrequency == EChooserEvaluationFrequency::OnInitialUpdate || EvaluationFrequency == EChooserEvaluationFrequency::OnBecomeRelevant )
198   Если (Chooser)
200     Объявляет — FChooserEvaluationContext ChooserContext;
201     Вызывает ChooserContext.AddStructViewParam(FStructView::Make(*Context.GetVariablesOwner()))
203     Объявляет — FUAFChooserPlayerNodeSettings Settings;
204     Вызывает ChooserContext.AddStructViewParam(FStructView::Make(Settings))
207     Вызывает ChooserContext.AddObjectParam(const_cast<UObject*>(Context.GetHostObject()))
209     Объявляет — UObject* Result = nullptr;
210     Вызывает UChooserTable::EvaluateChooser(ChooserContext, Chooser, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([&Result](UObject* InResult) { if (InResult) { Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; } return FObjectChooserBase::EIteratorStatus::Failed; }))
220     Объявляет — FUAFAnimNodePtr Instance;
221     Если (Settings.AnimNodeData)
223       Записывает в Instance значение Settings.AnimNodeData->CreateInstance(Context)
225     Иначе
225       Если (Settings.AssetData.IsValid())
227         Записывает в Instance значение FUAFGraphFactoryAssetAnimNodeFactory::CreateUAFAnimNodeFromObject(Settings.AssetData, Context)
229       Иначе
229         Если (Result)
231           Записывает в Instance значение FUAFAnimNodeFactory::CreateUAFAnimNodeFromObject(Result, Context)
234     Если (Instance)
236       Если (IUAFAnimNodeTimeline* Timeline = Instance->GetInterface<IUAFAnimNodeTimeline>())
238         Вызывает Timeline->SetCurrentTime(Settings.StartTime)
240       Возвращает Instance
245 Возвращает MakeAnimNode<FUAFChooserPlayerNode>(Context, Chooser, EvaluationFrequency, Transition)
```

<a id="sym-347226"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNode::CreateInstance::__anon95f2ee310202

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 211 · function

```
UE::UAF::Chooser::FUAFChooserPlayerNode::CreateInstance::__anon95f2ee310202(UObject* InResult)
```

Лямбда AST · строки 211–218

```
210 Захват лямбды — [&Result]
212 Если (InResult)
214   Записывает в Result значение InResult
215   Возвращает FObjectChooserBase::EIteratorStatus::Stop
217 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-347227"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNodeData::CreateInstance

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 248 · function

```
FUAFAnimNodePtr UE::UAF::Chooser::FUAFChooserPlayerNodeData::CreateInstance(FUAFAnimGraphUpdateContext & Context) const
```

Возвращает результат FUAFChooserPlayerNode::CreateInstance с аргументами Context, Chooser, EvaluationFrequency, &Transition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–252

```
250 Возвращает FUAFChooserPlayerNode::CreateInstance(Context, Chooser, EvaluationFrequency, &Transition)
```

<a id="sym-347228"></a>

## UE::UAF::Chooser::FUAFChooserPlayerNodeData::GetInterface

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 254 · function

```
void * UE::UAF::Chooser::FUAFChooserPlayerNodeData::GetInterface(FUAFAnimNodeDataInterfaceId Id)
```

AST · строки 254–261

```
256 Если (Id == IUAFAnimNodeDataHasAsset::InterfaceId)
258   Возвращает static_cast<IUAFAnimNodeDataHasAsset*>(this)
260 Возвращает nullptr
```

<a id="sym-347229"></a>

## UE::UAF::Chooser::FAnimNodeResult::ChooseObject

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 263 · function

```
UObject * UE::UAF::Chooser::FAnimNodeResult::ChooseObject(FChooserEvaluationContext & Context) const
```

AST · строки 263–285

```
265 Если (const FUAFAnimNodeData* NodeDataPtr = NodeData.Get().GetPtr())
267   Если (Context.Params.Num() >= 2)
269     Если (FUAFChooserPlayerNodeSettings* Settings = Context.Params[1].GetPtr<FUAFChooserPlayerNodeSettings>())
271       Записывает в Settings->AnimNodeData значение NodeDataPtr
275   Если (const IUAFAnimNodeDataHasAsset* HasAsset = NodeDataPtr->GetInterface<const IUAFAnimNodeDataHasAsset>())
277     Возвращает HasAsset->GetAsset()
281   Возвращает UObject::StaticClass()
284 Возвращает nullptr
```

<a id="sym-347230"></a>

## UE::UAF::Chooser::FAnimNodeResult::IterateObjects

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/AnimNode/UAFChooserPlayerNode.cpp, строка 287 · function

```
FAnimNodeResult::EIteratorStatus UE::UAF::Chooser::FAnimNodeResult::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

AST · строки 287–304

```
289 Если (Context.Params.Num() >= 2)
291   Если (FUAFChooserPlayerNodeSettings* Settings = Context.Params[1].GetPtr<FUAFChooserPlayerNodeSettings>())
293     Записывает в Settings->AnimNodeData значение NodeData.Get().GetPtr()
296 Если (NodeData.IsValid())
298   Если (const IUAFAnimNodeDataHasAsset* HasAsset = NodeData.Get()->GetInterface<IUAFAnimNodeDataHasAsset>())
300     Возвращает Callback.Execute(HasAsset->GetAsset())
303 Возвращает EIteratorStatus::Continue
```

<a id="sym-347231"></a>

## UE::UAF::Private::GetFirstUAFAssetInstance

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 12 · function

```
FUAFAssetInstance * UE::UAF::Private::GetFirstUAFAssetInstance(FChooserEvaluationContext & Context)
```

AST · строки 12–23

```
14 Перебор — for(const FStructView& Param : Context.Params)
16   Если (Param.GetScriptStruct()->IsChildOf(FUAFAssetInstance::StaticStruct()))
18     Возвращает Param.GetPtr<FUAFAssetInstance>()
22 Возвращает nullptr
```

<a id="sym-347232"></a>

## UE::UAF::Private::GetVariableValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 26 · function

```
EPropertyBagResult UE::UAF::Private::GetVariableValue(const FUAFAssetInstance * Instance,const FAnimNextVariableReference & Variable,ValueType & OutValue)
```

AST · строки 26–39

```
28 Цикл с условием — while(Instance)
30   Если (Instance->GetVariable(Variable, OutValue) == EPropertyBagResult::Success)
32     Возвращает EPropertyBagResult::Success
35   Записывает в Instance значение Instance->GetHost()
38 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-347233"></a>

## UE::UAF::Private::SetVariableValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 42 · function

```
EPropertyBagResult UE::UAF::Private::SetVariableValue(const FUAFAssetInstance * Instance,const FAnimNextVariableReference & Variable,ValueType Value)
```

AST · строки 42–55

```
44 Цикл с условием — while(Instance)
46   Если (Instance->SetVariable(Variable, Value) == EPropertyBagResult::Success)
48     Возвращает EPropertyBagResult::Success
51   Записывает в Instance значение Instance->GetHost()
54 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-347234"></a>

## FBoolAnimProperty::GetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 59 · function

```
bool FBoolAnimProperty::GetValue(FChooserEvaluationContext & Context,bool & OutResult) const
```

AST · строки 59–66

```
61 Если (FUAFAssetInstance* Instance = UE::UAF::Private::GetFirstUAFAssetInstance(Context))
63   Возвращает UE::UAF::Private::GetVariableValue(Instance, Variable, OutResult) == EPropertyBagResult::Success
65 Возвращает false
```

<a id="sym-347235"></a>

## FBoolAnimProperty::SetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 68 · function

```
bool FBoolAnimProperty::SetValue(FChooserEvaluationContext & Context,bool InValue) const
```

AST · строки 68–75

```
70 Если (FUAFAssetInstance* Instance = UE::UAF::Private::GetFirstUAFAssetInstance(Context))
72   Возвращает UE::UAF::Private::SetVariableValue(Instance, Variable, InValue) == EPropertyBagResult::Success
74 Возвращает false
```

<a id="sym-347236"></a>

## FBoolAnimProperty::GetDisplayName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 77 · function

```
void FBoolAnimProperty::GetDisplayName(FText & OutName) const
```

AST · строки 77–88

```
79 Объявляет — FString DisplayName = Variable.GetName().ToString();
80 Объявляет — int Index = -1;
81 Вызывает DisplayName.FindLastChar(':', Index)
82 Если (Index>=0)
84   Записывает в DisplayName значение DisplayName.RightChop(Index + 1)
87 Записывает в OutName значение FText::FromString(DisplayName)
```

<a id="sym-347237"></a>

## FBoolAnimProperty::Serialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 91 · function

```
bool FBoolAnimProperty::Serialize(FArchive & Ar)
```

AST · строки 91–95

```
93 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
94 Возвращает false
```

<a id="sym-347238"></a>

## FBoolAnimProperty::PostSerialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 97 · function

```
void FBoolAnimProperty::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 97–105

```
99 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextVariableReferences)
101   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Variable = FAnimNextVariableReference(VariableName_DEPRECATED);
103   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-347239"></a>

## FFloatAnimProperty::GetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 108 · function

```
bool FFloatAnimProperty::GetValue(FChooserEvaluationContext & Context,double & OutResult) const
```

AST · строки 108–115

```
110 Если (FUAFAssetInstance* Instance = UE::UAF::Private::GetFirstUAFAssetInstance(Context))
112   Возвращает UE::UAF::Private::GetVariableValue(Instance, Variable, OutResult) == EPropertyBagResult::Success
114 Возвращает false
```

<a id="sym-347240"></a>

## FFloatAnimProperty::SetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 117 · function

```
bool FFloatAnimProperty::SetValue(FChooserEvaluationContext & Context,double InValue) const
```

AST · строки 117–124

```
119 Если (FUAFAssetInstance* Instance = UE::UAF::Private::GetFirstUAFAssetInstance(Context))
121   Возвращает UE::UAF::Private::SetVariableValue(Instance, Variable, InValue) == EPropertyBagResult::Success
123 Возвращает false
```

<a id="sym-347241"></a>

## FFloatAnimProperty::GetDisplayName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 126 · function

```
void FFloatAnimProperty::GetDisplayName(FText & OutName) const
```

AST · строки 126–137

```
128 Объявляет — FString DisplayName = Variable.GetName().ToString();
129 Объявляет — int Index = -1;
130 Вызывает DisplayName.FindLastChar(':', Index)
131 Если (Index>=0)
133   Записывает в DisplayName значение DisplayName.RightChop(Index + 1)
136 Записывает в OutName значение FText::FromString(DisplayName)
```

<a id="sym-347242"></a>

## FFloatAnimProperty::Serialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 140 · function

```
bool FFloatAnimProperty::Serialize(FArchive & Ar)
```

AST · строки 140–144

```
142 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
143 Возвращает false
```

<a id="sym-347243"></a>

## FFloatAnimProperty::PostSerialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 146 · function

```
void FFloatAnimProperty::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 146–154

```
148 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextVariableReferences)
150   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Variable = FAnimNextVariableReference(VariableName_DEPRECATED);
152   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-347244"></a>

## FEnumAnimProperty::GetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 157 · function

```
bool FEnumAnimProperty::GetValue(FChooserEvaluationContext & Context,uint8 & OutResult) const
```

AST · строки 157–164

```
159 Если (FUAFAssetInstance* Instance = UE::UAF::Private::GetFirstUAFAssetInstance(Context))
161   Возвращает UE::UAF::Private::GetVariableValue(Instance, Variable, OutResult) == EPropertyBagResult::Success
163 Возвращает false
```

<a id="sym-347245"></a>

## FEnumAnimProperty::SetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 166 · function

```
bool FEnumAnimProperty::SetValue(FChooserEvaluationContext & Context,uint8 InValue) const
```

AST · строки 166–173

```
168 Если (FUAFAssetInstance* Instance = UE::UAF::Private::GetFirstUAFAssetInstance(Context))
170   Возвращает UE::UAF::Private::SetVariableValue(Instance, Variable, InValue) == EPropertyBagResult::Success
172 Возвращает false
```

<a id="sym-347246"></a>

## FEnumAnimProperty::GetDisplayName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 175 · function

```
void FEnumAnimProperty::GetDisplayName(FText & OutName) const
```

AST · строки 175–186

```
177 Объявляет — FString DisplayName = Variable.GetName().ToString();
178 Объявляет — int Index = -1;
179 Вызывает DisplayName.FindLastChar(':', Index)
180 Если (Index>=0)
182   Записывает в DisplayName значение DisplayName.RightChop(Index + 1)
185 Записывает в OutName значение FText::FromString(DisplayName)
```

<a id="sym-347247"></a>

## FEnumAnimProperty::Serialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 189 · function

```
bool FEnumAnimProperty::Serialize(FArchive & Ar)
```

AST · строки 189–193

```
191 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
192 Возвращает false
```

<a id="sym-347248"></a>

## FEnumAnimProperty::PostSerialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 195 · function

```
void FEnumAnimProperty::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 195–203

```
197 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextVariableReferences)
199   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Variable = FAnimNextVariableReference(VariableName_DEPRECATED);
201   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-347249"></a>

## FNameAnimProperty::GetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 207 · function

```
bool FNameAnimProperty::GetValue(FChooserEvaluationContext & Context,FName & OutResult) const
```

AST · строки 207–214

```
209 Если (FUAFAssetInstance* Instance = UE::UAF::Private::GetFirstUAFAssetInstance(Context))
211   Возвращает UE::UAF::Private::GetVariableValue(Instance, Variable, OutResult) == EPropertyBagResult::Success
213 Возвращает false
```

<a id="sym-347250"></a>

## FNameAnimProperty::SetValue

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 216 · function

```
bool FNameAnimProperty::SetValue(FChooserEvaluationContext & Context,const FName & InValue) const
```

AST · строки 216–223

```
218 Если (FUAFAssetInstance* Instance = UE::UAF::Private::GetFirstUAFAssetInstance(Context))
220   Возвращает UE::UAF::Private::SetVariableValue(Instance, Variable, InValue) == EPropertyBagResult::Success
222 Возвращает false
```

<a id="sym-347251"></a>

## FNameAnimProperty::GetDisplayName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserParameters.cpp, строка 225 · function

```
void FNameAnimProperty::GetDisplayName(FText & OutName) const
```

AST · строки 225–236

```
227 Объявляет — FString DisplayName = Variable.GetName().ToString();
228 Объявляет — int Index = -1;
229 Вызывает DisplayName.FindLastChar(':', Index)
230 Если (Index>=0)
232   Записывает в DisplayName значение DisplayName.RightChop(Index + 1)
235 Записывает в OutName значение FText::FromString(DisplayName)
```

<a id="sym-347252"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.cpp, строка 31 · function

```
FChooserPlayerTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FChooserPlayerTrait,TRAIT_INTERFACE_ENUMERATOR,TRAIT_REQUIRED_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Передаёт управление FTrait::FInstanceData::Construct с аргументами Context, Binding. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 31–37

```
36 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
```

<a id="sym-347253"></a>

## UE::UAF::FChooserPlayerTrait::FInstanceData::Destruct

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.cpp, строка 39 · function

```
void UE::UAF::FChooserPlayerTrait::FInstanceData::Destruct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Передаёт управление FTrait::FInstanceData::Destruct с аргументами Context, Binding. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 39–42

```
41 Вызывает FTrait::FInstanceData::Destruct(Context, Binding)
```

<a id="sym-347254"></a>

## UE::UAF::FChooserPlayerTrait::EvaluateChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.cpp, строка 44 · function

```
void UE::UAF::FChooserPlayerTrait::EvaluateChooser(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 44–163

```
47 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
48 Вызывает check(SharedData)
50 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
51 Вызывает check(InstanceData)
53 Объявляет — const UUAFAnimChooserTable* Chooser = SharedData->GetChooser(Binding);
55 Если (Chooser)
57   Объявляет — FChooserEvaluationContext ChooserContext;
58   Вызывает ChooserContext.AddStructViewParam(FStructView::Make(Binding.GetTraitPtr().GetNodeInstance()->GetOwner()))
60   Объявляет — FUAFChooserPlayerSettings Settings;
62   Записывает в Settings.PlayingAsset значение InstanceData->CurrentSelection
64   Объявляет — TTraitBinding<ITimeline> TimelineTrait;
65   Объявляет — FTimelineState TimelineState;
66   Объявляет — FTraitStackBinding StackBinding;
67   Если (IHierarchy::GetForwardedStackInterface<ITimeline>(Context, Binding, StackBinding, TimelineTrait) && TimelineTrait.GetState(Context, TimelineState))
70     Записывает в Settings.PlayingAssetAccumulatedTime значение TimelineState.GetPosition()
78   Вызывает ChooserContext.AddStructViewParam(FStructView::Make(Settings))
81   Вызывает ChooserContext.AddObjectParam(const_cast<UObject*>(Context.GetHostObject()))
83   Объявляет — UObject* Result = nullptr;
84   Вызывает UChooserTable::EvaluateChooser(ChooserContext, Chooser, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([&Result](UObject* InResult) { if (InResult) { Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; } return FObjectChooserBase::EIteratorStatus::Failed; }))
104   Если (Settings.bForceBlendTo || Result != InstanceData->CurrentSelection || InstanceData->CurrentMirror != Settings.bMirror || (!FMath::IsNearlyEqual(InstanceData->CurrentStartTime, Settings.StartTime, Settings.MinDeltaTimeToForceBlendTo) && Settings.PlaybackRate == 0.0f) || InstanceData->CurrentCurveOverridesHash != Settings.CurveOverrides.Hash)
109     Объявляет — IBlendStack::FGraphRequest GraphRequest;
111     Объявляет — const UUAFAnimGraph* AnimationGraph = nullptr;
113     Если (Settings.AssetData.IsValid())
115       Записывает в AnimationGraph значение IGraphFactory::GetOrBuildGraph(Context, Binding, Settings.AssetData, GraphRequest.FactoryParams)
117     Иначе
117       Если (Result != nullptr)
120         Записывает в AnimationGraph значение IGraphFactory::GetOrBuildGraph(Context, Binding, Result, GraphRequest.FactoryParams)
123     Если (AnimationGraph != nullptr)
125       Объявляет — TTraitBinding<IBlendStack> BlendStackTrait;
126       Вызывает Binding.GetStackInterface(BlendStackTrait)
128       Записывает в GraphRequest.FactoryObject значение Result
129       Записывает в GraphRequest.AnimationGraph значение AnimationGraph
130       Записывает в GraphRequest.BlendArgs.BlendTime значение Settings.BlendTime
131       Записывает в GraphRequest.BlendArgs.BlendOption значение Settings.BlendOption
133       Вызывает BlendStackTrait.PushGraph(Context, MoveTemp(GraphRequest))
135       Объявляет — FAnimNextGraphInstance* ActiveGraphInstance;
136       Вызывает BlendStackTrait.GetActiveGraphInstance(Context, ActiveGraphInstance)
139       Если (ActiveGraphInstance)
141         Вызывает ActiveGraphInstance->AccessVariablesStruct<FSequencePlayerData>([&Settings](FSequencePlayerData& InSequencePlayer) { InSequencePlayer.PlayRate = Settings.PlaybackRate; InSequencePlayer.StartPosition = Settings.StartTime; })
147         Вызывает ActiveGraphInstance->AccessVariablesStruct<FBlendSpacePlayerData>([&Settings](FBlendSpacePlayerData& InBlendSpacePlayer) { InBlendSpacePlayer.PlayRate = Settings.PlaybackRate; InBlendSpacePlayer.StartPosition = Settings.StartTime; InBlendSpacePlayer.XAxisSamplePoint = Settings.PlayingAssetBlendParameters.X; InBlendSpacePlayer.YAxisSamplePoint = Settings.PlayingAssetBlendParameters.Y; })
157     Записывает в InstanceData->CurrentSelection значение Result
158     Записывает в InstanceData->CurrentMirror значение Settings.bMirror
159     Записывает в InstanceData->CurrentStartTime значение Settings.StartTime
160     Записывает в InstanceData->CurrentCurveOverridesHash значение Settings.CurveOverrides.Hash
```

<a id="sym-347255"></a>

## UE::UAF::FChooserPlayerTrait::EvaluateChooser::__anonb16305790102

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.cpp, строка 85 · function

```
UE::UAF::FChooserPlayerTrait::EvaluateChooser::__anonb16305790102(UObject* InResult)
```

Лямбда AST · строки 85–92

```
84 Захват лямбды — [&Result]
86 Если (InResult)
88   Записывает в Result значение InResult
89   Возвращает FObjectChooserBase::EIteratorStatus::Stop
91 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-347256"></a>

## UE::UAF::FChooserPlayerTrait::EvaluateChooser::__anonb16305790202

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.cpp, строка 142 · function

```
UE::UAF::FChooserPlayerTrait::EvaluateChooser::__anonb16305790202(FSequencePlayerData& InSequencePlayer)
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — [&Settings]
143 Записывает в InSequencePlayer.PlayRate значение Settings.PlaybackRate
144 Записывает в InSequencePlayer.StartPosition значение Settings.StartTime
```

<a id="sym-347257"></a>

## UE::UAF::FChooserPlayerTrait::EvaluateChooser::__anonb16305790302

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.cpp, строка 148 · function

```
UE::UAF::FChooserPlayerTrait::EvaluateChooser::__anonb16305790302(FBlendSpacePlayerData& InBlendSpacePlayer)
```

Лямбда AST · строки 148–153

```
147 Захват лямбды — [&Settings]
149 Записывает в InBlendSpacePlayer.PlayRate значение Settings.PlaybackRate
150 Записывает в InBlendSpacePlayer.StartPosition значение Settings.StartTime
151 Записывает в InBlendSpacePlayer.XAxisSamplePoint значение Settings.PlayingAssetBlendParameters.X
152 Записывает в InBlendSpacePlayer.YAxisSamplePoint значение Settings.PlayingAssetBlendParameters.Y
```

<a id="sym-347258"></a>

## UE::UAF::FChooserPlayerTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.cpp, строка 165 · function

```
void UE::UAF::FChooserPlayerTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 165–176

```
167 Вызывает IUpdate::OnBecomeRelevant(Context, Binding, TraitState)
169 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
170 Вызывает check(SharedData)
172 Если (SharedData->GetEvaluationFrequency(Binding) == EChooserEvaluationFrequency::OnBecomeRelevant)
174   Вызывает EvaluateChooser(Context, Binding, TraitState)
```

<a id="sym-347259"></a>

## UE::UAF::FChooserPlayerTrait::PreUpdate

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.cpp, строка 178 · function

```
void UE::UAF::FChooserPlayerTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 178–213

```
180 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
181 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
182 Вызывает check(SharedData)
184 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
185 Вызывает check(InstanceData)
187 Объявляет — EChooserEvaluationFrequency EvaluationFrequency = SharedData->GetEvaluationFrequency(Binding);
189 Если (InstanceData->CurrentSelection == nullptr || EvaluationFrequency == EChooserEvaluationFrequency::OnUpdate)
191   Вызывает EvaluateChooser(Context, Binding, TraitState)
193 Иначе
193   Если (EvaluationFrequency == EChooserEvaluationFrequency::OnLoop)
195     Объявляет — TTraitBinding<IBlendStack> BlendStackTrait;
196     Вызывает Binding.GetStackInterface(BlendStackTrait)
198     Объявляет — TTraitBinding<ITimeline> TimelineTrait;
199     Объявляет — FTimelineState TimelineState;
200     Объявляет — FTraitStackBinding StackBinding;
201     Если (IHierarchy::GetForwardedStackInterface<ITimeline>(Context, Binding, StackBinding, TimelineTrait) && TimelineTrait.GetState(Context, TimelineState))
203       Объявляет — const float ChildTimeLeft = TimelineState.GetTimeLeft();
205       Если (ChildTimeLeft > InstanceData->CachedTimeLeft)
207         Вызывает EvaluateChooser(Context, Binding, TraitState)
210       Записывает в InstanceData->CachedTimeLeft значение ChildTimeLeft
```

<a id="sym-347260"></a>

## UE::UAF::FChooserPlayerTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.cpp, строка 215 · function

```
void UE::UAF::FChooserPlayerTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 215–223

```
217 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
218 Вызывает check(SharedData)
219 Если (TObjectPtr<const UObject> Chooser = SharedData->GetChooser(Binding))
221   Вызывает Collector.AddReferencedObject(Chooser)
```

<a id="sym-347261"></a>

## UE::UAF::FChooserPlayerTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.h, строка 32 · prototype

```
void UE::UAF::FChooserPlayerTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-347262"></a>

## UE::UAF::FChooserPlayerTrait::FInstanceData::Destruct

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.h, строка 33 · prototype

```
void UE::UAF::FChooserPlayerTrait::FInstanceData::Destruct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0348.md#sym-347253)

<a id="sym-347263"></a>

## UE::UAF::FChooserPlayerTrait::EvaluateChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.h, строка 43 · prototype

```
void UE::UAF::FChooserPlayerTrait::EvaluateChooser(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347254)

<a id="sym-347264"></a>

## UE::UAF::FChooserPlayerTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.h, строка 45 · prototype

```
void UE::UAF::FChooserPlayerTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347258)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-347265"></a>

## UE::UAF::FChooserPlayerTrait::PreUpdate

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.h, строка 46 · prototype

```
void UE::UAF::FChooserPlayerTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347259)

<a id="sym-347266"></a>

## UE::UAF::FChooserPlayerTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ChooserPlayerTrait.h, строка 49 · prototype

```
void UE::UAF::FChooserPlayerTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347260)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-347267"></a>

## UE::UAF::Chooser::FModule::StartupModule

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/Module.cpp, строка 28 · function

```
void UE::UAF::Chooser::FModule::StartupModule()
```

AST · строки 28–77

```
30 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UChooserTable::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UUAFAnimChooserTable::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, };
36 Вызывает FRigVMRegistry::Get().RegisterObjectTypes(AllowedObjectTypes)
40 Объявляет — FAnimNextFactoryParams Params;
41 Вызывает Params.AddTraitStruct<FAnimNextBlendStackCoreTraitSharedData>(ETraitVariableMapping::None, 0)
42 Вызывает Params.AddTraitStruct<FAnimNextBlendSmootherCoreTraitSharedData>(ETraitVariableMapping::None, 0)
43 Вызывает Params.AddTraitStruct<FChooserPlayerData>(ETraitVariableMapping::All, 0)
45 Вызывает FAnimGraphFactory::RegisterAsset<FUAFGraphFactoryAsset_Chooser>( MoveTemp(Params), [](const FUAFGraphFactoryAsset_Chooser& AssetData, FAnimNextFactoryParams& InOutParams) { ensure(InOutParams.AccessTraitStruct<FChooserPlayerData>(0, [&AssetData, &InOutParams](FChooserPlayerData& InStruct) { InStruct.SetChooser(AssetData.ChooserTable); InStruct.SetEvaluationFrequency(AssetData.EvaluationFrequency); })); })
59 Записывает в ChooserTableClassPath значение FAssetDataFactory::RegisterAsset<FUAFGraphFactoryAsset_Chooser, UUAFAnimChooserTable>( [](const UUAFAnimChooserTable* ChooserTable) { return FUAFGraphFactoryAsset_Chooser(ChooserTable); })
66 Вызывает FUAFAnimNodeFactory::RegisterAsset(UUAFAnimChooserTable::StaticClass(), [](UObject* Object, FUAFAnimGraphUpdateContext& Context) { UUAFAnimChooserTable* Chooser = CastChecked<UUAFAnimChooserTable>(Object); return FUAFChooserPlayerNode::CreateInstance(Context, Chooser); })
72 Записывает в ChooserStructPath значение FUAFGraphFactoryAssetAnimNodeFactory::RegisterStruct(FUAFGraphFactoryAsset_Chooser::StaticStruct(), [](TConstStructView<FUAFGraphFactoryAsset> Struct, FUAFAnimGraphUpdateContext& Context) { FUAFGraphFactoryAsset_Chooser ChooserData = Struct.Get<FUAFGraphFactoryAsset_Chooser>(); return FUAFChooserPlayerNode::CreateInstance(Context, ChooserData.ChooserTable, ChooserData.EvaluationFrequency); })
```

<a id="sym-347268"></a>

## UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0102

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/Module.cpp, строка 48 · function

```
UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0102(const FUAFGraphFactoryAsset_Chooser& AssetData, FAnimNextFactoryParams& InOutParams)
```

Лямбда AST · строки 48–54

```
47 Захват лямбды — []
49 Вызывает ensure(InOutParams.AccessTraitStruct<FChooserPlayerData>(0, [&AssetData, &InOutParams](FChooserPlayerData& InStruct) { InStruct.SetChooser(AssetData.ChooserTable); InStruct.SetEvaluationFrequency(AssetData.EvaluationFrequency); }))
```

<a id="sym-347269"></a>

## UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0102::__anon8531ee1b0202

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/Module.cpp, строка 50 · function

```
UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0102::__anon8531ee1b0202(FChooserPlayerData& InStruct)
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [&AssetData, &InOutParams]
51 Вызывает InStruct.SetChooser(AssetData.ChooserTable)
52 Вызывает InStruct.SetEvaluationFrequency(AssetData.EvaluationFrequency)
```

<a id="sym-347270"></a>

## UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0302

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/Module.cpp, строка 61 · function

```
UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0302(const UUAFAnimChooserTable* ChooserTable)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — []
62 Возвращает FUAFGraphFactoryAsset_Chooser(ChooserTable)
```

<a id="sym-347271"></a>

## UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0402

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/Module.cpp, строка 67 · function

```
UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0402(UObject* Object, FUAFAnimGraphUpdateContext& Context)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — []
68 Объявляет — UUAFAnimChooserTable* Chooser = CastChecked<UUAFAnimChooserTable>(Object);
69 Возвращает FUAFChooserPlayerNode::CreateInstance(Context, Chooser)
```

<a id="sym-347272"></a>

## UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0502

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/Module.cpp, строка 73 · function

```
UE::UAF::Chooser::FModule::StartupModule::__anon8531ee1b0502(TConstStructView<FUAFGraphFactoryAsset> Struct, FUAFAnimGraphUpdateContext& Context)
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — []
74 Объявляет — FUAFGraphFactoryAsset_Chooser ChooserData = Struct.Get<FUAFGraphFactoryAsset_Chooser>();
75 Возвращает FUAFChooserPlayerNode::CreateInstance(Context, ChooserData.ChooserTable, ChooserData.EvaluationFrequency)
```

<a id="sym-347273"></a>

## UE::UAF::Chooser::FModule::ShutdownModule

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/Module.cpp, строка 79 · function

```
void UE::UAF::Chooser::FModule::ShutdownModule()
```

AST · строки 79–85

```
81 Вызывает FAssetDataFactory::UnregisterAsset(ChooserTableClassPath)
83 Вызывает FUAFAnimNodeFactory::UnregisterAsset(ChooserTableClassPath)
84 Вызывает FUAFGraphFactoryAssetAnimNodeFactory::UnregisterStruct(ChooserStructPath)
```

<a id="sym-347274"></a>

## FUAFGraphChooser::Serialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ObjectChooser_UAFGraph.cpp, строка 11 · function

```
bool FUAFGraphChooser::Serialize(FArchive & Ar)
```

AST · строки 11–15

```
13 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
14 Возвращает false
```

<a id="sym-347275"></a>

## FUAFGraphChooser::PostSerialize

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ObjectChooser_UAFGraph.cpp, строка 17 · function

```
void FUAFGraphChooser::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 17–30

```
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::UAFAssetData)
22     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (AssetData.IsValid() == false && Asset_DEPRECATED != nullptr)
25     Записывает в AssetData значение UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject<FUAFGraphFactoryAsset>(Asset_DEPRECATED)
27     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-347276"></a>

## FUAFGraphChooser::ChooseObject

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ObjectChooser_UAFGraph.cpp, строка 33 · function

```
UObject * FUAFGraphChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

AST · строки 33–45

```
35 Если (Context.Params.Num() >= 2)
37   Если (FUAFChooserPlayerSettings* Settings = Context.Params[1].GetPtr<FUAFChooserPlayerSettings>())
39     Записывает в Settings->AssetData значение AssetData
44 Возвращает GetObjectFromAssetData()
```

<a id="sym-347277"></a>

## FUAFGraphChooser::IterateObjects

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ObjectChooser_UAFGraph.cpp, строка 47 · function

```
FObjectChooserBase::EIteratorStatus FUAFGraphChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

AST · строки 47–51

```
49 Объявляет — UObject* MutableObject = GetObjectFromAssetData();
50 Возвращает Callback.Execute(MutableObject)
```

<a id="sym-347278"></a>

## FUAFGraphChooser::GetObjectFromAssetData

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ObjectChooser_UAFGraph.cpp, строка 53 · function

```
UObject * FUAFGraphChooser::GetObjectFromAssetData() const
```

AST · строки 53–65

```
55 Если (AssetData.IsValid() == false)
57   Возвращает nullptr
60 Объявляет — TArray<const UObject*> ReferencedObjects;
61 Вызывает AssetData.GetPtr()->GetObjectReferences(ReferencedObjects)
64 Возвращает const_cast<UObject*>(ReferencedObjects.Num() != 0 ? ReferencedObjects[0] : nullptr)
```

<a id="sym-347279"></a>

## FUAFGraphChooser::GetReferencedObject

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/ObjectChooser_UAFGraph.cpp, строка 68 · function

```
UObject * FUAFGraphChooser::GetReferencedObject() const
```

Возвращает результат GetObjectFromAssetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает GetObjectFromAssetData()
```

<a id="sym-347280"></a>

## RunChooserHelper

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 10 · function

```
void RunChooserHelper(TConstArrayView<TObjectPtr<UObject>> ContextObjects,FStructView ContextStruct,TObjectPtr<UChooserTable> Chooser,TObjectPtr<UObject> & OutResult)
```

AST · строки 10–35

```
12 Записывает в OutResult значение nullptr
14 Если ((!ContextObjects.IsEmpty() || ContextStruct.IsValid()) && Chooser != nullptr)
16   Объявляет — FChooserEvaluationContext ChooserContext;
17   Перебор — for(TObjectPtr<UObject> ContextObject : ContextObjects)
19     Если (ContextObject != nullptr)
21       Вызывает ChooserContext.AddObjectParam(ContextObject)
24   Если (ContextStruct.IsValid())
26     Вызывает ChooserContext.AddStructViewParam(ContextStruct)
29   Вызывает UChooserTable::EvaluateChooser(ChooserContext, Chooser, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([&OutResult](UObject* InResult) { OutResult = InResult; return FObjectChooserBase::EIteratorStatus::Stop; }))
```

<a id="sym-347281"></a>

## RunChooserHelper::__anon2a2f11400102

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 30 · function

```
RunChooserHelper::__anon2a2f11400102(UObject* InResult)
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — [&OutResult]
31 Записывает в OutResult значение InResult
32 Возвращает FObjectChooserBase::EIteratorStatus::Stop
```

<a id="sym-347282"></a>

## FRigUnit_EvaluateChooser_ControlRig_Execute

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 37 · function

```
FRigUnit_EvaluateChooser_ControlRig_Execute()
```

AST · строки 37–42

```
39 Записывает в Result значение nullptr
41 Вызывает RunChooserHelper( { ContextObject, ExecuteContext.ControlRig }, FStructView(), Chooser, Result)
```

<a id="sym-347283"></a>

## FRigUnit_EvaluateChooser_AnimNext_Execute

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 44 · function

```
FRigUnit_EvaluateChooser_AnimNext_Execute()
```

AST · строки 44–50

```
46 Записывает в Result значение nullptr
48 Объявляет — const FUAFAssetInstance& Instance = ExecuteContext.GetContextData<FUAFAssetContextData>().GetInstance();
49 Вызывает RunChooserHelper({ ContextObject }, FStructView::Make(const_cast<FUAFAssetInstance&>(Instance)), Chooser, Result)
```

<a id="sym-347284"></a>

## FRigVMDispatch_EvaluateChooser::FRigVMDispatch_EvaluateChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 56 · function

```
FRigVMDispatch_EvaluateChooser::FRigVMDispatch_EvaluateChooser()
```

AST · строки 56–59

```
58 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-347285"></a>

## FRigVMDispatch_EvaluateChooser::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 61 · function

```
FName FRigVMDispatch_EvaluateChooser::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 61–71

```
63 Объявляет — static const FName ArgumentNames[] = { ChooserName, ContextObjectName, ResultName, };
69 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
70 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-347286"></a>

## FRigVMDispatch_EvaluateChooser::GetArgumentInfos

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 73 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_EvaluateChooser::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 73–91

```
75 Если (CachedArgumentInfos.IsEmpty())
77   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ResultCategories = { FRigVMTemplateArgument::ETypeCategory_SingleObjectValue, FRigVMTemplateArgument::ETypeCategory_ArrayObjectValue };
83   Объявляет — const TRigVMTypeIndex ChooserTypeIndex = InRegistry->GetTypeIndex_NoLock<UChooserTable>();
84   Объявляет — const TRigVMTypeIndex ObjectTypeIndex = InRegistry->GetTypeIndex_NoLock<UObject>();
85   Вызывает CachedArgumentInfos.Emplace(ChooserName, ERigVMPinDirection::Input, ChooserTypeIndex)
86   Вызывает CachedArgumentInfos.Emplace(ContextObjectName, ERigVMPinDirection::Input, ObjectTypeIndex)
87   Вызывает CachedArgumentInfos.Emplace(ResultName, ERigVMPinDirection::Output, ResultCategories)
90 Возвращает CachedArgumentInfos
```

<a id="sym-347287"></a>

## FRigVMDispatch_EvaluateChooser::Execute

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 93 · function

```
void FRigVMDispatch_EvaluateChooser::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 93–159

```
96 Объявляет — const FProperty* ResultProperty = Handles[2].GetResolvedProperty();
98 Объявляет — TObjectPtr<UChooserTable>* Chooser = reinterpret_cast<TObjectPtr<UChooserTable>*>(Handles[0].GetOutputData());
99 Объявляет — TObjectPtr<UObject>* ContextObject = reinterpret_cast<TObjectPtr<UObject>*>(Handles[1].GetOutputData());
102 Объявляет — FChooserEvaluationContext ChooserContext;
103 Если (InContext.GetContextPublicDataStruct()->IsChildOf(FAnimNextExecuteContext::StaticStruct()))
105   Объявляет — FAnimNextExecuteContext& VMExecuteContext = InContext.GetPublicData<FAnimNextExecuteContext>();
106   Объявляет — const FUAFAssetInstance& Instance = VMExecuteContext.GetContextData<FUAFAssetContextData>().GetInstance();
107   Вызывает ChooserContext.AddStructViewParam( FStructView::Make(const_cast<FUAFAssetInstance&>(Instance)))
109 Иначе
111   Объявляет — FControlRigExecuteContext& ControlRigContext = InContext.GetPublicDataSafe<FControlRigExecuteContext>();
112   Вызывает ChooserContext.AddObjectParam(ControlRigContext.ControlRig)
114 Вызывает ChooserContext.AddObjectParam(*ContextObject)
116 Если (const FArrayProperty* ArrayResultProperty = CastField<FArrayProperty>(ResultProperty))
118   Если (const FObjectProperty* ObjectResultProperty = CastField<FObjectProperty>(ArrayResultProperty->Inner))
120     Объявляет — UClass* ObjectClass = ObjectResultProperty->PropertyClass;
121     Объявляет — FScriptArrayHelper ArrayHelper(ArrayResultProperty, Handles[2].GetOutputData());
122     Вызывает ArrayHelper.Resize(0)
124     Вызывает UChooserTable::EvaluateChooser(ChooserContext, *Chooser, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([ObjectClass, &ArrayHelper](UObject* InResult) { if (InResult) { if (InResult->GetClass()->IsChildOf(ObjectClass)) { int Index = ArrayHelper.AddValue(); TObjectPtr<UObject>* Result = (TObjectPtr<UObject>*)ArrayHelper.GetElementPtr(Index); *Result = InResult; return FObjectChooserBase::EIteratorStatus::Continue; } } return FObjectChooserBase::EIteratorStatus::Failed; }))
140 Иначе
140   Если (const FObjectProperty* ObjectResultProperty = CastField<FObjectProperty>(ResultProperty))
142     Объявляет — UClass* ObjectClass = ObjectResultProperty->PropertyClass;
143     Объявляет — TObjectPtr<UObject>* Result = (TObjectPtr<UObject>*)Handles[2].GetOutputData();
144     Записывает в *Result значение nullptr
145     Вызывает UChooserTable::EvaluateChooser(ChooserContext, *Chooser, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([ObjectClass, &Result](UObject* InResult) { if (InResult) { if (InResult->GetClass()->IsChildOf(ObjectClass)) { *Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; } } return FObjectChooserBase::EIteratorStatus::Failed; }))
```

<a id="sym-347288"></a>

## FRigVMDispatch_EvaluateChooser::Execute::__anon2a2f11400202

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 125 · function

```
FRigVMDispatch_EvaluateChooser::Execute::__anon2a2f11400202(UObject* InResult)
```

Лямбда AST · строки 125–137

```
124 Захват лямбды — [ObjectClass, &ArrayHelper]
126 Если (InResult)
128   Если (InResult->GetClass()->IsChildOf(ObjectClass))
130     Объявляет — int Index = ArrayHelper.AddValue();
131     Объявляет — TObjectPtr<UObject>* Result = (TObjectPtr<UObject>*)ArrayHelper.GetElementPtr(Index);
132     Записывает в *Result значение InResult
133     Возвращает FObjectChooserBase::EIteratorStatus::Continue
136 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-347289"></a>

## FRigVMDispatch_EvaluateChooser::Execute::__anon2a2f11400302

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.cpp, строка 146 · function

```
FRigVMDispatch_EvaluateChooser::Execute::__anon2a2f11400302(UObject* InResult)
```

Лямбда AST · строки 146–157

```
145 Захват лямбды — [ObjectClass, &Result]
147 Если (InResult)
149   Если (InResult->GetClass()->IsChildOf(ObjectClass))
151     Записывает в *Result значение InResult
152     Возвращает FObjectChooserBase::EIteratorStatus::Stop
156 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-347290"></a>

## FRigVMDispatch_EvaluateChooser::FRigVMDispatch_EvaluateChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.h, строка 25 · prototype

```
FRigVMDispatch_EvaluateChooser::FRigVMDispatch_EvaluateChooser()
```

[Разбор связанной реализации](symbols-0348.md#sym-347284)

<a id="sym-347291"></a>

## FRigVMDispatch_EvaluateChooser::GetExecuteContextStruct

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.h, строка 30 · function

```
UScriptStruct * FRigVMDispatch_EvaluateChooser::GetExecuteContextStruct() const
```

Возвращает результат FRigVMExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FRigVMExecuteContext::StaticStruct()
```

<a id="sym-347292"></a>

## FRigVMDispatch_EvaluateChooser::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.h, строка 31 · prototype

```
FName FRigVMDispatch_EvaluateChooser::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347285)

<a id="sym-347293"></a>

## FRigVMDispatch_EvaluateChooser::GetArgumentInfos

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.h, строка 32 · prototype

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_EvaluateChooser::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347286)

<a id="sym-347294"></a>

## FRigVMDispatch_EvaluateChooser::IsSingleton

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.h, строка 34 · function

```
bool FRigVMDispatch_EvaluateChooser::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-347295"></a>

## FRigVMDispatch_EvaluateChooser::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.h, строка 36 · function

```
FRigVMFunctionPtr FRigVMDispatch_EvaluateChooser::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_EvaluateChooser::Execute и возвращает результат.

AST · строки 36–39

```
38 Возвращает &FRigVMDispatch_EvaluateChooser::Execute
```

<a id="sym-347296"></a>

## FRigVMDispatch_EvaluateChooser::Execute

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.h, строка 41 · prototype

```
void FRigVMDispatch_EvaluateChooser::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0348.md#sym-347287)

<a id="sym-347297"></a>

## FRigUnit_EvaluateChooser_ControlRig::RIGVM_METHOD

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.h, строка 79 · prototype

```
FRigUnit_EvaluateChooser_ControlRig::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-347298"></a>

## FRigUnit_EvaluateChooser_AnimNext::RIGVM_METHOD

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_EvaluateChooser.h, строка 93 · prototype

```
FRigUnit_EvaluateChooser_AnimNext::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-347299"></a>

## FRigUnit_OwningObject_Execute

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_OwningObject.cpp, строка 8 · function

```
FRigUnit_OwningObject_Execute()
```

AST · строки 8–11

```
10 Записывает в Result значение const_cast<UObject*>(ExecuteContext.GetOwningObject())
```

<a id="sym-347300"></a>

## FRigUnit_OwningObject::RIGVM_METHOD

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/RigUnit_OwningObject.h, строка 23 · prototype

```
FRigUnit_OwningObject::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

Комментарий исходника

```
Execute logic for this rig unit
```

<a id="sym-347301"></a>

## UUAFAnimChooserTable::UUAFAnimChooserTable

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/UAFAnimChooser.cpp, строка 13 · function

```
UUAFAnimChooserTable::UUAFAnimChooserTable(const FObjectInitializer & Initializer)
```

AST · строки 13–17

```
14 Инициализирует — :Super(Initializer)
15 Пустое тело функции.
```

<a id="sym-347302"></a>

## AddExportsForChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/UAFAnimChooser.cpp, строка 20 · prototype

```
void AddExportsForChooser(const UChooserTable * Chooser,FWorkspaceOutlinerItemExports & Exports,FWorkspaceOutlinerItemExport ParentExport)
```

[Разбор связанной реализации](symbols-0348.md#sym-347304)

<a id="sym-347303"></a>

## AddExportForResult

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/UAFAnimChooser.cpp, строка 22 · function

```
void AddExportForResult(const FInstancedStruct & ResultStruct,FWorkspaceOutlinerItemExports & Exports,FWorkspaceOutlinerItemExport ParentExport)
```

AST · строки 22–37

```
24 Если (const FObjectChooserBase* Result = ResultStruct.GetPtr<FObjectChooserBase>())
26   Если (const UObject* Reference = Result->GetReferencedObject())
28     Объявляет — FWorkspaceOutlinerItemExport& ReferencedAssetExport = Exports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(FName(Reference->GetPathName()), ParentExport));
30     Вызывает ReferencedAssetExport.GetData().InitializeAs<FWorkspaceOutlinerAssetReferenceItemData>()
31     Объявляет — FWorkspaceOutlinerAssetReferenceItemData& RefData = ReferencedAssetExport.GetData().GetMutable<FWorkspaceOutlinerAssetReferenceItemData>();
32     Записывает в RefData.ReferredObjectPath значение Reference
33     Записывает в RefData.bRecursiveReference значение false
34     Записывает в RefData.bShouldExpandReference значение true
```

<a id="sym-347304"></a>

## AddExportsForChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/UAFAnimChooser.cpp, строка 39 · function

```
void AddExportsForChooser(const UChooserTable * Chooser,FWorkspaceOutlinerItemExports & Exports,FWorkspaceOutlinerItemExport ParentExport)
```

AST · строки 39–46

```
41 Перебор — for(const FInstancedStruct& ResultStruct : Chooser->ResultsStructs)
43   Вызывает AddExportForResult(ResultStruct, Exports, ParentExport)
45 Вызывает AddExportForResult(Chooser->FallbackResult, Exports, ParentExport)
```

<a id="sym-347305"></a>

## __anon0d5dfb090111::MakeParentExport

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/UAFAnimChooser.cpp, строка 50 · function

```
void __anon0d5dfb090111::MakeParentExport(UObject * Object,FWorkspaceOutlinerItemExport & RootExport,FWorkspaceOutlinerItemExport & Export)
```

AST · строки 50–63

```
52 Если (RootExport.GetTopLevelAssetPath() == Object)
54   Записывает в Export значение RootExport
56 Иначе
58   Объявляет — FWorkspaceOutlinerItemExport ParentExport;
59   Вызывает MakeParentExport(Object->GetOuter(), RootExport, ParentExport)
61   Записывает в Export значение FWorkspaceOutlinerItemExport(FName(Object->GetPathName()), ParentExport)
```

<a id="sym-347306"></a>

## UUAFAnimChooserTable::GetAssetRegistryTags

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/UAFAnimChooser.cpp, строка 67 · function

```
void UUAFAnimChooserTable::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 67–117

```
69 Вызывает Super::GetAssetRegistryTags(Context)
71 Ветка препроцессора — #if WITH_EDITOR
72   Объявляет — FWorkspaceOutlinerItemExports Exports;
74   Объявляет — FWorkspaceOutlinerItemExport& RootChooserAssetExport = Exports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(GetFName(), this));
76   Вызывает RootChooserAssetExport.GetData().InitializeAsScriptStruct(FUAFChooserOutlinerItemData::StaticStruct())
77   Объявляет — FUAFChooserOutlinerItemData& RootData = RootChooserAssetExport.GetData().GetMutable<FUAFChooserOutlinerItemData>();
78   Записывает в RootData.ObjectPath значение this
79   Записывает в RootData.bIsNestedObject значение false
81   Объявляет — FWorkspaceOutlinerItemExport RootChooserExportCopy = RootChooserAssetExport;
83   Объявляет — TArray<const UObject*> ExportedChoosers;
84   Вызывает AddExportsForChooser(this, Exports, RootChooserAssetExport)
87   Перебор — for (const UObject* NestedObject : NestedObjects)
89     Если (!ExportedChoosers.Contains(NestedObject))
91       Вызывает ExportedChoosers.Add(NestedObject)
93       Объявляет — FWorkspaceOutlinerItemExport ParentExport;
94       Вызывает MakeParentExport(NestedObject->GetOuter(), RootChooserExportCopy, ParentExport)
96       Объявляет — FWorkspaceOutlinerItemExport& ChooserAssetExport = Exports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(FName(NestedObject->GetPathName()), ParentExport));
97       Вызывает ChooserAssetExport.GetData().InitializeAsScriptStruct(FUAFChooserOutlinerItemData::StaticStruct())
98       Объявляет — FUAFChooserOutlinerItemData& ChooserData = ChooserAssetExport.GetData().GetMutable<FUAFChooserOutlinerItemData>();
99       Записывает в ChooserData.ObjectPath значение NestedObject
100       Записывает в ChooserData.bIsNestedObject значение true
102       Если (const UChooserTable* NestedChooser = Cast<UChooserTable>(NestedObject))
104         Вызывает AddExportsForChooser(NestedChooser, Exports, ChooserAssetExport)
106       Иначе
108         Записывает в ChooserData.bExternalAsset значение true
113   Объявляет — FString TagValue;
114   Вызывает FWorkspaceOutlinerItemExports::StaticStruct()->ExportText(TagValue, &Exports, nullptr, nullptr, PPF_None, nullptr)
115   Вызывает Context.AddTag(FAssetRegistryTag(UE::Workspace::ExportsWorkspaceItemsRegistryTag, TagValue, FAssetRegistryTag::TT_Hidden))
```

<a id="sym-347307"></a>

## FUAFGraphFactoryAsset_Chooser::GetObjectReferences

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Private/UAFGraphFactoryAsset_Chooser.cpp, строка 7 · function

```
void FUAFGraphFactoryAsset_Chooser::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

Передаёт управление OutReferencedObjects.Add с аргументами ChooserTable. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает OutReferencedObjects.Add(ChooserTable)
```

<a id="sym-347308"></a>

## FUAFChooserPlayerTraitSharedData::SetChooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Public/ChooserPlayerTraitData.h, строка 31 · function

```
void FUAFChooserPlayerTraitSharedData::SetChooser(const UUAFAnimChooserTable * InChooser)
```

Выполняет присваивание Chooser из InChooser. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в Chooser значение InChooser
```

<a id="sym-347309"></a>

## FUAFChooserPlayerTraitSharedData::SetEvaluationFrequency

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Public/ChooserPlayerTraitData.h, строка 36 · function

```
void FUAFChooserPlayerTraitSharedData::SetEvaluationFrequency(EChooserEvaluationFrequency InEvaluationFrequency)
```

Выполняет присваивание EvaluationFrequency из InEvaluationFrequency. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в EvaluationFrequency значение InEvaluationFrequency
```

<a id="sym-347310"></a>

## UUAFAnimChooserTable::UUAFAnimChooserTable

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Public/UAFAnimChooser.h, строка 15 · function

```
UUAFAnimChooserTable::UUAFAnimChooserTable()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-347311"></a>

## UUAFAnimChooserTable::GetAssetRegistryTags

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Public/UAFAnimChooser.h, строка 17 · prototype

```
void UUAFAnimChooserTable::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347306)

<a id="sym-347312"></a>

## FUAFGraphFactoryAsset_Chooser::FUAFGraphFactoryAsset_Chooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Public/UAFGraphFactoryAsset_Chooser.h, строка 18 · prototype

```
FUAFGraphFactoryAsset_Chooser::FUAFGraphFactoryAsset_Chooser()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347313"></a>

## FUAFGraphFactoryAsset_Chooser::FUAFGraphFactoryAsset_Chooser

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Public/UAFGraphFactoryAsset_Chooser.h, строка 19 · function

```
FUAFGraphFactoryAsset_Chooser::FUAFGraphFactoryAsset_Chooser(const UUAFAnimChooserTable * InChooserTable)
```

AST · строки 19–19

```
19 Инициализирует — : ChooserTable(InChooserTable)
19 Пустое тело функции.
```

<a id="sym-347314"></a>

## FUAFGraphFactoryAsset_Chooser::Validate

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Public/UAFGraphFactoryAsset_Chooser.h, строка 21 · function

```
bool FUAFGraphFactoryAsset_Chooser::Validate() const
```

Результат определяет оператор != для левого операнда ChooserTable и правого операнда nullptr.

AST · строки 21–21

```
21 Возвращает ChooserTable != nullptr
```

<a id="sym-347315"></a>

## FUAFGraphFactoryAsset_Chooser::GetObjectReferences

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooser/Public/UAFGraphFactoryAsset_Chooser.h, строка 23 · prototype

```
void FUAFGraphFactoryAsset_Chooser::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347307)

<a id="sym-347316"></a>

## UE::UAF::ChooserEditor::CreateUAFAnimNodeWidget

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/AnimNode/UAFAnimNodeWidget.cpp, строка 24 · function

```
TSharedRef<SWidget> UE::UAF::ChooserEditor::CreateUAFAnimNodeWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,UE::ChooserEditor::FChooserWidgetValueChanged ValueChanged)
```

AST · строки 24–100

```
26 Объявляет — Chooser::FAnimNodeResult* AnimNodeResult = static_cast<FAnimNodeResult*>(Value);
28 Объявляет — const FUAFAnimNodeData* AnimNodeData = AnimNodeResult->NodeData.Get().GetPtr();
30 Объявляет — UObject* Asset = nullptr;
32 Если (AnimNodeData)
34   Если (const IUAFAnimNodeDataHasAsset* HasAsset = AnimNodeData->GetInterface<IUAFAnimNodeDataHasAsset>())
36     Записывает в Asset значение HasAsset->GetAsset()
40 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
41 Вызывает AssetReferenceFilterContext.AddReferencingAssets({&TransactionObject, 1})
42 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
44 Возвращает SNew(SObjectPropertyEntryBox) .IsEnabled(!bReadOnly) .AllowedClass(UObject::StaticClass()) .OnShouldFilterAsset_Lambda([AssetReferenceFilter](const FAssetData& AssetData) { if (AssetReferenceFilter.IsValid()) { if (!AssetReferenceFilter->PassesFilter(AssetData)) { // filter out assets that can't be referenced due to to being in unrelated game feature plugins return true; } } if (const UClass* AssetClass = AssetData.GetClass()) { if (FUAFAnimNodeDataFactory::IsAssetRegistered(AssetClass)) { return false; } } return true; } ) .ObjectPath_Lambda([AnimNodeResult]() { if (const FUAFAnimNodeData* AnimNodeData = AnimNodeResult->NodeData.Get().GetPtr()) { if (const IUAFAnimNodeDataHasAsset* HasAsset = AnimNodeData->GetInterface<IUAFAnimNodeDataHasAsset>()) { if (UObject* Asset = HasAsset->GetAsset()) { return Asset->GetPathName(); } } } return FString(); }) .bOnlyRecognizeOnDragEnter(true) .OnObjectChanged_Lambda([TransactionObject, AnimNodeResult, ValueChanged](const FAssetData& AssetData) { const FScopedTransaction Transaction(LOCTEXT("Edit Asset", "Edit Asset")); TransactionObject->Modify(true); UObject* Asset = AssetData.GetAsset(); if (Asset) { AnimNodeResult->NodeData.SetBase(FUAFAnimNodeDataFactory::CreateUAFAnimNodeDataFromObject(Asset)); } else { AnimNodeResult->NodeData.SetBase(TInstancedStruct<FUAFAnimNodeData>()); } ValueChanged.ExecuteIfBound(); TransactionObject->PostEditChange(); })
```

<a id="sym-347317"></a>

## UE::UAF::ChooserEditor::CreateUAFAnimNodeWidget::__anona3ff37010102

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/AnimNode/UAFAnimNodeWidget.cpp, строка 48 · function

```
UE::UAF::ChooserEditor::CreateUAFAnimNodeWidget::__anona3ff37010102(const FAssetData& AssetData)
```

Лямбда AST · строки 48–65

```
47 Захват лямбды — [AssetReferenceFilter]
49 Если (AssetReferenceFilter.IsValid())
51   Если (!AssetReferenceFilter->PassesFilter(AssetData))
54     Возвращает true
57 Если (const UClass* AssetClass = AssetData.GetClass())
59   Если (FUAFAnimNodeDataFactory::IsAssetRegistered(AssetClass))
61     Возвращает false
64 Возвращает true
```

<a id="sym-347318"></a>

## UE::UAF::ChooserEditor::CreateUAFAnimNodeWidget::__anona3ff37010202

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/AnimNode/UAFAnimNodeWidget.cpp, строка 68 · function

```
UE::UAF::ChooserEditor::CreateUAFAnimNodeWidget::__anona3ff37010202()
```

Лямбда AST · строки 68–80

```
67 Захват лямбды — [AnimNodeResult]
69 Если (const FUAFAnimNodeData* AnimNodeData = AnimNodeResult->NodeData.Get().GetPtr())
71   Если (const IUAFAnimNodeDataHasAsset* HasAsset = AnimNodeData->GetInterface<IUAFAnimNodeDataHasAsset>())
73     Если (UObject* Asset = HasAsset->GetAsset())
75       Возвращает Asset->GetPathName()
79 Возвращает FString()
```

<a id="sym-347319"></a>

## UE::UAF::ChooserEditor::CreateUAFAnimNodeWidget::__anona3ff37010302

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/AnimNode/UAFAnimNodeWidget.cpp, строка 83 · function

```
UE::UAF::ChooserEditor::CreateUAFAnimNodeWidget::__anona3ff37010302(const FAssetData& AssetData)
```

Лямбда AST · строки 83–99

```
82 Захват лямбды — [TransactionObject, AnimNodeResult, ValueChanged]
84 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Asset", "Edit Asset"));
85 Вызывает TransactionObject->Modify(true)
86 Объявляет — UObject* Asset = AssetData.GetAsset();
88 Если (Asset)
90   Вызывает AnimNodeResult->NodeData.SetBase(FUAFAnimNodeDataFactory::CreateUAFAnimNodeDataFromObject(Asset))
92 Иначе
94   Вызывает AnimNodeResult->NodeData.SetBase(TInstancedStruct<FUAFAnimNodeData>())
97 Вызывает ValueChanged.ExecuteIfBound()
98 Вызывает TransactionObject->PostEditChange()
```

<a id="sym-347320"></a>

## UE::UAF::ChooserEditor::RegisterChooserAnimNodeWidgets

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/AnimNode/UAFAnimNodeWidget.cpp, строка 102 · function

```
void UE::UAF::ChooserEditor::RegisterChooserAnimNodeWidgets()
```

AST · строки 102–105

```
104 Вызывает UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator(Chooser::FAnimNodeResult::StaticStruct(), CreateUAFAnimNodeWidget)
```

<a id="sym-347321"></a>

## UE::UAF::ChooserEditor::RegisterChooserAnimNodeWidgets

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/AnimNode/UAFAnimNodeWidget.h, строка 7 · prototype

```
void UE::UAF::ChooserEditor::RegisterChooserAnimNodeWidgets()
```

[Разбор связанной реализации](symbols-0348.md#sym-347320)

<a id="sym-347322"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetDisplayString

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.cpp, строка 22 · function

```
FString UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetDisplayString(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 22–42

```
24 Если (const FUAFChooserOutlinerItemData* Data = Export.GetData().GetPtr<FUAFChooserOutlinerItemData>())
26   Если (Data->bIsNestedObject)
28     Объявляет — FString ObjectName = Data->ObjectPath.GetSubPathString();
29     Объявляет — int32 DotIndex = INDEX_NONE;
30     Если (ObjectName.FindLastChar('.', DotIndex))
32       Вызывает ObjectName.RightChopInline(DotIndex + 1)
34     Возвращает ObjectName
36   Иначе
38     Возвращает Data->ObjectPath.GetAssetName()
41 Возвращает ""
```

<a id="sym-347323"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetItemColor

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.cpp, строка 44 · function

```
FSlateColor UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetItemColor(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 44–56

```
46 Если (const FUAFChooserOutlinerItemData* Data = Export.GetData().GetPtr<FUAFChooserOutlinerItemData>())
48   Если (Data->bIsNestedObject)
50     Возвращает EStyleColor::AccentPink
52   Возвращает EStyleColor::AccentBlue
55 Возвращает FSlateColor::UseForeground()
```

<a id="sym-347324"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.cpp, строка 58 · function

```
const FSlateBrush * UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 58–70

```
60 Если (const FUAFChooserOutlinerItemData* Data = Export.GetData().GetPtr<FUAFChooserOutlinerItemData>())
62   Если (Data->bIsNestedObject)
64     Возвращает UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.NestedChooserIcon")
66   Возвращает UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.ChooserTableIconSmall")
69 Возвращает nullptr
```

<a id="sym-347325"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.cpp, строка 72 · function

```
bool UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

AST · строки 72–105

```
74 Объявляет — const UWorkspaceItemMenuContext* WorkspaceItemContext = ToolMenuContext.FindContext<UWorkspaceItemMenuContext>();
75 Объявляет — const UAssetEditorToolkitMenuContext* AssetEditorContext = ToolMenuContext.FindContext<UAssetEditorToolkitMenuContext>();
76 Если (WorkspaceItemContext && AssetEditorContext)
78   Если (const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorContext->Toolkit.Pin()))
80     Объявляет — const uint32 NumSelectedExports = WorkspaceItemContext->SelectedExports.Num();
81     Если (NumSelectedExports == 1)
83       Объявляет — const FWorkspaceOutlinerItemExport& SelectedExport = WorkspaceItemContext->SelectedExports[0].GetResolvedExport();
85       Если (const FUAFChooserOutlinerItemData* Data = SelectedExport.GetData().GetPtr<FUAFChooserOutlinerItemData>())
87         Если (Data->bExternalAsset)
89           Если (UObject* Object = Data->ObjectPath.TryLoad())
91             Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
94         Иначе
96           Вызывает WorkspaceEditor->OpenExports({SelectedExport})
98         Возвращает true
104 Возвращает false
```

<a id="sym-347326"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::CanDelete

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.cpp, строка 107 · function

```
bool UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::CanDelete(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 107–115

```
109 Если (const FUAFChooserOutlinerItemData* Data = Export.GetData().GetPtr<FUAFChooserOutlinerItemData>())
111   Возвращает Data->bIsNestedObject
114 Возвращает false
```

<a id="sym-347327"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::Delete

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.cpp, строка 117 · function

```
void UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::Delete(TConstArrayView<FWorkspaceOutlinerItemExport> Exports) const
```

AST · строки 117–155

```
119 Объявляет — TArray<UObject*> ModifiedAssets;
121 Объявляет — FScopedTransaction Transaction(LOCTEXT("Delete Nested Chooser(s)", "Delete Nested Chooser(s)"));
123 Перебор — for(const FWorkspaceOutlinerItemExport& Export : Exports)
125   Если (const FUAFChooserOutlinerItemData* Data = Export.GetData().GetPtr<FUAFChooserOutlinerItemData>())
127     Если (Data->bIsNestedObject)
129       Если (UObject* Object = Data->ObjectPath.ResolveObject())
131         Если (UChooserTable* Chooser = Cast<UChooserTable>(Object))
133           Объявляет — UChooserTable* RootChooser = Chooser->GetRootChooser();
134           Вызывает RootChooser->DeleteNestedChooser(Chooser)
135           Вызывает ModifiedAssets.AddUnique(RootChooser)
137         Иначе
137           Если (UChooserTable* RootChooser = Cast<UChooserTable>(Object->GetOuter()))
139             Вызывает RootChooser->DeleteNestedObject(Object)
140             Вызывает ModifiedAssets.AddUnique(RootChooser)
148 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
150   Перебор — for(UObject* Asset : ModifiedAssets)
152     Вызывает AssetRegistry->AssetUpdateTags(Asset, EAssetRegistryTagsCaller::Fast)
```

<a id="sym-347328"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::CanRename

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.cpp, строка 157 · function

```
bool UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::CanRename(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 157–165

```
159 Если (const FUAFChooserOutlinerItemData* Data = Export.GetData().GetPtr<FUAFChooserOutlinerItemData>())
161   Возвращает Data->bIsNestedObject
164 Возвращает false
```

<a id="sym-347329"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::Rename

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.cpp, строка 168 · function

```
void UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::Rename(const FWorkspaceOutlinerItemExport & Export,const FText & InName) const
```

AST · строки 168–202

```
170 Если (const FUAFChooserOutlinerItemData* Data = Export.GetData().GetPtr<FUAFChooserOutlinerItemData>())
172   Если (Data->bIsNestedObject)
174     Если (UObject* NestedObject = Cast<UObject>(Data->ObjectPath.ResolveObject()))
176       Если (NestedObject->GetName() != InName.ToString())
178         Объявляет — FScopedTransaction Transaction(LOCTEXT("Rename Nested Object", "Rename Nested Object"));
180         Вызывает NestedObject->Modify()
181         Вызывает NestedObject->Rename(*InName.ToString())
183         Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
185           Если (UChooserTable* NestedChooser = Cast<UChooserTable>(NestedObject))
187             Вызывает AssetRegistry->AssetUpdateTags(NestedChooser->GetRootChooser(), EAssetRegistryTagsCaller::Fast)
189           Иначе
191             Вызывает AssetRegistry->AssetUpdateTags(NestedObject->GetOuter(), EAssetRegistryTagsCaller::Fast)
195         Вызывает NestedObject->PostEditChange()
```

<a id="sym-347330"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::ValidateName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.cpp, строка 204 · function

```
bool UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::ValidateName(const FWorkspaceOutlinerItemExport & Export,const FText & InName,FText & OutErrorMessage) const
```

AST · строки 204–239

```
206 Если (const FUAFChooserOutlinerItemData* Data = Export.GetData().GetPtr<FUAFChooserOutlinerItemData>())
208   Если (Data->bIsNestedObject)
210     Если (UObject* Object = Cast<UObject>(Data->ObjectPath.ResolveObject()))
212       Объявляет — FString StringName = InName.ToString();
213       Если (Object->GetName() == InName.ToString())
216         Возвращает true
218       Иначе
218         Если (UObject* Outer = Object->GetOuter())
220           Если (UObject* ExistingNestedObject = FindObject<UObject>(Outer, *StringName))
222             Записывает в OutErrorMessage значение LOCTEXT("SameNameError", "Another Nested Object by this name already exists")
223             Возвращает false
225           Иначе
227             Если (!FName(InName.ToString()).IsValidObjectName(OutErrorMessage))
229               Возвращает false
233       Возвращает true
238 Возвращает false
```

<a id="sym-347331"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::~FChooserOutlinerItemDetails

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 12 · prototype

```
UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::~FChooserOutlinerItemDetails()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347332"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetDisplayString

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 14 · prototype

```
FString UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetDisplayString(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347322)

<a id="sym-347333"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetItemColor

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 15 · prototype

```
FSlateColor UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetItemColor(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347323)

<a id="sym-347334"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 16 · prototype

```
const FSlateBrush * UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347324)

<a id="sym-347335"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 17 · prototype

```
bool UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347325)

<a id="sym-347336"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::CanDelete

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 18 · prototype

```
bool UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::CanDelete(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347326)

<a id="sym-347337"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::Delete

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 19 · prototype

```
void UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::Delete(TConstArrayView<FWorkspaceOutlinerItemExport> Exports) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347327)

<a id="sym-347338"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::CanRename

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 20 · prototype

```
bool UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::CanRename(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347328)

<a id="sym-347339"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::Rename

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 21 · prototype

```
void UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::Rename(const FWorkspaceOutlinerItemExport & Export,const FText & InName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347329)

<a id="sym-347340"></a>

## UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::ValidateName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/ChooserOutlinerItemDetails.h, строка 22 · prototype

```
bool UE::UAF::ChooserEditor::FChooserOutlinerItemDetails::ValidateName(const FWorkspaceOutlinerItemExport & Export,const FText & InName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347330)

<a id="sym-347341"></a>

## FUAFAnimationChooserInitializer::InitializeSignature

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFAnimationChooserInitializer.cpp, строка 11 · function

```
void FUAFAnimationChooserInitializer::InitializeSignature(UChooserSignature * Chooser) const
```

AST · строки 11–23

```
13 Вызывает Chooser->ContextData.SetNum(2)
14 Вызывает Chooser->ContextData[0].InitializeAs(FUAFSharedVariablesContext::StaticStruct())
15 Объявляет — FUAFSharedVariablesContext& UAFVariablesData = Chooser->ContextData[0].GetMutable<FUAFSharedVariablesContext>();
16 Записывает в UAFVariablesData.SharedVariablesAssets значение SharedVariablesAssets
17 Записывает в UAFVariablesData.Direction значение EContextObjectDirection::ReadWrite
19 Вызывает Chooser->ContextData[1].InitializeAs(FContextObjectTypeStruct::StaticStruct())
20 Объявляет — FContextObjectTypeStruct& StructData = Chooser->ContextData[1].GetMutable<FContextObjectTypeStruct>();
21 Записывает в StructData.Struct значение FUAFChooserPlayerSettings::StaticStruct()
22 Записывает в StructData.Direction значение EContextObjectDirection::Write
```

<a id="sym-347342"></a>

## FUAFAnimationChooserInitializer::OverrideClass

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFAnimationChooserInitializer.cpp, строка 25 · function

```
UClass * FUAFAnimationChooserInitializer::OverrideClass(UClass * Class) const
```

AST · строки 25–32

```
27 Если (Class == UChooserTable::StaticClass())
29   Возвращает UUAFAnimChooserTable::StaticClass()
31 Возвращает Class
```

<a id="sym-347343"></a>

## FUAFAnimationChooserInitializer::InitializeSignature

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFAnimationChooserInitializer.h, строка 13 · prototype

```
void FUAFAnimationChooserInitializer::InitializeSignature(UChooserSignature * Chooser) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347341)

<a id="sym-347344"></a>

## FUAFAnimationChooserInitializer::OverrideClass

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFAnimationChooserInitializer.h, строка 14 · prototype

```
UClass * FUAFAnimationChooserInitializer::OverrideClass(UClass * Class) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347342)

<a id="sym-347345"></a>

## UUAFChooserEditorMode::UUAFChooserEditorMode

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.cpp, строка 16 · function

```
UUAFChooserEditorMode::UUAFChooserEditorMode()
```

AST · строки 16–22

```
18 Записывает в Info значение FEditorModeInfo(UUAFChooserEditorMode::EM_UAFChooser, LOCTEXT("UAFChooserEditorModeName", "UAFChooserEditorMode"), FSlateIcon(), false)
```

<a id="sym-347346"></a>

## UUAFChooserEditorMode::Enter

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.cpp, строка 24 · function

```
void UUAFChooserEditorMode::Enter()
```

Передаёт управление Super::Enter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Super::Enter()
```

<a id="sym-347347"></a>

## UUAFChooserEditorMode::Exit

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.cpp, строка 30 · function

```
void UUAFChooserEditorMode::Exit()
```

AST · строки 30–39

```
32 Если (Toolkit.IsValid())
34   Вызывает FToolkitManager::Get().CloseToolkit(Toolkit.ToSharedRef())
35   Вызывает Toolkit.Reset()
38 Вызывает Super::Exit()
```

<a id="sym-347348"></a>

## UUAFChooserEditorMode::CreateToolkit

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.cpp, строка 41 · function

```
void UUAFChooserEditorMode::CreateToolkit()
```

AST · строки 41–44

```
43 Записывает в Toolkit значение MakeShareable(new FUAFChooserEditorModeToolkit(this))
```

<a id="sym-347349"></a>

## UUAFChooserEditorMode::BindCommands

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.cpp, строка 46 · function

```
void UUAFChooserEditorMode::BindCommands()
```

AST · строки 46–51

```
47 Пустое тело функции.
```

<a id="sym-347350"></a>

## UUAFChooserEditorMode::UUAFChooserEditorMode

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.h, строка 21 · prototype

```
UUAFChooserEditorMode::UUAFChooserEditorMode()
```

[Разбор связанной реализации](symbols-0348.md#sym-347345)

<a id="sym-347351"></a>

## UUAFChooserEditorMode::Enter

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.h, строка 23 · prototype

```
void UUAFChooserEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0348.md#sym-347346)

<a id="sym-347352"></a>

## UUAFChooserEditorMode::Exit

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.h, строка 24 · prototype

```
void UUAFChooserEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0348.md#sym-347347)

<a id="sym-347353"></a>

## UUAFChooserEditorMode::CreateToolkit

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.h, строка 25 · prototype

```
void UUAFChooserEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0348.md#sym-347348)

<a id="sym-347354"></a>

## UUAFChooserEditorMode::BindCommands

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorMode.h, строка 26 · prototype

```
void UUAFChooserEditorMode::BindCommands()
```

[Разбор связанной реализации](symbols-0348.md#sym-347349)

<a id="sym-347355"></a>

## FUAFChooserEditorModeToolkit::FUAFChooserEditorModeToolkit

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.cpp, строка 21 · function

```
FUAFChooserEditorModeToolkit::FUAFChooserEditorModeToolkit(UUAFChooserEditorMode * InEditorMode)
```

AST · строки 21–24

```
22 Инициализирует — : WeakEditorMode(InEditorMode)
23 Пустое тело функции.
```

<a id="sym-347356"></a>

## FUAFChooserEditorModeToolkit::Init

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.cpp, строка 26 · function

```
void FUAFChooserEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

Передаёт управление FModeToolkit::Init с аргументами InitToolkitHost, InOwningMode. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
```

<a id="sym-347357"></a>

## FUAFChooserEditorModeToolkit::GetToolkitFName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.cpp, строка 31 · function

```
FName FUAFChooserEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "UAFChooserMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FName("UAFChooserMode")
```

<a id="sym-347358"></a>

## FUAFChooserEditorModeToolkit::GetBaseToolkitName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.cpp, строка 36 · function

```
FText FUAFChooserEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "UAF Chooser Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("ToolkitName", "UAF Chooser Mode")
```

<a id="sym-347359"></a>

## FUAFChooserEditorModeToolkit::ShutdownUI

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.cpp, строка 42 · function

```
void FUAFChooserEditorModeToolkit::ShutdownUI()
```

Передаёт управление FModeToolkit::ShutdownUI без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает FModeToolkit::ShutdownUI()
```

<a id="sym-347360"></a>

## FUAFChooserEditorModeToolkit::FUAFChooserEditorModeToolkit

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.h, строка 12 · prototype

```
FUAFChooserEditorModeToolkit::FUAFChooserEditorModeToolkit(UUAFChooserEditorMode * InEditorMode)
```

[Разбор связанной реализации](symbols-0348.md#sym-347355)

<a id="sym-347361"></a>

## FUAFChooserEditorModeToolkit::GetToolkitFName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.h, строка 15 · prototype

```
FName FUAFChooserEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347357)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-347362"></a>

## FUAFChooserEditorModeToolkit::GetBaseToolkitName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.h, строка 16 · prototype

```
FText FUAFChooserEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347358)

<a id="sym-347363"></a>

## FUAFChooserEditorModeToolkit::Init

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.h, строка 18 · prototype

```
void FUAFChooserEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0348.md#sym-347356)

<a id="sym-347364"></a>

## FUAFChooserEditorModeToolkit::ShutdownUI

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModeToolkit.h, строка 19 · prototype

```
void FUAFChooserEditorModeToolkit::ShutdownUI()
```

[Разбор связанной реализации](symbols-0348.md#sym-347359)

<a id="sym-347365"></a>

## UE::UAF::ChooserEditor::MakeParentExport

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 33 · function

```
void UE::UAF::ChooserEditor::MakeParentExport(UObject * Object,FWorkspaceOutlinerItemExport & RootExport,FWorkspaceOutlinerItemExport & Export)
```

AST · строки 33–46

```
35 Если (RootExport.GetTopLevelAssetPath() == Object)
37   Записывает в Export значение RootExport
39 Иначе
41   Объявляет — FWorkspaceOutlinerItemExport ParentExport;
42   Вызывает MakeParentExport(Object->GetOuter(), RootExport, ParentExport)
44   Записывает в Export значение FWorkspaceOutlinerItemExport(FName(Object->GetPathName()), ParentExport)
```

<a id="sym-347366"></a>

## UE::UAF::ChooserEditor::MakeChooserExport

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 49 · function

```
void UE::UAF::ChooserEditor::MakeChooserExport(UChooserTable * Chooser,FWorkspaceOutlinerItemExport & OutExport)
```

AST · строки 49–64

```
51 Объявляет — FWorkspaceOutlinerItemExport RootChooserAssetExport(FWorkspaceOutlinerItemExport(Chooser->GetRootChooser()->GetFName(), Chooser->GetRootChooser()));
53 Если (Chooser == Chooser->GetRootChooser())
55   Записывает в OutExport значение RootChooserAssetExport
57 Иначе
59   Объявляет — FWorkspaceOutlinerItemExport ParentExport;
60   Вызывает MakeParentExport(Chooser->GetOuter(), RootChooserAssetExport, ParentExport)
62   Записывает в OutExport значение FWorkspaceOutlinerItemExport(FName(Chooser->GetPathName()), ParentExport)
```

<a id="sym-347367"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 66 · function

```
void UE::UAF::ChooserEditor::FModule::StartupModule()
```

AST · строки 66–220

```
68 Вызывает RegisterChooserWidgets()
69 Вызывает RegisterChooserAnimNodeWidgets()
70 Вызывает RegisterVariableMenus()
72 Записывает в ChooserClassPath значение FUAFAnimNodeDataFactory::RegisterAsset<Chooser::FUAFChooserPlayerNodeData, UUAFAnimChooserTable>( [](UUAFAnimChooserTable* Chooser) { Chooser::FUAFChooserPlayerNodeData ChooserPlayer; ChooserPlayer.Chooser = Chooser; return ChooserPlayer; })
80 Объявляет — Editor::IAnimNextEditorModule& AnimNextEditorModule = FModuleManager::Get().LoadModuleChecked<Editor::IAnimNextEditorModule>("UAFEditor");
81 Вызывает AnimNextEditorModule.AddWorkspaceSupportedAssetClass(UUAFAnimChooserTable::StaticClass()->GetClassPathName())
83 Объявляет — Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
85 Объявляет — Workspace::FObjectDocumentArgs ChooserDocumentArgs( Workspace::FOnMakeDocumentWidget::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext)-> TSharedRef<SWidget> { UObject* Object = InContext.Document.Object; if(const FUAFChooserOutlinerItemData* ItemData = InContext.Document.Export.GetData().GetPtr<FUAFChooserOutlinerItemData>()) { if(UObject* LoadedObject = ItemData->ObjectPath.TryLoad()) { Object = LoadedObject; } } if (UChooserTable* Chooser = Cast<UChooserTable>(Object)) { TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor; UE::ChooserEditor::IChooserEditorModule& ChooserEditorModule = FModuleManager::Get().LoadModuleChecked<UE::ChooserEditor::IChooserEditorModule>("ChooserEditor"); TSharedPtr<UE::ChooserEditor::IChooserTableViewModel> Model = ChooserEditorModule.CreateChooserTableViewModel(Chooser); Model->SetOpenObjectDelegate(UE::ChooserEditor::FOpenObject::CreateLambda([WeakWorkspaceEditor](UObject* Object) { if (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin()) { if (UChooserTable* Chooser = Cast<UChooserTable>(Object)) { FWorkspaceOutlinerItemExport ChooserAssetExport; MakeChooserExport(Chooser, ChooserAssetExport); SharedWorkspaceEditor->OpenExports({ChooserAssetExport}); } } } )); if(!InContext.WorkspaceEditor->GetEditorModeManager().IsModeActive(UUAFChooserEditorMode::EM_UAFChooser)) { InContext.WorkspaceEditor->GetEditorModeManager().ActivateMode(UUAFChooserEditorMode::EM_UAFChooser); } FEdMode* EditorMode = InContext.WorkspaceEditor->GetEditorModeManager().GetActiveMode(UUAFChooserEditorMode::EM_UAFChooser); TSharedPtr<SWidget> ChooserTableView = ChooserEditorModule.CreateChooserTableView(Model, InContext.WorkspaceEditor->GetToolkitCommands()); Model->RegisterMenus(InContext.WorkspaceEditor->GetToolkitCommands()); TSharedPtr<IDetailsView> DetailsView = InContext.WorkspaceEditor->GetDetailsView(); Model->SetShowDetailsDelegate(UE::ChooserEditor::FShowDetails::CreateLambda([DetailsViewWeakPtr = DetailsView.ToWeakPtr()](const TArray<UObject*>& Objects) { if (TSharedPtr<IDetailsView> Details = DetailsViewWeakPtr.Pin()) { Details->SetObjects(Objects, true); } })); Model->RefreshAll(); FToolMenuContext MenuContext; // FAssetEditorToolkit::InitToolMenuContext(MenuContext); UChooserEditorToolMenuContext* Context = NewObject<UChooserEditorToolMenuContext>(); Context->ViewModel = Model; MenuContext.AddObject(Context); MenuContext.AppendCommandList(InContext.WorkspaceEditor->GetToolkitCommands()); return SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ UToolMenus::Get()->GenerateWidget(UE::ChooserEditor::IChooserTableViewModel::ChooserToolbarName, MenuContext) ] + SVerticalBox::Slot() [ ChooserTableView.ToSharedRef() ]; } return SNullWidget::NullWidget; } ), Workspace::WorkspaceTabs::TopMiddleDocumentArea );
163 Записывает в ChooserDocumentArgs.OnGetTabName значение Workspace::FOnGetTabName::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext) { if (UChooserTable* Chooser = InContext.Document.GetTypedObject<UChooserTable>()) { return FText::FromName(Chooser->GetFName()); } else { return LOCTEXT("ChooserTable", "ChooserTable"); } })
175 Записывает в ChooserDocumentArgs.DocumentEditorMode значение UUAFChooserEditorMode::EM_UAFChooser
177 Записывает в ChooserDocumentArgs.OnGetDocumentBreadcrumbTrail значение Workspace::FOnGetDocumentBreadcrumbTrail::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, TArray<TSharedPtr<Workspace::FWorkspaceBreadcrumb>>& OutBreadcrumbs) { if (UChooserTable* Chooser = InContext.Document.GetTypedObject<UChooserTable>()) { while (Chooser) { const TSharedPtr<Workspace::FWorkspaceBreadcrumb>& GraphCrumb = OutBreadcrumbs.Add_GetRef(MakeShared<Workspace::FWorkspaceBreadcrumb>()); GraphCrumb->OnGetLabel = Workspace::FWorkspaceBreadcrumb::FOnGetBreadcrumbLabel::CreateLambda([ChooserName = Chooser->GetFName()]{ return FText::FromName(ChooserName); }); GraphCrumb->CanSave = Workspace::FWorkspaceBreadcrumb::FCanSaveBreadcrumb::CreateLambda( [Chooser] { return Chooser->GetPackage()->IsDirty(); } ); TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor; GraphCrumb->OnClicked = Workspace::FWorkspaceBreadcrumb::FOnBreadcrumbClicked::CreateLambda( [WeakWorkspaceEditor, Chooser] { if (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin()) { FWorkspaceOutlinerItemExport ChooserAssetExport; MakeChooserExport(Chooser, ChooserAssetExport); SharedWorkspaceEditor->OpenExports({ChooserAssetExport}); } } ); Chooser = Cast<UChooserTable>(Chooser->GetOuter()); } } })
210 Записывает в ChooserDocumentArgs.OnGetTabIcon значение Workspace::FOnGetTabIcon::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext) { return UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.ChooserTableIconSmall"); })
215 Вызывает WorkspaceEditorModule.RegisterObjectDocumentType(UChooserTable::StaticClass()->GetClassPathName(), ChooserDocumentArgs)
216 Вызывает WorkspaceEditorModule.RegisterObjectDocumentType(UUAFAnimChooserTable::StaticClass()->GetClassPathName(), ChooserDocumentArgs)
218 Объявляет — TSharedPtr<FChooserOutlinerItemDetails> ChooserItemDetails = MakeShareable<FChooserOutlinerItemDetails>(new FChooserOutlinerItemDetails());
219 Вызывает WorkspaceEditorModule.RegisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FUAFChooserOutlinerItemData::StaticStruct()->GetFName()), StaticCastSharedPtr<UE::Workspace::IWorkspaceOutlinerItemDetails>(ChooserItemDetails))
```

<a id="sym-347368"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980102

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 74 · function

```
UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980102(UUAFAnimChooserTable* Chooser)
```

Лямбда AST · строки 74–78

```
73 Захват лямбды — []
75 Объявляет — Chooser::FUAFChooserPlayerNodeData ChooserPlayer;
76 Записывает в ChooserPlayer.Chooser значение Chooser
77 Возвращает ChooserPlayer
```

<a id="sym-347369"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980202

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 87 · function

```
TSharedRef<SWidget> UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980202(const Workspace::FWorkspaceEditorContext& InContext)
```

Лямбда AST · строки 87–160

```
86 Захват лямбды — []
88 Объявляет — UObject* Object = InContext.Document.Object;
89 Если (const FUAFChooserOutlinerItemData* ItemData = InContext.Document.Export.GetData().GetPtr<FUAFChooserOutlinerItemData>())
91   Если (UObject* LoadedObject = ItemData->ObjectPath.TryLoad())
93     Записывает в Object значение LoadedObject
98 Если (UChooserTable* Chooser = Cast<UChooserTable>(Object))
100   Объявляет — TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor;
101   Объявляет — UE::ChooserEditor::IChooserEditorModule& ChooserEditorModule = FModuleManager::Get().LoadModuleChecked<UE::ChooserEditor::IChooserEditorModule>("ChooserEditor");
102   Объявляет — TSharedPtr<UE::ChooserEditor::IChooserTableViewModel> Model = ChooserEditorModule.CreateChooserTableViewModel(Chooser);
103   Вызывает Model->SetOpenObjectDelegate(UE::ChooserEditor::FOpenObject::CreateLambda([WeakWorkspaceEditor](UObject* Object) { if (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin()) { if (UChooserTable* Chooser = Cast<UChooserTable>(Object)) { FWorkspaceOutlinerItemExport ChooserAssetExport; MakeChooserExport(Chooser, ChooserAssetExport); SharedWorkspaceEditor->OpenExports({ChooserAssetExport}); } } } ))
117   Если (!InContext.WorkspaceEditor->GetEditorModeManager().IsModeActive(UUAFChooserEditorMode::EM_UAFChooser))
119     Вызывает InContext.WorkspaceEditor->GetEditorModeManager().ActivateMode(UUAFChooserEditorMode::EM_UAFChooser)
122   Объявляет — FEdMode* EditorMode = InContext.WorkspaceEditor->GetEditorModeManager().GetActiveMode(UUAFChooserEditorMode::EM_UAFChooser);
124   Объявляет — TSharedPtr<SWidget> ChooserTableView = ChooserEditorModule.CreateChooserTableView(Model, InContext.WorkspaceEditor->GetToolkitCommands());
126   Вызывает Model->RegisterMenus(InContext.WorkspaceEditor->GetToolkitCommands())
128   Объявляет — TSharedPtr<IDetailsView> DetailsView = InContext.WorkspaceEditor->GetDetailsView();
130   Вызывает Model->SetShowDetailsDelegate(UE::ChooserEditor::FShowDetails::CreateLambda([DetailsViewWeakPtr = DetailsView.ToWeakPtr()](const TArray<UObject*>& Objects) { if (TSharedPtr<IDetailsView> Details = DetailsViewWeakPtr.Pin()) { Details->SetObjects(Objects, true); } }))
138   Вызывает Model->RefreshAll()
140   Объявляет — FToolMenuContext MenuContext;
142   Объявляет — UChooserEditorToolMenuContext* Context = NewObject<UChooserEditorToolMenuContext>();
143   Записывает в Context->ViewModel значение Model
144   Вызывает MenuContext.AddObject(Context)
146   Вызывает MenuContext.AppendCommandList(InContext.WorkspaceEditor->GetToolkitCommands())
148   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ UToolMenus::Get()->GenerateWidget(UE::ChooserEditor::IChooserTableViewModel::ChooserToolbarName, MenuContext) ] + SVerticalBox::Slot() [ ChooserTableView.ToSharedRef() ]
159 Возвращает SNullWidget::NullWidget
```

<a id="sym-347370"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980202::__anond4f9fe980302

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 104 · function

```
UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980202::__anond4f9fe980302(UObject* Object)
```

Лямбда AST · строки 104–114

```
103 Захват лямбды — [WeakWorkspaceEditor]
105 Если (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin())
107   Если (UChooserTable* Chooser = Cast<UChooserTable>(Object))
109     Объявляет — FWorkspaceOutlinerItemExport ChooserAssetExport;
110     Вызывает MakeChooserExport(Chooser, ChooserAssetExport)
111     Вызывает SharedWorkspaceEditor->OpenExports({ChooserAssetExport})
```

<a id="sym-347371"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980202::__anond4f9fe980402

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 131 · function

```
UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980202::__anond4f9fe980402(const TArray<UObject*>& Objects)
```

Лямбда AST · строки 131–136

```
130 Захват лямбды — [DetailsViewWeakPtr = DetailsView.ToWeakPtr()]
132 Если (TSharedPtr<IDetailsView> Details = DetailsViewWeakPtr.Pin())
134   Вызывает Details->SetObjects(Objects, true)
```

<a id="sym-347372"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980502

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 164 · function

```
UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980502(const Workspace::FWorkspaceEditorContext& InContext)
```

Лямбда AST · строки 164–173

```
163 Захват лямбды — []
165 Если (UChooserTable* Chooser = InContext.Document.GetTypedObject<UChooserTable>())
167   Возвращает FText::FromName(Chooser->GetFName())
169 Иначе
171   Возвращает LOCTEXT("ChooserTable", "ChooserTable")
```

<a id="sym-347373"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980602

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 178 · function

```
UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980602(const Workspace::FWorkspaceEditorContext& InContext, TArray<TSharedPtr<Workspace::FWorkspaceBreadcrumb>>& OutBreadcrumbs)
```

Лямбда AST · строки 178–208

```
177 Захват лямбды — []
179 Если (UChooserTable* Chooser = InContext.Document.GetTypedObject<UChooserTable>())
181   Цикл с условием — while (Chooser)
183     Объявляет — const TSharedPtr<Workspace::FWorkspaceBreadcrumb>& GraphCrumb = OutBreadcrumbs.Add_GetRef(MakeShared<Workspace::FWorkspaceBreadcrumb>());
184     Записывает в GraphCrumb->OnGetLabel значение Workspace::FWorkspaceBreadcrumb::FOnGetBreadcrumbLabel::CreateLambda([ChooserName = Chooser->GetFName()]{ return FText::FromName(ChooserName); })
186     Записывает в GraphCrumb->CanSave значение Workspace::FWorkspaceBreadcrumb::FCanSaveBreadcrumb::CreateLambda( [Chooser] { return Chooser->GetPackage()->IsDirty(); } )
193     Объявляет — TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor;
194     Записывает в GraphCrumb->OnClicked значение Workspace::FWorkspaceBreadcrumb::FOnBreadcrumbClicked::CreateLambda( [WeakWorkspaceEditor, Chooser] { if (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin()) { FWorkspaceOutlinerItemExport ChooserAssetExport; MakeChooserExport(Chooser, ChooserAssetExport); SharedWorkspaceEditor->OpenExports({ChooserAssetExport}); } } )
205     Записывает в Chooser значение Cast<UChooserTable>(Chooser->GetOuter())
```

<a id="sym-347374"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980602::__anond4f9fe980702

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 184 · function

```
UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980602::__anond4f9fe980702
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — [ChooserName = Chooser->GetFName()]
184 Возвращает FText::FromName(ChooserName)
```

<a id="sym-347375"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980602::__anond4f9fe980802

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 188 · function

```
UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980602::__anond4f9fe980802
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [Chooser]
189 Возвращает Chooser->GetPackage()->IsDirty()
```

<a id="sym-347376"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980602::__anond4f9fe980902

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 196 · function

```
UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980602::__anond4f9fe980902
```

Лямбда AST · строки 196–203

```
195 Захват лямбды — [WeakWorkspaceEditor, Chooser]
197 Если (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin())
199   Объявляет — FWorkspaceOutlinerItemExport ChooserAssetExport;
200   Вызывает MakeChooserExport(Chooser, ChooserAssetExport)
201   Вызывает SharedWorkspaceEditor->OpenExports({ChooserAssetExport})
```

<a id="sym-347377"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980a02

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 211 · function

```
UE::UAF::ChooserEditor::FModule::StartupModule::__anond4f9fe980a02(const Workspace::FWorkspaceEditorContext& InContext)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — []
212 Возвращает UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.ChooserTableIconSmall")
```

<a id="sym-347378"></a>

## UE::UAF::ChooserEditor::FModule::ShutdownModule

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 222 · function

```
void UE::UAF::ChooserEditor::FModule::ShutdownModule()
```

AST · строки 222–240

```
224 Вызывает FUAFAnimNodeDataFactory::UnregisterAsset(ChooserClassPath)
226 Если (UObjectInitialized())
228   Если (Workspace::IWorkspaceEditorModule* WorkspaceEditorModule = FModuleManager::Get().GetModulePtr<Workspace::IWorkspaceEditorModule>("WorkspaceEditor"))
230     Вызывает WorkspaceEditorModule->UnregisterObjectDocumentType(UChooserTable::StaticClass()->GetClassPathName())
231     Вызывает WorkspaceEditorModule->UnregisterObjectDocumentType(UUAFAnimChooserTable::StaticClass()->GetClassPathName())
232     Вызывает WorkspaceEditorModule->UnregisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FUAFChooserOutlinerItemData::StaticStruct()->GetFName()))
235   Если ( Editor::IAnimNextEditorModule* AnimNextEditorModule = FModuleManager::Get().GetModulePtr<Editor::IAnimNextEditorModule>("UAFEditor"))
237     Вызывает AnimNextEditorModule->RemoveWorkspaceSupportedAssetClass(UUAFAnimChooserTable::StaticClass()->GetClassPathName())
```

<a id="sym-347379"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.cpp, строка 244 · prototype

```
IMPLEMENT_MODULE(UE::UAF::ChooserEditor::FModule,UAFChooserEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-347380"></a>

## UE::UAF::ChooserEditor::FModule::StartupModule

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.h, строка 15 · prototype

```
void UE::UAF::ChooserEditor::FModule::StartupModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347367)

<a id="sym-347381"></a>

## UE::UAF::ChooserEditor::FModule::ShutdownModule

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserEditorModule.h, строка 16 · prototype

```
void UE::UAF::ChooserEditor::FModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347378)

<a id="sym-347382"></a>

## UAssetDefinition_UAFAnimChooserTable::OpenAssets

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.cpp, строка 9 · function

```
EAssetCommandResult UAssetDefinition_UAFAnimChooserTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 9–20

```
11 Объявляет — using namespace UE::Workspace;
13 Перебор — for (UUAFAnimChooserTable* Asset : OpenArgs.LoadObjects<UUAFAnimChooserTable>())
15   Объявляет — IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<IWorkspaceEditorModule>("WorkspaceEditor");
16   Вызывает WorkspaceEditorModule.OpenWorkspaceForObject(Asset, EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass())
19 Возвращает EAssetCommandResult::Handled
```

<a id="sym-347383"></a>

## UAssetDefinition_UAFAnimChooserTable::GetThumbnailBrush

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.cpp, строка 22 · function

```
const FSlateBrush * UAssetDefinition_UAFAnimChooserTable::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 22–25

```
24 Возвращает UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.ChooserTableIconLarge")
```

<a id="sym-347384"></a>

## UAssetDefinition_UAFAnimChooserTable::GetIconBrush

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.cpp, строка 27 · function

```
const FSlateBrush * UAssetDefinition_UAFAnimChooserTable::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 27–30

```
29 Возвращает UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.ChooserTableIconSmall")
```

<a id="sym-347385"></a>

## UAssetDefinition_UAFAnimChooserTable::GetAssetDisplayName

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.h, строка 18 · function

```
FText UAssetDefinition_UAFAnimChooserTable::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UAFAnimChooserTable", "UAF Anim Chooser Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает LOCTEXT("UAFAnimChooserTable", "UAF Anim Chooser Table")
```

<a id="sym-347386"></a>

## UAssetDefinition_UAFAnimChooserTable::GetThumbnailBrush

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.h, строка 19 · prototype

```
const FSlateBrush * UAssetDefinition_UAFAnimChooserTable::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347383)

<a id="sym-347387"></a>

## UAssetDefinition_UAFAnimChooserTable::GetIconBrush

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.h, строка 20 · prototype

```
const FSlateBrush * UAssetDefinition_UAFAnimChooserTable::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347384)

<a id="sym-347388"></a>

## UAssetDefinition_UAFAnimChooserTable::GetAssetColor

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.h, строка 21 · function

```
FLinearColor UAssetDefinition_UAFAnimChooserTable::GetAssetColor() const
```

AST · строки 21–21

```
21 Возвращает FLinearColor(FColor(100,100,50))
```

<a id="sym-347389"></a>

## UAssetDefinition_UAFAnimChooserTable::GetAssetClass

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.h, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_UAFAnimChooserTable::GetAssetClass() const
```

Возвращает результат UUAFAnimChooserTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UUAFAnimChooserTable::StaticClass()
```

<a id="sym-347390"></a>

## UAssetDefinition_UAFAnimChooserTable::OpenAssets

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.h, строка 23 · prototype

```
EAssetCommandResult UAssetDefinition_UAFAnimChooserTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347382)

<a id="sym-347391"></a>

## UAssetDefinition_UAFAnimChooserTable::GetAssetCategories

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.h, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UAFAnimChooserTable::GetAssetCategories() const
```

AST · строки 24–28

```
26 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
27 Возвращает Categories
```

<a id="sym-347392"></a>

## UAssetDefinition_UAFAnimChooserTable::ShouldSaveExternalPackages

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFChooserTableAssetDefinition.h, строка 29 · function

```
bool UAssetDefinition_UAFAnimChooserTable::ShouldSaveExternalPackages() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-347393"></a>

## UE::UAF::ChooserEditor::CreateUAFGraphWidget

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFGraphChooserWidget.cpp, строка 22 · function

```
TSharedRef<SWidget> UE::UAF::ChooserEditor::CreateUAFGraphWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,UE::ChooserEditor::FChooserWidgetValueChanged ValueChanged)
```

AST · строки 22–81

```
24 Объявляет — FUAFGraphChooser* GraphChooser = static_cast<FUAFGraphChooser*>(Value);
26 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
27 Вызывает AssetReferenceFilterContext.AddReferencingAssets({&TransactionObject, 1})
28 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
30 Возвращает SNew(SObjectPropertyEntryBox) .IsEnabled(!bReadOnly) .AllowedClass(UObject::StaticClass()) .OnShouldFilterAsset_Lambda([AssetReferenceFilter](const FAssetData& AssetData) { if (AssetReferenceFilter.IsValid()) { if (!AssetReferenceFilter->PassesFilter(AssetData)) { // filter out assets that can't be referenced due to to being in unrelated game feature plugins return true; } } if (UClass* Class = AssetData.GetClass()) { return !UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses().Contains(Class); } return true; } ) .ObjectPath_Lambda([GraphChooser]() { const UObject* Object = GraphChooser->GetReferencedObject(); return Object != nullptr ? Object->GetPathName() : ""; }) .bOnlyRecognizeOnDragEnter(true) .OnObjectChanged_Lambda([TransactionObject, GraphChooser, ValueChanged](const FAssetData& AssetData) { const FScopedTransaction Transaction(LOCTEXT("Edit Asset", "Edit Asset")); TransactionObject->Modify(true); UObject* Asset = AssetData.GetAsset(); if (Asset) { // Create a UAF asset from the uobject FGraphAssetHandle UAFAsset = UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject<FUAFGraphFactoryAsset>(Asset); if (UAFAsset.IsValid() && UAFAsset.Get().Validate()) { GraphChooser->AssetData = MoveTemp(UAFAsset); } } else { GraphChooser->AssetData.Reset(); } TransactionObject->PostEditChange(); ValueChanged.ExecuteIfBound(); })
```

<a id="sym-347394"></a>

## UE::UAF::ChooserEditor::CreateUAFGraphWidget::__anon03cfc7810102

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFGraphChooserWidget.cpp, строка 34 · function

```
UE::UAF::ChooserEditor::CreateUAFGraphWidget::__anon03cfc7810102(const FAssetData& AssetData)
```

Лямбда AST · строки 34–50

```
33 Захват лямбды — [AssetReferenceFilter]
35 Если (AssetReferenceFilter.IsValid())
37   Если (!AssetReferenceFilter->PassesFilter(AssetData))
40     Возвращает true
44 Если (UClass* Class = AssetData.GetClass())
46   Возвращает !UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses().Contains(Class)
49 Возвращает true
```

<a id="sym-347395"></a>

## UE::UAF::ChooserEditor::CreateUAFGraphWidget::__anon03cfc7810202

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFGraphChooserWidget.cpp, строка 53 · function

```
UE::UAF::ChooserEditor::CreateUAFGraphWidget::__anon03cfc7810202()
```

Лямбда AST · строки 53–56

```
52 Захват лямбды — [GraphChooser]
54 Объявляет — const UObject* Object = GraphChooser->GetReferencedObject();
55 Возвращает Object != nullptr ? Object->GetPathName() : ""
```

<a id="sym-347396"></a>

## UE::UAF::ChooserEditor::CreateUAFGraphWidget::__anon03cfc7810302

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFGraphChooserWidget.cpp, строка 59 · function

```
UE::UAF::ChooserEditor::CreateUAFGraphWidget::__anon03cfc7810302(const FAssetData& AssetData)
```

Лямбда AST · строки 59–80

```
58 Захват лямбды — [TransactionObject, GraphChooser, ValueChanged]
60 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Asset", "Edit Asset"));
61 Вызывает TransactionObject->Modify(true)
62 Объявляет — UObject* Asset = AssetData.GetAsset();
64 Если (Asset)
67   Объявляет — FGraphAssetHandle UAFAsset = UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject<FUAFGraphFactoryAsset>(Asset);
68   Если (UAFAsset.IsValid() && UAFAsset.Get().Validate())
70     Записывает в GraphChooser->AssetData значение MoveTemp(UAFAsset)
73 Иначе
75   Вызывает GraphChooser->AssetData.Reset()
77 Вызывает TransactionObject->PostEditChange()
79 Вызывает ValueChanged.ExecuteIfBound()
```

<a id="sym-347397"></a>

## UE::UAF::ChooserEditor::RegisterChooserWidgets

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFGraphChooserWidget.cpp, строка 83 · function

```
void UE::UAF::ChooserEditor::RegisterChooserWidgets()
```

AST · строки 83–86

```
85 Вызывает UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator(FUAFGraphChooser::StaticStruct(), CreateUAFGraphWidget)
```

<a id="sym-347398"></a>

## UE::UAF::ChooserEditor::RegisterChooserWidgets

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFGraphChooserWidget.h, строка 7 · prototype

```
void UE::UAF::ChooserEditor::RegisterChooserWidgets()
```

[Разбор связанной реализации](symbols-0348.md#sym-347397)

<a id="sym-347399"></a>

## UE::UAF::ChooserEditor::CollectSharedVariablesRecursive

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 24 · function

```
void UE::UAF::ChooserEditor::CollectSharedVariablesRecursive(TObjectPtr<const UUAFRigVMAsset> SharedVariables,TArray<TObjectPtr<const UUAFRigVMAsset>> & SharedVariablesList)
```

AST · строки 24–38

```
26 Если (SharedVariables)
28   Если (!SharedVariablesList.Contains(SharedVariables))
30     Вызывает SharedVariablesList.Add(SharedVariables)
32     Перебор — for(auto& SharedVariablesRef : SharedVariables->GetReferencedVariableAssets())
34       Вызывает CollectSharedVariablesRecursive(SharedVariablesRef, SharedVariablesList)
```

<a id="sym-347400"></a>

## UE::UAF::ChooserEditor::CreateUAFVariableMenus

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 41 · function

```
void UE::UAF::ChooserEditor::CreateUAFVariableMenus(const FString & TypeFilter,UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder)
```

AST · строки 41–241

```
43 Если (ContextClassOwner)
45   Объявляет — FString AlternateTypeFilter;
46   Если (TypeFilter.Len() > 0)
48     Если (TypeFilter[TypeFilter.Len() - 1] == '*')
50       Объявляет — FString Trimmed = TypeFilter.TrimChar('*');
51       Записывает в AlternateTypeFilter значение "TObjectPtr<" + Trimmed + ">"
55   Объявляет — TConstArrayView<FInstancedStruct> ContextData;
56   Если (ContextClassOwner)
58     Записывает в ContextData значение ContextClassOwner->GetContextData()
62   Объявляет — TArray<TObjectPtr<const UUAFRigVMAsset>> SharedVariablesList;
64   Цикл — for(int ContextIndex = 0; ContextIndex < ContextData.Num(); ContextIndex++)
66     Объявляет — const FInstancedStruct &ContextEntry = ContextData[ContextIndex];
67     Если (const FUAFSharedVariablesContext* UAFSharedVariablesContext = ContextEntry.GetPtr<FUAFSharedVariablesContext>())
69       Перебор — for (const TObjectPtr<UUAFSharedVariables>& SharedVariables : UAFSharedVariablesContext->SharedVariablesAssets)
71         Вызывает CollectSharedVariablesRecursive(SharedVariables, SharedVariablesList)
77   Перебор — for (const TObjectPtr<const UUAFRigVMAsset>& SharedVariables : SharedVariablesList)
79     Если (SharedVariables)
81       Объявляет — const UStruct* PropertyBagStruct = SharedVariables->GetVariableDefaults().GetPropertyBagStruct();
82       Объявляет — UStruct* Struct = const_cast<UStruct*>(PropertyBagStruct);
85       Вызывает MenuBuilder.AddSubMenu( SNew(STextBlock).Text(FText::FromName(SharedVariables->GetFName())), FNewMenuDelegate::CreateLambda([TypeFilter, AlternateTypeFilter, TransactionObject, Struct, Parameter, ContextClassOwner, SharedVariables](FMenuBuilder& MenuBuilder) { // Make first chain element representing the index in the context array. TArray<TSharedPtr<FBindingChainElement>> BindingChain; BindingChain.Emplace(MakeShared<FBindingChainElement>(nullptr, 0)); FPropertyBindingWidgetArgs Args; Args.bAllowPropertyBindings = true; Args.bAllowUObjectFunctions = true; Args.bAllowOnlyThreadSafeFunctions = true; auto CanBindProperty = [TypeFilter, AlternateTypeFilter, TransactionObject](FProperty* Property, TConstArrayView<FBindingChainElement> InBindingChain) { if (InBindingChain.Num() > 2) { // for now, we only support binding directly to UAF variables (eg not members of structs) // so filter out anything with a deeper binding chain return false; } if (TypeFilter == "" || Property == nullptr) { return true; } if (TypeFilter == "struct") { // special case for struct of any type return CastField<FStructProperty>(Property) != nullptr; } if (TypeFilter == "object") { // special case for objects references of any type return CastField<FObjectPropertyBase>(Property) != nullptr; } if (TypeFilter == "double") { // special case for doubles to bind to either floats or doubles return Property->GetCPPType() == "float" || Property->GetCPPType() == "double" || Property->GetCPPType() == "int32"; } else if (TypeFilter == "enum") { // special case for enums, to find properties of type EnumProperty or ByteProperty which have an Enum if (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property)) { return true; } else if (const FByteProperty* ByteProperty = CastField<const FByteProperty>(Property)) { return ByteProperty->Enum != nullptr; } return false; } else if (TypeFilter == "bool") { // special case for bools, because CPPType == "bool" doesn't catch: uint8 bBool : 1

											if (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property))
											{
												return true;
											}
											return false;
										}

										const FString CPPType = Property->GetCPPType();

										return CPPType == TypeFilter || CPPType == AlternateTypeFilter;
									};

								// allow struct bindings to bind context structs directly
								Args.OnCanBindToContextStructWithIndex = FOnCanBindToContextStructWithIndex::CreateLambda([TypeFilter](UStruct* StructType, int32 StructIndex)
									{
										if (StructType)
										{
											if (TypeFilter == "struct" && !StructType->IsChildOf(UObject::StaticClass()))
											{
												// struct bindings can bind any type of struct
												return true;
											}
											else
											{
												const FString CPPName = StructType->GetPrefixCPP() + StructType->GetName();
												return CPPName == TypeFilter;
											}
										}
										return false;
									});

								Args.OnCanBindPropertyWithBindingChain = FOnCanBindPropertyWithBindingChain::CreateLambda(CanBindProperty);

								Args.OnCanBindFunction = FOnCanBindFunction::CreateLambda([CanBindProperty](UFunction* Function)
									{
										if (Function->NumParms != 1)
										{
											// only allow binding object member functions which have no parameters
											return false;
										}

										if (FProperty* ReturnProperty = Function->GetReturnProperty())
										{
											return CanBindProperty(ReturnProperty, {});
										}

										return false;
									});

								Args.OnCanBindToClass = FOnCanBindToClass::CreateLambda([](UClass* InClass)
									{
										return true;
									});

								Args.OnCanBindToSubObjectClass = FOnCanBindToSubObjectClass::CreateLambda([](UClass* InClass)
									{
										// CanBindToSubObjectClass does the opposite of what it's name says. True means don't allow bindings
										// don't allow binding to any object propertoes (forcing use of thread safe functions to access objects) return true; }); Args.OnCanAcceptPropertyOrChildrenWithBindingChain = FOnCanAcceptPropertyOrChildrenWithBindingChain::CreateLambda([](FProperty* InProperty, TConstArrayView<FBindingChainElement> BindingChain) { // Make only blueprint visible properties visible for binding. return true;// InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible); }); Args.OnAddBinding = FOnAddBinding::CreateLambda( [Parameter, TransactionObject, ContextClassOwner, SharedVariables](FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain) { if (Parameter) { const FScopedTransaction Transaction(NSLOCTEXT("ContextPropertyWidget", "Change Property Binding", "Change Property Binding")); TransactionObject->Modify(true); if (!Parameter->GetPtr<PropertyType>()) { Parameter->InitializeAs(PropertyType::StaticStruct()); } PropertyType& Property = Parameter->GetMutable<PropertyType>(); Property.Variable = FAnimNextVariableReference::FromName(InBindingChain.Last().Field.GetFName(), SharedVariables); TransactionObject->PostEditChange(); } }); const IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor"); PropertyAccessEditor.FillPropertyMenu(MenuBuilder, Args, NAME_None, Struct, BindingChain); } ))
```

<a id="sym-347401"></a>

## UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 88 · function

```
UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 88–236

```
87 Захват лямбды — [TypeFilter, AlternateTypeFilter, TransactionObject, Struct, Parameter, ContextClassOwner, SharedVariables]
90 Объявляет — TArray<TSharedPtr<FBindingChainElement>> BindingChain;
91 Вызывает BindingChain.Emplace(MakeShared<FBindingChainElement>(nullptr, 0))
93 Объявляет — FPropertyBindingWidgetArgs Args;
94 Записывает в Args.bAllowPropertyBindings значение true
97 Записывает в Args.bAllowUObjectFunctions значение true
98 Записывает в Args.bAllowOnlyThreadSafeFunctions значение true
100 Объявляет — auto CanBindProperty = [TypeFilter, AlternateTypeFilter, TransactionObject](FProperty* Property, TConstArrayView<FBindingChainElement> InBindingChain) { if (InBindingChain.Num() > 2) { // for now, we only support binding directly to UAF variables (eg not members of structs) // so filter out anything with a deeper binding chain return false; } if (TypeFilter == "" || Property == nullptr) { return true; } if (TypeFilter == "struct") { // special case for struct of any type return CastField<FStructProperty>(Property) != nullptr; } if (TypeFilter == "object") { // special case for objects references of any type return CastField<FObjectPropertyBase>(Property) != nullptr; } if (TypeFilter == "double") { // special case for doubles to bind to either floats or doubles return Property->GetCPPType() == "float" || Property->GetCPPType() == "double" || Property->GetCPPType() == "int32"; } else if (TypeFilter == "enum") { // special case for enums, to find properties of type EnumProperty or ByteProperty which have an Enum if (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property)) { return true; } else if (const FByteProperty* ByteProperty = CastField<const FByteProperty>(Property)) { return ByteProperty->Enum != nullptr; } return false; } else if (TypeFilter == "bool") { // special case for bools, because CPPType == "bool" doesn't catch: uint8 bBool : 1 if (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property)) { return true; } return false; } const FString CPPType = Property->GetCPPType(); return CPPType == TypeFilter || CPPType == AlternateTypeFilter; };
159 Записывает в Args.OnCanBindToContextStructWithIndex значение FOnCanBindToContextStructWithIndex::CreateLambda([TypeFilter](UStruct* StructType, int32 StructIndex) { if (StructType) { if (TypeFilter == "struct" && !StructType->IsChildOf(UObject::StaticClass())) { // struct bindings can bind any type of struct return true; } else { const FString CPPName = StructType->GetPrefixCPP() + StructType->GetName(); return CPPName == TypeFilter; } } return false; })
177 Записывает в Args.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda(CanBindProperty)
179 Записывает в Args.OnCanBindFunction значение FOnCanBindFunction::CreateLambda([CanBindProperty](UFunction* Function) { if (Function->NumParms != 1) { // only allow binding object member functions which have no parameters return false; } if (FProperty* ReturnProperty = Function->GetReturnProperty()) { return CanBindProperty(ReturnProperty, {}); } return false; })
195 Записывает в Args.OnCanBindToClass значение FOnCanBindToClass::CreateLambda([](UClass* InClass) { return true; })
200 Записывает в Args.OnCanBindToSubObjectClass значение FOnCanBindToSubObjectClass::CreateLambda([](UClass* InClass) { // CanBindToSubObjectClass does the opposite of what it's name says.  True means don't allow bindings // don't allow binding to any object propertoes (forcing use of thread safe functions to access objects) return true; })
207 Записывает в Args.OnCanAcceptPropertyOrChildrenWithBindingChain значение FOnCanAcceptPropertyOrChildrenWithBindingChain::CreateLambda([](FProperty* InProperty, TConstArrayView<FBindingChainElement> BindingChain) { // Make only blueprint visible properties visible for binding. return true;// InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible); })
214 Записывает в Args.OnAddBinding значение FOnAddBinding::CreateLambda( [Parameter, TransactionObject, ContextClassOwner, SharedVariables](FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain) { if (Parameter) { const FScopedTransaction Transaction(NSLOCTEXT("ContextPropertyWidget", "Change Property Binding", "Change Property Binding")); TransactionObject->Modify(true); if (!Parameter->GetPtr<PropertyType>()) { Parameter->InitializeAs(PropertyType::StaticStruct()); } PropertyType& Property = Parameter->GetMutable<PropertyType>(); Property.Variable = FAnimNextVariableReference::FromName(InBindingChain.Last().Field.GetFName(), SharedVariables); TransactionObject->PostEditChange(); } })
234 Объявляет — const IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
235 Вызывает PropertyAccessEditor.FillPropertyMenu(MenuBuilder, Args, NAME_None, Struct, BindingChain)
```

<a id="sym-347402"></a>

## UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860202

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 101 · function

```
UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860202(FProperty* Property, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 101–156

```
100 Захват лямбды — [TypeFilter, AlternateTypeFilter, TransactionObject]
102 Если (InBindingChain.Num() > 2)
106   Возвращает false
109 Если (TypeFilter == "" || Property == nullptr)
111   Возвращает true
113 Если (TypeFilter == "struct")
116   Возвращает CastField<FStructProperty>(Property) != nullptr
118 Если (TypeFilter == "object")
121   Возвращает CastField<FObjectPropertyBase>(Property) != nullptr
123 Если (TypeFilter == "double")
126   Возвращает Property->GetCPPType() == "float" || Property->GetCPPType() == "double" || Property->GetCPPType() == "int32"
128 Иначе
128   Если (TypeFilter == "enum")
132     Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property))
134       Возвращает true
136     Иначе
136       Если (const FByteProperty* ByteProperty = CastField<const FByteProperty>(Property))
138         Возвращает ByteProperty->Enum != nullptr
140     Возвращает false
142   Иначе
142     Если (TypeFilter == "bool")
146       Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property))
148         Возвращает true
150       Возвращает false
153 Объявляет — const FString CPPType = Property->GetCPPType();
155 Возвращает CPPType == TypeFilter || CPPType == AlternateTypeFilter
```

<a id="sym-347403"></a>

## UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860302

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 160 · function

```
UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860302(UStruct* StructType, int32 StructIndex)
```

Лямбда AST · строки 160–175

```
159 Захват лямбды — [TypeFilter]
161 Если (StructType)
163   Если (TypeFilter == "struct" && !StructType->IsChildOf(UObject::StaticClass()))
166     Возвращает true
168   Иначе
170     Объявляет — const FString CPPName = StructType->GetPrefixCPP() + StructType->GetName();
171     Возвращает CPPName == TypeFilter
174 Возвращает false
```

<a id="sym-347404"></a>

## UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860402

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 180 · function

```
UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860402(UFunction* Function)
```

Лямбда AST · строки 180–193

```
179 Захват лямбды — [CanBindProperty]
181 Если (Function->NumParms != 1)
184   Возвращает false
187 Если (FProperty* ReturnProperty = Function->GetReturnProperty())
189   Возвращает CanBindProperty(ReturnProperty, {})
192 Возвращает false
```

<a id="sym-347405"></a>

## UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860502

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 196 · function

```
UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860502(UClass* InClass)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — []
197 Возвращает true
```

<a id="sym-347406"></a>

## UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860602

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 201 · function

```
UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860602(UClass* InClass)
```

Лямбда AST · строки 201–205

```
200 Захват лямбды — []
204 Возвращает true
```

<a id="sym-347407"></a>

## UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860702

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 208 · function

```
UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860702(FProperty* InProperty, TConstArrayView<FBindingChainElement> BindingChain)
```

Лямбда AST · строки 208–211

```
207 Захват лямбды — []
210 Возвращает true
```

<a id="sym-347408"></a>

## UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860802

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 216 · function

```
UE::UAF::ChooserEditor::CreateUAFVariableMenus::__anon614f7b860102::__anon614f7b860802(FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain)
```

Лямбда AST · строки 216–232

```
215 Захват лямбды — [Parameter, TransactionObject, ContextClassOwner, SharedVariables]
217 Если (Parameter)
219   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ContextPropertyWidget", "Change Property Binding", "Change Property Binding"));
220   Вызывает TransactionObject->Modify(true)
222   Если (!Parameter->GetPtr<PropertyType>())
224     Вызывает Parameter->InitializeAs(PropertyType::StaticStruct())
227   Объявляет — PropertyType& Property = Parameter->GetMutable<PropertyType>();
229   Записывает в Property.Variable значение FAnimNextVariableReference::FromName(InBindingChain.Last().Field.GetFName(), SharedVariables)
230   Вызывает TransactionObject->PostEditChange()
```

<a id="sym-347409"></a>

## UE::UAF::ChooserEditor::CreateUAFFloatPropertyMenus

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 243 · function

```
void UE::UAF::ChooserEditor::CreateUAFFloatPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 243–246

```
245 Вызывает CreateUAFVariableMenus<FFloatAnimProperty>("double", TransactionObject, ContextClassOwner, Parameter, MenuBuilder)
```

<a id="sym-347410"></a>

## UE::UAF::ChooserEditor::CreateUAFNamePropertyMenus

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 248 · function

```
void UE::UAF::ChooserEditor::CreateUAFNamePropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 248–251

```
250 Вызывает CreateUAFVariableMenus<FNameAnimProperty>("FName", TransactionObject, ContextClassOwner, Parameter, MenuBuilder)
```

<a id="sym-347411"></a>

## UE::UAF::ChooserEditor::CreateUAFBoolPropertyMenus

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 253 · function

```
void UE::UAF::ChooserEditor::CreateUAFBoolPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 253–256

```
255 Вызывает CreateUAFVariableMenus<FBoolAnimProperty>("bool", TransactionObject, ContextClassOwner, Parameter, MenuBuilder)
```

<a id="sym-347412"></a>

## UE::UAF::ChooserEditor::CreateUAFEnumPropertyMenus

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 258 · function

```
void UE::UAF::ChooserEditor::CreateUAFEnumPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 258–261

```
260 Вызывает CreateUAFVariableMenus<FEnumAnimProperty>("enum", TransactionObject, ContextClassOwner, Parameter, MenuBuilder)
```

<a id="sym-347413"></a>

## UE::UAF::ChooserEditor::RegisterVariableMenus

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.cpp, строка 263 · function

```
void UE::UAF::ChooserEditor::RegisterVariableMenus()
```

AST · строки 263–269

```
265 Вызывает UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterFloatBase::StaticStruct(), CreateUAFFloatPropertyMenus)
266 Вызывает UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterNameBase::StaticStruct(), CreateUAFNamePropertyMenus)
267 Вызывает UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterBoolBase::StaticStruct(), CreateUAFBoolPropertyMenus)
268 Вызывает UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterEnumBase::StaticStruct(), CreateUAFEnumPropertyMenus)
```

<a id="sym-347414"></a>

## UE::UAF::ChooserEditor::RegisterVariableMenus

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserEditor/Private/UAFVariableMenus.h, строка 7 · prototype

```
void UE::UAF::ChooserEditor::RegisterVariableMenus()
```

[Разбор связанной реализации](symbols-0348.md#sym-347413)

<a id="sym-347415"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserUncookedOnly/Private/UAFChooserUncookedOnlyModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,UAFChooserUncookedOnly)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-347416"></a>

## FUAFChooserOutlinerItemData::FUAFChooserOutlinerItemData

Plugins/Experimental/UAF/UAFChooser/Source/UAFChooserUncookedOnly/Public/UAFAnimChooserOutlinerData.h, строка 13 · prototype

```
FUAFChooserOutlinerItemData::FUAFChooserOutlinerItemData()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347417"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::FAnimNextControlRigHierarchyMappings

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 30 · prototype

```
UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::FAnimNextControlRigHierarchyMappings()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347418"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::InitializeInstance

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 32 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::InitializeInstance()
```

[Разбор связанной реализации](symbols-0348.md#sym-347492)

<a id="sym-347419"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::LinkToHierarchy

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 34 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::LinkToHierarchy(URigHierarchy * InHierarchy)
```

[Разбор связанной реализации](symbols-0348.md#sym-347493)

<a id="sym-347420"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::CanExecute

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 36 · function

```
bool UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::CanExecute() const
```

Возвращает результат PoseAdapter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает PoseAdapter.IsValid()
```

<a id="sym-347421"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::ResetRefPoseSetterHash

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 41 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::ResetRefPoseSetterHash()
```

Передаёт управление RefPoseSetterHash.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает RefPoseSetterHash.Reset()
```

<a id="sym-347422"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateControlRigRefPoseIfNeeded

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 46 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateControlRigRefPoseIfNeeded(UControlRig * ControlRig,const UObject * InstanceObject,const USkeletalMeshComponent * SkeletalMeshComponent,const UE::UAF::FReferencePose & InRefPose,bool bInSetRefPoseFromSkeleton,bool bIncludePoseInHash)
```

[Разбор связанной реализации](symbols-0348.md#sym-347494)

<a id="sym-347423"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateInputOutputMappingIfRequired

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 53 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateInputOutputMappingIfRequired(UControlRig * InControlRig,URigHierarchy * InHierarchy,const UE::UAF::FReferencePose & InRefPose,int32 InCurrentLOD,const TArray<FBoneReference> & InInputBonesToTransfer,const TArray<FBoneReference> & InOutputBonesToTransfer,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInTransferPoseInGlobalSpace,bool bResetInputPoseToInitial)
```

[Разбор связанной реализации](symbols-0348.md#sym-347495)

<a id="sym-347424"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateInput

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 63 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateInput(UControlRig * ControlRig,UE::UAF::FKeyframeState & InOutput,const FControlRigIOSettings & InInputSettings,const FControlRigIOSettings & InOutputSettings,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInExecute,bool bInTransferInputPose,bool bInResetInputPoseToInitial,bool bInTransferPoseInGlobalSpace,bool bInTransferInputCurves)
```

[Разбор связанной реализации](symbols-0348.md#sym-347496)

<a id="sym-347425"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateOutput

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 74 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateOutput(UControlRig * ControlRig,UE::UAF::FKeyframeState & InOutput,const FControlRigIOSettings & InOutputSettings,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInExecute,bool bInTransferPoseInGlobalSpace)
```

[Разбор связанной реализации](symbols-0348.md#sym-347497)

<a id="sym-347426"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::GetControlRigBoneInputMappingByIndex

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 81 · function

```
const TArray<TPair<uint16,uint16>> & UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::GetControlRigBoneInputMappingByIndex() const
```

Границы Ctags · строки 81–84

```
83 Возвращает ControlRigBoneInputMappingByIndex
```

<a id="sym-347427"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::GetControlRigBoneOutputMappingByIndex

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 86 · function

```
TArray<TPair<uint16,uint16>> & UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::GetControlRigBoneOutputMappingByIndex()
```

Границы Ctags · строки 86–89

```
88 Возвращает ControlRigBoneOutputMappingByIndex
```

<a id="sym-347428"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::GetControlRigBoneInputMappingByName

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 91 · function

```
const TMap<FName,uint16> & UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::GetControlRigBoneInputMappingByName() const
```

Границы Ctags · строки 91–94

```
93 Возвращает ControlRigBoneInputMappingByName
```

<a id="sym-347429"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::GetControlRigBoneOutputMappingByName

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 96 · function

```
TMap<FName,uint16> & UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::GetControlRigBoneOutputMappingByName()
```

Границы Ctags · строки 96–99

```
98 Возвращает ControlRigBoneOutputMappingByName
```

<a id="sym-347430"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::CheckPoseAdapter

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 101 · prototype

```
bool UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::CheckPoseAdapter() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347499)

<a id="sym-347431"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::IsUpdateToDate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 103 · prototype

```
bool UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::IsUpdateToDate(const URigHierarchy * InHierarchy) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347500)

<a id="sym-347432"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::PerformUpdateToDate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigHierarchyMappings.h, строка 105 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::PerformUpdateToDate(UControlRig * ControlRig,URigHierarchy * InHierarchy,const UE::UAF::FReferencePose & InRefPose,int32 InCurrentLOD,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInTransferPoseInGlobalSpace,bool bInResetInputPoseToInitial)
```

[Разбор связанной реализации](symbols-0348.md#sym-347501)

<a id="sym-347433"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::StartupModule

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigModule.h, строка 18 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::StartupModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347502)

<a id="sym-347434"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::ShutdownModule

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigModule.h, строка 19 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347504)

<a id="sym-347435"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterGraphFactories

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigModule.h, строка 22 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterGraphFactories() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347505)

Комментарий исходника

```
Register asset class -> graph factory mappings
```

<a id="sym-347436"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigModule.h, строка 25 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347508)

Комментарий исходника

```
Register asset class -> system factory mappings
```

<a id="sym-347437"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterAssetData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigModule.h, строка 27 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterAssetData()
```

[Разбор связанной реализации](symbols-0348.md#sym-347512)

<a id="sym-347438"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::UnregisterAssetData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigModule.h, строка 28 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::UnregisterAssetData() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347515)

<a id="sym-347439"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigModule.h, строка 32 · prototype

```
UE::UAF::ControlRig::FAnimNextControlRigModule::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnObjectsReinstanced,const FReplacementObjectMap &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-347440"></a>

## UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::FAnimNextControlRigPoseAdapter

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigPoseAdapter.h, строка 26 · prototype

```
UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::FAnimNextControlRigPoseAdapter()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347441"></a>

## UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::CopyBonesFrom

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigPoseAdapter.h, строка 28 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::CopyBonesFrom(const FLODPoseStack & InPose)
```

Передаёт управление InPose.CopyTransformsTo с аргументами LocalPose. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает InPose.CopyTransformsTo(LocalPose)
```

<a id="sym-347442"></a>

## UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::UpdateInputOutputMappingIfRequired

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigPoseAdapter.h, строка 33 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::UpdateInputOutputMappingIfRequired(UControlRig * InControlRig,URigHierarchy * InHierarchy,const UE::UAF::FReferencePose & InRefPose,const int32 InCurentLOD,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInTransferPoseInGlobalSpace,bool bInResetInputPoseToInitial)
```

[Разбор связанной реализации](symbols-0348.md#sym-347516)

<a id="sym-347443"></a>

## UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::GetReferenceSkeleton

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/AnimNextControlRigPoseAdapter.h, строка 41 · prototype

```
const FReferenceSkeleton * UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::GetReferenceSkeleton(const UE::UAF::FReferencePose & InRefPose)
```

[Разбор связанной реализации](symbols-0348.md#sym-347517)

<a id="sym-347444"></a>

## FControlRigExposedProperty::FControlRigExposedProperty

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 34 · prototype

```
FControlRigExposedProperty::FControlRigExposedProperty()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347445"></a>

## FControlRigExposedProperty::FControlRigExposedProperty

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 35 · function

```
FControlRigExposedProperty::FControlRigExposedProperty(const FName & InExposedPropertyName,bool bInIsvariable)
```

AST · строки 35–38

```
36 Инициализирует — : ExposedPropertyName(InExposedPropertyName) , bIsVaraible(bInIsvariable)
38 Пустое тело функции.
```

<a id="sym-347446"></a>

## FControlRigTraitSharedDataBase::InitializeLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 149 · prototype

```
void FControlRigTraitSharedDataBase::InitializeLatentProperties(const TArray<FControlRigVariableMappings::FCustomPropertyData> & Mappings)
```

[Разбор связанной реализации](symbols-0348.md#sym-347541)

Комментарий исходника

```
Manual handling of latent properties
```

<a id="sym-347447"></a>

## FControlRigTraitSharedDataBase::DestructLatentPropertiesValues

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 151 · prototype

```
void FControlRigTraitSharedDataBase::DestructLatentPropertiesValues(const TArray<FControlRigVariableMappings::FCustomPropertyData> & Mappings)
```

[Разбор связанной реализации](symbols-0348.md#sym-347544)

<a id="sym-347448"></a>

## FControlRigTraitSharedDataBase::InitializeControlLatentPinDefaultValue

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 153 · prototype

```
void FControlRigTraitSharedDataBase::InitializeControlLatentPinDefaultValue(ERigControlType InControlType,uint8 * InTargetLatentPinMemory)
```

[Разбор связанной реализации](symbols-0348.md#sym-347545)

<a id="sym-347449"></a>

## FControlRigTraitSharedData::GetControlRigAssetReference

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 165 · function

```
FControlRigAssetStrongReference FControlRigTraitSharedData::GetControlRigAssetReference() const
```

Возвращает результат FControlRigAssetStrongReference с аргументами ControlRigClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает FControlRigAssetStrongReference(ControlRigClass)
```

<a id="sym-347450"></a>

## FControlRigTraitSharedData::HasValidControlRigReference

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 166 · function

```
bool FControlRigTraitSharedData::HasValidControlRigReference() const
```

Результат определяет оператор != для левого операнда ControlRigClass и правого операнда nullptr.

AST · строки 166–166

```
166 Возвращает ControlRigClass != nullptr
```

<a id="sym-347451"></a>

## FControlRigTraitSharedData::ConstructLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 169 · prototype

```
void FControlRigTraitSharedData::ConstructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0348.md#sym-347539)

Комментарий исходника

```
Manual handling of latent properties
```

<a id="sym-347452"></a>

## FControlRigTraitSharedData::DestructLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 171 · prototype

```
void FControlRigTraitSharedData::DestructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0348.md#sym-347542)

<a id="sym-347453"></a>

## FControlRigTraitSharedData::GetPreviewSkeleton

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 175 · prototype

```
USkeleton * FControlRigTraitSharedData::GetPreviewSkeleton() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347546)

<a id="sym-347454"></a>

## FControlRigTraitSharedData::GetControlRigEditorAsset

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 176 · prototype

```
TScriptInterface<const IControlRigEditorAssetInterface> FControlRigTraitSharedData::GetControlRigEditorAsset() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347548)

<a id="sym-347455"></a>

## FControlRigTraitSharedData_v2::GetControlRigAssetReference

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 188 · function

```
FControlRigAssetStrongReference FControlRigTraitSharedData_v2::GetControlRigAssetReference() const
```

AST · строки 188–188

```
188 Возвращает ControlRigAssetReference
```

<a id="sym-347456"></a>

## FControlRigTraitSharedData_v2::HasValidControlRigReference

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 189 · function

```
bool FControlRigTraitSharedData_v2::HasValidControlRigReference() const
```

Возвращает результат ControlRigAssetReference.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает ControlRigAssetReference.IsValid()
```

<a id="sym-347457"></a>

## FControlRigTraitSharedData_v2::ConstructLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 192 · prototype

```
void FControlRigTraitSharedData_v2::ConstructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0348.md#sym-347540)

Комментарий исходника

```
Manual handling of latent properties
```

<a id="sym-347458"></a>

## FControlRigTraitSharedData_v2::DestructLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 194 · prototype

```
void FControlRigTraitSharedData_v2::DestructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0348.md#sym-347543)

<a id="sym-347459"></a>

## FControlRigTraitSharedData_v2::GetPreviewSkeleton

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 198 · prototype

```
USkeleton * FControlRigTraitSharedData_v2::GetPreviewSkeleton() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347547)

<a id="sym-347460"></a>

## FControlRigTraitSharedData_v2::GetControlRigEditorAsset

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 199 · prototype

```
TScriptInterface<const IControlRigEditorAssetInterface> FControlRigTraitSharedData_v2::GetControlRigEditorAsset() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347549)

<a id="sym-347461"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::Construct

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 226 · prototype

```
void UE::UAF::TControlRigTraitBase::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-347462"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::Destruct

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 227 · prototype

```
void UE::UAF::TControlRigTraitBase::FInstanceData::Destruct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0348.md#sym-347551)

<a id="sym-347463"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::InitializeControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 229 · prototype

```
void UE::UAF::TControlRigTraitBase::FInstanceData::InitializeControlRig(const FExecutionContext & Context,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0348.md#sym-347552)

<a id="sym-347464"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::DestroyControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 230 · prototype

```
void UE::UAF::TControlRigTraitBase::FInstanceData::DestroyControlRig(const FExecutionContext & Context,const FTraitBinding & Binding)
```

[Разбор связанной реализации](symbols-0348.md#sym-347553)

<a id="sym-347465"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetAnimContext

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 232 · prototype

```
UObject * UE::UAF::TControlRigTraitBase::FInstanceData::GetAnimContext(const FExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0348.md#sym-347554)

<a id="sym-347466"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetBindableObject

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 233 · prototype

```
const USkeletalMeshComponent * UE::UAF::TControlRigTraitBase::FInstanceData::GetBindableObject(const FExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0348.md#sym-347555)

<a id="sym-347467"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetTargetAssetReference

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 234 · prototype

```
FControlRigAssetStrongReference UE::UAF::TControlRigTraitBase::FInstanceData::GetTargetAssetReference(const TSharedData * SharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-347468"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedVariablesData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 237 · prototype

```
int32 UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedVariablesData(const UE::UAF::FTraitBinding & Binding,const TSharedData * SharedData,FControlRigVariableMappings::FCustomPropertyMappings & OutMappings)
```

Комментарий исходника

```
Returns the property, variable name and the memory of the variable (as target) and the memory of the latent property (as source)
```

<a id="sym-347469"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedControlsData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 238 · prototype

```
int32 UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedControlsData(const UE::UAF::FTraitBinding & Binding,const TSharedData * SharedData,FControlRigVariableMappings::FCustomPropertyMappings & OutMappings)
```

Реализация для этой записи пока не установлена.

<a id="sym-347470"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::MapUAFVariablesToControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 239 · prototype

```
void UE::UAF::TControlRigTraitBase::FInstanceData::MapUAFVariablesToControlRig(const UE::UAF::FTraitBinding & Binding,const TSharedData * SharedData,FControlRigVariableMappings::FCustomPropertyMappings & OutMappings)
```

Реализация для этой записи пока не установлена.

<a id="sym-347471"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::HandleOnInitialized_AnyThread

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 241 · prototype

```
void UE::UAF::TControlRigTraitBase::FInstanceData::HandleOnInitialized_AnyThread(URigVMHost *,const FName &)
```

[Разбор связанной реализации](symbols-0348.md#sym-347563)

<a id="sym-347472"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::InitializeCustomProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 243 · prototype

```
void UE::UAF::TControlRigTraitBase::FInstanceData::InitializeCustomProperties(const FTraitBinding & Binding,const TSharedData * SharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-347473"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::OnObjectsReinstanced

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 246 · prototype

```
void UE::UAF::TControlRigTraitBase::FInstanceData::OnObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0348.md#sym-347565)

<a id="sym-347474"></a>

## UE::UAF::TControlRigTraitBase::SerializeTraitSharedData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 254 · prototype

```
void UE::UAF::TControlRigTraitBase::SerializeTraitSharedData(FArchive & Ar,FAnimNextTraitSharedData & SharedData) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347566)

Комментарий исходника

```
FTrait impl
```

<a id="sym-347475"></a>

## UE::UAF::TControlRigTraitBase::GetNumLatentTraitProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 255 · prototype

```
uint32 UE::UAF::TControlRigTraitBase::GetNumLatentTraitProperties() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347567)

<a id="sym-347476"></a>

## UE::UAF::TControlRigTraitBase::GetLatentPropertyMemoryLayout

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 256 · prototype

```
UE::UAF::FTraitLatentPropertyMemoryLayout UE::UAF::TControlRigTraitBase::GetLatentPropertyMemoryLayout(const FAnimNextTraitSharedData & SharedData,FName PropertyName,uint32 PropertyIndex) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347568)

<a id="sym-347477"></a>

## UE::UAF::TControlRigTraitBase::OnBecomeRelevant

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 259 · prototype

```
void UE::UAF::TControlRigTraitBase::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347569)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-347478"></a>

## UE::UAF::TControlRigTraitBase::PreUpdate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 260 · prototype

```
void UE::UAF::TControlRigTraitBase::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347570)

<a id="sym-347479"></a>

## UE::UAF::TControlRigTraitBase::PostEvaluate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 263 · prototype

```
void UE::UAF::TControlRigTraitBase::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347571)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-347480"></a>

## UE::UAF::TControlRigTraitBase::GetNumChildren

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 266 · prototype

```
uint32 UE::UAF::TControlRigTraitBase::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347572)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-347481"></a>

## UE::UAF::TControlRigTraitBase::GetChildren

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 267 · prototype

```
void UE::UAF::TControlRigTraitBase::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347573)

<a id="sym-347482"></a>

## UE::UAF::TControlRigTraitBase::AddReferencedObjects

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 270 · prototype

```
void UE::UAF::TControlRigTraitBase::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347574)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-347483"></a>

## UE::UAF::TControlRigTraitBase::GetControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 273 · prototype

```
UControlRig * UE::UAF::TControlRigTraitBase::GetControlRig(FInstanceData * InstanceData)
```

[Разбор связанной реализации](symbols-0348.md#sym-347575)

<a id="sym-347484"></a>

## UE::UAF::TControlRigTraitBase::CreateControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 275 · prototype

```
bool UE::UAF::TControlRigTraitBase::CreateControlRig(UObject * InAnimContext,UObject * InBindableObject,FControlRigAssetStrongReference InControlRigAssetReference,FInstanceData * InstanceData)
```

[Разбор связанной реализации](symbols-0348.md#sym-347576)

<a id="sym-347485"></a>

## UE::UAF::TControlRigTraitBase::SetBindableObject

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 276 · prototype

```
bool UE::UAF::TControlRigTraitBase::SetBindableObject(UControlRig * ControlRig,UObject * InAnimContext,UObject * InBindableObject)
```

[Разбор связанной реализации](symbols-0348.md#sym-347577)

<a id="sym-347486"></a>

## UE::UAF::TControlRigTraitBase::GetTargetAssetReference

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 278 · prototype

```
FControlRigAssetStrongReference UE::UAF::TControlRigTraitBase::GetTargetAssetReference(const FSharedData * SharedData,const TTraitBinding<IUpdate> & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-347487"></a>

## UE::UAF::TControlRigTraitBase::GetProgrammaticPins

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 281 · prototype

```
void UE::UAF::TControlRigTraitBase::GetProgrammaticPins(FAnimNextTraitSharedData * InSharedData,URigVMController * InController,int32 InParentPinIndex,const URigVMPin * TraitPin,const FString & InDefaultValue,struct FRigVMPinInfoArray & OutPinArray) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347578)

<a id="sym-347488"></a>

## UE::UAF::TControlRigTraitBase::GetLatentPropertyIndex

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 288 · prototype

```
int32 UE::UAF::TControlRigTraitBase::GetLatentPropertyIndex(const FAnimNextTraitSharedData & InSharedData,FName PropertyName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347579)

<a id="sym-347489"></a>

## UE::UAF::TControlRigTraitBase::GetLatentPropertyHandles

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 290 · prototype

```
uint32 UE::UAF::TControlRigTraitBase::GetLatentPropertyHandles(const FAnimNextTraitSharedData * InSharedData,TArray<FLatentPropertyMetadata> & OutLatentPropertyHandles,bool bFilterEditorOnly,const TFunction<uint16 (FName PropertyName)> & GetTraitLatentPropertyIndex) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347580)

<a id="sym-347490"></a>

## UE::UAF::TControlRigTraitBase::GetVariableSizeAndAlignment

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 299 · prototype

```
bool UE::UAF::TControlRigTraitBase::GetVariableSizeAndAlignment(const FRigVMExternalVariable & Variable,uint32 & PropertySize,uint32 & PropertyAlignment)
```

[Разбор связанной реализации](symbols-0348.md#sym-347581)

<a id="sym-347491"></a>

## UE::UAF::TControlRigTraitBase::GetControlSizeAndAlignment

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Internal/ControlRigTrait.h, строка 300 · prototype

```
bool UE::UAF::TControlRigTraitBase::GetControlSizeAndAlignment(ERigControlType ControlType,uint32 & PropertySize,uint32 & PropertyAlignment)
```

[Разбор связанной реализации](symbols-0348.md#sym-347582)

<a id="sym-347492"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::InitializeInstance

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 23 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::InitializeInstance()
```

AST · строки 23–26

```
25 Записывает в PoseAdapter значение MakeShareable(new FAnimNextControlRigPoseAdapter())
```

<a id="sym-347493"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::LinkToHierarchy

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 28 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::LinkToHierarchy(URigHierarchy * InHierarchy)
```

AST · строки 28–34

```
30 Если (InHierarchy)
32   Вызывает InHierarchy->LinkPoseAdapter(PoseAdapter)
```

<a id="sym-347494"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateControlRigRefPoseIfNeeded

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 36 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateControlRigRefPoseIfNeeded(UControlRig * ControlRig,const UObject * InstanceObject,const USkeletalMeshComponent * SkeletalMeshComponent,const UE::UAF::FReferencePose & InRefPose,bool bInSetRefPoseFromSkeleton,bool bIncludePoseInHash)
```

AST · строки 36–83

```
43 Вызывает check(ControlRig)
45 Если (!bInSetRefPoseFromSkeleton)
47   Завершает вызов без значения
50 Объявляет — int32 ExpectedHash = 0;
51 Записывает в ExpectedHash значение HashCombine(ExpectedHash, (int32)reinterpret_cast<uintptr_t>(InstanceObject))
52 Записывает в ExpectedHash значение HashCombine(ExpectedHash, (int32)reinterpret_cast<uintptr_t>(SkeletalMeshComponent))
54 Если (SkeletalMeshComponent)
56   Записывает в ExpectedHash значение HashCombine(ExpectedHash, (int32)reinterpret_cast<uintptr_t>(SkeletalMeshComponent->GetSkeletalMeshAsset()))
59 Если (bIncludePoseInHash)
61   Объявляет — const int32 NumRefTransforms = InRefPose.ReferenceLocalTransforms.Num();
62   Цикл — for (int32 Index = 0; Index < NumRefTransforms; Index++)
64     Объявляет — const FTransform& Transform = InRefPose.ReferenceLocalTransforms[Index];
65     Объявляет — const FQuat Rotation = Transform.GetRotation();
67     Записывает в ExpectedHash значение HashCombine(ExpectedHash, GetTypeHash(Transform.GetTranslation()))
68     Записывает в ExpectedHash значение HashCombine(ExpectedHash, GetTypeHash(FVector4(Rotation.X, Rotation.Y, Rotation.Z, Rotation.W)))
69     Записывает в ExpectedHash значение HashCombine(ExpectedHash, GetTypeHash(Transform.GetScale3D()))
73 Если (RefPoseSetterHash.IsSet() && (ExpectedHash == RefPoseSetterHash.GetValue()))
75   Завершает вызов без значения
78 Объявляет — const FReferenceSkeleton* RefSkeleton = FAnimNextControlRigPoseAdapter::GetReferenceSkeleton(InRefPose);
79 Вызывает check(RefSkeleton != nullptr)
80 Вызывает ControlRig->SetBoneInitialTransformsFromRefSkeleton(*RefSkeleton)
82 Записывает в RefPoseSetterHash значение ExpectedHash
```

<a id="sym-347495"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateInputOutputMappingIfRequired

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 85 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateInputOutputMappingIfRequired(UControlRig * InControlRig,URigHierarchy * InHierarchy,const UE::UAF::FReferencePose & InRefPose,int32 InCurrentLOD,const TArray<FBoneReference> & InInputBonesToTransfer,const TArray<FBoneReference> & InOutputBonesToTransfer,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInTransferPoseInGlobalSpace,bool bInResetInputPoseToInitial)
```

AST с фрагментами · строки 85–116

```
95 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
97 Если (InHierarchy == nullptr)
99   Завершает вызов без значения
102 Вызывает InHierarchy->UnlinkPoseAdapter()
104 Если (!PoseAdapter.IsValid())
106   Завершает вызов без значения
109 Вызывает PoseAdapter->UpdateInputOutputMappingIfRequired(InControlRig , InHierarchy , InRefPose , InCurrentLOD , InNodeMappingContainer , bInTransferPoseInGlobalSpace , bInResetInputPoseToInitial)
```

<a id="sym-347496"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateInput

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 118 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateInput(UControlRig * ControlRig,UE::UAF::FKeyframeState & InOutput,const FControlRigIOSettings & InInputSettings,const FControlRigIOSettings & InOutputSettings,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInExecute,bool bInTransferInputPose,bool bInResetInputPoseToInitial,bool bInTransferPoseInGlobalSpace,bool bInTransferInputCurves)
```

AST с фрагментами · строки 118–197

```
129 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
131 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
132 Если (Hierarchy == nullptr)
134   Завершает вызов без значения
137 Ветка препроцессора — #if WITH_EDITOR
139   Если (bInExecute && Hierarchy->IsTracingChanges())
141     Вызывает Hierarchy->ResetTransformStack()
145 Если (InOutputSettings.bUpdatePose && PoseAdapter)
147   Если (InInputSettings.bUpdatePose)
152     Если (!PoseAdapter->GetBonesToResetToInitial().IsEmpty())
154       Объявляет — FRigHierarchyValidityBracket ValidityBracket(Hierarchy);
156       Ветка препроцессора — #if WITH_EDITOR
158         Объявляет — UControlRig::FTransientControlPoseScope PoseScope(ControlRig);
160       Перебор — for (const int32& BoneElementIndex : PoseAdapter->GetBonesToResetToInitial())
162         Если (FRigTransformElement* BoneElement = Hierarchy->Get<FRigBoneElement>(BoneElementIndex))
164           Объявляет — const FTransform InitialLocalTransform = Hierarchy->GetTransform(BoneElement, ERigTransformType::InitialLocal);
165           Вызывает BoneElement->GetTransform().Set(ERigTransformType::CurrentLocal, InitialLocalTransform)
166           Вызывает BoneElement->GetDirtyState().MarkClean(ERigTransformType::CurrentLocal)
167           Вызывает BoneElement->GetDirtyState().MarkDirty(ERigTransformType::CurrentGlobal)
173     Если (bInTransferInputPose && InOutput.Pose.GetNumBones() == PoseAdapter->GetLocalPose().Num())
175       Вызывает PoseAdapter->MarkDependentsDirty()
176       Вызывает PoseAdapter->CopyBonesFrom(InOutput.Pose)
177       Вызывает PoseAdapter->UpdateDirtyStates(true)
181   Если (InInputSettings.bUpdateCurves || InOutputSettings.bUpdateCurves)
183     Вызывает Hierarchy->UnsetCurveValues()
185     Объявляет — const TArray<FRigBaseElement*> HierarchyCurves = Hierarchy->GetCurvesFast();
186     Вызывает PoseAdapter->SetHierarchyCurvesLookup(HierarchyCurves)
187     Вызывает PoseAdapter->SetPoseCurveToHierarchyCurve(HierarchyCurves, InOutput.Curves)
191 Ветка препроцессора — #if WITH_EDITOR
192   Если (bInExecute && Hierarchy->IsTracingChanges())
194     Вызывает Hierarchy->StorePoseForTrace(TEXT("FAnimNode_ControlRigBase::UpdateInput"))
```

<a id="sym-347497"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateOutput

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 199 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateOutput(UControlRig * ControlRig,UE::UAF::FKeyframeState & InOutput,const FControlRigIOSettings & InOutputSettings,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInExecute,bool bInTransferPoseInGlobalSpace)
```

AST с фрагментами · строки 199–297

```
206 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
208 Объявляет — URigHierarchy* Hierarchy = ControlRig->GetHierarchy();
209 Если (Hierarchy == nullptr)
211   Завершает вызов без значения
214 Если (InOutputSettings.bUpdatePose && PoseAdapter)
217   Если (PoseAdapter->GetTransferInLocalSpace())
219     Вызывает PoseAdapter->ConvertToLocalPose()
221   Иначе
223     Вызывает PoseAdapter->ConvertToGlobalPose()
227   Если (!PoseAdapter->GetTransferInLocalSpace())
229     Если (PoseAdapter->GetGlobalPose().Num() == InOutput.Pose.GetNumBones())
231       Вызывает PoseAdapter->ConvertToLocalPose()
235   Вызывает InOutput.Pose.CopyTransformsFrom(PoseAdapter->GetLocalPose())
238 Если (InOutputSettings.bUpdateCurves)
240   Объявляет — const TArray<int32>& ChangedCurveIndices = Hierarchy->GetChangedCurveIndices();
241   Если (ChangedCurveIndices.Num() > 0)
243     Объявляет — const TArray<FRigBaseElement*> HierarchyCurves = Hierarchy->GetCurvesFast();
245     Объявляет — int32 CurveIndex = 0;
246     Объявляет — int32 CurvesCopied = 0;
247     Вызывает InOutput.Curves.ForEachElement([this, &CurveIndex, &CurvesCopied, &HierarchyCurves](const UE::Anim::FCurveElement& InCurveElement) { // the index stored here is the sub index of the curve (the index of the curve within the list of curves) const int32& HierarchyIndex = PoseAdapter->GetPoseCurveToHierarchyCurve()[CurveIndex]; if (HierarchyIndex != INDEX_NONE) { const FRigCurveElement* HierarchyCurve = CastChecked<FRigCurveElement>(HierarchyCurves[HierarchyIndex]); if (HierarchyCurve->IsValueSet()) { const_cast<UE::Anim::FCurveElement*>(&InCurveElement)->Value = HierarchyCurve->Get(); } CurvesCopied++; } CurveIndex++; })
263     Если (CurvesCopied < HierarchyCurves.Num())
265       Вызывает HierarchyCurveCopied.SetNumUninitialized(Hierarchy->Num())
266       Вызывает FMemory::Memzero(HierarchyCurveCopied.GetData(), HierarchyCurveCopied.GetAllocatedSize())
268       Объявляет — FBlendedCurve ControlRigCurves;
269       Вызывает ControlRigCurves.Reserve(ChangedCurveIndices.Num())
270       Перебор — for (const int32& ChangedCurveIndex : ChangedCurveIndices)
272         Если (!HierarchyCurveCopied[ChangedCurveIndex])
274           Если (const FRigCurveElement* HierarchyCurve = Hierarchy->Get<FRigCurveElement>(ChangedCurveIndex))
276             Если (HierarchyCurve->IsValueSet())
278               Вызывает ControlRigCurves.Add(HierarchyCurve->GetFName(), HierarchyCurve->Get())
281           Записывает в HierarchyCurveCopied[ChangedCurveIndex] значение true
285       Вызывает InOutput.Curves.Combine(ControlRigCurves)
290 Ветка препроцессора — #if WITH_EDITOR
291   Если (bInExecute && Hierarchy->IsTracingChanges())
293     Вызывает Hierarchy->StorePoseForTrace(TEXT("FAnimNode_ControlRigBase::UpdateOutput"))
294     Вызывает Hierarchy->DumpTransformStackToFile()
```

<a id="sym-347498"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateOutput::__anon77ee309a0102

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 248 · function

```
UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::UpdateOutput::__anon77ee309a0102(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 248–261

```
247 Захват лямбды — [this, &CurveIndex, &CurvesCopied, &HierarchyCurves]
250 Объявляет — const int32& HierarchyIndex = PoseAdapter->GetPoseCurveToHierarchyCurve()[CurveIndex];
251 Если (HierarchyIndex != INDEX_NONE)
253   Объявляет — const FRigCurveElement* HierarchyCurve = CastChecked<FRigCurveElement>(HierarchyCurves[HierarchyIndex]);
254   Если (HierarchyCurve->IsValueSet())
256     Записывает в const_cast<UE::Anim::FCurveElement*>(&InCurveElement)->Value значение HierarchyCurve->Get()
258   Операция — CurvesCopied++
260 Операция — CurveIndex++
```

<a id="sym-347499"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::CheckPoseAdapter

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 299 · function

```
bool UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::CheckPoseAdapter() const
```

AST с фрагментами · строки 299–308

```
301 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
303 Если (!PoseAdapter.IsValid())
305   Возвращает false
307 Возвращает true
```

<a id="sym-347500"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::IsUpdateToDate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 310 · function

```
bool UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::IsUpdateToDate(const URigHierarchy * InHierarchy) const
```

AST с фрагментами · строки 310–319

```
312 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
314 Если (!PoseAdapter->IsUpdateToDate(InHierarchy))
316   Возвращает false
318 Возвращает true
```

<a id="sym-347501"></a>

## UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::PerformUpdateToDate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigHierarchyMappings.cpp, строка 321 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings::PerformUpdateToDate(UControlRig * ControlRig,URigHierarchy * InHierarchy,const UE::UAF::FReferencePose & InRefPose,int32 InCurrentLOD,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInTransferPoseInGlobalSpace,bool bInResetInputPoseToInitial)
```

AST с фрагментами · строки 321–337

```
329 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
331 Если (!PoseAdapter->IsUpdateToDate(InHierarchy))
333   Вызывает InHierarchy->UnlinkPoseAdapter()
334   Вызывает PoseAdapter->UpdateInputOutputMappingIfRequired(ControlRig, InHierarchy, InRefPose, InCurrentLOD, InNodeMappingContainer, bInTransferPoseInGlobalSpace, bInResetInputPoseToInitial)
335   Вызывает InHierarchy->LinkPoseAdapter(PoseAdapter)
```

<a id="sym-347502"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::StartupModule

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 37 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::StartupModule()
```

AST · строки 37–70

```
39 Ветка препроцессора — #if WITH_EDITOR
41   Записывает в OnObjectsReinstancedHandle значение FCoreUObjectDelegates::OnObjectsReinstanced.AddLambda([this](const FReplacementObjectMap& ObjectMap) { if (OnObjectsReinstanced.IsBound()) { OnObjectsReinstanced.Broadcast(ObjectMap); } })
49   Записывает в VariableProvider значение MakeShared<FAnimNextControlRigVariableProvider>()
52 Объявляет — FRigVMRegistry& RigVMRegistry = FRigVMRegistry::Get();
54 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FControlRigAssetStrongReference::StaticStruct() };
59 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UControlRigRuntimeAsset::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, };
64 Вызывает RigVMRegistry.RegisterStructTypes(AllowedStructTypes)
65 Вызывает RigVMRegistry.RegisterObjectTypes(AllowedObjectTypes)
67 Вызывает RegisterGraphFactories()
68 Вызывает RegisterSystemFactories()
69 Вызывает RegisterAssetData()
```

<a id="sym-347503"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::StartupModule::__anon392254220102

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 42 · function

```
UE::UAF::ControlRig::FAnimNextControlRigModule::StartupModule::__anon392254220102(const FReplacementObjectMap& ObjectMap)
```

Лямбда AST · строки 42–47

```
41 Захват лямбды — [this]
43 Если (OnObjectsReinstanced.IsBound())
45   Вызывает OnObjectsReinstanced.Broadcast(ObjectMap)
```

<a id="sym-347504"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::ShutdownModule

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 72 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::ShutdownModule()
```

AST · строки 72–80

```
74 Вызывает UnregisterAssetData()
75 Ветка препроцессора — #if WITH_EDITOR
76   Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.Remove(OnObjectsReinstancedHandle)
78   Вызывает VariableProvider.Reset()
```

<a id="sym-347505"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterGraphFactories

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 82 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterGraphFactories() const
```

AST · строки 82–103

```
84 Объявляет — FAnimNextFactoryParams Params;
85 Вызывает Params.AddTraitStruct<FControlRigTraitSharedData_v2>(ETraitVariableMapping::All, 0)
87 Вызывает FAnimGraphFactory::RegisterAsset<FUAFGraphFactoryAsset_ControlRig>( MoveTemp(Params), [](const FUAFGraphFactoryAsset_ControlRig& AssetData, FAnimNextFactoryParams& InOutParams) { ensure( InOutParams.AccessTraitStruct<FControlRigTraitSharedData_v2>(0, [&AssetData, &InOutParams](FControlRigTraitSharedData_v2& InStruct) { InStruct.ControlRigAssetReference = AssetData.ControlRigAssetReference; })); // Add control rig variables to public api for the graph if (AssetData.ControlRigAssetReference.IsValid()) { InOutParams.AddPublicVariablesRigVMAsset(AssetData.ControlRigAssetReference.Get()); } })
```

<a id="sym-347506"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterGraphFactories::__anon392254220202

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 90 · function

```
UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterGraphFactories::__anon392254220202(const FUAFGraphFactoryAsset_ControlRig& AssetData, FAnimNextFactoryParams& InOutParams)
```

Лямбда AST · строки 90–102

```
89 Захват лямбды — []
91 Вызывает ensure( InOutParams.AccessTraitStruct<FControlRigTraitSharedData_v2>(0, [&AssetData, &InOutParams](FControlRigTraitSharedData_v2& InStruct) { InStruct.ControlRigAssetReference = AssetData.ControlRigAssetReference; }))
98 Если (AssetData.ControlRigAssetReference.IsValid())
100   Вызывает InOutParams.AddPublicVariablesRigVMAsset(AssetData.ControlRigAssetReference.Get())
```

<a id="sym-347507"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterGraphFactories::__anon392254220202::__anon392254220302

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 93 · function

```
UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterGraphFactories::__anon392254220202::__anon392254220302(FControlRigTraitSharedData_v2& InStruct)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [&AssetData, &InOutParams]
94 Записывает в InStruct.ControlRigAssetReference значение AssetData.ControlRigAssetReference
```

<a id="sym-347508"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 105 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories() const
```

AST · строки 105–134

```
108 Объявляет — FUAFSystemFactoryParams Params;
109 Вызывает Params.AddComponent<FUAFSimplePrePhysicsGraphComponent>()
110 Вызывает Params.AddPublicVariablesStruct<FControlRigTraitSharedData_v2>()
111 Вызывает Params.AddPublicVariablesStruct<FInjectionSiteTraitData>()
114 Вызывает FSystemFactory::RegisterAsset<FUAFGraphFactoryAsset_ControlRig>( MoveTemp(Params), [](const FUAFGraphFactoryAsset_ControlRig& AssetData, FUAFSystemFactoryParams& Params) { ensure(Params.AccessVariablesStruct<FInjectionSiteTraitData>([&AssetData, &Params](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.ControlRigAssetReference.Get(); })); ensure(Params.AccessVariablesStruct<FControlRigTraitSharedData_v2>([&AssetData, &Params](FControlRigTraitSharedData_v2& InStruct) { InStruct.ControlRigAssetReference = AssetData.ControlRigAssetReference; })); if (AssetData.ControlRigAssetReference.IsValid()) { Params.AddPublicVariablesRigVMAsset(AssetData.ControlRigAssetReference.Get()); } })
```

<a id="sym-347509"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories::__anon392254220402

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 117 · function

```
UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories::__anon392254220402(const FUAFGraphFactoryAsset_ControlRig& AssetData, FUAFSystemFactoryParams& Params)
```

Лямбда AST · строки 117–132

```
116 Захват лямбды — []
118 Вызывает ensure(Params.AccessVariablesStruct<FInjectionSiteTraitData>([&AssetData, &Params](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.ControlRigAssetReference.Get(); }))
123 Вызывает ensure(Params.AccessVariablesStruct<FControlRigTraitSharedData_v2>([&AssetData, &Params](FControlRigTraitSharedData_v2& InStruct) { InStruct.ControlRigAssetReference = AssetData.ControlRigAssetReference; }))
128 Если (AssetData.ControlRigAssetReference.IsValid())
130   Вызывает Params.AddPublicVariablesRigVMAsset(AssetData.ControlRigAssetReference.Get())
```

<a id="sym-347510"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories::__anon392254220402::__anon392254220502

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 119 · function

```
UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories::__anon392254220402::__anon392254220502(FInjectionSiteTraitData& InStruct)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&AssetData, &Params]
120 Записывает в InStruct.Graph.Asset значение AssetData.ControlRigAssetReference.Get()
```

<a id="sym-347511"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories::__anon392254220402::__anon392254220602

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 124 · function

```
UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterSystemFactories::__anon392254220402::__anon392254220602(FControlRigTraitSharedData_v2& InStruct)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [&AssetData, &Params]
125 Записывает в InStruct.ControlRigAssetReference значение AssetData.ControlRigAssetReference
```

<a id="sym-347512"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterAssetData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 136 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterAssetData()
```

AST · строки 136–151

```
138 Ветка препроцессора — #if WITH_EDITORONLY_DATA
139   Записывает в ControlRigBlueprintClassPath значение UE::UAF::FAssetDataFactory::RegisterAsset<FUAFGraphFactoryAsset_ControlRig, UControlRigBlueprint>( [](const UControlRigBlueprint* Blueprint) { return FUAFGraphFactoryAsset_ControlRig(Blueprint->GetControlRigAssetReference().GetBlueprintClass()); })
146 Записывает в ControlRigBlueprintGeneratedClassPath значение UE::UAF::FAssetDataFactory::RegisterAsset<FUAFGraphFactoryAsset_ControlRig, UControlRigBlueprintGeneratedClass>( [](const UControlRigBlueprintGeneratedClass* BlueprintClass) { return FUAFGraphFactoryAsset_ControlRig(const_cast<UControlRigBlueprintGeneratedClass*>(BlueprintClass)); })
```

<a id="sym-347513"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterAssetData::__anon392254220702

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 141 · function

```
UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterAssetData::__anon392254220702(const UControlRigBlueprint* Blueprint)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — []
142 Возвращает FUAFGraphFactoryAsset_ControlRig(Blueprint->GetControlRigAssetReference().GetBlueprintClass())
```

<a id="sym-347514"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterAssetData::__anon392254220802

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 148 · function

```
UE::UAF::ControlRig::FAnimNextControlRigModule::RegisterAssetData::__anon392254220802(const UControlRigBlueprintGeneratedClass* BlueprintClass)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — []
149 Возвращает FUAFGraphFactoryAsset_ControlRig(const_cast<UControlRigBlueprintGeneratedClass*>(BlueprintClass))
```

<a id="sym-347515"></a>

## UE::UAF::ControlRig::FAnimNextControlRigModule::UnregisterAssetData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigModule.cpp, строка 153 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigModule::UnregisterAssetData() const
```

AST · строки 153–159

```
155 Ветка препроцессора — #if WITH_EDITORONLY_DATA
156   Вызывает FAssetDataFactory::UnregisterAsset(ControlRigBlueprintClassPath)
158 Вызывает FAssetDataFactory::UnregisterAsset(ControlRigBlueprintGeneratedClassPath)
```

<a id="sym-347516"></a>

## UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::UpdateInputOutputMappingIfRequired

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigPoseAdapter.cpp, строка 12 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::UpdateInputOutputMappingIfRequired(UControlRig * InControlRig,URigHierarchy * InHierarchy,const UE::UAF::FReferencePose & InRefPose,const int32 InCurentLOD,const TWeakObjectPtr<UNodeMappingContainer> & InNodeMappingContainer,bool bInTransferPoseInGlobalSpace,bool bInResetInputPoseToInitial)
```

AST с фрагментами · строки 12–196

```
20 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
22 Если (InHierarchy == nullptr)
24   Завершает вызов без значения
27 Вызывает ParentPoseIndices.Reset()
28 Вызывает RequiresHierarchyForSpaceConversion.Reset()
29 Вызывает ElementIndexToPoseIndex.Reset()
30 Вызывает PoseIndexToElementIndex.Reset()
31 Вызывает GlobalPose.Reset()
32 Вызывает LocalPose.Reset()
33 Вызывает HierarchyCurveLookup.Reset()
35 Объявляет — const int32 NumBonesInPose = InRefPose.GetNumBonesForLOD(InCurentLOD);
37 Вызывает ParentPoseIndices.Reserve(NumBonesInPose)
38 Вызывает RequiresHierarchyForSpaceConversion.Reserve(NumBonesInPose)
39 Вызывает GlobalPose.AddDefaulted(NumBonesInPose)
40 Вызывает LocalPose.AddDefaulted(NumBonesInPose)
42 Записывает в bTransferInLocalSpace значение !(bInTransferPoseInGlobalSpace || InNodeMappingContainer.IsValid())
44 Вызывает ParentPoseIndices.SetNumUninitialized(NumBonesInPose)
45 Цикл — for (int32 Index = 0; Index < NumBonesInPose; Index++)
47   Записывает в ParentPoseIndices[Index] значение FCompactPoseBoneIndex(InRefPose.GetLODParentBoneIndex(InCurentLOD, Index))
49 Вызывает RequiresHierarchyForSpaceConversion.AddDefaulted(NumBonesInPose)
51 Вызывает UpdateDirtyStates()
53 Объявляет — TArray<int32> MappedBoneElementIndices;
54 Если (NumBonesInPose > 0)
56   Вызывает ElementIndexToPoseIndex.Reserve(NumBonesInPose)
57   Вызывает PoseIndexToElementIndex.Reserve(NumBonesInPose)
59   Объявляет — const FReferenceSkeleton* RefSkeleton = GetReferenceSkeleton(InRefPose);
60   Если (const USkeleton* Skeleton = InRefPose.GetSkeletonAsset())
62     Записывает в RefSkeleton значение &Skeleton->GetReferenceSkeleton()
66   Если (InNodeMappingContainer.IsValid())
69     Объявляет — TMap<FName, FName> TargetToSourceMappingTable;
70     Вызывает InNodeMappingContainer->GetTargetToSourceMappingTable(TargetToSourceMappingTable)
73     Цикл — for (uint16 Index = 0; Index < NumBonesInPose; ++Index)
76       Объявляет — const FSkeletonPoseBoneIndex BoneIndex(InRefPose.GetSkeletonBoneIndexFromLODBoneIndex(Index));
77       Если (BoneIndex.IsValid())
79         Объявляет — const FName TargetNodeName = RefSkeleton->GetBoneName(BoneIndex.GetInt());
80         Объявляет — const FName* SourceName = TargetToSourceMappingTable.Find(TargetNodeName);
81         Если (SourceName)
83           Объявляет — const int32 ElementIndex = InHierarchy->GetIndex({ *SourceName, ERigElementType::Bone });
84           Если (ElementIndex != INDEX_NONE)
86             Вызывает MappedBoneElementIndices.Add(ElementIndex)
87             Вызывает ElementIndexToPoseIndex.Add(static_cast<uint16>(ElementIndex), Index)
88             Вызывает PoseIndexToElementIndex.Add(ElementIndex)
89             Записывает в LocalPose[Index] значение InHierarchy->GetLocalTransform(ElementIndex)
90             Записывает в GlobalPose[Index] значение InHierarchy->GetGlobalTransform(ElementIndex)
91             Переходит к следующей итерации — continue;
95       Вызывает PoseIndexToElementIndex.Add(INDEX_NONE)
98   Иначе
100     Объявляет — TArray<FName> NodeNames;
101     Объявляет — TArray<FNodeItem> NodeItems;
102     Вызывает InControlRig->GetMappableNodeData(NodeNames, NodeItems)
105     Цикл — for (uint16 Index = 0; Index < NumBonesInPose; ++Index)
107       Объявляет — const FSkeletonPoseBoneIndex BoneIndex(InRefPose.GetSkeletonBoneIndexFromLODBoneIndex(Index));
108       Если (BoneIndex.IsValid())
110         Объявляет — const FName BoneName = RefSkeleton->GetBoneName(BoneIndex.GetInt());
111         Если (NodeNames.Contains(BoneName))
113           Объявляет — const int32 ElementIndex = InHierarchy->GetIndex({ BoneName, ERigElementType::Bone });
114           Если (ElementIndex != INDEX_NONE)
116             Вызывает MappedBoneElementIndices.Add(ElementIndex)
117             Вызывает ElementIndexToPoseIndex.Add(static_cast<uint16>(ElementIndex), Index)
118             Вызывает PoseIndexToElementIndex.Add(ElementIndex)
119             Записывает в LocalPose[Index] значение InHierarchy->GetLocalTransform(ElementIndex)
120             Записывает в GlobalPose[Index] значение InHierarchy->GetGlobalTransform(ElementIndex)
121             Переходит к следующей итерации — continue;
125       Вызывает PoseIndexToElementIndex.Add(INDEX_NONE)
131   Если (bTransferInLocalSpace)
133     Перебор — for (const int32& BoneElementIndex : MappedBoneElementIndices)
135       Объявляет — const int32 HierarchyParentIndex = InHierarchy->GetFirstParent(BoneElementIndex);
136       Объявляет — const int16 PoseIndex = ElementIndexToPoseIndex.FindChecked(BoneElementIndex);
137       Объявляет — const FBoneIndexType ParentIndex = ParentPoseIndices[PoseIndex].GetBoneIndex();
139       Объявляет — FName HierarchyParentName(NAME_None);
140       Объявляет — FName PoseParentName(NAME_None);
142       Если (HierarchyParentIndex != INDEX_NONE)
144         Записывает в HierarchyParentName значение InHierarchy->Get(HierarchyParentIndex)->GetFName()
146       Если (ParentIndex != INVALID_BONE_INDEX)
148         Объявляет — FBoneIndexType SkeletonIndex = InRefPose.GetSkeletonBoneIndexFromLODBoneIndex(ParentIndex);
149         Если (SkeletonIndex != INVALID_BONE_INDEX && RefSkeleton->IsValidIndex((int32)SkeletonIndex))
151           Записывает в PoseParentName значение RefSkeleton->GetBoneName((int32)SkeletonIndex)
155       Если (HierarchyParentName.IsEqual(PoseParentName, ENameCase::CaseSensitive))
157         Переходит к следующей итерации — continue;
160       Записывает в RequiresHierarchyForSpaceConversion[PoseIndex] значение true
161       Вызывает check(PoseIndexToElementIndex[PoseIndex] != INDEX_NONE)
162       Записывает в bTransferInLocalSpace значение false
167   Объявляет — const TArray<FRigBaseElement*>& HierarchyBones = InHierarchy->GetBonesFast();
168   Объявляет — const bool bMapsAllBones = MappedBoneElementIndices.Num() == HierarchyBones.Num();
169   Вызывает BonesToResetToInitial.Reset()
170   Записывает в bRequiresResetPoseToInitial значение bInResetInputPoseToInitial && !bMapsAllBones
172   Если (bRequiresResetPoseToInitial)
174     Вызывает BonesToResetToInitial.Reserve(HierarchyBones.Num() - MappedBoneElementIndices.Num())
177     Объявляет — TArray<bool> BoneIsMapped;
178     Вызывает BoneIsMapped.AddZeroed(HierarchyBones.Num())
179     Перебор — for (const int32& MappedTransformIndex : MappedBoneElementIndices)
181       Объявляет — const FRigBaseElement* MappedElement = InHierarchy->Get(MappedTransformIndex);
182       Вызывает check(MappedElement)
183       Записывает в BoneIsMapped[MappedElement->GetSubIndex()] значение true
187     Цикл — for (int32 UnmappedBoneIndex = 0; UnmappedBoneIndex < BoneIsMapped.Num(); UnmappedBoneIndex++)
189       Если (!BoneIsMapped[UnmappedBoneIndex])
191         Вызывает BonesToResetToInitial.Add(HierarchyBones[UnmappedBoneIndex]->GetIndex())
```

<a id="sym-347517"></a>

## UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::GetReferenceSkeleton

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigPoseAdapter.cpp, строка 198 · function

```
const FReferenceSkeleton * UE::UAF::ControlRig::FAnimNextControlRigPoseAdapter::GetReferenceSkeleton(const UE::UAF::FReferencePose & InRefPose)
```

AST · строки 198–212

```
200 Объявляет — const FReferenceSkeleton* ReferenceSkeleton = nullptr;
202 Если (const USkeletalMesh* SkeletalMesh = InRefPose.GetSkeletalMeshAsset())
204   Записывает в ReferenceSkeleton значение &SkeletalMesh->GetRefSkeleton()
206 Иначе
206   Если (const USkeleton* Skeleton = InRefPose.GetSkeletonAsset())
208     Записывает в ReferenceSkeleton значение &Skeleton->GetReferenceSkeleton()
211 Возвращает ReferenceSkeleton
```

<a id="sym-347518"></a>

## UE::UAF::ControlRig::GetAnimNextVariableReferenceFromRigVMExternalVariable

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigVariableProvider.cpp, строка 8 · function

```
FAnimNextVariableReference UE::UAF::ControlRig::GetAnimNextVariableReferenceFromRigVMExternalVariable(const FRigVMExternalVariable & RigVMVariable,const IRigVMRuntimeAssetInterface * Asset)
```

Границы Ctags · строки 8–12

```
11 Возвращает FAnimNextVariableReference::FromName(RigVMVariable.GetName(), Cast<const UObject>(Asset))
```

<a id="sym-347519"></a>

## UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::FAnimNextControlRigVariableProvider

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigVariableProvider.cpp, строка 23 · function

```
UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::FAnimNextControlRigVariableProvider()
```

AST · строки 23–26

```
25 Записывает в OnGetExtraObjectTagsHandle значение UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.AddStatic(&FAnimNextControlRigVariableProvider::GetAssetRegistryTags)
```

<a id="sym-347520"></a>

## UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::~FAnimNextControlRigVariableProvider

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigVariableProvider.cpp, строка 28 · function

```
UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::~FAnimNextControlRigVariableProvider()
```

Передаёт управление UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.Remove с аргументами OnGetExtraObjectTagsHandle. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.Remove(OnGetExtraObjectTagsHandle)
```

<a id="sym-347521"></a>

## UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::GetAssetRegistryTags

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigVariableProvider.cpp, строка 33 · function

```
void UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::GetAssetRegistryTags(FAssetRegistryTagsContext Context)
```

AST · строки 33–90

```
64 Если (const IRigVMEditorAssetInterface* RigVMAsset = Cast<IRigVMEditorAssetInterface>(Context.GetObject()))
66   Объявляет — FAnimNextAssetRegistryExports Exports;
68   Перебор — for (const FRigVMGraphVariableDescription& VariableDesc : RigVMAsset->GetAssetVariables())
70     Если (!VariableDesc.bPublic)
72       Переходит к следующей итерации — continue;
75     Объявляет — FAnimNextParamType AnimNextType = FAnimNextParamType::FromString(VariableDesc.CPPType);
76     Если (const FProperty* Property = RigVMAsset->GetRuntimeAssetInterface()->FindGeneratedPropertyByName(VariableDesc.Name))
78       Объявляет — FGuid Guid = FGuid::NewDeterministicGuid(Property->GetPathName());
79       Объявляет — FAnimNextExport ParameterExport = FAnimNextExport::MakeExport<FAnimNextVariableDeclarationData>(VariableDesc.Name, AnimNextType, Guid, EAnimNextExportedVariableFlags::Public | EAnimNextExportedVariableFlags::Declared);
80       Вызывает Exports.Exports.Add(ParameterExport)
85   Объявляет — FString TagValue;
86   Вызывает FAnimNextAssetRegistryExports::StaticStruct()->ExportText(TagValue, &Exports, nullptr, nullptr, PPF_None, nullptr)
87   Вызывает Context.AddTag(UObject::FAssetRegistryTag(UE::UAF::ExportsAnimNextAssetRegistryTag, TagValue, UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-347522"></a>

## UE::UAF::ControlRig::GetAnimNextVariableReferenceFromRigVMExternalVariable

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigVariableProvider.h, строка 14 · prototype

```
FAnimNextVariableReference UE::UAF::ControlRig::GetAnimNextVariableReferenceFromRigVMExternalVariable(const FRigVMExternalVariable & RigVMVariable,const IRigVMRuntimeAssetInterface * Asset)
```

[Разбор связанной реализации](symbols-0348.md#sym-347518)

<a id="sym-347523"></a>

## UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::FAnimNextControlRigVariableProvider

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigVariableProvider.h, строка 20 · prototype

```
UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::FAnimNextControlRigVariableProvider()
```

[Разбор связанной реализации](symbols-0348.md#sym-347519)

<a id="sym-347524"></a>

## UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::~FAnimNextControlRigVariableProvider

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigVariableProvider.h, строка 21 · prototype

```
UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::~FAnimNextControlRigVariableProvider()
```

[Разбор связанной реализации](symbols-0348.md#sym-347520)

<a id="sym-347525"></a>

## UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::GetVariableReferenceFromControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigVariableProvider.h, строка 23 · prototype

```
FAnimNextVariableReference UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::GetVariableReferenceFromControlRig(const FRigVMExternalVariable & RigVMVariable,const IRigVMRuntimeAssetInterface * Asset)
```

Реализация для этой записи пока не установлена.

<a id="sym-347526"></a>

## UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::GetAssetRegistryTags

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/AnimNextControlRigVariableProvider.h, строка 26 · prototype

```
void UE::UAF::ControlRig::FAnimNextControlRigVariableProvider::GetAssetRegistryTags(FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-0348.md#sym-347521)

<a id="sym-347527"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 23 · prototype

```
DEFINE_STAT(STAT_AnimNext_Task_ControlRig)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-347528"></a>

## FAnimNextControlRigTask::Initialize

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 26 · function

```
void FAnimNextControlRigTask::Initialize(bool bInitControlRig,const FControlRigVariableMappings::FCustomPropertyMappings * PropertyMappings)
```

AST · строки 26–64

```
28 Если (Params.ControlRig)
31   Если (PropertyMappings)
33     Вызывает Params.ControlRigVariableMappings.InitializeCustomProperties(Params.ControlRig, *PropertyMappings)
34     Вызывает Params.ControlRigVariableMappings.PropagateCustomInputProperties(Params.ControlRig)
37   Вызывает Params.ControlRigHierarchyMappings.InitializeInstance()
39   Если (Params.ControlRig->GetObjectBinding())
41     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(FControlRigObjectBinding::GetBindableObject(Params.ControlRig->GetObjectBinding()->GetBoundObject())))
43       Вызывает Params.ControlRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, SkeletalMeshComponent)
47   Если (bInitControlRig)
49     Вызывает Params.ControlRig->Initialize(true)
50     Вызывает Params.ControlRig->RequestInit()
53   Вызывает Params.ControlRigHierarchyMappings.ResetRefPoseSetterHash()
54   Вызывает Params.ControlRigVariableMappings.ResetCurvesInputToControlCache()
55   Вызывает Params.ControlRigVariableMappings.CacheCurveMappings(Params.InputMapping, Params.OutputMapping, Params.ControlRig->GetHierarchy())
57   Если (PropertyMappings)
60     Вызывает Params.ControlRigVariableMappings.InitializeCustomProperties(Params.ControlRig, *PropertyMappings)
61     Вызывает Params.ControlRigVariableMappings.PropagateCustomInputProperties(Params.ControlRig)
```

<a id="sym-347529"></a>

## FAnimNextControlRigTask::RequestInit

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 66 · function

```
void FAnimNextControlRigTask::RequestInit()
```

AST · строки 66–77

```
68 Если (UControlRig* ControlRig = GetControlRig())
70   Вызывает ControlRig->RequestInit()
72 Записывает в Params.bControlRigRequiresInitialization значение true
73 Записывает в Params.LastBonesSerialNumberForCacheBones значение 0
74 Вызывает Params.ControlRigHierarchyMappings.InitializeInstance()
75 Вызывает Params.ControlRigHierarchyMappings.ResetRefPoseSetterHash()
76 Записывает в Params.bUpdateInputOutputMapping значение true
```

<a id="sym-347530"></a>

## FAnimNextControlRigTask::OnControlRigInitialized

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 79 · function

```
void FAnimNextControlRigTask::OnControlRigInitialized()
```

Передаёт управление Params.ControlRigHierarchyMappings.ResetRefPoseSetterHash без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Params.ControlRigHierarchyMappings.ResetRefPoseSetterHash()
```

<a id="sym-347531"></a>

## FAnimNextControlRigTask::Execute

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 85 · function

```
void FAnimNextControlRigTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST с фрагментами · строки 85–130

```
87 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Task_ControlRig)
88 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
90 Объявляет — using namespace UE::UAF;
92 Если (VM.GetActiveNamedSet())
95   Завершает вызов без значения
98 Объявляет — TUniquePtr<FKeyframeState> KeyframeOut;
100 Если (Params.bConsumesPreviousPose)
103   Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeOut))
108 Иначе
108   Если (const TUniquePtr<FKeyframeState>* SourcePose = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0))
110     Если (SourcePose->IsValid())
112       Записывает в KeyframeOut значение MakeUnique<FKeyframeState>(VM.MakeUninitializedKeyframe(false))
113       Вызывает KeyframeOut->Pose.CopyFrom((*SourcePose)->Pose)
114       Вызывает KeyframeOut->Curves.CopyFrom((*SourcePose)->Curves)
115       Вызывает KeyframeOut->Attributes.CopyFrom((*SourcePose)->Attributes)
119 Если (!KeyframeOut.IsValid())
121   Записывает в KeyframeOut значение MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(false))
124 Вызывает ExecuteControlRig(VM, *KeyframeOut.Get())
127 Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeOut))
129 Записывает в LastLOD значение VM.GetCurrentLOD()
```

<a id="sym-347532"></a>

## FAnimNextControlRigTask::ExecuteControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 132 · function

```
void FAnimNextControlRigTask::ExecuteControlRig(UE::UAF::FEvaluationVM & VM,UE::UAF::FKeyframeState & KeyFrameState) const
```

AST с фрагментами · строки 132–268

```
134 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
136 Если (Params.ControlRig)
139   Объявляет — UE::TScopeLock LockRig(Params.ControlRig->GetEvaluateMutex());
141   Объявляет — URigHierarchy* Hierarchy = Params.ControlRig->GetHierarchy();
142   Если (Hierarchy == nullptr)
144     Завершает вызов без значения
147   Объявляет — const UE::UAF::FLODPoseStack& Pose = KeyFrameState.Pose;
148   Объявляет — const UE::UAF::FReferencePose& RefPose = Pose.GetRefPose();
151   Объявляет — UE::Anim::FMeshAttributeContainer MeshAttributeContainer;
152   Вызывает UE::UAF::FGenerationTools::RemapAttributes(Pose, KeyFrameState.Attributes, MeshAttributeContainer)
156   Объявляет — UControlRig::FAnimAttributeContainerPtrScope AttributeScope(Params.ControlRig, MeshAttributeContainer);
158   Объявляет — const int32 CurrentLOD = VM.GetCurrentLOD();
159   Объявляет — const bool bIsLODChange = LastLOD != CurrentLOD;
160   Объявляет — const bool bRunPrepareForExecution = bIsLODChange || Params.bControlRigRequiresInitialization || Params.bUpdateInputOutputMapping;
160   Операция — ;
161   Если (bRunPrepareForExecution)
163     Если (Params.ControlRig->IsConstructionModeEnabled() || (Params.ControlRig->IsConstructionRequired() && bRunPrepareForExecution))
167       Вызывает Params.ControlRig->Execute(FRigUnit_PrepareForExecution::EventName)
168       Вызывает Params.ControlRig->Execute(FRigUnit_PostPrepareForExecution::EventName)
172     Вызывает Params.ControlRigHierarchyMappings.UpdateInputOutputMappingIfRequired(Params.ControlRig , Params.ControlRig->GetHierarchy() , RefPose , CurrentLOD , TArray<FBoneReference>() , TArray<FBoneReference>() , nullptr , Params.bTransferPoseInGlobalSpace , Params.bResetInputPoseToInitial)
182     Записывает в Params.bUpdateInputOutputMapping значение false
183     Записывает в Params.bControlRigRequiresInitialization значение false
186   Если (!Params.ControlRigHierarchyMappings.IsUpdateToDate(Hierarchy))
188     Вызывает Params.ControlRigHierarchyMappings.PerformUpdateToDate(Params.ControlRig , Hierarchy , RefPose , CurrentLOD , nullptr , Params.bTransferPoseInGlobalSpace , Params.bResetInputPoseToInitial)
198   Вызывает UpdateInput(VM, KeyFrameState, KeyFrameState)
200   Если (bExecute)
202     Объявляет — const TGuardValue<bool> ResetCurrentTransfromsAfterConstructionGuard = Params.ControlRig->GetResetCurrentTransformsAfterConstructionGuard(true);
204     Ветка препроцессора — #if WITH_EDITOR
205       Если (Hierarchy->IsTracingChanges())
207         Вызывает Hierarchy->StorePoseForTrace(TEXT("FAnimNode_ControlRigBase::BeforeEvaluate"))
212     Если (Params.EventQueue.IsEmpty())
214       Если (bClearEventQueueRequired)
216         Вызывает Params.ControlRig->SetEventQueue({ FRigUnit_BeginExecution::EventName })
217         Записывает в bClearEventQueueRequired значение false
220     Иначе
222       Объявляет — TArray<FName> EventNames;
223       Вызывает Algo::Transform(Params.EventQueue, EventNames, [](const FControlRigEventName& InEventName) { return InEventName.EventName; })
227       Вызывает Params.ControlRig->SetEventQueue(EventNames)
228       Записывает в bClearEventQueueRequired значение true
231     Если (Params.ControlRig->IsAdditive())
233       Вызывает Params.ControlRig->ClearPoseBeforeBackwardsSolve()
238     Вызывает Params.ControlRig->Evaluate_AnyThread()
240     Ветка препроцессора — #if ENABLE_ANIM_DEBUG
241       Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
243         Объявляет — const bool bShowDebug = (CVarAnimNodeControlRigDebug.GetValueOnAnyThread() == 1 && Params.ControlRig->ExecutionType != ERigExecutionType::Editing);
244         Если (bShowDebug)
246           Если (Params.DebugDrawInterface)
248             Вызывает QueueControlRigDrawInstructions(Params.DebugDrawInterface, Params.ComponentTransform)
254     Ветка препроцессора — #if WITH_EDITOR
255       Если (Hierarchy->IsTracingChanges())
257         Вызывает Hierarchy->StorePoseForTrace(TEXT("FAnimNode_ControlRigBase::AfterEvaluate"))
263   Вызывает UpdateOutput(VM, KeyFrameState, KeyFrameState)
266   Вызывает UE::UAF::FGenerationTools::RemapAttributes(Pose, MeshAttributeContainer, KeyFrameState.Attributes)
```

<a id="sym-347533"></a>

## FAnimNextControlRigTask::ExecuteControlRig::__anon0e97102b0102

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 224 · function

```
FAnimNextControlRigTask::ExecuteControlRig::__anon0e97102b0102(const FControlRigEventName& InEventName)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — []
225 Возвращает InEventName.EventName
```

<a id="sym-347534"></a>

## FAnimNextControlRigTask::UpdateInput

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 270 · function

```
void FAnimNextControlRigTask::UpdateInput(UE::UAF::FEvaluationVM & VM,UE::UAF::FKeyframeState & KeyFrameState,UE::UAF::FKeyframeState & InOutput) const
```

AST с фрагментами · строки 270–293

```
272 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
274 Если (!CanExecute())
276   Завершает вызов без значения
279 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() Params.ControlRigHierarchyMappings.UpdateInput(Params.ControlRig , InOutput , InputSettings , OutputSettings , nullptr , bExecute , Params.bTransferInputPose , Params.bResetInputPoseToInitial , Params.bTransferPoseInGlobalSpace , Params.bTransferInputCurves)
292 Вызывает Params.ControlRigVariableMappings.UpdateCurveInputs(Params.ControlRig, Params.InputMapping, InOutput.Curves)
```

<a id="sym-347535"></a>

## FAnimNextControlRigTask::UpdateOutput

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 295 · function

```
void FAnimNextControlRigTask::UpdateOutput(UE::UAF::FEvaluationVM & VM,UE::UAF::FKeyframeState & KeyFrameState,UE::UAF::FKeyframeState & InOutput) const
```

AST с фрагментами · строки 295–314

```
297 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
299 Если (!CanExecute())
301   Завершает вызов без значения
304 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC() Params.ControlRigHierarchyMappings.UpdateOutput(Params.ControlRig , InOutput , OutputSettings , nullptr , bExecute , Params.bTransferPoseInGlobalSpace)
313 Вызывает Params.ControlRigVariableMappings.UpdateCurveOutputs(Params.ControlRig, Params.OutputMapping, InOutput.Curves)
```

<a id="sym-347536"></a>

## FAnimNextControlRigTask::CanExecute

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 316 · function

```
bool FAnimNextControlRigTask::CanExecute() const
```

AST · строки 316–334

```
318 Если (CVarControlRigDisableExecutionAnimNext->GetInt() != 0)
320   Возвращает false
323 Если (!Params.ControlRigHierarchyMappings.CanExecute())
325   Возвращает false
328 Если (Params.ControlRig)
330   Возвращает Params.ControlRig->CanExecute()
333 Возвращает false
```

<a id="sym-347537"></a>

## FAnimNextControlRigTask::QueueControlRigDrawInstructions

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 336 · function

```
void FAnimNextControlRigTask::QueueControlRigDrawInstructions(FRigVMDrawInterface * InDebugDrawInterface,const FTransform & InComponentTransform) const
```

AST · строки 336–355

```
338 Вызывает ensure(Params.ControlRig)
339 Вызывает ensure(InDebugDrawInterface)
341 Если (Params.ControlRig && InDebugDrawInterface)
343   Перебор — for (FRigVMDrawInstruction& Instruction : Params.ControlRig->GetDrawInterface().Instructions)
345     Если (!Instruction.IsValid())
347       Переходит к следующей итерации — continue;
350     Объявляет — const FTransform InstructionTransform = Instruction.Transform * InComponentTransform;
351     Записывает в Instruction.Transform значение InstructionTransform
352     Вызывает InDebugDrawInterface->DrawInstruction(Instruction)
```

<a id="sym-347538"></a>

## FAnimNextControlRigTask::SetComponentTransform

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTask.cpp, строка 358 · function

```
void FAnimNextControlRigTask::SetComponentTransform(const FTransform & InComponentTransform)
```

Выполняет присваивание Params.ComponentTransform из InComponentTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в Params.ComponentTransform значение InComponentTransform
```

<a id="sym-347539"></a>

## FControlRigTraitSharedData::ConstructLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 33 · function

```
void FControlRigTraitSharedData::ConstructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

AST · строки 33–47

```
35 Объявляет — const FControlRigTraitSharedData* SharedData = Binding.GetSharedData<FControlRigTraitSharedData>();
36 Если (SharedData && SharedData->HasValidControlRigReference())
38   Объявляет — UE::UAF::FControlRigTrait::FInstanceData* InstanceData = Binding.GetInstanceData<UE::UAF::FControlRigTrait::FInstanceData>();
40   Вызывает UE::UAF::FControlRigTrait::FInstanceData::GetExposedVariablesData(Binding, SharedData, InstanceData->PropertyMappings)
41   Вызывает UE::UAF::FControlRigTrait::FInstanceData::GetExposedControlsData(Binding, SharedData, InstanceData->PropertyMappings)
42   Вызывает UE::UAF::FControlRigTrait::FInstanceData::MapUAFVariablesToControlRig(Binding, SharedData, InstanceData->PropertyMappings)
44   Объявляет — const TArray<FControlRigVariableMappings::FCustomPropertyData>& Mappings = InstanceData->PropertyMappings.GetMappings();
45   Вызывает InitializeLatentProperties(Mappings)
```

<a id="sym-347540"></a>

## FControlRigTraitSharedData_v2::ConstructLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 49 · function

```
void FControlRigTraitSharedData_v2::ConstructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

AST · строки 49–63

```
51 Объявляет — const FControlRigTraitSharedData_v2* SharedData = Binding.GetSharedData<FControlRigTraitSharedData_v2>();
52 Если (SharedData && SharedData->HasValidControlRigReference())
54   Объявляет — UE::UAF::FControlRigTrait_v2::FInstanceData* InstanceData = Binding.GetInstanceData<UE::UAF::FControlRigTrait_v2::FInstanceData>();
56   Вызывает UE::UAF::FControlRigTrait_v2::FInstanceData::GetExposedVariablesData(Binding, SharedData, InstanceData->PropertyMappings)
57   Вызывает UE::UAF::FControlRigTrait_v2::FInstanceData::GetExposedControlsData(Binding, SharedData, InstanceData->PropertyMappings)
58   Вызывает UE::UAF::FControlRigTrait_v2::FInstanceData::MapUAFVariablesToControlRig(Binding, SharedData, InstanceData->PropertyMappings)
60   Объявляет — const TArray<FControlRigVariableMappings::FCustomPropertyData>& Mappings = InstanceData->PropertyMappings.GetMappings();
61   Вызывает InitializeLatentProperties(Mappings)
```

<a id="sym-347541"></a>

## FControlRigTraitSharedDataBase::InitializeLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 65 · function

```
void FControlRigTraitSharedDataBase::InitializeLatentProperties(const TArray<FControlRigVariableMappings::FCustomPropertyData> & Mappings)
```

AST · строки 65–87

```
67 Объявляет — const int32 NumProperties = Mappings.Num();
69 Перебор — for (const FControlRigVariableMappings::FCustomPropertyData& Mapping : Mappings)
71   Объявляет — const FProperty* Property = Mapping.Property;
72   Если (const uint8* LatentPinMemory = Mapping.SourceMemory)
74     Если (Property)
77       Объявляет — uint8* MutableMemory = const_cast<uint8*>(LatentPinMemory);
78       Вызывает Property->InitializeValue(MutableMemory)
80     Иначе
80       Если (Mapping.Type == FControlRigVariableMappings::FCustomPropertyData::ECustomPropertyType::Control)
82         Объявляет — uint8* MutableMemory = const_cast<uint8*>(LatentPinMemory);
83         Вызывает InitializeControlLatentPinDefaultValue(Mapping.ControlType, MutableMemory)
```

<a id="sym-347542"></a>

## FControlRigTraitSharedData::DestructLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 89 · function

```
void FControlRigTraitSharedData::DestructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

AST · строки 89–99

```
91 Объявляет — const FControlRigTraitSharedData* SharedData = Binding.GetSharedData<FControlRigTraitSharedData>();
92 Если (SharedData && SharedData->HasValidControlRigReference())
94   Объявляет — UE::UAF::FControlRigTrait::FInstanceData* InstanceData = Binding.GetInstanceData<UE::UAF::FControlRigTrait::FInstanceData>();
96   Объявляет — const TArray<FControlRigVariableMappings::FCustomPropertyData>& Mappings = InstanceData->PropertyMappings.GetMappings();
97   Вызывает DestructLatentPropertiesValues(Mappings)
```

<a id="sym-347543"></a>

## FControlRigTraitSharedData_v2::DestructLatentProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 101 · function

```
void FControlRigTraitSharedData_v2::DestructLatentProperties(const UE::UAF::FTraitBinding & Binding)
```

AST · строки 101–111

```
103 Объявляет — const FControlRigTraitSharedData_v2* SharedData = Binding.GetSharedData<FControlRigTraitSharedData_v2>();
104 Если (SharedData && SharedData->HasValidControlRigReference())
106   Объявляет — UE::UAF::FControlRigTrait_v2::FInstanceData* InstanceData = Binding.GetInstanceData<UE::UAF::FControlRigTrait_v2::FInstanceData>();
108   Объявляет — const TArray<FControlRigVariableMappings::FCustomPropertyData>& Mappings = InstanceData->PropertyMappings.GetMappings();
109   Вызывает DestructLatentPropertiesValues(Mappings)
```

<a id="sym-347544"></a>

## FControlRigTraitSharedDataBase::DestructLatentPropertiesValues

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 113 · function

```
void FControlRigTraitSharedDataBase::DestructLatentPropertiesValues(const TArray<FControlRigVariableMappings::FCustomPropertyData> & Mappings)
```

AST · строки 113–127

```
115 Объявляет — const int32 NumProperties = Mappings.Num();
117 Перебор — for (const FControlRigVariableMappings::FCustomPropertyData& Mapping : Mappings)
119   Объявляет — const FProperty* Property = Mapping.Property;
120   Объявляет — const uint8* LatentPinMemory = Mapping.SourceMemory;
121   Если (Property && LatentPinMemory)
123     Объявляет — uint8* MutableMemory = const_cast<uint8*>(LatentPinMemory);
124     Вызывает Property->DestroyValue(MutableMemory)
```

<a id="sym-347545"></a>

## FControlRigTraitSharedDataBase::InitializeControlLatentPinDefaultValue

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 132 · function

```
void FControlRigTraitSharedDataBase::InitializeControlLatentPinDefaultValue(ERigControlType InControlType,uint8 * InTargetLatentPinMemory)
```

AST · строки 132–189

```
134 Вызывает check(InTargetLatentPinMemory != nullptr)
136 Выбор ветви — switch (InControlType)
138   Ветка ERigControlType::Bool
140     Объявляет — bool& ValuePtr = *(bool*)InTargetLatentPinMemory;
141     Записывает в ValuePtr значение false
142     Выходит из ближайшего цикла или switch — break;
144   Ветка ERigControlType::Float
145   Ветка ERigControlType::ScaleFloat
147     Объявляет — float& ValuePtr = *(float*)InTargetLatentPinMemory;
148     Записывает в ValuePtr значение 0.f
149     Выходит из ближайшего цикла или switch — break;
151   Ветка ERigControlType::Integer
153     Объявляет — int32& ValuePtr = *(int32*)InTargetLatentPinMemory;
154     Записывает в ValuePtr значение 0
155     Выходит из ближайшего цикла или switch — break;
157   Ветка ERigControlType::Vector2D
159     Объявляет — FVector2D& ValuePtr = *(FVector2D*)InTargetLatentPinMemory;
160     Записывает в ValuePtr значение FVector2D::ZeroVector
161     Выходит из ближайшего цикла или switch — break;
163   Ветка ERigControlType::Position
164   Ветка ERigControlType::Scale
166     Объявляет — FVector& ValuePtr = *(FVector*)InTargetLatentPinMemory;
167     Записывает в ValuePtr значение FVector::ZeroVector
168     Выходит из ближайшего цикла или switch — break;
170   Ветка ERigControlType::Rotator
172     Объявляет — FRotator& ValuePtr = *(FRotator*)InTargetLatentPinMemory;
173     Записывает в ValuePtr значение FRotator::ZeroRotator
174     Выходит из ближайшего цикла или switch — break;
176   Ветка ERigControlType::Transform
177   Ветка ERigControlType::TransformNoScale
178   Ветка ERigControlType::EulerTransform
180     Объявляет — FTransform& ValuePtr = *(FTransform*)InTargetLatentPinMemory;
181     Записывает в ValuePtr значение FTransform::Identity
182     Выходит из ближайшего цикла или switch — break;
184   Ветка default
186     Вызывает checkNoEntry()
```

<a id="sym-347546"></a>

## FControlRigTraitSharedData::GetPreviewSkeleton

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 192 · function

```
USkeleton * FControlRigTraitSharedData::GetPreviewSkeleton() const
```

AST · строки 192–211

```
194 Объявляет — USkeleton* PreviewSkeleton = ControlRigSkeleton;
196 Если (PreviewSkeleton == nullptr && HasValidControlRigReference())
201   Если (TScriptInterface<const IControlRigEditorAssetInterface> RigVMBlueprint = GetControlRigEditorAsset())
203     Если (USkeletalMesh* SkeletalMesh = RigVMBlueprint->GetPreviewMesh())
205       Записывает в PreviewSkeleton значение SkeletalMesh->GetSkeleton()
210 Возвращает PreviewSkeleton
```

<a id="sym-347547"></a>

## FControlRigTraitSharedData_v2::GetPreviewSkeleton

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 213 · function

```
USkeleton * FControlRigTraitSharedData_v2::GetPreviewSkeleton() const
```

AST · строки 213–232

```
215 Объявляет — USkeleton* PreviewSkeleton = ControlRigSkeleton;
217 Если (PreviewSkeleton == nullptr && HasValidControlRigReference())
222   Если (TScriptInterface<const IControlRigEditorAssetInterface> RigVMBlueprint = GetControlRigEditorAsset())
224     Если (USkeletalMesh* SkeletalMesh = RigVMBlueprint->GetPreviewMesh())
226       Записывает в PreviewSkeleton значение SkeletalMesh->GetSkeleton()
231 Возвращает PreviewSkeleton
```

<a id="sym-347548"></a>

## FControlRigTraitSharedData::GetControlRigEditorAsset

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 234 · function

```
TScriptInterface<const IControlRigEditorAssetInterface> FControlRigTraitSharedData::GetControlRigEditorAsset() const
```

AST · строки 234–241

```
236 Если (ControlRigClass)
238   Возвращает ControlRigClass->ClassGeneratedBy
240 Возвращает nullptr
```

<a id="sym-347549"></a>

## FControlRigTraitSharedData_v2::GetControlRigEditorAsset

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 243 · function

```
TScriptInterface<const IControlRigEditorAssetInterface> FControlRigTraitSharedData_v2::GetControlRigEditorAsset() const
```

AST · строки 243–250

```
245 Если (ControlRigAssetReference.IsValid())
247   Возвращает ControlRigAssetReference.GetEditorAsset()
249 Возвращает nullptr
```

<a id="sym-347550"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 258 · function

```
FControlRigTrait UE::UAF::AUTO_REGISTER_ANIM_TRAIT(FControlRigTrait_v2)
```

Границы Ctags · строки 258–328

```
289 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
291 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
292 Вызывает check(SharedData)
294 Ветка препроцессора — #if WITH_EDITOR
296   Записывает в OnObjectsReinstancedHandle значение UE::UAF::ControlRig::FAnimNextControlRigModule::OnObjectsReinstanced.AddRaw(this, &FInstanceData::OnObjectsReinstanced)
300 Объявляет — FControlRigAssetStrongReference CRAssetReference = GetTargetAssetReference(SharedData);
301 Если (CRAssetReference.IsValid())
303   Если (UObject* AnimContext = GetAnimContext(Context))
305     Объявляет — USkeletalMeshComponent* BindableObject = const_cast<USkeletalMeshComponent*>(FInstanceData::GetBindableObject(Context));
306     Если (ensure(CreateControlRig(GetAnimContext(Context), BindableObject, SharedData->GetControlRigAssetReference(), this)))
308       Объявляет — FAnimNextControlRigTaskParams Params;
309       Записывает в Params.ControlRig значение ControlRig
310       Записывает в Params.bResetInputPoseToInitial значение SharedData->bResetInputPoseToInitial
311       Записывает в Params.bTransferInputPose значение SharedData->bTransferInputPose
312       Записывает в Params.bTransferInputCurves значение SharedData->bTransferInputCurves
313       Записывает в Params.bSetRefPoseFromSkeleton значение SharedData->bSetRefPoseFromSkeleton
314       Записывает в Params.bTransferPoseInGlobalSpace значение SharedData->bTransferPoseInGlobalSpace
315       Записывает в Params.EventQueue значение SharedData->EventQueue
316       Записывает в Params.InputMapping значение SharedData->InputMapping
317       Записывает в Params.OutputMapping значение SharedData->OutputMapping
318       Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
319         Записывает в Params.DebugDrawInterface значение Context.GetDebugDrawInterface()
322       Записывает в EvaluationTask значение MakeShared<FAnimNextControlRigTask>(MoveTemp(Params))
324       Вызывает InitializeControlRig(Context, Binding)
```

<a id="sym-347551"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::Destruct

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 331 · function

```
void UE::UAF::TControlRigTraitBase::FInstanceData::Destruct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Границы Ctags · строки 331–342

```
333 Вызывает FTrait::FInstanceData::Destruct(Context, Binding)
335 Ветка препроцессора — #if WITH_EDITOR
336   Вызывает UE::UAF::ControlRig::FAnimNextControlRigModule::OnObjectsReinstanced.Remove(OnObjectsReinstancedHandle)
339 Вызывает EvaluationTask.Reset()
341 Вызывает DestroyControlRig(Context, Binding)
```

<a id="sym-347552"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::InitializeControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 345 · function

```
void UE::UAF::TControlRigTraitBase::FInstanceData::InitializeControlRig(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Границы Ctags · строки 345–356

```
347 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
348 Вызывает check(EvaluationTask)
349 Если (ControlRig)
351   Вызывает EvaluationTask->Initialize(true, &PropertyMappings)
353   Вызывает ControlRig->OnInitialized_AnyThread().RemoveAll(this)
354   Записывает в OnInitializedHandle значение ControlRig->OnInitialized_AnyThread().AddRaw(this, &TControlRigTraitBase<TSharedData>::FInstanceData::HandleOnInitialized_AnyThread)
```

<a id="sym-347553"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::DestroyControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 359 · function

```
void UE::UAF::TControlRigTraitBase::FInstanceData::DestroyControlRig(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Границы Ctags · строки 359–371

```
361 Если (ControlRig.Get() != nullptr)
363   Если (OnInitializedHandle.IsValid())
365     Вызывает ControlRig->OnInitialized_AnyThread().Remove(OnInitializedHandle)
366     Вызывает OnInitializedHandle.Reset()
368   Вызывает ControlRig->MarkAsGarbage()
369   Записывает в ControlRig значение nullptr
```

<a id="sym-347554"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetAnimContext

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 374 · function

```
UObject * UE::UAF::TControlRigTraitBase::FInstanceData::GetAnimContext(const FExecutionContext & Context)
```

Границы Ctags · строки 374–384

```
376 Объявляет — UObject* AnimContext = nullptr;
378 Если (const FAnimNextModuleInstance* ModuleInstance = Context.GetRootGraphInstance().GetModuleInstance())
380   Записывает в AnimContext значение ModuleInstance->GetObject()
383 Возвращает AnimContext
```

<a id="sym-347555"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetBindableObject

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 387 · function

```
const USkeletalMeshComponent * UE::UAF::TControlRigTraitBase::FInstanceData::GetBindableObject(const FExecutionContext & Context)
```

Границы Ctags · строки 387–392

```
389 Объявляет — const USkeletalMeshComponent* BindableObject = Context.GetBindingObject().Get();
391 Возвращает BindableObject
```

<a id="sym-347556"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetTargetAssetReference

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 395 · function

```
FControlRigAssetStrongReference UE::UAF::TControlRigTraitBase::FInstanceData::GetTargetAssetReference(const FSharedData * SharedData)
```

Границы Ctags · строки 395–402

```
397 Если (SharedData != nullptr)
399   Возвращает SharedData->GetControlRigAssetReference()
401 Возвращает nullptr
```

<a id="sym-347557"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedVariablesData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 405 · function

```
int32 UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedVariablesData(const UE::UAF::FTraitBinding & Binding,const FSharedData * SharedData,FControlRigVariableMappings::FCustomPropertyMappings & OutMappings)
```

Границы Ctags · строки 405–455

```
407 Объявляет — int32 NumElementsAdded = 0;
409 Если (SharedData && SharedData->HasValidControlRigReference() && SharedData->ExposedPropertyVariableNames.Num() > 0)
411   Объявляет — FControlRigAssetStrongReference CRAsset = SharedData->GetControlRigAssetReference();
412   Объявляет — const int32 NumLatentProperties = SharedData->LatentProperties.Num();
413   Если (ensure(NumLatentProperties == SharedData->LatentPropertyMemoryLayouts.Num()))
415     Объявляет — const TArray<FRigVMExternalVariable> PublicVariables = CRAsset.GetExternalVariables();
416     Цикл — for (int32 LatentPropertyIndex = 0; LatentPropertyIndex < NumLatentProperties; LatentPropertyIndex++)
418       Объявляет — const FName& LatentPropertyName = SharedData->LatentProperties[LatentPropertyIndex];
420       Если (!SharedData->ExposedPropertyVariableNames.Contains(LatentPropertyName))
422         Переходит к следующей итерации — continue;
425       Объявляет — const FRigVMExternalVariable* Variable = PublicVariables.FindByPredicate([&LatentPropertyName](const FRigVMExternalVariable& In) { return In.GetName() == LatentPropertyName; });
430       Если (Variable != nullptr)
432         Объявляет — uint32 PropertyAlignment = 0;
433         Объявляет — uint32 PropertySize = 0;
434         Вызывает UE::UAF::TControlRigTraitBase<TSharedData>::GetVariableSizeAndAlignment(*Variable, PropertySize, PropertyAlignment)
435         Вызывает check(PropertyAlignment < MAX_uint16)
436         Вызывает check(PropertySize < MAX_uint16)
438         Если (ensure(SharedData->LatentPropertyMemoryLayouts[LatentPropertyIndex] == ((PropertySize << 16) | PropertyAlignment)))
440           Объявляет — const UE::UAF::FLatentPropertyHandle* TraitLatentPropertyHandles = Binding.GetLatentPropertyHandles();
442           Объявляет — const UE::UAF::FLatentPropertyHandle& LatentPropertyHandle = TraitLatentPropertyHandles[LatentPropertyIndex];
443           Если (LatentPropertyHandle.IsOffsetValid())
445             Объявляет — const uint8* LatentPropertyMemory = const_cast<uint8*>(Binding.GetLatentProperty<uint8>(LatentPropertyHandle));
446             Вызывает OutMappings.AddVariable(Variable->GetName(), const_cast<uint8*>(Variable->GetMemory()), Variable->GetProperty(), LatentPropertyMemory)
454 Возвращает NumElementsAdded
```

<a id="sym-347558"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedVariablesData::__anon286b0dfc0102

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 426 · function

```
UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedVariablesData::__anon286b0dfc0102(const FRigVMExternalVariable& In)
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [&LatentPropertyName]
427 Возвращает In.GetName() == LatentPropertyName
```

<a id="sym-347559"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedControlsData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 458 · function

```
int32 UE::UAF::TControlRigTraitBase::FInstanceData::GetExposedControlsData(const UE::UAF::FTraitBinding & Binding,const FSharedData * SharedData,FControlRigVariableMappings::FCustomPropertyMappings & OutMappings)
```

Границы Ctags · строки 458–507

```
460 Объявляет — int32 NumElementsAdded = 0;
462 Если (SharedData && SharedData->HasValidControlRigReference())
464   Объявляет — const int32 NumLatentProperties = SharedData->LatentProperties.Num();
465   Если (ensure(NumLatentProperties == SharedData->LatentPropertyMemoryLayouts.Num()))
467     Цикл — for (int32 LatentPropertyIndex = 0; LatentPropertyIndex < NumLatentProperties; LatentPropertyIndex++)
469       Объявляет — const FName& LatentPropertyName = SharedData->LatentProperties[LatentPropertyIndex];
471       Объявляет — const int32 ControlIndex = SharedData->ExposedPropertyControlNames.IndexOfByKey(LatentPropertyName);
472       Если (ControlIndex == INDEX_NONE)
474         Переходит к следующей итерации — continue;
479       Если (ensure(SharedData->ExposedPropertyControlNames.Num() == SharedData->ExposedPropertyControlTypes.Num()))
481         Объявляет — const FName ControlName = SharedData->ExposedPropertyControlNames[ControlIndex];
482         Объявляет — const ERigControlType ControlType = SharedData->ExposedPropertyControlTypes[ControlIndex];
484         Объявляет — uint32 PropertyAlignment = 0;
485         Объявляет — uint32 PropertySize = 0;
486         Вызывает UE::UAF::TControlRigTraitBase<TSharedData>::GetControlSizeAndAlignment(ControlType, PropertySize, PropertyAlignment)
487         Вызывает ensure(PropertyAlignment < MAX_uint16)
488         Вызывает ensure(PropertySize < MAX_uint16)
490         Если (ensure(SharedData->LatentPropertyMemoryLayouts[LatentPropertyIndex] == ((PropertySize << 16) | PropertyAlignment)))
492           Объявляет — const UE::UAF::FLatentPropertyHandle* TraitLatentPropertyHandles = Binding.GetLatentPropertyHandles();
494           Объявляет — const UE::UAF::FLatentPropertyHandle& LatentPropertyHandle = TraitLatentPropertyHandles[LatentPropertyIndex];
495           Если (LatentPropertyHandle.IsOffsetValid())
497             Объявляет — const uint8* LatentPropertyMemory = const_cast<uint8*>(Binding.GetLatentProperty<uint8>(LatentPropertyHandle));
498             Вызывает OutMappings.AddControl(ControlType, ControlName, nullptr, nullptr, LatentPropertyMemory)
506 Возвращает NumElementsAdded
```

<a id="sym-347560"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::MapUAFVariablesToControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 510 · function

```
void UE::UAF::TControlRigTraitBase::FInstanceData::MapUAFVariablesToControlRig(const UE::UAF::FTraitBinding & Binding,const FSharedData * SharedData,FControlRigVariableMappings::FCustomPropertyMappings & OutMappings)
```

Границы Ctags · строки 510–559

```
513 Объявляет — FUAFInstanceVariableData& Variables = Binding.GetTraitPtr().GetNodeInstance()->GetOwner().GetVariables();
515 Объявляет — FControlRigAssetStrongReference CRAssetReference = SharedData->GetControlRigAssetReference();
516 Если (const IRigVMRuntimeAssetInterface* ControlRigAsset = Cast<const IRigVMRuntimeAssetInterface>(CRAssetReference.Get()))
520   Объявляет — TArray<FRigVMExternalVariable> ControlRigVariables = const_cast<IRigVMRuntimeAssetInterface*>(ControlRigAsset)->GetExternalVariables();
522   Перебор — for(FRigVMExternalVariable& ControlRigVar: ControlRigVariables)
525     Если (OutMappings.GetMappings().ContainsByPredicate([&ControlRigVar](const FControlRigVariableMappings::FCustomPropertyData& Candidate) { return Candidate.TargetName == ControlRigVar.GetName(); }))
532       Переходит к следующей итерации — continue;
536     Если (ControlRigVar.GetMemory() == nullptr)
538       Переходит к следующей итерации — continue;
542     Объявляет — FAnimNextVariableReference AnimNextReference = ControlRig::GetAnimNextVariableReferenceFromRigVMExternalVariable(ControlRigVar, ControlRigAsset);
544     Вызывает Variables.AccessVariableProperty(AnimNextReference, [&OutMappings, &ControlRigVar](const FProperty* Property, TArrayView<uint8> Data) { // Verify types match if (ControlRigVar.GetProperty()->SameType(Property)) { OutMappings.AddVariable(ControlRigVar.GetName(), ControlRigVar.GetMemory(), Property, Data.GetData()); } else { UE_LOGF(LogAnimation, Error, "Control rig property type %ls does not match UAF property type %ls for variable %ls", *ControlRigVar.GetProperty()->GetClass()->GetName(), *Property->GetClass()->GetName(), *ControlRigVar.GetName().ToString()); } })
```

<a id="sym-347561"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::MapUAFVariablesToControlRig::__anon286b0dfc0202

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 526 · function

```
UE::UAF::TControlRigTraitBase::FInstanceData::MapUAFVariablesToControlRig::__anon286b0dfc0202(const FControlRigVariableMappings::FCustomPropertyData& Candidate)
```

Лямбда AST · строки 526–528

```
525 Захват лямбды — [&ControlRigVar]
527 Возвращает Candidate.TargetName == ControlRigVar.GetName()
```

<a id="sym-347562"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::MapUAFVariablesToControlRig::__anon286b0dfc0302

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 545 · function

```
UE::UAF::TControlRigTraitBase::FInstanceData::MapUAFVariablesToControlRig::__anon286b0dfc0302(const FProperty* Property, TArrayView<uint8> Data)
```

Лямбда AST · строки 545–555

```
544 Захват лямбды — [&OutMappings, &ControlRigVar]
547 Если (ControlRigVar.GetProperty()->SameType(Property))
549   Вызывает OutMappings.AddVariable(ControlRigVar.GetName(), ControlRigVar.GetMemory(), Property, Data.GetData())
551 Иначе
553   Вызывает UE_LOGF(LogAnimation, Error, "Control rig property type %ls does not match UAF property type %ls for variable %ls", *ControlRigVar.GetProperty()->GetClass()->GetName(), *Property->GetClass()->GetName(), *ControlRigVar.GetName().ToString())
```

<a id="sym-347563"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::HandleOnInitialized_AnyThread

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 562 · function

```
void UE::UAF::TControlRigTraitBase::FInstanceData::HandleOnInitialized_AnyThread(URigVMHost *,const FName &)
```

Границы Ctags · строки 562–570

```
564 Вызывает check(EvaluationTask)
565 Вызывает EvaluationTask->OnControlRigInitialized()
567 Ветка препроцессора — #if WITH_EDITOR
568   Записывает в bRegenerateVariableMappings значение true
```

<a id="sym-347564"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::InitializeCustomProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 573 · function

```
void UE::UAF::TControlRigTraitBase::FInstanceData::InitializeCustomProperties(const FTraitBinding & Binding,const FSharedData * SharedData)
```

Границы Ctags · строки 573–578

```
575 Вызывает check(EvaluationTask)
577 Вызывает EvaluationTask->GetControlRigVariableMappings().InitializeCustomProperties(ControlRig, PropertyMappings)
```

<a id="sym-347565"></a>

## UE::UAF::TControlRigTraitBase::FInstanceData::OnObjectsReinstanced

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 582 · function

```
void UE::UAF::TControlRigTraitBase::FInstanceData::OnObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

Границы Ctags · строки 582–602

```
584 Если (ControlRig)
586   Перебор — for (const TPair<UObject*, UObject*>& Pair : OldToNewInstanceMap)
588     Объявляет — const UObject* NewObject = Pair.Value;
589     Если ((NewObject == nullptr) || (NewObject->GetOuter() != ControlRig->GetOuter()) || (!NewObject->IsA<UControlRig>()))
591       Переходит к следующей итерации — continue;
594     Если (NewObject->GetClass() == ControlRig->GetClass())
596       Записывает в bRefreshBindableObject значение true
597       Записывает в bReinitializeControlRig значение true
598       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-347566"></a>

## UE::UAF::TControlRigTraitBase::SerializeTraitSharedData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 610 · function

```
void UE::UAF::TControlRigTraitBase::SerializeTraitSharedData(FArchive & Ar,FAnimNextTraitSharedData & SharedData) const
```

AST · строки 610–677

```
612 Объявляет — TSharedData& ControlRigSharedData = static_cast<TSharedData&>(SharedData);
614 Вызывает TraitSuper::SerializeTraitSharedData(Ar, SharedData)
616 Если (Ar.IsLoading())
619   Если (ControlRigSharedData.HasValidControlRigReference())
623     Объявляет — const int32 NumLatentProperties = ControlRigSharedData.ExposedPropertyVariableNames.Num() + ControlRigSharedData.ExposedPropertyControlNames.Num();
624     Вызывает ControlRigSharedData.LatentProperties.Reserve(NumLatentProperties)
625     Вызывает ControlRigSharedData.LatentPropertyMemoryLayouts.Reserve(NumLatentProperties)
627     Если (ControlRigSharedData.ExposedPropertyVariableNames.Num() > 0)
629       Объявляет — const TArray<FRigVMExternalVariable> PublicVariables = ControlRigSharedData.GetControlRigAssetReference().GetExternalVariables();
630       Если (!ensureMsgf(PublicVariables.Num() <= (int32)GetNumLatentTraitProperties(), TEXT("The ControlRig Trait only supports up to %u input variables"), GetNumLatentTraitProperties()))
632         Завершает вызов без значения
635       Перебор — for (const FRigVMExternalVariable& Variable : PublicVariables)
637         Если (!ControlRigSharedData.ExposedPropertyVariableNames.Contains(Variable.GetName()))
639           Переходит к следующей итерации — continue;
642         Объявляет — uint32 PropertyAlignment = 0;
643         Объявляет — uint32 PropertySize = 0;
644         Если (GetVariableSizeAndAlignment(Variable, PropertySize, PropertyAlignment))
646           Вызывает check(PropertyAlignment < MAX_uint16)
647           Вызывает check(PropertySize < MAX_uint16)
649           Вызывает ControlRigSharedData.LatentProperties.Add(Variable.GetName())
650           Вызывает ControlRigSharedData.LatentPropertyMemoryLayouts.Add((PropertySize << 16) | PropertyAlignment)
655     Если (ControlRigSharedData.ExposedPropertyControlNames.Num() > 0)
658       Объявляет — const int32 NumControls = ControlRigSharedData.ExposedPropertyControlNames.Num();
659       Вызывает check(NumControls == ControlRigSharedData.ExposedPropertyControlTypes.Num())
661       Цикл — for (int32 i = 0; i < NumControls; ++i)
663         Объявляет — uint32 PropertyAlignment = 0;
664         Объявляет — uint32 PropertySize = 0;
665         Если (GetControlSizeAndAlignment(ControlRigSharedData.ExposedPropertyControlTypes[i], PropertySize, PropertyAlignment))
667           Вызывает check(PropertyAlignment < MAX_uint16)
668           Вызывает check(PropertySize < MAX_uint16)
670           Вызывает ControlRigSharedData.LatentProperties.Add(ControlRigSharedData.ExposedPropertyControlNames[i])
671           Вызывает ControlRigSharedData.LatentPropertyMemoryLayouts.Add((PropertySize << 16) | PropertyAlignment)
```

<a id="sym-347567"></a>

## UE::UAF::TControlRigTraitBase::GetNumLatentTraitProperties

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 680 · function

```
uint32 UE::UAF::TControlRigTraitBase::GetNumLatentTraitProperties() const
```

AST · строки 680–685

```
684 Возвращает 64
```

<a id="sym-347568"></a>

## UE::UAF::TControlRigTraitBase::GetLatentPropertyMemoryLayout

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 688 · function

```
FTraitLatentPropertyMemoryLayout UE::UAF::TControlRigTraitBase::GetLatentPropertyMemoryLayout(const FAnimNextTraitSharedData & SharedData,FName PropertyName,uint32 PropertyIndex) const
```

AST · строки 688–704

```
690 Объявляет — const TSharedData& ControlRigSharedData = static_cast<const TSharedData&>(SharedData);
692 Объявляет — const int32 LatentPropertyIndex = ControlRigSharedData.LatentProperties.IndexOfByKey(PropertyName);
693 Если (LatentPropertyIndex == INDEX_NONE)
696   Возвращает FTraitLatentPropertyMemoryLayout()
699 Объявляет — const uint32 PropertyLayout = ControlRigSharedData.LatentPropertyMemoryLayouts[LatentPropertyIndex];
700 Объявляет — const uint32 PropertySize = PropertyLayout >> 16;
701 Объявляет — const uint32 PropertyAlignment = PropertyLayout & MAX_uint16;
703 Возвращает FTraitLatentPropertyMemoryLayout{ PropertySize, PropertyAlignment, LatentPropertyIndex }
```

<a id="sym-347569"></a>

## UE::UAF::TControlRigTraitBase::OnBecomeRelevant

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 708 · function

```
void UE::UAF::TControlRigTraitBase::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 708–719

```
710 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
711 Вызывает check(SharedData)
713 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
714 Вызывает check(InstanceData)
715 Если (ensure(InstanceData->EvaluationTask))
717   Вызывает InstanceData->EvaluationTask->RequestInit()
```

<a id="sym-347570"></a>

## UE::UAF::TControlRigTraitBase::PreUpdate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 722 · function

```
void UE::UAF::TControlRigTraitBase::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 722–768

```
724 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
726 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
727 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
729 Если (!InstanceData->Input.IsValid())
731   Записывает в InstanceData->Input значение Context.AllocateNodeInstance(Binding, SharedData->Input)
734 Ветка препроцессора — #if WITH_EDITOR
735   Если (InstanceData->bRefreshBindableObject)
737     Объявляет — UObject* AnimContext = InstanceData->GetAnimContext(Context);
738     Объявляет — USkeletalMeshComponent* BindableObject = const_cast<USkeletalMeshComponent*>(FInstanceData::GetBindableObject(Context));
739     Записывает в InstanceData->bRefreshBindableObject значение !SetBindableObject(InstanceData->ControlRig, AnimContext, BindableObject)
741   Если (InstanceData->bReinitializeControlRig)
743     Вызывает InstanceData->PropertyMappings.Reset()
744     Вызывает UE::UAF::TControlRigTraitBase<TSharedData>::FInstanceData::GetExposedVariablesData(Binding, SharedData, InstanceData->PropertyMappings)
745     Вызывает UE::UAF::TControlRigTraitBase<TSharedData>::FInstanceData::GetExposedControlsData(Binding, SharedData, InstanceData->PropertyMappings)
746     Вызывает UE::UAF::TControlRigTraitBase<TSharedData>::FInstanceData::MapUAFVariablesToControlRig(Binding, SharedData, InstanceData->PropertyMappings)
748     Вызывает InstanceData->InitializeControlRig(Context, Binding)
749     Записывает в InstanceData->bReinitializeControlRig значение false
753 Если (UControlRig* ControlRig = GetControlRig(InstanceData))
755   Ветка препроцессора — #if WITH_EDITOR
756     Если (InstanceData->bRegenerateVariableMappings)
758       Вызывает InstanceData->InitializeCustomProperties(Binding, SharedData)
759       Записывает в InstanceData->bRegenerateVariableMappings значение false
763   Объявляет — const float DeltaTime = TraitState.GetDeltaTime();
764   Вызывает ControlRig->SetDeltaTime(DeltaTime)
766   Вызывает InstanceData->EvaluationTask->GetControlRigVariableMappings().PropagateCustomInputProperties(ControlRig)
```

<a id="sym-347571"></a>

## UE::UAF::TControlRigTraitBase::PostEvaluate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 772 · function

```
void UE::UAF::TControlRigTraitBase::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 772–792

```
774 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
775 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
776 Вызывает check(InstanceData)
777 Если (ensure(InstanceData->EvaluationTask))
779   Если (UControlRig* ControlRig = GetControlRig(InstanceData))
782     Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
783       Если (const USkeletalMeshComponent* BindableObject = FInstanceData::GetBindableObject(Context))
785         Вызывает InstanceData->EvaluationTask->SetComponentTransform(BindableObject->GetComponentTransform())
789     Вызывает Context.AppendTaskPtr(InstanceData->EvaluationTask)
```

<a id="sym-347572"></a>

## UE::UAF::TControlRigTraitBase::GetNumChildren

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 796 · function

```
uint32 UE::UAF::TControlRigTraitBase::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 796–799

```
798 Возвращает 1
```

<a id="sym-347573"></a>

## UE::UAF::TControlRigTraitBase::GetChildren

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 802 · function

```
void UE::UAF::TControlRigTraitBase::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 802–806

```
804 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
805 Вызывает Children.Add(InstanceData->Input)
```

<a id="sym-347574"></a>

## UE::UAF::TControlRigTraitBase::AddReferencedObjects

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 810 · function

```
void UE::UAF::TControlRigTraitBase::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 810–821

```
812 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
814 Если (FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>())
816   Если (InstanceData->ControlRig.Get() != nullptr)
818     Вызывает Collector.AddReferencedObject(InstanceData->ControlRig)
```

<a id="sym-347575"></a>

## UE::UAF::TControlRigTraitBase::GetControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 826 · function

```
UControlRig * UE::UAF::TControlRigTraitBase::GetControlRig(FInstanceData * InstanceData)
```

AST · строки 826–834

```
828 Если (InstanceData)
830   Возвращает InstanceData->ControlRig.Get()
833 Возвращает nullptr
```

<a id="sym-347576"></a>

## UE::UAF::TControlRigTraitBase::CreateControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 837 · function

```
bool UE::UAF::TControlRigTraitBase::CreateControlRig(UObject * InAnimContext,UObject * InBindableObject,FControlRigAssetStrongReference InControlRigAssetReference,FInstanceData * InstanceData)
```

AST · строки 837–858

```
839 Если (InstanceData->ControlRig == nullptr && InControlRigAssetReference.IsValid())
841   Объявляет — bool bSuccess = false;
845   Объявляет — FGCScopeGuard GCGuard;
846   Записывает в InstanceData->ControlRig значение InControlRigAssetReference.CreateInstance(InAnimContext)
847   Вызывает InstanceData->ControlRig->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
849   Записывает в bSuccess значение SetBindableObject(InstanceData->ControlRig, InAnimContext, InBindableObject)
852   Ветка препроцессора — #if WITH_EDITOR
853     Записывает в InstanceData->bRefreshBindableObject значение !bSuccess
857 Возвращает InstanceData->ControlRig != nullptr
```

<a id="sym-347577"></a>

## UE::UAF::TControlRigTraitBase::SetBindableObject

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 862 · function

```
bool UE::UAF::TControlRigTraitBase::SetBindableObject(UControlRig * ControlRig,UObject * InAnimContext,UObject * InBindableObject)
```

AST · строки 862–879

```
864 Если (ControlRig != nullptr && ensure(InAnimContext) && InBindableObject)
866   Вызывает ControlRig->SetObjectBinding(MakeShared<FControlRigObjectBinding>())
868   Объявляет — UObject* ObjectToBind = InBindableObject != nullptr ? InBindableObject : FControlRigObjectBinding::GetBindableObject(InAnimContext);
869   Вызывает check(ObjectToBind != nullptr)
871   Вызывает ControlRig->GetObjectBinding()->BindToObject(ObjectToBind)
874   Вызывает ControlRig->GetDataSourceRegistry()->RegisterDataSource(UControlRig::OwnerComponent, ObjectToBind)
876   Возвращает true
878 Возвращает false
```

<a id="sym-347578"></a>

## UE::UAF::TControlRigTraitBase::GetProgrammaticPins

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 883 · function

```
void UE::UAF::TControlRigTraitBase::GetProgrammaticPins(FAnimNextTraitSharedData * InSharedData,URigVMController * InController,int32 InParentPinIndex,const URigVMPin * InTraitPin,const FString & InDefaultValue,struct FRigVMPinInfoArray & OutPinArray) const
```

AST · строки 883–967

```
885 Если (TSharedData* SharedData = (TSharedData*)InSharedData)
887   Если (SharedData->HasValidControlRigReference())
890     Если (SharedData->ExposedPropertyVariableNames.Num() > 0)
892       Объявляет — const TArray<FRigVMExternalVariable> PublicVariables = SharedData->GetControlRigAssetReference().GetExternalVariables();
894       Перебор — for (const FRigVMExternalVariable& Variable : PublicVariables)
896         Если (!SharedData->ExposedPropertyVariableNames.Contains(Variable.GetName()))
898           Переходит к следующей итерации — continue;
901         Если (Variable.GetMemory() == nullptr)
903           Переходит к следующей итерации — continue;
906         Если (const URigVMPin* SubPin = InTraitPin->FindSubPin(Variable.GetName().ToString()))
908           Объявляет — const FString PinDefaultValue = SubPin->GetDefaultValue();
909           Объявляет — FRigVMMemoryStorageStruct StorageDefaultValue(ERigVMMemoryType::External, {FRigVMPropertyDescription(Variable.GetProperty(), PinDefaultValue, Variable.GetName())});
911           Объявляет — const uint8* DefaultMemory = StorageDefaultValue.GetDataByName<const uint8>(Variable.GetName());
913           Вызывает OutPinArray.AddPin(const_cast<FProperty*>(Variable.GetProperty()), InController, ERigVMPinDirection::Input, InParentPinIndex, ERigVMPinDefaultValueType::AutoDetect, DefaultMemory, true)
915         Иначе
917           Вызывает OutPinArray.AddPin(const_cast<FProperty*>(Variable.GetProperty()), InController, ERigVMPinDirection::Input, InParentPinIndex, ERigVMPinDefaultValueType::AutoDetect, Variable.GetMemory(), true)
923     Объявляет — const int32 NumExposedControls = SharedData->ExposedPropertyControlNames.Num();
924     Если (NumExposedControls > 0)
926       Если (NumExposedControls == SharedData->ExposedPropertyControlDefaultValues.Num() && NumExposedControls == SharedData->ExposedPropertyControlTypes.Num())
928         Цикл — for (int32 ControlIndex = 0; ControlIndex < NumExposedControls; ControlIndex++)
930           Объявляет — const FName& ControlName = SharedData->ExposedPropertyControlNames[ControlIndex];
931           Объявляет — const FString& ControlDefaultValue = SharedData->ExposedPropertyControlDefaultValues[ControlIndex];
932           Объявляет — const TRigVMTypeIndex TypeIndex = RigVMTypeUtils::TypeIndexFromPinType(URigHierarchy::GetControlPinType(SharedData->ExposedPropertyControlTypes[ControlIndex]));
934           Если (ensure(TypeIndex != INDEX_NONE))
936             Вызывает OutPinArray.AddPin(InController, InParentPinIndex, ControlName, ERigVMPinDirection::Input, TypeIndex, ControlDefaultValue, ERigVMPinDefaultValueType::AutoDetect, nullptr, nullptr, true)
940       Иначе
942         Если (USkeleton* PreviewSkeleton = SharedData->GetPreviewSkeleton())
945           Объявляет — const TArray<FControlRigIOMapping::FControlsInfo>& RigControls = RigControlsData.GetControls(SharedData->GetControlRigAssetReference(), PreviewSkeleton);
947           Перебор — for (const FControlRigIOMapping::FControlsInfo& Control : RigControls)
949             Объявляет — const FName& ControlName = Control.Name;
950             Если (!SharedData->ExposedPropertyControlNames.Contains(ControlName))
952               Переходит к следующей итерации — continue;
955             Объявляет — const FString& ControlDefaultValue = Control.DefaultValue;
956             Объявляет — const TRigVMTypeIndex TypeIndex = RigVMTypeUtils::TypeIndexFromPinType(Control.PinType);
957             Если (ensure(TypeIndex != INDEX_NONE))
959               Вызывает OutPinArray.AddPin(InController, InParentPinIndex, ControlName, ERigVMPinDirection::Input, TypeIndex, ControlDefaultValue, ERigVMPinDefaultValueType::AutoDetect, nullptr, nullptr, true)
```

<a id="sym-347579"></a>

## UE::UAF::TControlRigTraitBase::GetLatentPropertyIndex

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 970 · function

```
int32 UE::UAF::TControlRigTraitBase::GetLatentPropertyIndex(const FAnimNextTraitSharedData & InSharedData,FName PropertyName) const
```

AST · строки 970–974

```
972 Объявляет — const TSharedData& SharedData = (const TSharedData&)InSharedData;
973 Возвращает SharedData.LatentProperties.IndexOfByKey(PropertyName)
```

<a id="sym-347580"></a>

## UE::UAF::TControlRigTraitBase::GetLatentPropertyHandles

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 977 · function

```
uint32 UE::UAF::TControlRigTraitBase::GetLatentPropertyHandles(const FAnimNextTraitSharedData * InSharedData,TArray<FLatentPropertyMetadata> & OutLatentPropertyHandles,bool bFilterEditorOnly,const TFunction<uint16 (FName PropertyName)> & GetTraitLatentPropertyIndex) const
```

AST · строки 977–1048

```
984 Объявляет — uint32 NumLatentPinsAdded = Super::GetLatentPropertyHandles(InSharedData, OutLatentPropertyHandles, bFilterEditorOnly, GetTraitLatentPropertyIndex);
987 Если (TSharedData* SharedData = (TSharedData*)InSharedData)
989   Если (SharedData->HasValidControlRigReference())
992     Если (SharedData->ExposedPropertyVariableNames.Num() > 0)
994       Объявляет — const TArray<FRigVMExternalVariable> PublicVariables = SharedData->GetControlRigAssetReference().GetExternalVariables();
995       Перебор — for (const FRigVMExternalVariable& Variable : PublicVariables)
997         Если (!SharedData->ExposedPropertyVariableNames.Contains(Variable.GetName()))
999           Переходит к следующей итерации — continue;
1002         Объявляет — const FProperty* Property = Variable.GetProperty();
1004         Объявляет — FLatentPropertyMetadata Metadata;
1005         Записывает в Metadata.Name значение Property->GetFName()
1006         Записывает в Metadata.RigVMIndex значение GetTraitLatentPropertyIndex(Property->GetFName())
1009         Записывает в Metadata.bCanFreeze значение false
1011         Вызывает OutLatentPropertyHandles.Add(Metadata)
1012         Операция — NumLatentPinsAdded++
1017     Если (SharedData->ExposedPropertyControlNames.Num() > 0)
1019       Если (USkeleton* PreviewSkeleton = SharedData->GetPreviewSkeleton())
1022         Объявляет — const TArray<FControlRigIOMapping::FControlsInfo>& RigControls = RigControlsData.GetControls(SharedData->GetControlRigAssetReference(), PreviewSkeleton);
1024         Перебор — for (const FControlRigIOMapping::FControlsInfo& Control : RigControls)
1026           Объявляет — const FName& ControlName = Control.Name;
1027           Если (!SharedData->ExposedPropertyControlNames.Contains(ControlName))
1029             Переходит к следующей итерации — continue;
1032           Объявляет — FLatentPropertyMetadata Metadata;
1033           Записывает в Metadata.Name значение ControlName
1034           Записывает в Metadata.RigVMIndex значение GetTraitLatentPropertyIndex(ControlName)
1037           Записывает в Metadata.bCanFreeze значение false
1039           Вызывает OutLatentPropertyHandles.Add(Metadata)
1040           Операция — NumLatentPinsAdded++
1047 Возвращает NumLatentPinsAdded
```

<a id="sym-347581"></a>

## UE::UAF::TControlRigTraitBase::GetVariableSizeAndAlignment

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 1053 · function

```
bool UE::UAF::TControlRigTraitBase::GetVariableSizeAndAlignment(const FRigVMExternalVariable & Variable,uint32 & PropertySize,uint32 & PropertyAlignment)
```

AST · строки 1053–1092

```
1055 Объявляет — bool bValidType = false;
1057 Если (Variable.GetCPPTypeObject() != nullptr)
1059   Если (const UScriptStruct* Struct = Cast<UScriptStruct>(Variable.GetCPPTypeObject()))
1061     Записывает в PropertySize значение Struct->GetStructureSize()
1062     Записывает в PropertyAlignment значение Struct->GetMinAlignment()
1063     Записывает в bValidType значение true
1065   Иначе
1065     Если (const UEnum* Enum = Cast<UEnum>(Variable.GetCPPTypeObject()))
1067       Записывает в PropertySize значение Variable.GetProperty()->GetSize()
1068       Записывает в PropertyAlignment значение Variable.GetProperty()->GetMinAlignment()
1069       Записывает в bValidType значение true
1071     Иначе
1071       Если (const UClass* Class = Cast<UClass>(Variable.GetCPPTypeObject()))
1073         Записывает в PropertySize значение Class->GetStructureSize()
1074         Записывает в PropertyAlignment значение Class->GetMinAlignment()
1075         Записывает в bValidType значение true
1077       Иначе
1079         Вызывает ensureMsgf(false, TEXT("Unsupported ControlRig public variable type: %s"), *Variable.GetExtendedCPPType().ToString())
1080         Записывает в PropertySize значение Variable.GetProperty()->GetSize()
1081         Записывает в PropertyAlignment значение Variable.GetProperty()->GetMinAlignment()
1084 Иначе
1086   Записывает в PropertySize значение Variable.GetProperty()->GetSize()
1087   Записывает в PropertyAlignment значение Variable.GetProperty()->GetMinAlignment()
1088   Записывает в bValidType значение true
1091 Возвращает bValidType
```

<a id="sym-347582"></a>

## UE::UAF::TControlRigTraitBase::GetControlSizeAndAlignment

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/ControlRigTrait.cpp, строка 1095 · function

```
bool UE::UAF::TControlRigTraitBase::GetControlSizeAndAlignment(ERigControlType ControlType,uint32 & PropertySize,uint32 & PropertyAlignment)
```

AST · строки 1095–1166

```
1097 Выбор ветви — switch (ControlType)
1099   Ветка ERigControlType::Bool
1101     Записывает в PropertySize значение sizeof(bool)
1102     Записывает в PropertyAlignment значение PropertySize
1103     Возвращает true
1105   Ветка ERigControlType::Float
1106   Ветка ERigControlType::ScaleFloat
1108     Записывает в PropertySize значение sizeof(float)
1109     Записывает в PropertyAlignment значение PropertySize
1110     Возвращает true
1112   Ветка ERigControlType::Integer
1114     Записывает в PropertySize значение sizeof(int32)
1115     Записывает в PropertyAlignment значение PropertySize
1116     Возвращает true
1118   Ветка ERigControlType::Vector2D
1120     Если (const UScriptStruct* Struct = TBaseStructure<FVector2D>::Get())
1122       Записывает в PropertySize значение Struct->GetStructureSize()
1123       Записывает в PropertyAlignment значение Struct->GetMinAlignment()
1124       Возвращает true
1127   Ветка ERigControlType::Position
1128   Ветка ERigControlType::Scale
1130     Если (const UScriptStruct* Struct = TBaseStructure<FVector>::Get())
1132       Записывает в PropertySize значение Struct->GetStructureSize()
1133       Записывает в PropertyAlignment значение Struct->GetMinAlignment()
1134       Возвращает true
1137   Ветка ERigControlType::Rotator
1139     Если (const UScriptStruct* Struct = TBaseStructure<FRotator>::Get())
1141       Записывает в PropertySize значение Struct->GetStructureSize()
1142       Записывает в PropertyAlignment значение Struct->GetMinAlignment()
1143       Возвращает true
1145     Выходит из ближайшего цикла или switch — break;
1147   Ветка ERigControlType::Transform
1148   Ветка ERigControlType::TransformNoScale
1149   Ветка ERigControlType::EulerTransform
1151     Если (const UScriptStruct* Struct = TBaseStructure<FTransform>::Get())
1153       Записывает в PropertySize значение Struct->GetStructureSize()
1154       Записывает в PropertyAlignment значение Struct->GetMinAlignment()
1155       Возвращает true
1157     Выходит из ближайшего цикла или switch — break;
1159   Ветка default
1161     Вызывает ensureMsgf(false, TEXT("Unsupported ControlRig control type."))
1162     Выходит из ближайшего цикла или switch — break;
1165 Возвращает false
```

<a id="sym-347583"></a>

## FUAFGraphFactoryAsset_ControlRig::Validate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/UAFControlRigAssetData.cpp, строка 7 · function

```
bool FUAFGraphFactoryAsset_ControlRig::Validate() const
```

Возвращает результат ControlRigAssetReference.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает ControlRigAssetReference.IsValid()
```

<a id="sym-347584"></a>

## FUAFGraphFactoryAsset_ControlRig::GetObjectReferences

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/UAFControlRigAssetData.cpp, строка 12 · function

```
void FUAFGraphFactoryAsset_ControlRig::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

AST · строки 12–15

```
14 Вызывает OutReferencedObjects.Add(ControlRigAssetReference.Get())
```

<a id="sym-347585"></a>

## FUAFGraphFactoryAsset_ControlRig::PostSerialize

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Private/UAFControlRigAssetData.cpp, строка 18 · function

```
void FUAFGraphFactoryAsset_ControlRig::PostSerialize(const FArchive & Ar)
```

AST · строки 18–25

```
20 Если (ControlRigClass_DEPRECATED)
22   Вызывает ControlRigAssetReference.Set(ControlRigClass_DEPRECATED)
23   Записывает в ControlRigClass_DEPRECATED значение nullptr
```

<a id="sym-347586"></a>

## FControlRigEventName::FControlRigEventName

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 34 · function

```
FControlRigEventName::FControlRigEventName()
```

AST · строки 34–37

```
35 Инициализирует — : EventName(NAME_None)
36 Пустое тело функции.
```

<a id="sym-347587"></a>

## FAnimNextControlRigTask::FAnimNextControlRigTask

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 79 · prototype

```
FAnimNextControlRigTask FAnimNextControlRigTask::FAnimNextControlRigTask()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347588"></a>

## FAnimNextControlRigTask::FAnimNextControlRigTask

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 80 · function

```
FAnimNextControlRigTask::FAnimNextControlRigTask(FAnimNextControlRigTaskParams && InParams)
```

AST · строки 80–83

```
81 Инициализирует — : Params(MoveTemp(InParams))
82 Пустое тело функции.
```

<a id="sym-347589"></a>

## FAnimNextControlRigTask::Execute

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 86 · prototype

```
void FAnimNextControlRigTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347531)

Комментарий исходника

```
Task entry point
```

<a id="sym-347590"></a>

## FAnimNextControlRigTask::GetParams

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 89 · function

```
const FAnimNextControlRigTaskParams & FAnimNextControlRigTask::GetParams() const
```

Границы Ctags · строки 89–89

```
89 Возвращает Params
```

<a id="sym-347591"></a>

## FAnimNextControlRigTask::Initialize

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 92 · prototype

```
void FAnimNextControlRigTask::Initialize(bool bInitControlRig,const FControlRigVariableMappings::FCustomPropertyMappings * PropertyMappings=nullptr)
```

[Разбор связанной реализации](symbols-0348.md#sym-347528)

Комментарий исходника

```
Initializes the control rig
```

<a id="sym-347592"></a>

## FAnimNextControlRigTask::RequestInit

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 95 · prototype

```
void FAnimNextControlRigTask::RequestInit()
```

[Разбор связанной реализации](symbols-0348.md#sym-347529)

Комментарий исходника

```
Marks the control rig as needing initialization on the next execute
```

<a id="sym-347593"></a>

## FAnimNextControlRigTask::OnControlRigInitialized

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 98 · prototype

```
void FAnimNextControlRigTask::OnControlRigInitialized()
```

[Разбор связанной реализации](symbols-0348.md#sym-347530)

Комментарий исходника

```
Called when the control rig has been initialized
```

<a id="sym-347594"></a>

## FAnimNextControlRigTask::SetComponentTransform

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 101 · prototype

```
void FAnimNextControlRigTask::SetComponentTransform(const FTransform & InComponentTransform)
```

[Разбор связанной реализации](symbols-0348.md#sym-347538)

<a id="sym-347595"></a>

## FAnimNextControlRigTask::GetControlRigVariableMappings

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 104 · function

```
FControlRigVariableMappings & FAnimNextControlRigTask::GetControlRigVariableMappings()
```

Границы Ctags · строки 104–104

```
104 Возвращает Params.ControlRigVariableMappings
```

<a id="sym-347596"></a>

## FAnimNextControlRigTask::GetControlRigVariableMappings

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 105 · function

```
const FControlRigVariableMappings & FAnimNextControlRigTask::GetControlRigVariableMappings() const
```

Границы Ctags · строки 105–105

```
105 Возвращает Params.ControlRigVariableMappings
```

<a id="sym-347597"></a>

## FAnimNextControlRigTask::GetControlRigHierarchyMappings

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 107 · function

```
UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings & FAnimNextControlRigTask::GetControlRigHierarchyMappings()
```

Границы Ctags · строки 107–107

```
107 Возвращает Params.ControlRigHierarchyMappings
```

<a id="sym-347598"></a>

## FAnimNextControlRigTask::GetControlRigHierarchyMappings

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 108 · function

```
const UE::UAF::ControlRig::FAnimNextControlRigHierarchyMappings & FAnimNextControlRigTask::GetControlRigHierarchyMappings() const
```

Границы Ctags · строки 108–108

```
108 Возвращает Params.ControlRigHierarchyMappings
```

<a id="sym-347599"></a>

## FAnimNextControlRigTask::GetControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 110 · function

```
UControlRig * FAnimNextControlRigTask::GetControlRig() const
```

AST · строки 110–110

```
110 Возвращает Params.ControlRig
```

<a id="sym-347600"></a>

## FAnimNextControlRigTask::ExecuteControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 122 · prototype

```
void FAnimNextControlRigTask::ExecuteControlRig(UE::UAF::FEvaluationVM & VM,UE::UAF::FKeyframeState & KeyFrameState) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347532)

<a id="sym-347601"></a>

## FAnimNextControlRigTask::UpdateInput

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 123 · prototype

```
void FAnimNextControlRigTask::UpdateInput(UE::UAF::FEvaluationVM & VM,UE::UAF::FKeyframeState & KeyFrameState,UE::UAF::FKeyframeState & InOutput) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347534)

<a id="sym-347602"></a>

## FAnimNextControlRigTask::UpdateOutput

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 124 · prototype

```
void FAnimNextControlRigTask::UpdateOutput(UE::UAF::FEvaluationVM & VM,UE::UAF::FKeyframeState & KeyFrameState,UE::UAF::FKeyframeState & InOutput) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347535)

<a id="sym-347603"></a>

## FAnimNextControlRigTask::CanExecute

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 126 · prototype

```
bool FAnimNextControlRigTask::CanExecute() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347536)

<a id="sym-347604"></a>

## FAnimNextControlRigTask::QueueControlRigDrawInstructions

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/ControlRigTask.h, строка 128 · prototype

```
void FAnimNextControlRigTask::QueueControlRigDrawInstructions(FRigVMDrawInterface * DebugDrawInterface,const FTransform & ComponentTransform) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347537)

<a id="sym-347605"></a>

## FUAFGraphFactoryAsset_ControlRig::FUAFGraphFactoryAsset_ControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/UAFControlRigAssetData.h, строка 18 · function

```
FUAFGraphFactoryAsset_ControlRig::FUAFGraphFactoryAsset_ControlRig(const FControlRigAssetStrongReference & InControlRigReference)
```

AST · строки 18–18

```
18 Инициализирует — : ControlRigAssetReference(InControlRigReference)
18 Пустое тело функции.
```

<a id="sym-347606"></a>

## FUAFGraphFactoryAsset_ControlRig::FUAFGraphFactoryAsset_ControlRig

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/UAFControlRigAssetData.h, строка 19 · prototype

```
FUAFGraphFactoryAsset_ControlRig::FUAFGraphFactoryAsset_ControlRig()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347607"></a>

## FUAFGraphFactoryAsset_ControlRig::Validate

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/UAFControlRigAssetData.h, строка 21 · prototype

```
bool FUAFGraphFactoryAsset_ControlRig::Validate() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347583)

<a id="sym-347608"></a>

## FUAFGraphFactoryAsset_ControlRig::GetObjectReferences

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/UAFControlRigAssetData.h, строка 23 · prototype

```
void FUAFGraphFactoryAsset_ControlRig::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347584)

<a id="sym-347609"></a>

## FUAFGraphFactoryAsset_ControlRig::PostSerialize

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRig/Public/UAFControlRigAssetData.h, строка 36 · prototype

```
void FUAFGraphFactoryAsset_ControlRig::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347585)

<a id="sym-347610"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::FControlRigTraitSharedDataCustomization

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 28 · prototype

```
UE::UAF::Editor::FControlRigTraitSharedDataCustomization::FControlRigTraitSharedDataCustomization()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347611"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::~FControlRigTraitSharedDataCustomization

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 29 · prototype

```
UE::UAF::Editor::FControlRigTraitSharedDataCustomization::~FControlRigTraitSharedDataCustomization()
```

[Разбор связанной реализации](symbols-0348.md#sym-347629)

<a id="sym-347612"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 33 · prototype

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0348.md#sym-347630)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-347613"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 34 · prototype

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0348.md#sym-347631)

<a id="sym-347614"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnVariableMappingChanged

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 37 · prototype

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnVariableMappingChanged(const FName & PathName,const FName & Curve,bool bInput)
```

[Разбор связанной реализации](symbols-0348.md#sym-347634)

Комментарий исходника

```
--- IO Mapping ---
```

<a id="sym-347615"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnPropertyExposeCheckboxChanged

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 38 · prototype

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnPropertyExposeCheckboxChanged(ECheckBoxState NewState,FName PropertyName)
```

[Разбор связанной реализации](symbols-0348.md#sym-347632)

<a id="sym-347616"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlRigSharedData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 40 · prototype

```
TSharedPtr<FStructOnScope> UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlRigSharedData(const TSharedPtr<IPropertyHandle> & StructPropertyHandle)
```

[Разбор связанной реализации](symbols-0348.md#sym-347635)

<a id="sym-347617"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetTargetAssetReference

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 41 · prototype

```
FControlRigAssetStrongReference UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetTargetAssetReference() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347636)

<a id="sym-347618"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetTargetSkeleton

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 42 · prototype

```
USkeleton * UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetTargetSkeleton() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347637)

<a id="sym-347619"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlInfo

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 44 · prototype

```
const FControlRigIOMapping::FControlsInfo * UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlInfo(const TArray<FControlRigIOMapping::FControlsInfo> & Controls,const FName & ControlName)
```

[Разбор связанной реализации](symbols-0348.md#sym-347638)

<a id="sym-347620"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::IsVariableProperty

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 46 · prototype

```
bool UE::UAF::Editor::FControlRigTraitSharedDataCustomization::IsVariableProperty(TSharedData * ControlRigTraitSharedData,const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0348.md#sym-347640)

<a id="sym-347621"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 48 · prototype

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0348.md#sym-347642)

<a id="sym-347622"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::FindControlRigTraitPinName

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Internal/ControlRigTraitCustomization.h, строка 50 · prototype

```
FString UE::UAF::Editor::FControlRigTraitSharedDataCustomization::FindControlRigTraitPinName(URigVMNode * ModelNode)
```

[Разбор связанной реализации](symbols-0348.md#sym-347646)

<a id="sym-347623"></a>

## UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::StartupModule

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/AnimNextControlRigEditorModule.cpp, строка 24 · function

```
void UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::StartupModule()
```

AST · строки 24–88

```
26 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UControlRig::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::ClassAndChildren }, { UClass::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { USkeleton::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, };
33 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FInputScaleBias::StaticStruct(), FInputAlphaBoolBlend::StaticStruct(), };
39 Объявляет — FRigVMRegistry& RigVMRegistry = FRigVMRegistry::Get();
40 Вызывает RigVMRegistry.RegisterObjectTypes(AllowedObjectTypes)
41 Вызывает RigVMRegistry.RegisterStructTypes(AllowedStructTypes)
43 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
46 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "ControlRigTraitSharedData", FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<UE::UAF::Editor::FControlRigTraitSharedDataCustomization>(); }))
50 Объявляет — UE::UAF::Editor::IAnimNextEditorModule& AnimNextEditorModule = FModuleManager::LoadModuleChecked<UE::UAF::Editor::IAnimNextEditorModule>("UAFEditor");
52 Записывает в OnNodeDblClickDelegateHandle значение AnimNextEditorModule.RegisterNodeDblClickHandler(UE::UAF::Editor::IAnimNextEditorModule::FNodeDblClickNotificationDelegate::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, const UEdGraphNode* InNode) { if (const UAnimNextEdGraphNode* RigVMEdGraphNode = Cast<UAnimNextEdGraphNode>(InNode)) { const URigVMNode* ModelNode = RigVMEdGraphNode->GetModelNode(); if (UncookedOnly::FAnimGraphUtils::IsTraitStackNode(ModelNode)) { static const FString ControlRigTraitName = FString(TEXT("FControlRigTrait")); static const FString ControlRigClassPinName = FString(TEXT("ControlRigClass")); const TArray<URigVMPin*> TraitPins = ModelNode->GetTraitPins(); for (const URigVMPin* TraitPin : TraitPins) { if (TraitPin->GetName() == ControlRigTraitName) { for (const URigVMPin* SubPin : TraitPin->GetSubPins()) { if (SubPin->GetName() == ControlRigClassPinName) { if (UClass* ResultClass = UClass::TryFindTypeSlow<UClass>(SubPin->GetDefaultValue())) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = InContext.WorkspaceEditor) { // Control Rig is not integrated in AnimNext, so we open the whole BlueprintEditor for the asset GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ResultClass->ClassGeneratedBy); break; } } } } } } } } }))
```

<a id="sym-347624"></a>

## UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::StartupModule::__anonc2cd3e900102

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/AnimNextControlRigEditorModule.cpp, строка 48 · function

```
UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::StartupModule::__anonc2cd3e900102
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает MakeShared<UE::UAF::Editor::FControlRigTraitSharedDataCustomization>()
```

<a id="sym-347625"></a>

## UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::StartupModule::__anonc2cd3e900202

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/AnimNextControlRigEditorModule.cpp, строка 53 · function

```
UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::StartupModule::__anonc2cd3e900202(const Workspace::FWorkspaceEditorContext& InContext, const UEdGraphNode* InNode)
```

Лямбда AST · строки 53–87

```
52 Захват лямбды — []
54 Если (const UAnimNextEdGraphNode* RigVMEdGraphNode = Cast<UAnimNextEdGraphNode>(InNode))
56   Объявляет — const URigVMNode* ModelNode = RigVMEdGraphNode->GetModelNode();
58   Если (UncookedOnly::FAnimGraphUtils::IsTraitStackNode(ModelNode))
60     Объявляет — static const FString ControlRigTraitName = FString(TEXT("FControlRigTrait"));
61     Объявляет — static const FString ControlRigClassPinName = FString(TEXT("ControlRigClass"));
63     Объявляет — const TArray<URigVMPin*> TraitPins = ModelNode->GetTraitPins();
64     Перебор — for (const URigVMPin* TraitPin : TraitPins)
66       Если (TraitPin->GetName() == ControlRigTraitName)
68         Перебор — for (const URigVMPin* SubPin : TraitPin->GetSubPins())
70           Если (SubPin->GetName() == ControlRigClassPinName)
72             Если (UClass* ResultClass = UClass::TryFindTypeSlow<UClass>(SubPin->GetDefaultValue()))
74               Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = InContext.WorkspaceEditor)
77                 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ResultClass->ClassGeneratedBy)
78                 Выходит из ближайшего цикла или switch — break;
```

<a id="sym-347626"></a>

## UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::ShutdownModule

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/AnimNextControlRigEditorModule.cpp, строка 90 · function

```
void UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::ShutdownModule()
```

AST · строки 90–98

```
92 Если (FModuleManager::Get().IsModuleLoaded("UAFEditor"))
94   Объявляет — UE::UAF::Editor::IAnimNextEditorModule& AnimNextEditorModule = FModuleManager::LoadModuleChecked<UE::UAF::Editor::IAnimNextEditorModule>("UAFEditor");
96   Вызывает AnimNextEditorModule.UnregisterNodeDblClickHandler(OnNodeDblClickDelegateHandle)
```

<a id="sym-347627"></a>

## UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::StartupModule

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/AnimNextControlRigEditorModule.h, строка 13 · prototype

```
void UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347623)

<a id="sym-347628"></a>

## UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::ShutdownModule

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/AnimNextControlRigEditorModule.h, строка 14 · prototype

```
void UE::UAF::ControlRig::Editor::FAnimNextControlRigEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347626)

<a id="sym-347629"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::~FControlRigTraitSharedDataCustomization

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 32 · function

```
UE::UAF::Editor::FControlRigTraitSharedDataCustomization::~FControlRigTraitSharedDataCustomization()
```

AST · строки 32–38

```
34 Если (OnObjectsReinstancedHandle.IsValid())
36   Вызывает UE::UAF::ControlRig::FAnimNextControlRigModule::OnObjectsReinstanced.Remove(OnObjectsReinstancedHandle)
```

<a id="sym-347630"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 40 · function

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 40–88

```
42 Если (TSharedPtr<IPropertyUtilities> PropertyUtils = InCustomizationUtils.GetPropertyUtilities())
44   Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = PropertyUtils->GetSelectedObjects();
45   Если (SelectedObjects.Num() != 1)
47     Завершает вызов без значения
50   Записывает в SelectedNodeWeak значение Cast<UEdGraphNode>(SelectedObjects[0])
53 Записывает в StructPropertyHandle значение InPropertyHandle
54 Записывает в ScopedControlRigTraitSharedData значение GetControlRigSharedData(StructPropertyHandle)
56 Объявляет — FControlRigTraitSharedDataBase* ControlRigTraitSharedData = (FControlRigTraitSharedDataBase*)ScopedControlRigTraitSharedData->GetStructMemory();
57 Если (!ControlRigTraitSharedData)
59   Завершает вызов без значения
62 Вызывает CustomPinProperties.Reset(ControlRigTraitSharedData->ExposedPropertyVariableNames.Num() + ControlRigTraitSharedData->ExposedPropertyControlNames.Num())
63 Перебор — for (const FName& PropertyName : ControlRigTraitSharedData->ExposedPropertyVariableNames)
65   Объявляет — FOptionalPinFromProperty OptionalPin(PropertyName, true, true, FString(), FText(), false, NAME_None, false);
66   Записывает в OptionalPin.bIsOverrideEnabled значение false
67   Вызывает CustomPinProperties.Add(OptionalPin)
69 Перебор — for (const FName& PropertyName : ControlRigTraitSharedData->ExposedPropertyControlNames)
71   Объявляет — FOptionalPinFromProperty OptionalPin(PropertyName, true, true, FString(), FText(), false, NAME_None, false);
72   Записывает в OptionalPin.bIsOverrideEnabled значение false
73   Вызывает CustomPinProperties.Add(OptionalPin)
75 Записывает в ControlRigIOMapping значение MakeShared<FControlRigIOMapping>(ControlRigTraitSharedData->InputMapping, ControlRigTraitSharedData->OutputMapping, CustomPinProperties)
76 Вызывает ControlRigIOMapping->GetOnPinCheckStateChangedDelegate().BindSP(this, &FControlRigTraitSharedDataCustomization::OnPropertyExposeCheckboxChanged)
77 Вызывает ControlRigIOMapping->GetOnVariableMappingChanged().BindSP(this, &FControlRigTraitSharedDataCustomization::OnVariableMappingChanged)
78 Вызывает ControlRigIOMapping->GetOnGetTargetSkeletonDelegate().BindSP(this, &FControlRigTraitSharedDataCustomization::GetTargetSkeleton)
79 Вызывает ControlRigIOMapping->GetOnGetTargetAssetReferenceDelegate().BindSP(this, &FControlRigTraitSharedDataCustomization::GetTargetAssetReference)
80 Вызывает ControlRigIOMapping->SetIgnoreVariablesWithNoMemory(true)
82 Записывает в OnObjectsReinstancedHandle значение UE::UAF::ControlRig::FAnimNextControlRigModule::OnObjectsReinstanced.AddRaw(this, &FControlRigTraitSharedDataCustomization::OnObjectsReinstanced)
84 Операция — InHeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-347631"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 90 · function

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 90–110

```
93 Объявляет — uint32 NumChildren = 0;
94 Если (InPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
96   Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
98     Объявляет — TSharedRef<IPropertyHandle> ChildPropertyHandle = InPropertyHandle->GetChildHandle(Index).ToSharedRef();
100     Вызывает InChildBuilder.AddProperty(ChildPropertyHandle)
104 Объявляет — IDetailLayoutBuilder& DetailBuilder = InChildBuilder.GetParentCategory().GetParentLayout();
106 Если (ControlRigIOMapping.IsValid())
108   Вызывает ControlRigIOMapping->CreateVariableMappingWidget(DetailBuilder)
```

<a id="sym-347632"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnPropertyExposeCheckboxChanged

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 112 · function

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnPropertyExposeCheckboxChanged(ECheckBoxState NewState,FName PropertyName)
```

AST · строки 112–248

```
114 Если (FControlRigTraitSharedDataBase* ControlRigTraitSharedData = (FControlRigTraitSharedDataBase*)ScopedControlRigTraitSharedData->GetStructMemory())
116   Объявляет — const bool bInput = ControlRigIOMapping->IsInputProperty(PropertyName);
117   Вызывает ControlRigIOMapping->SetIOMapping(bInput, PropertyName, NAME_None)
119   Если (URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(SelectedNodeWeak.Get()))
121     Если (URigVMNode* ModelNode = EdGraphNode->GetModelNode())
123       Если (URigVMGraph* Model = EdGraphNode->GetModel())
125         Объявляет — URigVMController* Controller = EdGraphNode->GetController();
127         Если (URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(SelectedNodeWeak->GetGraph()))
129           Объявляет — static FName ExposedPropertyVariablesName = GET_MEMBER_NAME_CHECKED(FControlRigTraitSharedDataBase, ExposedPropertyVariableNames);
130           Объявляет — static FName ExposedPropertyControlsName = GET_MEMBER_NAME_CHECKED(FControlRigTraitSharedDataBase, ExposedPropertyControlNames);
131           Объявляет — static FName ExposedPropertyControlTypesName = GET_MEMBER_NAME_CHECKED(FControlRigTraitSharedDataBase, ExposedPropertyControlTypes);
132           Объявляет — static FName ExposedPropertyControlDefaultValuesName = GET_MEMBER_NAME_CHECKED(FControlRigTraitSharedDataBase, ExposedPropertyControlDefaultValues);
134           Объявляет — const FString ControlRigTraitName = FindControlRigTraitPinName(ModelNode);
135           Вызывает ensureAlwaysMsgf(!ControlRigTraitName.IsEmpty(), TEXT("Can not Find a Control Rig Trait pin by name at node : [%s]."), *ModelNode->GetFName().ToString())
137           Объявляет — const FString ControlRigTraitPrefix(ControlRigTraitName + TEXT("."));
138           Объявляет — const FString ExposedVariablesSubPath(ControlRigTraitPrefix + ExposedPropertyVariablesName.ToString());
139           Объявляет — const FString ExposedControlsSubPath(ControlRigTraitPrefix + ExposedPropertyControlsName.ToString());
140           Объявляет — const FString ExposedControlTypesSubPath(ControlRigTraitPrefix + ExposedPropertyControlTypesName.ToString());
141           Объявляет — const FString ExposedControlDefaultValuesSubPath(ControlRigTraitPrefix + ExposedPropertyControlDefaultValuesName.ToString());
143           Объявляет — static const FText ExposePropertyToPinText = LOCTEXT("ExposePropertyToPin", "Expose Property to Pin");
144           Объявляет — static const FText RemovePropertyPinText = LOCTEXT("RemovePropertyOptionalPin", "Removed Property Optional Pin");
145           Объявляет — const FText& TransactionText = NewState == ECheckBoxState::Checked ? ExposePropertyToPinText : RemovePropertyPinText;
147           Объявляет — FRigVMControllerCompileBracketScope CompileScope(Controller);
148           Объявляет — FScopedTransaction Transaction(TransactionText);
149           Вызывает Model->Modify()
151           Если (NewState == ECheckBoxState::Checked)
153             Объявляет — const bool bIsInput = ControlRigIOMapping->IsInputProperty(PropertyName);
155             Вызывает ControlRigIOMapping->SetIOMapping(bIsInput, PropertyName, NAME_None)
158           Объявляет — URigVMPin* VariablesPin = ModelNode->FindPin(ExposedVariablesSubPath);
159           Объявляет — URigVMPin* ControlsPin = ModelNode->FindPin(ExposedControlsSubPath);
160           Объявляет — URigVMPin* ControlsTypesPin = ModelNode->FindPin(ExposedControlTypesSubPath);
161           Объявляет — URigVMPin* ControlsDefaultValuesPin = ModelNode->FindPin(ExposedControlDefaultValuesSubPath);
162           Если (ensure(VariablesPin && ControlsPin && ControlsTypesPin && ControlsDefaultValuesPin))
164             Вызывает ControlRigTraitSharedData->ExposedPropertyVariableNames.Reset(CustomPinProperties.Num())
165             Вызывает ControlRigTraitSharedData->ExposedPropertyControlNames.Reset(CustomPinProperties.Num())
166             Вызывает ControlRigTraitSharedData->ExposedPropertyControlTypes.Reset(CustomPinProperties.Num())
167             Вызывает ControlRigTraitSharedData->ExposedPropertyControlDefaultValues.Reset(CustomPinProperties.Num())
169             Перебор — for (const FOptionalPinFromProperty& OptionalPin : CustomPinProperties)
171               Если (OptionalPin.bShowPin)
173                 Объявляет — bool bIsVariableProperty = false;
174                 Если (ScopedControlRigTraitSharedData->GetStruct() == FControlRigTraitSharedData::StaticStruct())
176                   Объявляет — FControlRigTraitSharedData* SharedData = (FControlRigTraitSharedData*)ScopedControlRigTraitSharedData->GetStructMemory();
177                   Записывает в bIsVariableProperty значение IsVariableProperty(SharedData, OptionalPin.PropertyName)
179                 Иначе
179                   Если (ScopedControlRigTraitSharedData->GetStruct() == FControlRigTraitSharedData_v2::StaticStruct())
181                     Объявляет — FControlRigTraitSharedData_v2* SharedData = (FControlRigTraitSharedData_v2*)ScopedControlRigTraitSharedData->GetStructMemory();
182                     Записывает в bIsVariableProperty значение IsVariableProperty(SharedData, OptionalPin.PropertyName)
184                 Если (bIsVariableProperty)
186                   Вызывает ControlRigTraitSharedData->ExposedPropertyVariableNames.Add(OptionalPin.PropertyName)
188                 Иначе
190                   Объявляет — const TArray<FControlRigIOMapping::FControlsInfo>& Controls = ControlRigIOMapping->GetControls();
191                   Если (const FControlRigIOMapping::FControlsInfo* ControlInfo = GetControlInfo(Controls, OptionalPin.PropertyName))
193                     Вызывает ControlRigTraitSharedData->ExposedPropertyControlNames.Add(OptionalPin.PropertyName)
194                     Вызывает ControlRigTraitSharedData->ExposedPropertyControlTypes.Add(ControlInfo->ControlType)
195                     Вызывает ControlRigTraitSharedData->ExposedPropertyControlDefaultValues.Add(ControlInfo->DefaultValue)
201             Объявляет — static constexpr const auto SetPinArrayDefaultValue = ([](URigVMController* Controller, URigVMPin* Pin, FControlRigTraitSharedDataBase* ControlRigTraitSharedData, const FName& PropertyName, void* ArrayData) -> bool { if (const FProperty* Property = ControlRigTraitSharedData->StaticStruct()->FindPropertyByName(PropertyName)) { FString DefaultValue; Property->ExportText_Direct(DefaultValue, ArrayData, nullptr, nullptr, PPF_None); if (DefaultValue.IsEmpty()) { static FString EmptyArray(TEXT("()")); DefaultValue = EmptyArray; } return Controller->SetPinDefaultValue(Pin->GetPinPath(), DefaultValue); } return false; });
217             Вызывает SetPinArrayDefaultValue(Controller, VariablesPin, ControlRigTraitSharedData, ExposedPropertyVariablesName, &ControlRigTraitSharedData->ExposedPropertyVariableNames)
218             Вызывает SetPinArrayDefaultValue(Controller, ControlsPin, ControlRigTraitSharedData, ExposedPropertyControlsName, &ControlRigTraitSharedData->ExposedPropertyControlNames)
219             Вызывает SetPinArrayDefaultValue(Controller, ControlsTypesPin, ControlRigTraitSharedData, ExposedPropertyControlTypesName, &ControlRigTraitSharedData->ExposedPropertyControlTypes)
220             Вызывает SetPinArrayDefaultValue(Controller, ControlsDefaultValuesPin, ControlRigTraitSharedData, ExposedPropertyControlDefaultValuesName, &ControlRigTraitSharedData->ExposedPropertyControlDefaultValues)
223           Вызывает Controller->RepopulatePinsOnNode(ModelNode, true, false, true)
226           Объявляет — TArray<URigVMPin*> Pins = ModelNode->GetAllPinsRecursively();
227           Объявляет — FRigVMNodeLayout Layout = ModelNode->GetNodeLayout();
228           Объявляет — TArray<FString> PinPathsRequiringCategory;
229           Вызывает PinPathsRequiringCategory.Reserve(Pins.Num())
230           Перебор — for(URigVMPin* Pin : Pins)
232             Если (Pin->GetIndexInCategory() == INDEX_NONE && Pin->GetDirection() != ERigVMPinDirection::Hidden)
234               Объявляет — FString PinPath = Pin->GetPinPath(false);
235               Объявляет — FString NodePrefix = ModelNode ->GetName() + ".";
236               Вызывает PinPath.RemoveFromStart(NodePrefix)
237               Вызывает PinPathsRequiringCategory.Add(PinPath)
241           Вызывает UUAFGraphNodeTemplate::SetCategoryForPinsInLayout(PinPathsRequiringCategory, TEXT("Control Rig"), Layout, true)
242           Вызывает Controller->SetNodeLayout(ModelNode->GetFName(), Layout)
```

<a id="sym-347633"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnPropertyExposeCheckboxChanged::__anon0cf268dc0102

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 202 · function

```
bool UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnPropertyExposeCheckboxChanged::__anon0cf268dc0102(URigVMController* Controller, URigVMPin* Pin, FControlRigTraitSharedDataBase* ControlRigTraitSharedData, const FName& PropertyName, void* ArrayData)
```

Лямбда AST · строки 202–215

```
201 Захват лямбды — []
203 Если (const FProperty* Property = ControlRigTraitSharedData->StaticStruct()->FindPropertyByName(PropertyName))
205   Объявляет — FString DefaultValue;
206   Вызывает Property->ExportText_Direct(DefaultValue, ArrayData, nullptr, nullptr, PPF_None)
207   Если (DefaultValue.IsEmpty())
209     Объявляет — static FString EmptyArray(TEXT("()"));
210     Записывает в DefaultValue значение EmptyArray
212   Возвращает Controller->SetPinDefaultValue(Pin->GetPinPath(), DefaultValue)
214 Возвращает false
```

<a id="sym-347634"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnVariableMappingChanged

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 250 · function

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnVariableMappingChanged(const FName & PathName,const FName & Curve,bool bInput)
```

AST · строки 250–270

```
252 Если (URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(SelectedNodeWeak.Get()))
254   Если (URigVMNode* ModelNode = EdGraphNode->GetModelNode())
256     Если (URigVMGraph* Model = EdGraphNode->GetModel())
258       Объявляет — URigVMController* Controller = EdGraphNode->GetController();
260       Объявляет — FRigVMControllerCompileBracketScope CompileScope(Controller);
262       Объявляет — FScopedTransaction Transaction(LOCTEXT("VariableMappingChanged", "Change Variable Mapping"));
263       Вызывает Model->Modify()
266       Вызывает ControlRigIOMapping->SetIOMapping(bInput, PathName, Curve)
```

<a id="sym-347635"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlRigSharedData

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 272 · function

```
TSharedPtr<FStructOnScope> UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlRigSharedData(const TSharedPtr<IPropertyHandle> & StructPropertyHandle)
```

AST · строки 272–285

```
274 Объявляет — TSharedPtr<FStructOnScope> ControlRigSharedData;
276 Объявляет — TArray<TSharedPtr<FStructOnScope>> OutStructs;
277 Вызывает StructPropertyHandle->GetOuterStructs(OutStructs)
279 Если (OutStructs.Num() == 1)
281   Записывает в ControlRigSharedData значение OutStructs[0]
284 Возвращает ControlRigSharedData
```

<a id="sym-347636"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetTargetAssetReference

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 287 · function

```
FControlRigAssetStrongReference UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetTargetAssetReference() const
```

AST · строки 287–300

```
289 Если (ScopedControlRigTraitSharedData->GetStruct() == FControlRigTraitSharedData::StaticStruct())
291   Объявляет — FControlRigTraitSharedData* ControlRigTraitSharedData = (FControlRigTraitSharedData*)ScopedControlRigTraitSharedData->GetStructMemory();
292   Возвращает ControlRigTraitSharedData->GetControlRigAssetReference()
294 Иначе
294   Если (ScopedControlRigTraitSharedData->GetStruct() == FControlRigTraitSharedData_v2::StaticStruct())
296     Объявляет — FControlRigTraitSharedData_v2* ControlRigTraitSharedData = (FControlRigTraitSharedData_v2*)ScopedControlRigTraitSharedData->GetStructMemory();
297     Возвращает ControlRigTraitSharedData->GetControlRigAssetReference()
299 Возвращает FControlRigAssetStrongReference()
```

<a id="sym-347637"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetTargetSkeleton

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 302 · function

```
USkeleton * UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetTargetSkeleton() const
```

AST · строки 302–318

```
304 Объявляет — USkeleton* TargetSkeleton = nullptr;
306 Если (ScopedControlRigTraitSharedData->GetStruct() == FControlRigTraitSharedData::StaticStruct())
308   Объявляет — FControlRigTraitSharedData* ControlRigTraitSharedData = (FControlRigTraitSharedData*)ScopedControlRigTraitSharedData->GetStructMemory();
309   Записывает в TargetSkeleton значение ControlRigTraitSharedData->GetPreviewSkeleton()
311 Иначе
311   Если (ScopedControlRigTraitSharedData->GetStruct() == FControlRigTraitSharedData_v2::StaticStruct())
313     Объявляет — FControlRigTraitSharedData_v2* ControlRigTraitSharedData = (FControlRigTraitSharedData_v2*)ScopedControlRigTraitSharedData->GetStructMemory();
314     Записывает в TargetSkeleton значение ControlRigTraitSharedData->GetPreviewSkeleton()
317 Возвращает TargetSkeleton
```

<a id="sym-347638"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlInfo

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 320 · function

```
const FControlRigIOMapping::FControlsInfo * UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlInfo(const TArray<FControlRigIOMapping::FControlsInfo> & Controls,const FName & ControlName)
```

AST · строки 320–328

```
322 Объявляет — const FControlRigIOMapping::FControlsInfo* ControlInfo = Controls.FindByPredicate([&ControlName](const FControlRigIOMapping::FControlsInfo& In) { return In.Name == ControlName; });
327 Возвращает ControlInfo
```

<a id="sym-347639"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlInfo::__anon0cf268dc0202

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 323 · function

```
UE::UAF::Editor::FControlRigTraitSharedDataCustomization::GetControlInfo::__anon0cf268dc0202(const FControlRigIOMapping::FControlsInfo& In)
```

Лямбда AST · строки 323–325

```
322 Захват лямбды — [&ControlName]
324 Возвращает In.Name == ControlName
```

<a id="sym-347640"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::IsVariableProperty

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 331 · function

```
bool UE::UAF::Editor::FControlRigTraitSharedDataCustomization::IsVariableProperty(TSharedData * ControlRigTraitSharedData,const FName & PropertyName)
```

AST · строки 331–350

```
333 Если (ControlRigTraitSharedData != nullptr)
335   Объявляет — FControlRigAssetStrongReference ControlRigClass = ControlRigTraitSharedData->GetControlRigAssetReference();
336   Если (ControlRigClass.IsValid())
338     Объявляет — const TArray<FRigVMExternalVariable> PublicVariables = ControlRigClass.GetExternalVariables();
340     Объявляет — const FRigVMExternalVariable* PublicVar = PublicVariables.FindByPredicate([&PropertyName](const FRigVMExternalVariable& In) { return In.GetName() == PropertyName; });
345     Возвращает PublicVar != nullptr
349 Возвращает false
```

<a id="sym-347641"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::IsVariableProperty::__anon0cf268dc0302

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 341 · function

```
UE::UAF::Editor::FControlRigTraitSharedDataCustomization::IsVariableProperty::__anon0cf268dc0302(const FRigVMExternalVariable& In)
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [&PropertyName]
342 Возвращает In.GetName() == PropertyName
```

<a id="sym-347642"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 352 · function

```
void UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 352–458

```
354 Если (ScopedControlRigTraitSharedData.IsValid())
356   Перебор — for (const TPair<UObject*, UObject*>& Pair : OldToNewInstanceMap)
358     Объявляет — UObject* NewObject = Pair.Value;
359     Если ((NewObject != nullptr) && NewObject->IsA<UControlRig>())
361       Объявляет — FControlRigAssetStrongReference ControlRigClass;
362       Если (ScopedControlRigTraitSharedData->GetStruct() == FControlRigTraitSharedData::StaticStruct())
364         Объявляет — FControlRigTraitSharedData* ControlRigTraitSharedData = (FControlRigTraitSharedData*)ScopedControlRigTraitSharedData->GetStructMemory();
365         Записывает в ControlRigClass значение ControlRigTraitSharedData->GetControlRigAssetReference()
367       Иначе
367         Если (ScopedControlRigTraitSharedData->GetStruct() == FControlRigTraitSharedData_v2::StaticStruct())
369           Объявляет — FControlRigTraitSharedData_v2* ControlRigTraitSharedData = (FControlRigTraitSharedData_v2*)ScopedControlRigTraitSharedData->GetStructMemory();
370           Записывает в ControlRigClass значение ControlRigTraitSharedData->GetControlRigAssetReference()
372       Если (FControlRigTraitSharedDataBase* ControlRigTraitSharedData = (FControlRigTraitSharedDataBase*)ScopedControlRigTraitSharedData->GetStructMemory())
374         Если (ControlRigClass.IsValid())
376           Если (URigVMEdGraphNode* EdGraphNode = Cast<URigVMEdGraphNode>(SelectedNodeWeak.Get()))
378             Объявляет — bool bRequiresPinRefresh = false;
380             Объявляет — const TArray<FRigVMExternalVariable> PublicVariables = ControlRigClass.GetExternalVariables();
383             Перебор — for (const FOptionalPinFromProperty& PinProperty : CustomPinProperties)
385               Если (!PinProperty.bShowPin)
387                 Переходит к следующей итерации — continue;
390               Объявляет — const FName& PropertyName = PinProperty.PropertyName;
391               Объявляет — const FRigVMExternalVariable* PublicVar = PublicVariables.FindByPredicate([&PropertyName](const FRigVMExternalVariable& In) { return In.GetName() == PropertyName; });
396               Если (PublicVar != nullptr)
398                 Объявляет — const TArray<URigVMPin*>& RootPins = EdGraphNode->GetInputPins();
399                 Перебор — for (const URigVMPin* RootPîn : RootPins)
402                   Если (const URigVMPin*const* PinPtr = RootPîn->GetSubPins().FindByPredicate([&PropertyName](const URigVMPin* In) { return In->GetFName() == PropertyName; }))
407                     Объявляет — const URigVMPin* Pin = (*PinPtr);
408                     Если (Pin->GetCPPType() != PublicVar->GetExtendedCPPType())
410                       Записывает в bRequiresPinRefresh значение true
411                       Выходит из ближайшего цикла или switch — break;
414                   Иначе
417                     Если (ControlRigTraitSharedData->ExposedPropertyVariableNames.Contains(PropertyName) || ControlRigTraitSharedData->ExposedPropertyControlNames.Contains(PropertyName))
420                       Записывает в bRequiresPinRefresh значение true
421                       Выходит из ближайшего цикла или switch — break;
427               Иначе
430                 Объявляет — const TArray<FControlRigIOMapping::FControlsInfo>& Controls = ControlRigIOMapping->GetControls();
431                 Если (Controls.FindByPredicate([&PropertyName](const FControlRigIOMapping::FControlsInfo& In) { return In.Name == PropertyName; }) == nullptr)
437                   Записывает в bRequiresPinRefresh значение true
438                   Выходит из ближайшего цикла или switch — break;
443             Если (bRequiresPinRefresh)
445               Если (URigVMController* Controller = EdGraphNode->GetController())
447                 Объявляет — FRigVMControllerCompileBracketScope CompileScope(Controller);
448                 Вызывает Controller->RepopulatePinsOnNode(EdGraphNode->GetModelNode(), true, false, true)
454       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-347643"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced::__anon0cf268dc0402

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 392 · function

```
UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced::__anon0cf268dc0402(const FRigVMExternalVariable& In)
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [&PropertyName]
393 Возвращает In.GetName() == PropertyName
```

<a id="sym-347644"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced::__anon0cf268dc0502

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 403 · function

```
UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced::__anon0cf268dc0502(const URigVMPin* In)
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [&PropertyName]
404 Возвращает In->GetFName() == PropertyName
```

<a id="sym-347645"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced::__anon0cf268dc0602

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 432 · function

```
UE::UAF::Editor::FControlRigTraitSharedDataCustomization::OnObjectsReinstanced::__anon0cf268dc0602(const FControlRigIOMapping::FControlsInfo& In)
```

Лямбда AST · строки 432–434

```
431 Захват лямбды — [&PropertyName]
433 Возвращает In.Name == PropertyName
```

<a id="sym-347646"></a>

## UE::UAF::Editor::FControlRigTraitSharedDataCustomization::FindControlRigTraitPinName

Plugins/Experimental/UAF/UAFControlRig/Source/UAFControlRigEditor/Private/ControlRigTraitCustomization.cpp, строка 460 · function

```
FString UE::UAF::Editor::FControlRigTraitSharedDataCustomization::FindControlRigTraitPinName(URigVMNode * ModelNode)
```

AST · строки 460–497

```
462 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
464 Объявляет — FString ControlRigTraitName;
465 Объявляет — FString ControlRigTraitDisplayName;
466 Если (const FTrait* Trait = TraitRegistry.Find(FControlRigTrait::TraitUID))
468   Записывает в ControlRigTraitName значение Trait->GetTraitName()
469   Вызывает ControlRigTraitName.RemoveAt(0)
470   Объявляет — FString DisplayNameMetadata;
471   Вызывает Trait->GetTraitSharedDataStruct()->GetStringMetaDataHierarchical(FRigVMStruct::DisplayNameMetaName, &DisplayNameMetadata)
472   Записывает в ControlRigTraitDisplayName значение DisplayNameMetadata.IsEmpty() ? Trait->GetTraitName() : DisplayNameMetadata
473   Вызывает RigVMStringUtils::SanitizeName(ControlRigTraitDisplayName, false, false, URigVMSchema::GetMaxNameLength())
475 Иначе
477   Записывает в ControlRigTraitName значение FString(TEXT("ControlRigTrait"))
480 Объявляет — FString Tmp;
481 Перебор — for (const auto& Pin : ModelNode->GetPins())
483   Вызывает Pin->GetName(Tmp)
485   Если (Tmp.Contains(ControlRigTraitName))
487     Возвращает Tmp
490   Если (Tmp.Contains(ControlRigTraitDisplayName))
492     Возвращает Tmp
496 Возвращает FString()
```

<a id="sym-347647"></a>

## FUAFLayerProperties::AddEvent

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Internal/Traits/LayerDataProviderTraitData.h, строка 20 · prototype

```
void FUAFLayerProperties::AddEvent(const UE::UAF::Layering::FLayerStack_LayerEvent & Event)
```

[Разбор связанной реализации](symbols-0348.md#sym-347683)

<a id="sym-347648"></a>

## FUAFLayerProperties::ProcessEvents

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Internal/Traits/LayerDataProviderTraitData.h, строка 21 · prototype

```
void FUAFLayerProperties::ProcessEvents()
```

[Разбор связанной реализации](symbols-0348.md#sym-347684)

<a id="sym-347649"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Tasks/UAFCachePoseTask.cpp, строка 10 · prototype

```
DEFINE_STAT(STAT_AnimNext_Task_CachePose)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-347650"></a>

## FUAFCachePoseTask::Make

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Tasks/UAFCachePoseTask.cpp, строка 12 · function

```
FUAFCachePoseTask FUAFCachePoseTask::Make()
```

Возвращает результат FUAFCachePoseTask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FUAFCachePoseTask()
```

<a id="sym-347651"></a>

## FUAFCachePoseTask::Execute

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Tasks/UAFCachePoseTask.cpp, строка 17 · function

```
void FUAFCachePoseTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 17–27

```
19 Объявляет — using namespace UE::UAF;
21 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Task_CachePose)
23 Объявляет — TUniquePtr<FKeyframeState> PoseToCache;
24 Объявляет — const bool bCachedPose = VM.PopValue(KEYFRAME_STACK_NAME, PoseToCache);
```

<a id="sym-347652"></a>

## FUAFCachePoseTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Tasks/UAFCachePoseTask.h, строка 22 · prototype

```
FUAFCachePoseTask::DECLARE_ANIM_EVALUATION_TASK(FUAFCachePoseTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-347653"></a>

## FUAFCachePoseTask::Execute

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Tasks/UAFCachePoseTask.h, строка 27 · prototype

```
UE_API void FUAFCachePoseTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347651)

Комментарий исходника

```
Task Entry point
```

<a id="sym-347654"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/CachePoseTrait.cpp, строка 15 · function

```
FCachePoseTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FCachePoseTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 15–24

```
21 Вызывает Context.AppendTask(FUAFCachePoseTask::Make())
23 Вызывает IEvaluate::PostEvaluate(Context, Binding)
```

<a id="sym-347655"></a>

## UE::UAF::FCachePoseTrait::PostEvaluate

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/CachePoseTrait.h, строка 22 · prototype

```
void UE::UAF::FCachePoseTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-347656"></a>

## UE::UAF::FCachePoseTrait::IsHidden

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/CachePoseTrait.h, строка 25 · function

```
bool UE::UAF::FCachePoseTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-347657"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerAssetDataProviderTrait.cpp, строка 20 · function

```
FLayerAssetDataProviderTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FLayerAssetDataProviderTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 20–30

```
27 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
29 Записывает в CachedAssetHandle значение FGraphAssetHandle()
```

<a id="sym-347658"></a>

## UE::UAF::FLayerAssetDataProviderTrait::PreUpdate

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerAssetDataProviderTrait.cpp, строка 32 · function

```
void UE::UAF::FLayerAssetDataProviderTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 32–78

```
35 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
36 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
38 Объявляет — const FGraphAssetHandle& SharedDataAssetHandle = SharedData->GetGraphAssetHandle(Binding);
39 Если (SharedDataAssetHandle != InstanceData->CachedAssetHandle)
41   Объявляет — TTraitBinding<IBlendStack> BlendStackBinding;
42   Если (Binding.GetStackInterface<IBlendStack>(BlendStackBinding))
44     Если (SharedDataAssetHandle.IsValid())
46       Записывает в InstanceData->CachedAssetHandle значение SharedDataAssetHandle
48       Объявляет — TArray<const UObject*> ReferencedObjects;
49       Вызывает SharedDataAssetHandle.GetPtr()->GetObjectReferences(ReferencedObjects)
50       Если (ReferencedObjects.Num() > 0)
52         Объявляет — FAnimNextFactoryParams FactoryParams = FAnimGraphFactory::GetDefaultParamsForAsset(SharedDataAssetHandle);
53         Объявляет — const UUAFAnimGraph* AnimationGraph = IGraphFactory::GetOrBuildGraph(Context, Binding, SharedDataAssetHandle, FactoryParams);
54         Если (AnimationGraph)
56           Объявляет — IBlendStack::FGraphRequest NewGraphRequest;
57           Записывает в NewGraphRequest.BlendArgs значение FAlphaBlendArgs(0.0f)
58           Записывает в NewGraphRequest.FactoryObject значение ReferencedObjects[0]
59           Записывает в NewGraphRequest.AnimationGraph значение AnimationGraph
60           Записывает в NewGraphRequest.FactoryParams значение MoveTemp(FactoryParams)
60           Операция — ;
62           Вызывает BlendStackBinding.PushGraph(Context, MoveTemp(NewGraphRequest))
64         Иначе
66           Вызывает UAF_TRAIT_LOG(Error, TEXT("Failed to create graph!"))
71   Иначе
73     Вызывает UAF_TRAIT_LOG(Error, TEXT("Blend Stack Trait is required but not found in stack!"))
77 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
```

<a id="sym-347659"></a>

## UE::UAF::FLayerAssetDataProviderTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerAssetDataProviderTrait.cpp, строка 80 · function

```
void UE::UAF::FLayerAssetDataProviderTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 80–91

```
82 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
84 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
85 Если (InstanceData->CachedAssetHandle.IsValid())
87   Объявляет — FGraphAssetHandle& AssetData = const_cast<FGraphAssetHandle&>(InstanceData->CachedAssetHandle);
88   Объявляет — TWeakObjectPtr<const UScriptStruct> ScriptStruct = AssetData.GetScriptStruct();
89   Вызывает Collector.AddReferencedObjects(ScriptStruct, AssetData.GetMutableMemory())
```

<a id="sym-347660"></a>

## UE::UAF::FLayerAssetDataProviderTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerAssetDataProviderTrait.h, строка 20 · prototype

```
void UE::UAF::FLayerAssetDataProviderTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-347661"></a>

## UE::UAF::FLayerAssetDataProviderTrait::PreUpdate

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerAssetDataProviderTrait.h, строка 26 · prototype

```
void UE::UAF::FLayerAssetDataProviderTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347658)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-347662"></a>

## UE::UAF::FLayerAssetDataProviderTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerAssetDataProviderTrait.h, строка 29 · prototype

```
void UE::UAF::FLayerAssetDataProviderTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347659)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-347663"></a>

## UE::UAF::FLayerAssetDataProviderTrait::IsHidden

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerAssetDataProviderTrait.h, строка 32 · function

```
bool UE::UAF::FLayerAssetDataProviderTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-347664"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.cpp, строка 20 · function

```
FLayerDataProviderTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FLayerDataProviderTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 20–66

```
26 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
27 Записывает в LayerProperties значение SharedData->GetLayerProperties(Binding)
29 Записывает в bLayerEnabled значение LayerProperties.bLayerEnabled
30 Записывает в TargetLayerWeight значение LayerProperties.DesiredLayerWeight
31 Записывает в EffectiveLayerWeight значение LayerProperties.DesiredLayerWeight
32 Записывает в LayerBlendInTime значение LayerProperties.BlendInTime
33 Записывает в LayerBlendOutTime значение LayerProperties.BlendOutTime
35 Если (LayerProperties.BlendCurve)
37   Вызывает AlphaBlend.SetBlendOption(EAlphaBlendOption::Custom)
38   Вызывает AlphaBlend.SetCustomCurve(LayerProperties.BlendCurve)
40 Иначе
42   Вызывает AlphaBlend.SetBlendOption(LayerProperties.BlendOption)
45 Если (bLayerEnabled)
47   Вызывает AlphaBlend.SetBlendTime(LayerBlendInTime)
48   Вызывает AlphaBlend.SetValueRange(0.0f, TargetLayerWeight)
50 Иначе
52   Вызывает AlphaBlend.SetBlendTime(LayerBlendOutTime)
53   Вызывает AlphaBlend.SetValueRange(TargetLayerWeight, 0.0f)
56 Вызывает AlphaBlend.SetAlpha(1.0f)
58 Если (SharedData->bCreateCacheInput)
60   Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
61   Если (!InstanceData->CacheOnlyInput.IsValid())
63     Записывает в InstanceData->CacheOnlyInput значение Context.AllocateNodeInstance(Binding, SharedData->CacheOnlyInput)
```

<a id="sym-347665"></a>

## UE::UAF::FLayerDataProviderTrait::PostUpdate

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.cpp, строка 68 · function

```
void UE::UAF::FLayerDataProviderTrait::PostUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 68–97

```
70 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
74 Объявляет — FUAFLayerProperties& LayerData = InstanceData->LayerProperties;
75 Вызывает LayerData.ProcessEvents()
81 Вызывает UpdateTargetLayerWeight(InstanceData, LayerData)
84 Вызывает UpdateLayerBlendTimes(InstanceData, LayerData)
87 Вызывает HandleLayerActivation(InstanceData, LayerData)
91 Вызывает InstanceData->AlphaBlend.Update(TraitState.GetDeltaTime())
94 Записывает в InstanceData->EffectiveLayerWeight значение InstanceData->AlphaBlend.GetBlendedValue()
96 Вызывает IUpdate::PostUpdate(Context, Binding, TraitState)
```

<a id="sym-347666"></a>

## UE::UAF::FLayerDataProviderTrait::UpdateTargetLayerWeight

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.cpp, строка 99 · function

```
void UE::UAF::FLayerDataProviderTrait::UpdateTargetLayerWeight(FInstanceData * InstanceData,const FUAFLayerProperties & LayerData) const
```

AST · строки 99–128

```
101 Если (LayerData.DesiredLayerWeight != InstanceData->TargetLayerWeight)
103   Записывает в InstanceData->TargetLayerWeight значение LayerData.DesiredLayerWeight
106   Если (InstanceData->AlphaBlend.IsComplete())
109     Если (InstanceData->AlphaBlend.GetDesiredValue() > 0.0f)
111       Вызывает InstanceData->AlphaBlend.SetDesiredValue(InstanceData->TargetLayerWeight)
112       Вызывает InstanceData->AlphaBlend.SetAlpha(1.0f)
115   Иначе
118     Если (InstanceData->AlphaBlend.GetDesiredValue() > 0.0f)
120       Вызывает InstanceData->AlphaBlend.SetValueRange(0.0f, InstanceData->TargetLayerWeight)
122     Иначе
124       Вызывает InstanceData->AlphaBlend.SetValueRange(InstanceData->TargetLayerWeight, 0.0f)
```

<a id="sym-347667"></a>

## UE::UAF::FLayerDataProviderTrait::UpdateLayerBlendTimes

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.cpp, строка 130 · function

```
void UE::UAF::FLayerDataProviderTrait::UpdateLayerBlendTimes(FInstanceData * InstanceData,const FUAFLayerProperties & LayerData) const
```

AST · строки 130–153

```
133 Если (LayerData.BlendInTime != InstanceData->LayerBlendInTime)
135   Записывает в InstanceData->LayerBlendInTime значение LayerData.BlendInTime
138   Если (!InstanceData->AlphaBlend.IsComplete() && InstanceData->AlphaBlend.GetDesiredValue() > 0.0f)
140     Вызывает InstanceData->AlphaBlend.SetBlendTime(InstanceData->LayerBlendInTime)
145 Если (LayerData.BlendOutTime != InstanceData->LayerBlendOutTime)
147   Записывает в InstanceData->LayerBlendOutTime значение LayerData.BlendOutTime
148   Если (!InstanceData->AlphaBlend.IsComplete() && InstanceData->AlphaBlend.GetDesiredValue() <= 0.0f)
150     Вызывает InstanceData->AlphaBlend.SetBlendTime(InstanceData->LayerBlendOutTime)
```

<a id="sym-347668"></a>

## UE::UAF::FLayerDataProviderTrait::HandleLayerActivation

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.cpp, строка 155 · function

```
void UE::UAF::FLayerDataProviderTrait::HandleLayerActivation(FInstanceData * InstanceData,const FUAFLayerProperties & LayerData) const
```

AST · строки 155–166

```
157 Если (LayerData.bLayerEnabled != InstanceData->bLayerEnabled)
159   Записывает в InstanceData->bLayerEnabled значение LayerData.bLayerEnabled
162   Объявляет — const bool bBlendingIn = InstanceData->bLayerEnabled;
163   Вызывает InstanceData->AlphaBlend.SetBlendTime(bBlendingIn ? InstanceData->LayerBlendInTime : InstanceData->LayerBlendOutTime)
164   Вызывает InstanceData->AlphaBlend.SetValueRange(InstanceData->EffectiveLayerWeight, bBlendingIn ? LayerData.DesiredLayerWeight : 0.0f)
```

<a id="sym-347669"></a>

## UE::UAF::FLayerDataProviderTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.cpp, строка 168 · function

```
float UE::UAF::FLayerDataProviderTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

AST · строки 168–183

```
170 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
171 Если (ChildIndex == 0)
173   Возвращает 1.0f - InstanceData->EffectiveLayerWeight
176 Если (ChildIndex == 1)
178   Возвращает InstanceData->EffectiveLayerWeight
181 Вызывает UAF_TRAIT_LOG(Warning, TEXT("Requested blend weight for invalid child index %d."), ChildIndex)
182 Возвращает -1.0f
```

<a id="sym-347670"></a>

## UE::UAF::FLayerDataProviderTrait::OnLayerEvent

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.cpp, строка 185 · function

```
ETraitStackPropagation UE::UAF::FLayerDataProviderTrait::OnLayerEvent(const FExecutionContext & Context,FTraitBinding & Binding,Layering::FLayerStack_LayerEvent & Event) const
```

AST · строки 185–200

```
187 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
188 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
190 Объявляет — const FName LayerName = SharedData->LayerName;
191 Объявляет — const int32 LayerIndex = SharedData->LayerIndex;
192 Объявляет — const FSoftObjectPath& LayerStackPath = SharedData->LayerStackPath;
193 Если ( (LayerName == Event.LayerName || LayerIndex == Event.LayerIndex) && LayerStackPath == Event.LayerStackAssetPath)
195   Вызывает InstanceData->LayerProperties.AddEvent(Event)
196   Операция — Event.bAutoConsumeEvent ? Event.MarkConsumed() : Event.MarkHandled()
199 Возвращает ETraitStackPropagation::Continue
```

<a id="sym-347671"></a>

## UE::UAF::FLayerDataProviderTrait::GetNumChildren

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.cpp, строка 202 · function

```
uint32 UE::UAF::FLayerDataProviderTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 202–206

```
204 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
205 Возвращает InstanceData->CacheOnlyInput.IsValid() ? 1 : 0
```

<a id="sym-347672"></a>

## UE::UAF::FLayerDataProviderTrait::GetChildren

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.cpp, строка 208 · function

```
void UE::UAF::FLayerDataProviderTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 208–216

```
211 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
212 Если (InstanceData->CacheOnlyInput.IsValid())
214   Вызывает Children.Add(InstanceData->CacheOnlyInput)
```

<a id="sym-347673"></a>

## UE::UAF::FLayerDataProviderTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 46 · prototype

```
void UE::UAF::FLayerDataProviderTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Реализация для этой записи пока не установлена.

<a id="sym-347674"></a>

## UE::UAF::FLayerDataProviderTrait::PostUpdate

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 52 · prototype

```
void UE::UAF::FLayerDataProviderTrait::PostUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347665)

Комментарий исходника

```
IUpdate imp
```

<a id="sym-347675"></a>

## UE::UAF::FLayerDataProviderTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 55 · prototype

```
float UE::UAF::FLayerDataProviderTrait::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347669)

Комментарий исходника

```
IContinuousBlend impl - this allows us to override the weight for any lower blend trait
```

<a id="sym-347676"></a>

## UE::UAF::FLayerDataProviderTrait::OnLayerEvent

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 58 · prototype

```
ETraitStackPropagation UE::UAF::FLayerDataProviderTrait::OnLayerEvent(const FExecutionContext & Context,FTraitBinding & Binding,Layering::FLayerStack_LayerEvent & Event) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347670)

Комментарий исходника

```
Event Handling
```

<a id="sym-347677"></a>

## UE::UAF::FLayerDataProviderTrait::GetNumChildren

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 61 · prototype

```
uint32 UE::UAF::FLayerDataProviderTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347671)

Комментарий исходника

```
IHierarchy Impl
```

<a id="sym-347678"></a>

## UE::UAF::FLayerDataProviderTrait::GetChildren

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 62 · prototype

```
void UE::UAF::FLayerDataProviderTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347672)

<a id="sym-347679"></a>

## UE::UAF::FLayerDataProviderTrait::IsHidden

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 65 · function

```
bool UE::UAF::FLayerDataProviderTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-347680"></a>

## UE::UAF::FLayerDataProviderTrait::UpdateTargetLayerWeight

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 69 · prototype

```
void UE::UAF::FLayerDataProviderTrait::UpdateTargetLayerWeight(FInstanceData * InstanceData,const FUAFLayerProperties & LayerData) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347666)

<a id="sym-347681"></a>

## UE::UAF::FLayerDataProviderTrait::UpdateLayerBlendTimes

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 70 · prototype

```
void UE::UAF::FLayerDataProviderTrait::UpdateLayerBlendTimes(FInstanceData * InstanceData,const FUAFLayerProperties & LayerData) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347667)

<a id="sym-347682"></a>

## UE::UAF::FLayerDataProviderTrait::HandleLayerActivation

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTrait.h, строка 71 · prototype

```
void UE::UAF::FLayerDataProviderTrait::HandleLayerActivation(FInstanceData * InstanceData,const FUAFLayerProperties & LayerData) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347668)

<a id="sym-347683"></a>

## FUAFLayerProperties::AddEvent

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTraitData.cpp, строка 5 · function

```
void FUAFLayerProperties::AddEvent(const UE::UAF::Layering::FLayerStack_LayerEvent & Event)
```

Передаёт управление EventsToProcess.Add с аргументами Event. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает EventsToProcess.Add(Event)
```

<a id="sym-347684"></a>

## FUAFLayerProperties::ProcessEvents

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/LayerDataProviderTraitData.cpp, строка 10 · function

```
void FUAFLayerProperties::ProcessEvents()
```

AST · строки 10–45

```
12 Объявляет — using namespace UE::UAF::Layering;
14 Перебор — for (const FLayerStack_LayerEvent& Event : EventsToProcess)
16   Выбор ветви — switch (Event.Action)
18     Ветка ELayerEventAction::EnableLayer
19       Записывает в bLayerEnabled значение true
20       Выходит из ближайшего цикла или switch — break;
21     Ветка ELayerEventAction::DisableLayer
22       Записывает в bLayerEnabled значение false
23       Выходит из ближайшего цикла или switch — break;
24     Ветка ELayerEventAction::SetFloatValue
25       Если (Event.PropertyToSet.IsEqual(FLayerStack_LayerEvent::LayerWeightProperty))
27         Записывает в DesiredLayerWeight значение Event.FloatValue
29       Иначе
29         Если (Event.PropertyToSet.IsEqual(FLayerStack_LayerEvent::BlendInTimeProperty))
31           Записывает в BlendInTime значение Event.FloatValue
33         Иначе
33           Если (Event.PropertyToSet.IsEqual(FLayerStack_LayerEvent::BlendOutTimeProperty))
35             Записывает в BlendOutTime значение Event.FloatValue
37       Выходит из ближайшего цикла или switch — break;
38     Ветка ELayerEventAction::None
39     Ветка default
40       Выходит из ближайшего цикла или switch — break;
44 Вызывает EventsToProcess.Empty()
```

<a id="sym-347685"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/MontageLayerDataTrait.cpp, строка 16 · function

```
FMontageLayerDataTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FMontageLayerDataTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 16–74

```
23 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
25 Объявляет — const bool bAutoEnableLayer = SharedData->bAutoEnableLayer;
26 Объявляет — const bool bAutoSetBlendTimes = SharedData->bAutoSetBlendTimes;
27 Если (bAutoEnableLayer || bAutoSetBlendTimes)
29   Если (FAnimNextModuleInstance* ModuleInstance = Context.GetRootGraphInstance().GetModuleInstance())
31     Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
32     Объявляет — FUAFMontageComponent& MontageComponent = ModuleInstance->GetOrAddComponent<FUAFMontageComponent>();
33     Объявляет — const bool bSlotActive = MontageComponent.IsSlotActive(SharedData->SlotName);
36     Если (bAutoEnableLayer && (bSlotActive != InstanceData->bLastEnableState || TraitState.IsNewlyRelevant()))
38       Записывает в InstanceData->bLastEnableState значение bSlotActive
40       Объявляет — TSharedPtr<Layering::FLayerStack_LayerEvent> Event = MakeTraitEvent<Layering::FLayerStack_LayerEvent>(SharedData->LayerName, SharedData->LayerStackPath);
41       Записывает в Event->Action значение bSlotActive ? Layering::ELayerEventAction::EnableLayer : Layering::ELayerEventAction::DisableLayer
42       Вызывает Context.RaiseOutputTraitEvent(Event)
45     Если (bAutoSetBlendTimes && bSlotActive)
47       Объявляет — const TObjectPtr<const UAnimMontage> PlayingMontage = MontageComponent.GetActiveMontageForSlot(SharedData->SlotName);
48       Если (PlayingMontage && InstanceData->LastActiveMontage != PlayingMontage)
50         Записывает в InstanceData->LastActiveMontage значение PlayingMontage
52         Объявляет — TSharedPtr<Layering::FLayerStack_LayerEvent> SetBlendInTimeEvent = MakeTraitEvent<Layering::FLayerStack_LayerEvent>(SharedData->LayerName, SharedData->LayerStackPath);
53         Записывает в SetBlendInTimeEvent->Action значение Layering::ELayerEventAction::SetFloatValue
54         Записывает в SetBlendInTimeEvent->PropertyToSet значение Layering::FLayerStack_LayerEvent::BlendInTimeProperty
55         Записывает в SetBlendInTimeEvent->FloatValue значение PlayingMontage->BlendIn.GetBlendTime()
56         Вызывает Context.RaiseOutputTraitEvent(SetBlendInTimeEvent)
58         Объявляет — TSharedPtr<Layering::FLayerStack_LayerEvent> SetBlendOutTimeEvent = MakeTraitEvent<Layering::FLayerStack_LayerEvent>(SharedData->LayerName, SharedData->LayerStackPath);
59         Записывает в SetBlendOutTimeEvent->Action значение Layering::ELayerEventAction::SetFloatValue
60         Записывает в SetBlendOutTimeEvent->PropertyToSet значение Layering::FLayerStack_LayerEvent::BlendOutTimeProperty
61         Записывает в SetBlendOutTimeEvent->FloatValue значение PlayingMontage->BlendOut.GetBlendTime()
62         Вызывает Context.RaiseOutputTraitEvent(SetBlendOutTimeEvent)
66     Если (!bSlotActive && InstanceData->LastActiveMontage.IsValid())
68       Записывает в InstanceData->LastActiveMontage значение nullptr
73 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
```

<a id="sym-347686"></a>

## UE::UAF::FMontageLayerDataTrait::PreUpdate

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/MontageLayerDataTrait.h, строка 24 · prototype

```
void UE::UAF::FMontageLayerDataTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

Комментарий исходника

```
IUpdate impl
```

<a id="sym-347687"></a>

## UE::UAF::FMontageLayerDataTrait::IsHidden

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/Traits/MontageLayerDataTrait.h, строка 27 · function

```
bool UE::UAF::FMontageLayerDataTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-347688"></a>

## FUAFLayeringModule::StartupModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringModule.cpp, строка 11 · function

```
void FUAFLayeringModule::StartupModule()
```

AST · строки 11–20

```
13 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FUAFLayerProperties::StaticStruct(), FAnimNextFactoryParams::StaticStruct(), };
19 Вызывает FRigVMRegistry::Get().RegisterStructTypes(AllowedStructTypes)
```

<a id="sym-347689"></a>

## FUAFLayeringModule::ShutdownModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringModule.cpp, строка 22 · function

```
void FUAFLayeringModule::ShutdownModule()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-347690"></a>

## FUAFLayeringModule::StartupModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringModule.h, строка 11 · prototype

```
void FUAFLayeringModule::StartupModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347688)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-347691"></a>

## FUAFLayeringModule::ShutdownModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringModule.h, строка 12 · prototype

```
void FUAFLayeringModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347689)

<a id="sym-347692"></a>

## UUAFLayeringUtils::DisableLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringUtils.cpp, строка 9 · function

```
void UUAFLayeringUtils::DisableLayer(UUAFComponent * UAFComponent,FName LayerName,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath)
```

AST · строки 9–19

```
11 Если (!UAFComponent || LayerName == NAME_None || LayerStackPath.IsNull())
13   Завершает вызов без значения
16 Объявляет — TSharedPtr<UE::UAF::Layering::FLayerStack_LayerEvent> Event = MakeTraitEvent<UE::UAF::Layering::FLayerStack_LayerEvent>(LayerName, LayerStackPath.ToSoftObjectPath());
17 Записывает в Event->Action значение UE::UAF::Layering::ELayerEventAction::DisableLayer
18 Вызывает UAFComponent->QueueInputTraitEvent(Event)
```

<a id="sym-347693"></a>

## UUAFLayeringUtils::EnableLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringUtils.cpp, строка 21 · function

```
void UUAFLayeringUtils::EnableLayer(UUAFComponent * UAFComponent,FName LayerName,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath)
```

AST · строки 21–31

```
23 Если (!UAFComponent || LayerName == NAME_None || LayerStackPath.IsNull())
25   Завершает вызов без значения
28 Объявляет — TSharedPtr<UE::UAF::Layering::FLayerStack_LayerEvent> Event = MakeTraitEvent<UE::UAF::Layering::FLayerStack_LayerEvent>(LayerName, LayerStackPath.ToSoftObjectPath());
29 Записывает в Event->Action значение UE::UAF::Layering::ELayerEventAction::EnableLayer
30 Вызывает UAFComponent->QueueInputTraitEvent(Event)
```

<a id="sym-347694"></a>

## UUAFLayeringUtils::SetLayerWeight

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringUtils.cpp, строка 33 · function

```
void UUAFLayeringUtils::SetLayerWeight(UUAFComponent * UAFComponent,FName LayerName,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath,const float Weight)
```

AST · строки 33–45

```
35 Если (!UAFComponent || LayerName == NAME_None || LayerStackPath.IsNull())
37   Завершает вызов без значения
40 Объявляет — TSharedPtr<UE::UAF::Layering::FLayerStack_LayerEvent> Event = MakeTraitEvent<UE::UAF::Layering::FLayerStack_LayerEvent>(LayerName, LayerStackPath.ToSoftObjectPath());
41 Записывает в Event->Action значение UE::UAF::Layering::ELayerEventAction::SetFloatValue
42 Записывает в Event->PropertyToSet значение UE::UAF::Layering::FLayerStack_LayerEvent::LayerWeightProperty
43 Записывает в Event->FloatValue значение Weight
44 Вызывает UAFComponent->QueueInputTraitEvent(Event)
```

<a id="sym-347695"></a>

## UUAFLayeringUtils::DisableLayerByIndex

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringUtils.cpp, строка 47 · function

```
void UUAFLayeringUtils::DisableLayerByIndex(UUAFComponent * UAFComponent,int32 LayerIndex,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath)
```

AST · строки 47–57

```
49 Если (!UAFComponent || LayerIndex == INDEX_NONE || LayerStackPath.IsNull())
51   Завершает вызов без значения
54 Объявляет — TSharedPtr<UE::UAF::Layering::FLayerStack_LayerEvent> Event = MakeTraitEvent<UE::UAF::Layering::FLayerStack_LayerEvent>(LayerIndex, LayerStackPath.ToSoftObjectPath());
55 Записывает в Event->Action значение UE::UAF::Layering::ELayerEventAction::DisableLayer
56 Вызывает UAFComponent->QueueInputTraitEvent(Event)
```

<a id="sym-347696"></a>

## UUAFLayeringUtils::EnableLayerByIndex

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringUtils.cpp, строка 59 · function

```
void UUAFLayeringUtils::EnableLayerByIndex(UUAFComponent * UAFComponent,int32 LayerIndex,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath)
```

AST · строки 59–69

```
61 Если (!UAFComponent || LayerIndex == INDEX_NONE || LayerStackPath.IsNull())
63   Завершает вызов без значения
66 Объявляет — TSharedPtr<UE::UAF::Layering::FLayerStack_LayerEvent> Event = MakeTraitEvent<UE::UAF::Layering::FLayerStack_LayerEvent>(LayerIndex, LayerStackPath.ToSoftObjectPath());
67 Записывает в Event->Action значение UE::UAF::Layering::ELayerEventAction::EnableLayer
68 Вызывает UAFComponent->QueueInputTraitEvent(Event)
```

<a id="sym-347697"></a>

## UUAFLayeringUtils::SetLayerWeightByIndex

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Private/UAFLayeringUtils.cpp, строка 71 · function

```
void UUAFLayeringUtils::SetLayerWeightByIndex(UUAFComponent * UAFComponent,int32 LayerIndex,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath,const float Weight)
```

AST · строки 71–83

```
73 Если (!UAFComponent || LayerIndex == INDEX_NONE || LayerStackPath.IsNull())
75   Завершает вызов без значения
78 Объявляет — TSharedPtr<UE::UAF::Layering::FLayerStack_LayerEvent> Event = MakeTraitEvent<UE::UAF::Layering::FLayerStack_LayerEvent>(LayerIndex, LayerStackPath.ToSoftObjectPath());
79 Записывает в Event->Action значение UE::UAF::Layering::ELayerEventAction::SetFloatValue
80 Записывает в Event->PropertyToSet значение UE::UAF::Layering::FLayerStack_LayerEvent::LayerWeightProperty
81 Записывает в Event->FloatValue значение Weight
82 Вызывает UAFComponent->QueueInputTraitEvent(Event)
```

<a id="sym-347698"></a>

## UE::UAF::Layering::FLayerStack_LayerEvent::DECLARE_ANIM_TRAIT_EVENT

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Public/UAFLayeringTypes.h, строка 20 · function

```
UE::UAF::Layering::FLayerStack_LayerEvent::DECLARE_ANIM_TRAIT_EVENT(FLayerStack_LayerEvent,FAnimNextTraitEvent)
```

Границы Ctags · строки 20–25

```
25 Пустое тело функции.
```

<a id="sym-347699"></a>

## UE::UAF::Layering::FLayerStack_LayerEvent::FLayerStack_LayerEvent

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Public/UAFLayeringTypes.h, строка 27 · function

```
UE::UAF::Layering::FLayerStack_LayerEvent::FLayerStack_LayerEvent(int32 InLayerIndex,const FSoftObjectPath & InObjectPath)
```

AST · строки 27–30

```
28 Инициализирует — : LayerIndex(InLayerIndex) , LayerStackAssetPath(InObjectPath)
30 Пустое тело функции.
```

<a id="sym-347700"></a>

## UUAFLayeringUtils::EnableLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Public/UAFLayeringUtils.h, строка 21 · prototype

```
UE_API void UUAFLayeringUtils::EnableLayer(UUAFComponent * UAFComponent,FName LayerName,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath)
```

[Разбор связанной реализации](symbols-0348.md#sym-347693)

Комментарий исходника

```
Enables the specified layer by name in the specified Layer Stack
```

<a id="sym-347701"></a>

## UUAFLayeringUtils::DisableLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Public/UAFLayeringUtils.h, строка 25 · prototype

```
UE_API void UUAFLayeringUtils::DisableLayer(UUAFComponent * UAFComponent,FName LayerName,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath)
```

[Разбор связанной реализации](symbols-0348.md#sym-347692)

Комментарий исходника

```
Disables the specified layer by name in the specified Layer Stack
```

<a id="sym-347702"></a>

## UUAFLayeringUtils::SetLayerWeight

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Public/UAFLayeringUtils.h, строка 29 · prototype

```
UE_API void UUAFLayeringUtils::SetLayerWeight(UUAFComponent * UAFComponent,FName LayerName,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath,const float Weight)
```

[Разбор связанной реализации](symbols-0348.md#sym-347694)

Комментарий исходника

```
Sets the weight of the specified layer by name in the specified Layer Stack
```

<a id="sym-347703"></a>

## UUAFLayeringUtils::EnableLayerByIndex

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Public/UAFLayeringUtils.h, строка 33 · prototype

```
UE_API void UUAFLayeringUtils::EnableLayerByIndex(UUAFComponent * UAFComponent,int32 LayerIndex,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath)
```

[Разбор связанной реализации](symbols-0348.md#sym-347696)

Комментарий исходника

```
Enables the specified layer by index in the specified Layer Stack
```

<a id="sym-347704"></a>

## UUAFLayeringUtils::DisableLayerByIndex

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Public/UAFLayeringUtils.h, строка 37 · prototype

```
UE_API void UUAFLayeringUtils::DisableLayerByIndex(UUAFComponent * UAFComponent,int32 LayerIndex,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath)
```

[Разбор связанной реализации](symbols-0348.md#sym-347695)

Комментарий исходника

```
Disables the specified layer by index in the specified Layer Stack
```

<a id="sym-347705"></a>

## UUAFLayeringUtils::SetLayerWeightByIndex

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayering/Public/UAFLayeringUtils.h, строка 41 · prototype

```
UE_API void UUAFLayeringUtils::SetLayerWeightByIndex(UUAFComponent * UAFComponent,int32 LayerIndex,const TSoftObjectPtr<UUAFLayerStack> LayerStackPath,const float Weight)
```

[Разбор связанной реализации](symbols-0348.md#sym-347697)

Комментарий исходника

```
Sets the weight of the specified layer by index in the specified Layer Stack
```

<a id="sym-347706"></a>

## UUAFLayerStackFactory::UUAFLayerStackFactory

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Internal/UAFLayerStackFactory.h, строка 14 · prototype

```
UUAFLayerStackFactory::UUAFLayerStackFactory()
```

[Разбор связанной реализации](symbols-0348.md#sym-347720)

<a id="sym-347707"></a>

## UUAFLayerStackFactory::ConfigureProperties

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Internal/UAFLayerStackFactory.h, строка 16 · prototype

```
bool UUAFLayerStackFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0348.md#sym-347721)

<a id="sym-347708"></a>

## UUAFLayerStackFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Internal/UAFLayerStackFactory.h, строка 17 · prototype

```
UObject * UUAFLayerStackFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0348.md#sym-347722)

<a id="sym-347709"></a>

## UUAFLayerStackFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Internal/UAFLayerStackFactory.h, строка 18 · prototype

```
UObject * UUAFLayerStackFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0348.md#sym-347723)

<a id="sym-347710"></a>

## UAssetDefinition_UAFLayerStack::GetAssetDisplayName

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.cpp, строка 11 · function

```
FText UAssetDefinition_UAFLayerStack::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UAFLayerStack", "UAF Layer Stack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("UAFLayerStack", "UAF Layer Stack")
```

<a id="sym-347711"></a>

## UAssetDefinition_UAFLayerStack::GetAssetColor

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.cpp, строка 16 · function

```
FLinearColor UAssetDefinition_UAFLayerStack::GetAssetColor() const
```

AST · строки 16–19

```
18 Возвращает FLinearColor(FColor(148, 49, 145))
```

<a id="sym-347712"></a>

## UAssetDefinition_UAFLayerStack::GetAssetClass

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_UAFLayerStack::GetAssetClass() const
```

Возвращает результат UUAFLayerStack::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UUAFLayerStack::StaticClass()
```

<a id="sym-347713"></a>

## UAssetDefinition_UAFLayerStack::GetAssetCategories

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.cpp, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UAFLayerStack::GetAssetCategories() const
```

AST · строки 26–30

```
28 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")) };
29 Возвращает Categories
```

<a id="sym-347714"></a>

## UAssetDefinition_UAFLayerStack::OpenAssets

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.cpp, строка 32 · function

```
EAssetCommandResult UAssetDefinition_UAFLayerStack::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 32–44

```
34 Объявляет — using namespace UE::UAF::Editor;
35 Объявляет — using namespace UE::Workspace;
37 Перебор — for (UUAFLayerStack* Asset : OpenArgs.LoadObjects<UUAFLayerStack>())
39   Объявляет — IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<IWorkspaceEditorModule>("WorkspaceEditor");
40   Вызывает WorkspaceEditorModule.OpenWorkspaceForObject(Asset, EOpenWorkspaceMethod::Default, UAnimNextWorkspaceFactory::StaticClass())
43 Возвращает EAssetCommandResult::Handled
```

<a id="sym-347715"></a>

## UAssetDefinition_UAFLayerStack::GetAssetDisplayName

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.h, строка 15 · prototype

```
FText UAssetDefinition_UAFLayerStack::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347710)

Комментарий исходника

```
Begin UAssetDefinition Interface
```

<a id="sym-347716"></a>

## UAssetDefinition_UAFLayerStack::GetAssetColor

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_UAFLayerStack::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347711)

<a id="sym-347717"></a>

## UAssetDefinition_UAFLayerStack::GetAssetClass

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_UAFLayerStack::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347712)

<a id="sym-347718"></a>

## UAssetDefinition_UAFLayerStack::GetAssetCategories

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_UAFLayerStack::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347713)

<a id="sym-347719"></a>

## UAssetDefinition_UAFLayerStack::OpenAssets

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_UAFLayerStack::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347714)

<a id="sym-347720"></a>

## UUAFLayerStackFactory::UUAFLayerStackFactory

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackFactory.cpp, строка 8 · function

```
UUAFLayerStackFactory::UUAFLayerStackFactory()
```

AST · строки 8–13

```
10 Записывает в bCreateNew значение true
11 Записывает в bEditAfterNew значение true
12 Записывает в SupportedClass значение UUAFLayerStack::StaticClass()
```

<a id="sym-347721"></a>

## UUAFLayerStackFactory::ConfigureProperties

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackFactory.cpp, строка 15 · function

```
bool UUAFLayerStackFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-347722"></a>

## UUAFLayerStackFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackFactory.cpp, строка 20 · function

```
UObject * UUAFLayerStackFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 20–44

```
22 Объявляет — EObjectFlags FlagsToUse = Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted;
23 Если (InParent == GetTransientPackage())
25   Обновляет FlagsToUse операцией &= с ~RF_Standalone
29 Объявляет — UUAFLayerStack* LayerStack = NewObject<UUAFLayerStack>(InParent, Class, Name, FlagsToUse);
32 Объявляет — const FName EditorDataName = FName(Name.ToString() + "_Layering_EditorData");
33 Объявляет — UUAFLayerStack_EditorData* EditorData = NewObject<UUAFLayerStack_EditorData>(LayerStack, EditorDataName, RF_Transactional);
36 Записывает в LayerStack->EditorData значение EditorData
38 Вызывает EditorData->Initialize(/*bRecompileVM*/false)
40 Вызывает UE::UAF::UncookedOnly::Compilation::RequestAssetCompilation(LayerStack)
41 Вызывает ensure(!EditorData->bErrorsDuringCompilation)
43 Возвращает LayerStack
```

<a id="sym-347723"></a>

## UUAFLayerStackFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayerStackFactory.cpp, строка 46 · function

```
UObject * UUAFLayerStackFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-347724"></a>

## UUAFLayeringEditorMode::UUAFLayeringEditorMode

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorMode.cpp, строка 9 · function

```
UUAFLayeringEditorMode::UUAFLayeringEditorMode()
```

AST · строки 9–15

```
11 Записывает в Info значение FEditorModeInfo(UUAFLayeringEditorMode::EM_UAFLayeringMode, LOCTEXT("UAFLayeringEditorModeName", "UAFLayeringEditorMode"), FSlateIcon(), false)
```

<a id="sym-347725"></a>

## UUAFLayeringEditorMode::UUAFLayeringEditorMode

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorMode.h, строка 16 · prototype

```
UUAFLayeringEditorMode::UUAFLayeringEditorMode()
```

[Разбор связанной реализации](symbols-0348.md#sym-347724)

<a id="sym-347726"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::StartupModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.cpp, строка 25 · function

```
void UE::UAF::LayeringEditor::FUAFLayeringEditorModule::StartupModule()
```

AST · строки 25–52

```
27 Вызывает FUAFLayeringStyle::Get()
29 Объявляет — UE::UAF::Editor::IAnimNextEditorModule& UAFEditorModule = FModuleManager::Get().LoadModuleChecked<UE::UAF::Editor::IAnimNextEditorModule>("UAFEditor");
30 Вызывает UAFEditorModule.AddWorkspaceSupportedAssetClass(UUAFLayerStack::StaticClass()->GetClassPathName())
33 Объявляет — UE::Workspace::FObjectDocumentArgs LayerStackDocumentArgs;
34 Вызывает LayerStackDocumentArgs.OnMakeDocumentWidget.BindRaw(this, &FUAFLayeringEditorModule::MakeDocumentWidget)
35 Вызывает LayerStackDocumentArgs.OnGetDocumentBreadcrumbTrail.BindRaw(this, &FUAFLayeringEditorModule::GetBreadcrumbTrail)
36 Записывает в LayerStackDocumentArgs.SpawnLocation значение UE::Workspace::WorkspaceTabs::TopMiddleDocumentArea
37 Записывает в LayerStackDocumentArgs.DocumentEditorMode значение UUAFLayeringEditorMode::EM_UAFLayeringMode
38 Записывает в LayerStackDocumentArgs.OnGetTabIcon значение UE::Workspace::FOnGetTabIcon::CreateLambda([](const UE::Workspace::FWorkspaceEditorContext& InContext) { return FUAFLayeringStyle::Get().GetBrush(TEXT("ClassIcon.UAFLayerStack")); })
43 Объявляет — UE::Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<UE::Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
44 Вызывает WorkspaceEditorModule.RegisterObjectDocumentType(UUAFLayerStack::StaticClass()->GetClassPathName(), LayerStackDocumentArgs)
45 Вызывает WorkspaceEditorModule.RegisterWorkspaceItemDetails(UE::Workspace::FOutlinerItemDetailsId(FUAFLayerStackWorkspaceOutlinerData::StaticStruct()->GetFName()), MakeShared<UE::UAF::LayeringEditor::ULayerStackItemDetails>())
46 Вызывает WorkspaceEditorModule.RegisterWorkspaceItemDetails(UE::Workspace::FOutlinerItemDetailsId(FUAFLayerStackLayerOutlinerData::StaticStruct()->GetFName()), MakeShared<UE::UAF::LayeringEditor::ULayerStackLayerItemDetails>())
48 Вызывает WorkspaceEditorModule.RegisterViewportControllerFactory(UUAFLayerStack::StaticClass(), []() { return MakeUnique<FLayerStackViewportController>(); })
```

<a id="sym-347727"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::StartupModule::__anon94e955100102

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.cpp, строка 39 · function

```
UE::UAF::LayeringEditor::FUAFLayeringEditorModule::StartupModule::__anon94e955100102(const UE::Workspace::FWorkspaceEditorContext& InContext)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — []
40 Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("ClassIcon.UAFLayerStack"))
```

<a id="sym-347728"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::StartupModule::__anon94e955100202

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.cpp, строка 49 · function

```
UE::UAF::LayeringEditor::FUAFLayeringEditorModule::StartupModule::__anon94e955100202()
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает MakeUnique<FLayerStackViewportController>()
```

<a id="sym-347729"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::ShutdownModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.cpp, строка 54 · function

```
void UE::UAF::LayeringEditor::FUAFLayeringEditorModule::ShutdownModule()
```

AST · строки 54–73

```
56 Если (UObjectInitialized())
59   Если (UE::Workspace::IWorkspaceEditorModule* WorkspaceEditorModule = FModuleManager::Get().GetModulePtr<UE::Workspace::IWorkspaceEditorModule>("WorkspaceEditor"))
61     Вызывает WorkspaceEditorModule->UnregisterObjectDocumentType(UUAFLayerStack::StaticClass()->GetClassPathName())
62     Вызывает WorkspaceEditorModule->UnregisterWorkspaceItemDetails(UE::Workspace::FOutlinerItemDetailsId(FUAFLayerStackWorkspaceOutlinerData::StaticStruct()->GetFName()))
63     Вызывает WorkspaceEditorModule->UnregisterWorkspaceItemDetails(UE::Workspace::FOutlinerItemDetailsId(FUAFLayerStackLayerOutlinerData::StaticStruct()->GetFName()))
64     Вызывает WorkspaceEditorModule->UnregisterViewportControllerFactory(UUAFLayerStack::StaticClass())
68   Если (UE::UAF::Editor::IAnimNextEditorModule* UAFEditorModule = FModuleManager::Get().GetModulePtr<UE::UAF::Editor::IAnimNextEditorModule>("UAFEditor"))
70     Вызывает UAFEditorModule->RemoveWorkspaceSupportedAssetClass(UUAFLayerStack::StaticClass()->GetClassPathName())
```

<a id="sym-347730"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::MakeDocumentWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.cpp, строка 75 · function

```
TSharedRef<SWidget> UE::UAF::LayeringEditor::FUAFLayeringEditorModule::MakeDocumentWidget(const UE::Workspace::FWorkspaceEditorContext & InContext)
```

AST · строки 75–85

```
77 Если (UUAFLayerStack* LayerStack = InContext.Document.GetTypedObject<UUAFLayerStack>())
79   Возвращает SNew(UE::UAF::Layering::SLayerStack) .LayerStack(LayerStack) .WorkspaceEditor(InContext.WorkspaceEditor)
84 Возвращает SNullWidget::NullWidget
```

<a id="sym-347731"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.cpp, строка 87 · function

```
void UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail(const UE::Workspace::FWorkspaceEditorContext & InContext,TArray<TSharedPtr<UE::Workspace::FWorkspaceBreadcrumb>> & OutBreadcrumbs)
```

AST · строки 87–121

```
89 Объявляет — UUAFLayerStack* LayerStack = InContext.Document.GetTypedObject<UUAFLayerStack>();
90 Если (!LayerStack)
92   Вызывает UE_LOGF(LogAnimation, Error, "Tried to get breadcrumb trail for LayerStack asset but object was not a LayerStack")
93   Завершает вызов без значения
97 Объявляет — const TSharedPtr<UE::Workspace::FWorkspaceBreadcrumb>& BreadCrumb = OutBreadcrumbs.Add_GetRef(MakeShared<UE::Workspace::FWorkspaceBreadcrumb>());
100 Записывает в BreadCrumb->OnGetLabel значение UE::Workspace::FWorkspaceBreadcrumb::FOnGetBreadcrumbLabel::CreateLambda([LayerStackName = LayerStack->GetFName()] { return FText::FromName(LayerStackName); })
106 Объявляет — TWeakObjectPtr<UUAFLayerStack> WeakLayerStack = LayerStack;
107 Записывает в BreadCrumb->CanSave значение UE::Workspace::FWorkspaceBreadcrumb::FCanSaveBreadcrumb::CreateLambda([WeakLayerStack] { return WeakLayerStack.IsValid() && WeakLayerStack->GetPackage()->IsDirty(); })
113 Объявляет — TWeakPtr<UE::Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor;
114 Записывает в BreadCrumb->OnClicked значение UE::Workspace::FWorkspaceBreadcrumb::FOnBreadcrumbClicked::CreateLambda([WeakWorkspaceEditor, Export = InContext.Document.Export] { if (const TSharedPtr<UE::Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin()) { SharedWorkspaceEditor->OpenExports({ Export }); } })
```

<a id="sym-347732"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail::__anon94e955100302

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.cpp, строка 101 · function

```
UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail::__anon94e955100302
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [LayerStackName = LayerStack->GetFName()]
102 Возвращает FText::FromName(LayerStackName)
```

<a id="sym-347733"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail::__anon94e955100402

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.cpp, строка 108 · function

```
UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail::__anon94e955100402
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [WeakLayerStack]
109 Возвращает WeakLayerStack.IsValid() && WeakLayerStack->GetPackage()->IsDirty()
```

<a id="sym-347734"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail::__anon94e955100502

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.cpp, строка 115 · function

```
UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail::__anon94e955100502
```

Лямбда AST · строки 115–120

```
114 Захват лямбды — [WeakWorkspaceEditor, Export = InContext.Document.Export]
116 Если (const TSharedPtr<UE::Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin())
118   Вызывает SharedWorkspaceEditor->OpenExports({ Export })
```

<a id="sym-347735"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::StartupModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.h, строка 17 · prototype

```
void UE::UAF::LayeringEditor::FUAFLayeringEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347726)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-347736"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::ShutdownModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.h, строка 18 · prototype

```
void UE::UAF::LayeringEditor::FUAFLayeringEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347729)

<a id="sym-347737"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::MakeDocumentWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::UAF::LayeringEditor::FUAFLayeringEditorModule::MakeDocumentWidget(const UE::Workspace::FWorkspaceEditorContext & InContext)
```

[Разбор связанной реализации](symbols-0348.md#sym-347730)

<a id="sym-347738"></a>

## UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/UAFLayeringEditorModule.h, строка 22 · prototype

```
void UE::UAF::LayeringEditor::FUAFLayeringEditorModule::GetBreadcrumbTrail(const UE::Workspace::FWorkspaceEditorContext & InContext,TArray<TSharedPtr<UE::Workspace::FWorkspaceBreadcrumb>> & OutBreadcrumbs)
```

[Разбор связанной реализации](symbols-0348.md#sym-347731)

<a id="sym-347739"></a>

## UE::UAF::LayeringEditor::ULayerStackItemDetails::HandleSelected

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.cpp, строка 18 · function

```
bool UE::UAF::LayeringEditor::ULayerStackItemDetails::HandleSelected(const FToolMenuContext & ToolMenuContext) const
```

AST · строки 18–42

```
20 Объявляет — const UWorkspaceItemMenuContext* WorkspaceItemContext = ToolMenuContext.FindContext<UWorkspaceItemMenuContext>();
21 Объявляет — const UAssetEditorToolkitMenuContext* AssetEditorContext = ToolMenuContext.FindContext<UAssetEditorToolkitMenuContext>();
22 Если (WorkspaceItemContext && AssetEditorContext)
24   Если (const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorContext->Toolkit.Pin()))
26     Если (WorkspaceItemContext->SelectedExports.Num() > 0)
28       Объявляет — const FWorkspaceOutlinerItemExport& SelectedExport = WorkspaceItemContext->SelectedExports[0].GetResolvedExport();
29       Если (UUAFLayerStack* LayerStack = SelectedExport.GetFirstObjectOfType<UUAFLayerStack>())
31         Если (const UUAFLayerStack_EditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFLayerStack_EditorData>(LayerStack))
33           Вызывает EditorData->ClearSelectedLayer()
34           Возвращает true
41 Возвращает false
```

<a id="sym-347740"></a>

## UE::UAF::LayeringEditor::ULayerStackItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.cpp, строка 44 · function

```
const FSlateBrush * UE::UAF::LayeringEditor::ULayerStackItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 44–47

```
46 Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("ClassIcon.UAFLayerStack"))
```

<a id="sym-347741"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::IsExpandedByDefault

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.cpp, строка 49 · function

```
bool UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::IsExpandedByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-347742"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::GetDisplayString

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.cpp, строка 54 · function

```
FString UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::GetDisplayString(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 54–64

```
56 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
57 Если (Data.IsValid() && Data.GetScriptStruct() == FUAFLayerStackLayerOutlinerData::StaticStruct())
59   Объявляет — const FUAFLayerStackLayerOutlinerData& LayerData = Data.Get<FUAFLayerStackLayerOutlinerData>();
60   Возвращает LayerData.LayerName.ToString()
63 Возвращает IWorkspaceOutlinerItemDetails::GetDisplayString(Export)
```

<a id="sym-347743"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.cpp, строка 66 · function

```
const FSlateBrush * UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 66–69

```
68 Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("ClassIcon.UAFLayer"))
```

<a id="sym-347744"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::HandleSelected

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.cpp, строка 71 · function

```
bool UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::HandleSelected(const FToolMenuContext & ToolMenuContext) const
```

AST · строки 71–95

```
73 Объявляет — const UWorkspaceItemMenuContext* WorkspaceItemContext = ToolMenuContext.FindContext<UWorkspaceItemMenuContext>();
74 Объявляет — const UAssetEditorToolkitMenuContext* AssetEditorContext = ToolMenuContext.FindContext<UAssetEditorToolkitMenuContext>();
75 Если (WorkspaceItemContext && AssetEditorContext)
77   Если (const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorContext->Toolkit.Pin()))
79     Если (WorkspaceItemContext->SelectedExports.Num() > 0)
81       Объявляет — const FWorkspaceOutlinerItemExport& SelectedExport = WorkspaceItemContext->SelectedExports[0].GetResolvedExport();
82       Если (UUAFLayer* SelectedLayer = SelectedExport.GetFirstObjectOfType<UUAFLayer>())
84         Если (const UUAFLayerStack_EditorData* EditorData = SelectedLayer->GetTypedOuter<UUAFLayerStack_EditorData>())
86           Вызывает EditorData->SelectLayer(SelectedLayer)
87           Возвращает true
94 Возвращает false
```

<a id="sym-347745"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.cpp, строка 97 · function

```
bool UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

AST · строки 97–129

```
99 Объявляет — const UWorkspaceItemMenuContext* WorkspaceItemContext = ToolMenuContext.FindContext<UWorkspaceItemMenuContext>();
100 Объявляет — const UAssetEditorToolkitMenuContext* AssetEditorContext = ToolMenuContext.FindContext<UAssetEditorToolkitMenuContext>();
101 Если (WorkspaceItemContext && AssetEditorContext)
103   Если (const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorContext->Toolkit.Pin()))
105     Если (WorkspaceItemContext->SelectedExports.Num() > 0)
107       Объявляет — const FWorkspaceOutlinerItemExport& SelectedExport = WorkspaceItemContext->SelectedExports[0].GetResolvedExport();
108       Если (UUAFLayer* SelectedLayer = SelectedExport.GetFirstObjectOfType<UUAFLayer>())
110         Если (UUAFLayerStack_EditorData* EditorData = SelectedLayer->GetTypedOuter<UUAFLayerStack_EditorData>())
112           Если (const UUAFRigVMAsset* RigVMAsset = UncookedOnly::FUtils::GetAsset(EditorData))
114             Объявляет — const Workspace::FWorkspaceDocument& Document = WorkspaceEditor->GetFocusedWorkspaceDocument();
115             Объявляет — const FWorkspaceOutlinerItemExport RelativeAssetExport = Document.Export.GetRelativeAssetExport(RigVMAsset);
116             Объявляет — const FWorkspaceOutlinerItemExport AssetExport = UncookedOnly::FUtils::MakeAssetReferenceExport(RigVMAsset, RelativeAssetExport);
118             Вызывает WorkspaceEditor->OpenExports({AssetExport})
119             Вызывает EditorData->SelectLayer(SelectedLayer)
120             Возвращает true
128 Возвращает false
```

<a id="sym-347746"></a>

## UE::UAF::LayeringEditor::ULayerStackItemDetails::HandleSelected

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.h, строка 12 · prototype

```
bool UE::UAF::LayeringEditor::ULayerStackItemDetails::HandleSelected(const FToolMenuContext & ToolMenuContext) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347739)

<a id="sym-347747"></a>

## UE::UAF::LayeringEditor::ULayerStackItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.h, строка 13 · prototype

```
const FSlateBrush * UE::UAF::LayeringEditor::ULayerStackItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347740)

<a id="sym-347748"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::IsExpandedByDefault

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.h, строка 19 · prototype

```
bool UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::IsExpandedByDefault() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347741)

<a id="sym-347749"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::GetDisplayString

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.h, строка 20 · prototype

```
FString UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::GetDisplayString(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347742)

<a id="sym-347750"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.h, строка 21 · prototype

```
const FSlateBrush * UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347743)

<a id="sym-347751"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::HandleSelected

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.h, строка 22 · prototype

```
bool UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::HandleSelected(const FToolMenuContext & ToolMenuContext) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347744)

<a id="sym-347752"></a>

## UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackItemDetails.h, строка 23 · prototype

```
bool UE::UAF::LayeringEditor::ULayerStackLayerItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347745)

<a id="sym-347753"></a>

## UE::UAF::LayeringEditor::FLayerStackViewportController::OnEnter

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackViewportController.cpp, строка 16 · function

```
void UE::UAF::LayeringEditor::FLayerStackViewportController::OnEnter(const FViewportContext & InViewportContext)
```

AST · строки 16–57

```
18 Объявляет — const TObjectPtr<const UUAFLayerStack> LayerStack = Cast<UUAFLayerStack>(InViewportContext.OutlinerObject);
19 Если (!LayerStack)
21   Вызывает UE_LOGF(LogAnimation, Warning, "Workspace Preview: OutlinerObject was null or not of the expected type: [%ls]", *GetNameSafe(UUAFLayerStack::StaticClass()))
22   Завершает вызов без значения
25 Объявляет — const TObjectPtr<const UUAFSystem> System = LoadObject<UUAFSystem>(GetTransientPackage(), TEXT("/UAFAnimGraph/Internal/S_SingleGraph.S_SingleGraph"));
26 Если (!System)
28   Вызывает UE_LOGF(LogAnimation, Warning, "Workspace Preview: Failed to load template system asset")
29   Завершает вызов без значения
32 Если (const UUAFViewportSceneDescription* UAFViewportSceneDescription = Cast<UUAFViewportSceneDescription>(InViewportContext.SceneDescription))
35   Если (UAFViewportSceneDescription->SkeletalMesh)
37     Вызывает AddMeshToPreview(InViewportContext.PreviewScene, System, LayerStack, UAFViewportSceneDescription->SkeletalMesh)
41   Если (UAFViewportSceneDescription->AdditionalMeshes)
43     Цикл — for (int32 MeshIndex = 0; MeshIndex < UAFViewportSceneDescription->AdditionalMeshes->SkeletalMeshes.Num(); ++MeshIndex)
45       Объявляет — const TSoftObjectPtr<USkeletalMesh> SkelMeshSoftPtr = UAFViewportSceneDescription->AdditionalMeshes->SkeletalMeshes[MeshIndex].SkeletalMesh;
47       Если (!SkelMeshSoftPtr.IsNull())
49         Если (USkeletalMesh* SkeletalMesh = SkelMeshSoftPtr.LoadSynchronous())
51           Вызывает AddMeshToPreview(InViewportContext.PreviewScene, System, LayerStack, SkeletalMesh)
```

<a id="sym-347754"></a>

## UE::UAF::LayeringEditor::FLayerStackViewportController::AddMeshToPreview

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackViewportController.cpp, строка 59 · function

```
void UE::UAF::LayeringEditor::FLayerStackViewportController::AddMeshToPreview(FAdvancedPreviewScene * PreviewScene,const TObjectPtr<const UUAFSystem> System,const TObjectPtr<const UUAFLayerStack> LayerStack,USkeletalMesh * InSkeletalMesh)
```

AST · строки 59–112

```
61 Если (!PreviewScene || !InSkeletalMesh || !System || !LayerStack)
63   Завершает вызов без значения
66 Если (const TObjectPtr<UWorld> PreviewWorld = PreviewScene->GetWorld())
68   Если (AActor* PreviewActor = PreviewWorld->SpawnActor<AActor>(AActor::StaticClass()))
70     Вызывает PreviewActors.Add(PreviewActor)
73     Если (USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(PreviewActor))
75       Вызывает PreviewScene->AddComponent(SkeletalMeshComponent, FTransform::Identity)
77       Вызывает PreviewActor->SetRootComponent(SkeletalMeshComponent)
78       Вызывает SkeletalMeshComponent->SetEnableAnimation(false)
79       Вызывает SkeletalMeshComponent->SetSkeletalMesh(InSkeletalMesh)
81     Иначе
83       Вызывает UE_LOGF(LogAnimation, Warning, "Workspace Preview: Failed to create a valid SkeletalMeshComponent")
87     Если (UUAFComponent* UAFComponent = NewObject<UUAFComponent>(PreviewActor))
89       Вызывает PreviewActor->AddInstanceComponent(UAFComponent)
91       Объявляет — TInstancedStruct<FUAFSystemFactoryAsset> AssetDataFromFactory = UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject<FUAFSystemFactoryAsset>(System);
92       Вызывает UAFComponent->SetAsset(MoveTemp(AssetDataFromFactory))
93       Вызывает UAFComponent->RegisterComponent()
94       Вызывает UAFComponent->InitializeComponent()
96       Объявляет — const bool bSet = UAFComponent->SetVariable<const TObjectPtr<const UObject>>(FAnimNextVariableReference::FromName("Graph", System), LayerStack);
97       Если (!bSet)
99         Вызывает UE_LOGF(LogAnimation, Warning, "Workspace Preview: Could not set %ls as the graph asset in %ls", *GetNameSafe(LayerStack), *GetNameSafe(System))
102     Иначе
104       Вызывает UE_LOGF(LogAnimation, Warning, "Workspace Preview: Failed to create a valid UAFComponent")
107   Иначе
109     Вызывает UE_LOGF(LogAnimation, Warning, "Workspace Preview: Failed to spawn preview actor")
```

<a id="sym-347755"></a>

## UE::UAF::LayeringEditor::FLayerStackViewportController::OnExit

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackViewportController.cpp, строка 114 · function

```
void UE::UAF::LayeringEditor::FLayerStackViewportController::OnExit(FAdvancedPreviewScene * PreviewScene)
```

AST · строки 114–131

```
116 Перебор — for (AActor* PreviewActor : PreviewActors)
118   Если (PreviewActor)
120     Если (PreviewScene && PreviewActor->GetRootComponent())
122       Вызывает PreviewScene->RemoveComponent(PreviewActor->GetRootComponent())
125     Вызывает PreviewActor->Destroy()
126     Записывает в PreviewActor значение nullptr
130 Вызывает PreviewActors.Empty()
```

<a id="sym-347756"></a>

## UE::UAF::LayeringEditor::FLayerStackViewportController::OnEnter

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackViewportController.h, строка 15 · prototype

```
void UE::UAF::LayeringEditor::FLayerStackViewportController::OnEnter(const FViewportContext & InViewportContext)
```

[Разбор связанной реализации](symbols-0348.md#sym-347753)

<a id="sym-347757"></a>

## UE::UAF::LayeringEditor::FLayerStackViewportController::OnExit

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackViewportController.h, строка 16 · prototype

```
void UE::UAF::LayeringEditor::FLayerStackViewportController::OnExit(FAdvancedPreviewScene * PreviewScene)
```

[Разбор связанной реализации](symbols-0348.md#sym-347755)

<a id="sym-347758"></a>

## UE::UAF::LayeringEditor::FLayerStackViewportController::AddMeshToPreview

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringEditor/Private/Workspace/LayerStackViewportController.h, строка 19 · prototype

```
void UE::UAF::LayeringEditor::FLayerStackViewportController::AddMeshToPreview(FAdvancedPreviewScene * PreviewScene,const TObjectPtr<const UUAFSystem> System,const TObjectPtr<const UUAFLayerStack> LayerStack,USkeletalMesh * InSkeletalMesh)
```

[Разбор связанной реализации](symbols-0348.md#sym-347754)

<a id="sym-347759"></a>

## UUAFBaseLayer::UUAFBaseLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFBaseLayer.h, строка 16 · prototype

```
UUAFBaseLayer::UUAFBaseLayer()
```

[Разбор связанной реализации](symbols-0348.md#sym-347875)

<a id="sym-347760"></a>

## UUAFBaseLayer::CreateLayerWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFBaseLayer.h, строка 17 · prototype

```
TSharedRef<SWidget> UUAFBaseLayer::CreateLayerWidget()
```

[Разбор связанной реализации](symbols-0348.md#sym-347876)

<a id="sym-347761"></a>

## UUAFLayer::UUAFLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 25 · prototype

```
UUAFLayer::UUAFLayer()
```

[Разбор связанной реализации](symbols-0348.md#sym-347878)

<a id="sym-347762"></a>

## UUAFLayer::CreateLayerWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 28 · prototype

```
TSharedRef<SWidget> UUAFLayer::CreateLayerWidget()
```

[Разбор связанной реализации](symbols-0348.md#sym-347896)

Комментарий исходника

```
Creates the widget to represent this layer within the layer stack
```

<a id="sym-347763"></a>

## UUAFLayer::CreateLayerGraphContentTraits

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 33 · prototype

```
URigVMPin * UUAFLayer::CreateLayerGraphContentTraits(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

[Разбор связанной реализации](symbols-0348.md#sym-347879)

Комментарий исходника

```
Responsible for creating all traits that describe this layer
Per default this will request the LayerContentProvider and LayerBlendProvider to specify the exact implementation
@return Returns the output pin of the created layer. This can be nullptr if the creation failed.
```

<a id="sym-347764"></a>

## UUAFLayer::TogglePreviewVisibility

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 36 · prototype

```
void UUAFLayer::TogglePreviewVisibility()
```

[Разбор связанной реализации](symbols-0348.md#sym-347880)

Комментарий исходника

```
Toggles the preview state of this layer
```

<a id="sym-347765"></a>

## UUAFLayer::GetLayerName

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 39 · prototype

```
FName UUAFLayer::GetLayerName() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347890)

Комментарий исходника

```
Gets the current layer name
```

<a id="sym-347766"></a>

## UUAFLayer::RenameLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 42 · prototype

```
void UUAFLayer::RenameLayer(const FName NewName)
```

[Разбор связанной реализации](symbols-0348.md#sym-347885)

Комментарий исходника

```
Renames this layer
```

<a id="sym-347767"></a>

## UUAFLayer::IsLayerNameValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 45 · prototype

```
bool UUAFLayer::IsLayerNameValid(const FName NewName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347886)

Комментарий исходника

```
Checks if the passed in name is a valid name for this layer
```

<a id="sym-347768"></a>

## UUAFLayer::GetLayerState

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 47 · prototype

```
EUAFLayerState UUAFLayer::GetLayerState() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347887)

<a id="sym-347769"></a>

## UUAFLayer::SetLayerState

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 48 · prototype

```
void UUAFLayer::SetLayerState(const EUAFLayerState InLayerState)
```

[Разбор связанной реализации](symbols-0348.md#sym-347888)

<a id="sym-347770"></a>

## UUAFLayer::IsLayerBlendProviderValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 50 · prototype

```
bool UUAFLayer::IsLayerBlendProviderValid() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347893)

<a id="sym-347771"></a>

## UUAFLayer::GetLayerBlendProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 51 · prototype

```
TInstancedStruct<FUAFLayerBlendProviderBase> & UUAFLayer::GetLayerBlendProvider()
```

[Разбор связанной реализации](symbols-0348.md#sym-347891)

<a id="sym-347772"></a>

## UUAFLayer::SetLayerBlendProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 52 · prototype

```
void UUAFLayer::SetLayerBlendProvider(const TInstancedStruct<FUAFLayerBlendProviderBase> & InLayerBlendProvider)
```

[Разбор связанной реализации](symbols-0348.md#sym-347892)

<a id="sym-347773"></a>

## UUAFLayer::IsLayerContentProviderValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 54 · prototype

```
bool UUAFLayer::IsLayerContentProviderValid() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347889)

<a id="sym-347774"></a>

## UUAFLayer::GetLayerContentProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 55 · prototype

```
TInstancedStruct<FUAFLayerContentProviderBase> & UUAFLayer::GetLayerContentProvider()
```

[Разбор связанной реализации](symbols-0348.md#sym-347894)

<a id="sym-347775"></a>

## UUAFLayer::SetLayerContentProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 56 · prototype

```
void UUAFLayer::SetLayerContentProvider(const TInstancedStruct<FUAFLayerContentProviderBase> & InLayerContentProvider)
```

[Разбор связанной реализации](symbols-0348.md#sym-347895)

<a id="sym-347776"></a>

## UUAFLayer::BroadcastModified

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 58 · prototype

```
void UUAFLayer::BroadcastModified(EAnimNextEditorDataNotifType InType,bool bNotifyLayerLayoutChanges=false) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347881)

<a id="sym-347777"></a>

## UUAFLayer::PreEditChange

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 61 · prototype

```
void UUAFLayer::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0348.md#sym-347882)

<a id="sym-347778"></a>

## UUAFLayer::PostEditChangeChainProperty

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 62 · prototype

```
void UUAFLayer::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0348.md#sym-347883)

<a id="sym-347779"></a>

## UUAFLayer::GetObjectReferences

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayer.h, строка 63 · prototype

```
void UUAFLayer::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347884)

<a id="sym-347780"></a>

## FUAFLayerAssetProvider::FUAFLayerAssetProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 25 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FUAFLayerAssetProvider::FUAFLayerAssetProvider()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347781"></a>

## FUAFLayerAssetProvider::~FUAFLayerAssetProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 26 · prototype

```
FUAFLayerAssetProvider::~FUAFLayerAssetProvider()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347782"></a>

## FUAFLayerAssetProvider::FUAFLayerAssetProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 27 · prototype

```
FUAFLayerAssetProvider::FUAFLayerAssetProvider(const FUAFLayerAssetProvider &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347783"></a>

## FUAFLayerAssetProvider::FUAFLayerAssetProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 28 · prototype

```
FUAFLayerAssetProvider::FUAFLayerAssetProvider(FUAFLayerAssetProvider &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347784"></a>

## FUAFLayerAssetProvider::operator =

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 29 · prototype

```
FUAFLayerAssetProvider & FUAFLayerAssetProvider::operator =(const FUAFLayerAssetProvider &)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-347785"></a>

## FUAFLayerAssetProvider::operator =

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 30 · prototype

```
FUAFLayerAssetProvider & FUAFLayerAssetProvider::operator =(FUAFLayerAssetProvider &&)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-347786"></a>

## FUAFLayerAssetProvider::CreateLayerContentTrait

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 33 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS URigVMPin * FUAFLayerAssetProvider::CreateLayerContentTrait(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

[Разбор связанной реализации](symbols-0348.md#sym-347897)

<a id="sym-347787"></a>

## FUAFLayerAssetProvider::CreateLayerContentWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 34 · prototype

```
TSharedRef<SWidget> FUAFLayerAssetProvider::CreateLayerContentWidget(UUAFLayer * InLayer)
```

[Разбор связанной реализации](symbols-0348.md#sym-347898)

<a id="sym-347788"></a>

## FUAFLayerAssetProvider::SetLayerAsset

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 36 · prototype

```
void FUAFLayerAssetProvider::SetLayerAsset(const UObject * InNewAsset)
```

[Разбор связанной реализации](symbols-0348.md#sym-347901)

<a id="sym-347789"></a>

## FUAFLayerAssetProvider::GetObjectReferences

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 39 · prototype

```
void FUAFLayerAssetProvider::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347903)

<a id="sym-347790"></a>

## FUAFLayerAssetProvider::PostSerialize

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 43 · prototype

```
void FUAFLayerAssetProvider::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0348.md#sym-347904)

<a id="sym-347791"></a>

## FUAFLayerAssetProvider::OnLayerAssetSelectionChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerAssetProvider.h, строка 47 · prototype

```
void FUAFLayerAssetProvider::OnLayerAssetSelectionChanged(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0348.md#sym-347902)

<a id="sym-347792"></a>

## FUAFLayerBlendProviderBase::FUAFLayerBlendProviderBase

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerBlendProviderBase.h, строка 21 · prototype

```
FUAFLayerBlendProviderBase::FUAFLayerBlendProviderBase()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347793"></a>

## FUAFLayerBlendProviderBase::~FUAFLayerBlendProviderBase

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerBlendProviderBase.h, строка 22 · prototype

```
FUAFLayerBlendProviderBase::~FUAFLayerBlendProviderBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347794"></a>

## FUAFLayerBlendProviderBase::CreateBlendGraphTrait

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerBlendProviderBase.h, строка 26 · function

```
URigVMPin * FUAFLayerBlendProviderBase::CreateBlendGraphTrait(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–26

```
26 Возвращает nullptr
```

<a id="sym-347795"></a>

## FUAFLayerBlendProviderBase::CreateLayerBlendWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerBlendProviderBase.h, строка 29 · function

```
TSharedRef<SWidget> FUAFLayerBlendProviderBase::CreateLayerBlendWidget(UUAFLayer * OuterLayer)
```

AST · строки 29–29

```
29 Возвращает SNullWidget::NullWidget
```

<a id="sym-347796"></a>

## FUAFLayerBlendProviderBase::GetOverrideLayerBackground

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerBlendProviderBase.h, строка 32 · function

```
const FSlateBrush * FUAFLayerBlendProviderBase::GetOverrideLayerBackground() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-347797"></a>

## FUAFLayerBlendProviderBase::GetOverrideIndicatorColor

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerBlendProviderBase.h, строка 35 · function

```
bool FUAFLayerBlendProviderBase::GetOverrideIndicatorColor(FSlateColor & OutSlateColor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-347798"></a>

## FUAFLayerBlendProviderBase::SetAlwaysUpdateChildren

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerBlendProviderBase.h, строка 37 · function

```
void FUAFLayerBlendProviderBase::SetAlwaysUpdateChildren(bool bInAlwaysUpdate)
```

Выполняет присваивание bAlwaysUpdateChildren из bInAlwaysUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в bAlwaysUpdateChildren значение bInAlwaysUpdate
```

<a id="sym-347799"></a>

## FUAFLayerBlendProviderBase::GetAlwaysUpdateChildren

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerBlendProviderBase.h, строка 38 · function

```
bool FUAFLayerBlendProviderBase::GetAlwaysUpdateChildren() const
```

AST · строки 38–38

```
38 Возвращает bAlwaysUpdateChildren
```

<a id="sym-347800"></a>

## FUAFLayerBlendProviderBase::GetObjectReferences

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerBlendProviderBase.h, строка 41 · function

```
void FUAFLayerBlendProviderBase::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-347801"></a>

## FUAFLayerContentProviderBase::FUAFLayerContentProviderBase

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerContentProviderBase.h, строка 19 · prototype

```
FUAFLayerContentProviderBase::FUAFLayerContentProviderBase()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347802"></a>

## FUAFLayerContentProviderBase::~FUAFLayerContentProviderBase

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerContentProviderBase.h, строка 20 · prototype

```
FUAFLayerContentProviderBase::~FUAFLayerContentProviderBase()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347803"></a>

## FUAFLayerContentProviderBase::CreateLayerContentTrait

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerContentProviderBase.h, строка 24 · function

```
URigVMPin * FUAFLayerContentProviderBase::CreateLayerContentTrait(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 24–24

```
24 Возвращает nullptr
```

<a id="sym-347804"></a>

## FUAFLayerContentProviderBase::CreateLayerContentWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerContentProviderBase.h, строка 27 · function

```
TSharedRef<SWidget> FUAFLayerContentProviderBase::CreateLayerContentWidget(UUAFLayer * InLayer)
```

AST · строки 27–27

```
27 Возвращает SNullWidget::NullWidget
```

<a id="sym-347805"></a>

## FUAFLayerContentProviderBase::GetObjectReferences

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerContentProviderBase.h, строка 30 · function

```
void FUAFLayerContentProviderBase::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

Границы Ctags · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-347806"></a>

## FUAFDefaultBlendProvider::CreateBlendGraphTrait

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerDefaultBlendProvider.h, строка 28 · prototype

```
URigVMPin * FUAFDefaultBlendProvider::CreateBlendGraphTrait(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

[Разбор связанной реализации](symbols-0348.md#sym-347905)

Комментарий исходника

```
Begin FUAFLayerBlendProvider
```

<a id="sym-347807"></a>

## FUAFDefaultBlendProvider::CreateLayerBlendWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerDefaultBlendProvider.h, строка 29 · prototype

```
TSharedRef<SWidget> FUAFDefaultBlendProvider::CreateLayerBlendWidget(UUAFLayer * InLayer)
```

[Разбор связанной реализации](symbols-0348.md#sym-347906)

<a id="sym-347808"></a>

## FUAFDefaultBlendProvider::GetOverrideLayerBackground

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerDefaultBlendProvider.h, строка 32 · prototype

```
const FSlateBrush * FUAFDefaultBlendProvider::GetOverrideLayerBackground() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347907)

Комментарий исходника

```
TODO: We can abstract this out to some layer override struct or to delegates we can pass into the widget
```

<a id="sym-347809"></a>

## FUAFDefaultBlendProvider::GetOverrideIndicatorColor

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerDefaultBlendProvider.h, строка 33 · prototype

```
bool FUAFDefaultBlendProvider::GetOverrideIndicatorColor(FSlateColor & OutSlateColor) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347908)

<a id="sym-347810"></a>

## UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::FDefaultLayerBlendStructureDataProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerDefaultBlendProvider.h, строка 92 · function

```
UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::FDefaultLayerBlendStructureDataProvider(TInstancedStruct<FUAFLayerBlendProviderBase> * InBlendProvider)
```

AST · строки 92–94

```
93 Инициализирует — : BlendProvider(InBlendProvider)
94 Пустое тело функции.
```

<a id="sym-347811"></a>

## UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::IsValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerDefaultBlendProvider.h, строка 96 · prototype

```
bool UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::IsValid() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347909)

<a id="sym-347812"></a>

## UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::GetBaseStructure

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerDefaultBlendProvider.h, строка 97 · prototype

```
const UStruct * UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::GetBaseStructure() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347910)

<a id="sym-347813"></a>

## UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::GetInstances

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFLayerDefaultBlendProvider.h, строка 98 · prototype

```
void UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347911)

<a id="sym-347814"></a>

## FUAFMontageProvider::CreateLayerContentTrait

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFMontageProvider.h, строка 20 · prototype

```
URigVMPin * FUAFMontageProvider::CreateLayerContentTrait(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

[Разбор связанной реализации](symbols-0348.md#sym-347912)

<a id="sym-347815"></a>

## FUAFMontageProvider::CreateLayerContentWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Layers/UAFMontageProvider.h, строка 21 · prototype

```
TSharedRef<SWidget> FUAFMontageProvider::CreateLayerContentWidget(UUAFLayer * InLayer)
```

[Разбор связанной реализации](symbols-0348.md#sym-347913)

<a id="sym-347816"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE(FLayerLayoutChangedDelegate)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FLayerLayoutChangedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-347817"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FLayerSelectionChangedDelegate,const TWeakObjectPtr<UUAFLayer>)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FLayerSelectionChangedDelegate,const TWeakObjectPtr<UUAFLayer>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-347818"></a>

## UUAFLayerStack_EditorData::UUAFLayerStack_EditorData

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 36 · prototype

```
UE_API UUAFLayerStack_EditorData::UUAFLayerStack_EditorData()
```

[Разбор связанной реализации](symbols-0348.md#sym-347915)

<a id="sym-347819"></a>

## UUAFLayerStack_EditorData::~UUAFLayerStack_EditorData

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 37 · prototype

```
UE_API UUAFLayerStack_EditorData::~UUAFLayerStack_EditorData()
```

[Разбор связанной реализации](symbols-0348.md#sym-347916)

<a id="sym-347820"></a>

## UUAFLayerStack_EditorData::PostUndo

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 40 · prototype

```
void UUAFLayerStack_EditorData::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0348.md#sym-347917)

Комментарий исходника

```
Begin FEditorUndoClient interface
```

<a id="sym-347821"></a>

## UUAFLayerStack_EditorData::PostRedo

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 41 · prototype

```
void UUAFLayerStack_EditorData::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0348.md#sym-347918)

<a id="sym-347822"></a>

## UUAFLayerStack_EditorData::GetNumLayers

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 46 · prototype

```
int32 UUAFLayerStack_EditorData::GetNumLayers(const UE::UAF::Layering::EBaseLayerInclusion IncludeBaseLayer=UE::UAF::Layering::EBaseLayerInclusion::Include) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347931)

Комментарий исходника

```
Gets the number of total layers
Per default, this also includes the base layer
```

<a id="sym-347823"></a>

## UUAFLayerStack_EditorData::GetIndexForLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 49 · prototype

```
int32 UUAFLayerStack_EditorData::GetIndexForLayer(const TObjectPtr<UUAFLayer> InLayer,const UE::UAF::Layering::EBaseLayerInclusion IncludeBaseLayer=UE::UAF::Layering::EBaseLayerInclusion::Include) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347930)

Комментарий исходника

```
Gets the index for the given layer, either including the base layer or excluding it
```

<a id="sym-347824"></a>

## UUAFLayerStack_EditorData::GetAllLayers

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 52 · prototype

```
TArray<TObjectPtr<UUAFLayer>> UUAFLayerStack_EditorData::GetAllLayers() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347923)

Комментарий исходника

```
Gets all layers including the base layer
```

<a id="sym-347825"></a>

## UUAFLayerStack_EditorData::IsBaseLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 55 · prototype

```
bool UUAFLayerStack_EditorData::IsBaseLayer(const TObjectPtr<UUAFLayer> InLayer) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347932)

Комментарий исходника

```
Checks if the given layer is the base layer of this layer stack
```

<a id="sym-347826"></a>

## UUAFLayerStack_EditorData::IsLastLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 58 · prototype

```
bool UUAFLayerStack_EditorData::IsLastLayer(const TObjectPtr<UUAFLayer> InLayer) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347933)

Комментарий исходника

```
Checks if the given layer is the last layer in this layer stack
```

<a id="sym-347827"></a>

## UUAFLayerStack_EditorData::MoveLayerToIndex

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 63 · prototype

```
void UUAFLayerStack_EditorData::MoveLayerToIndex(const TObjectPtr<UUAFLayer> LayerToMove,int32 NewLayerIndex)
```

[Разбор связанной реализации](symbols-0348.md#sym-347936)

Комментарий исходника

```
Moves the given layer to a specific index in the layer stack
Does not affect the base layer of the stack
NewLayerIndex == 0 is equivalent to the first layer under the base layer
```

<a id="sym-347828"></a>

## UUAFLayerStack_EditorData::MoveLayerUp

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 68 · prototype

```
void UUAFLayerStack_EditorData::MoveLayerUp(const TObjectPtr<UUAFLayer> LayerToMove)
```

[Разбор связанной реализации](symbols-0348.md#sym-347924)

Комментарий исходника

```
Decreases the index of the given layer within the layers array of this layer stack and moves it visually up in the stack
If index == 0, this layer will be the next layer under the base layer
Does not affect the base layer of the stack
```

<a id="sym-347829"></a>

## UUAFLayerStack_EditorData::MoveLayerDown

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 72 · prototype

```
void UUAFLayerStack_EditorData::MoveLayerDown(const TObjectPtr<UUAFLayer> LayerToMove)
```

[Разбор связанной реализации](symbols-0348.md#sym-347925)

Комментарий исходника

```
Increases the index of the given layer within the layers array of this layer stack and moves it visually down in the stack
Does not affect the base layer of the stack
```

<a id="sym-347830"></a>

## UUAFLayerStack_EditorData::RemoveLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 75 · prototype

```
void UUAFLayerStack_EditorData::RemoveLayer(const TObjectPtr<UUAFLayer> LayerToDelete)
```

[Разбор связанной реализации](symbols-0348.md#sym-347926)

Комментарий исходника

```
Removes the given layer from the layer stack
```

<a id="sym-347831"></a>

## UUAFLayerStack_EditorData::IsLayerNameValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 78 · prototype

```
bool UUAFLayerStack_EditorData::IsLayerNameValid(const TObjectPtr<const UUAFLayer> InLayer,const FName NewLayerName) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347934)

Комментарий исходника

```
Checks if NewLayerName is a valid name for the given layer
```

<a id="sym-347832"></a>

## UUAFLayerStack_EditorData::GetUniqueNameForLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 82 · prototype

```
FName UUAFLayerStack_EditorData::GetUniqueNameForLayer(const TObjectPtr<UUAFLayer> InLayer) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347935)

Комментарий исходника

```
Generates a unique name for the given layer in the current layer stack
Unless the layer name is already valid, then it will return that
```

<a id="sym-347833"></a>

## UUAFLayerStack_EditorData::SetLayerState

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 85 · prototype

```
void UUAFLayerStack_EditorData::SetLayerState(const TObjectPtr<UUAFLayer> Layer,EUAFLayerState LayerState)
```

[Разбор связанной реализации](symbols-0348.md#sym-347927)

Комментарий исходника

```
Set the state of the given layer
```

<a id="sym-347834"></a>

## UUAFLayerStack_EditorData::SelectLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 88 · prototype

```
UE_API void UUAFLayerStack_EditorData::SelectLayer(const TObjectPtr<UUAFLayer> Layer) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347928)

Комментарий исходника

```
Selects the given layer within the layer stack
```

<a id="sym-347835"></a>

## UUAFLayerStack_EditorData::ClearSelectedLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 91 · prototype

```
UE_API void UUAFLayerStack_EditorData::ClearSelectedLayer() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347929)

Комментарий исходника

```
Clears the current selection of the layer stack
```

<a id="sym-347836"></a>

## UUAFLayerStack_EditorData::AddDefaultAssetBasedLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 94 · prototype

```
TObjectPtr<UUAFLayer> UUAFLayerStack_EditorData::AddDefaultAssetBasedLayer(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-0348.md#sym-347937)

Комментарий исходника

```
Creates a new layer with a default asset and blend provider and adds it on top of the stack
```

<a id="sym-347837"></a>

## UUAFLayerStack_EditorData::Initialize

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 98 · prototype

```
UE_API void UUAFLayerStack_EditorData::Initialize(bool bRecompileVM)
```

[Разбор связанной реализации](symbols-0348.md#sym-347939)

Комментарий исходника

```
Begin UUAFAnimGraph_EditorData interface
```

<a id="sym-347838"></a>

## UUAFLayerStack_EditorData::GetAssetUserDataClass

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 99 · prototype

```
UE_API TSubclassOf<UAssetUserData> UUAFLayerStack_EditorData::GetAssetUserDataClass() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347940)

<a id="sym-347839"></a>

## UUAFLayerStack_EditorData::GetEntryClasses

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 100 · prototype

```
UE_API TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> UUAFLayerStack_EditorData::GetEntryClasses() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347941)

<a id="sym-347840"></a>

## UUAFLayerStack_EditorData::OnPreCompileGetProgrammaticGraphs

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 101 · prototype

```
void UUAFLayerStack_EditorData::OnPreCompileGetProgrammaticGraphs(const FRigVMCompileSettings & InSettings,FAnimNextGetGraphCompileContext & OutCompileContext)
```

[Разбор связанной реализации](symbols-0348.md#sym-347919)

<a id="sym-347841"></a>

## UUAFLayerStack_EditorData::PostEditChangeChainProperty

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 105 · prototype

```
UE_API void UUAFLayerStack_EditorData::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0348.md#sym-347920)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-347842"></a>

## UUAFLayerStack_EditorData::BroadcastLayerStackChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 110 · prototype

```
void UUAFLayerStack_EditorData::BroadcastLayerStackChanged(EAnimNextEditorDataNotifType InType,bool bRefreshUI=false)
```

[Разбор связанной реализации](symbols-0348.md#sym-347938)

Комментарий исходника

```
Broadcasts if anything has changed in the current layer stack, with the option to refresh the layering UI
```

<a id="sym-347843"></a>

## UUAFLayerStack_EditorData::NotifyLayerLayoutChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 113 · prototype

```
void UUAFLayerStack_EditorData::NotifyLayerLayoutChanged() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347922)

Комментарий исходника

```
Notify the layering UI to refresh its state
```

<a id="sym-347844"></a>

## UUAFLayerStack_EditorData::OnLayerAdded

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayerStack_EditorData.h, строка 115 · prototype

```
void UUAFLayerStack_EditorData::OnLayerAdded(const TObjectPtr<UUAFLayer> NewLayer)
```

[Разбор связанной реализации](symbols-0348.md#sym-347921)

<a id="sym-347845"></a>

## FUAFLayeringStyle::Get

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayeringStyle.h, строка 10 · prototype

```
FUAFLayeringStyle & FUAFLayeringStyle::Get()
```

[Разбор связанной реализации](symbols-0348.md#sym-347942)

<a id="sym-347846"></a>

## FUAFLayeringStyle::FUAFLayeringStyle

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayeringStyle.h, строка 13 · prototype

```
FUAFLayeringStyle::FUAFLayeringStyle()
```

[Разбор связанной реализации](symbols-0348.md#sym-347943)

<a id="sym-347847"></a>

## FUAFLayeringStyle::~FUAFLayeringStyle

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/UAFLayeringStyle.h, строка 14 · prototype

```
FUAFLayeringStyle::~FUAFLayeringStyle()
```

[Разбор связанной реализации](symbols-0348.md#sym-347944)

<a id="sym-347848"></a>

## UE::UAF::Layering::SDefaultBlendProvider::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SDefaultBlendProvider.h, строка 23 · function

```
UE::UAF::Layering::SDefaultBlendProvider::SLATE_BEGIN_ARGS(SDefaultBlendProvider)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-347849"></a>

## UE::UAF::Layering::SDefaultBlendProvider::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SDefaultBlendProvider.h, строка 24 · prototype

```
UE::UAF::Layering::SDefaultBlendProvider::SLATE_ARGUMENT(UUAFLayer *,Layer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-347850"></a>

## UE::UAF::Layering::SDefaultBlendProvider::NotifyPreChange

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SDefaultBlendProvider.h, строка 30 · prototype

```
void UE::UAF::Layering::SDefaultBlendProvider::NotifyPreChange(class FEditPropertyChain * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0348.md#sym-347953)

<a id="sym-347851"></a>

## UE::UAF::Layering::SDefaultBlendProvider::NotifyPostChange

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SDefaultBlendProvider.h, строка 31 · prototype

```
void UE::UAF::Layering::SDefaultBlendProvider::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0348.md#sym-347954)

<a id="sym-347852"></a>

## UE::UAF::Layering::SLayer::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 15 · function

```
UE::UAF::Layering::SLayer::SLATE_BEGIN_ARGS(SLayer)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-347853"></a>

## UE::UAF::Layering::SLayer::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 16 · prototype

```
UE::UAF::Layering::SLayer::SLATE_ARGUMENT(UUAFLayer *,Layer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-347854"></a>

## UE::UAF::Layering::SLayer::GetVisibilityBrushForLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 22 · prototype

```
const FSlateBrush * UE::UAF::Layering::SLayer::GetVisibilityBrushForLayer() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347960)

<a id="sym-347855"></a>

## UE::UAF::Layering::SLayer::GetAdvancedSettingBrushForLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 23 · prototype

```
const FSlateBrush * UE::UAF::Layering::SLayer::GetAdvancedSettingBrushForLayer() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347961)

<a id="sym-347856"></a>

## UE::UAF::Layering::SLayer::GetBackgroundBrush

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 24 · prototype

```
const FSlateBrush * UE::UAF::Layering::SLayer::GetBackgroundBrush() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347962)

<a id="sym-347857"></a>

## UE::UAF::Layering::SLayer::GetBackgroundOverlayBrush

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 25 · prototype

```
const FSlateBrush * UE::UAF::Layering::SLayer::GetBackgroundOverlayBrush() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347963)

<a id="sym-347858"></a>

## UE::UAF::Layering::SLayer::GetIndicatorColor

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 27 · prototype

```
FSlateColor UE::UAF::Layering::SLayer::GetIndicatorColor() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347965)

<a id="sym-347859"></a>

## UE::UAF::Layering::SLayer::GetLayerName

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 28 · prototype

```
FText UE::UAF::Layering::SLayer::GetLayerName() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347966)

<a id="sym-347860"></a>

## UE::UAF::Layering::SLayer::IsSelected

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 29 · prototype

```
bool UE::UAF::Layering::SLayer::IsSelected() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347967)

<a id="sym-347861"></a>

## UE::UAF::Layering::SLayer::VerifyLayerName

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 30 · prototype

```
bool UE::UAF::Layering::SLayer::VerifyLayerName(const FText & Text,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347968)

<a id="sym-347862"></a>

## UE::UAF::Layering::SLayer::OnLayerNameCommitted

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayer.h, строка 31 · prototype

```
void UE::UAF::Layering::SLayer::OnLayerNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347964)

<a id="sym-347863"></a>

## UE::UAF::Layering::SLayerStack::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayerStack.h, строка 24 · function

```
UE::UAF::Layering::SLayerStack::SLATE_BEGIN_ARGS(SLayerStack)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-347864"></a>

## UE::UAF::Layering::SLayerStack::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayerStack.h, строка 25 · prototype

```
UE::UAF::Layering::SLayerStack::SLATE_ARGUMENT(UUAFLayerStack *,LayerStack)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-347865"></a>

## UE::UAF::Layering::SLayerStack::GenerateLayerRow

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayerStack.h, строка 34 · prototype

```
TSharedRef<ITableRow> UE::UAF::Layering::SLayerStack::GenerateLayerRow(TWeakObjectPtr<UUAFLayer> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347976)

<a id="sym-347866"></a>

## UE::UAF::Layering::SLayerStack::OnListSelectionChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayerStack.h, строка 35 · prototype

```
void UE::UAF::Layering::SLayerStack::OnListSelectionChanged(TWeakObjectPtr<UUAFLayer> SelectedItem,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347975)

<a id="sym-347867"></a>

## UE::UAF::Layering::SLayerStack::OnConstructContextMenu

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayerStack.h, строка 36 · prototype

```
TSharedPtr<SWidget> UE::UAF::Layering::SLayerStack::OnConstructContextMenu() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347980)

<a id="sym-347868"></a>

## UE::UAF::Layering::SLayerStack::OnLayerLayoutChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayerStack.h, строка 37 · prototype

```
void UE::UAF::Layering::SLayerStack::OnLayerLayoutChanged()
```

[Разбор связанной реализации](symbols-0348.md#sym-347986)

<a id="sym-347869"></a>

## UE::UAF::Layering::SLayerStack::OnLayerSelectionChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayerStack.h, строка 38 · prototype

```
void UE::UAF::Layering::SLayerStack::OnLayerSelectionChanged(const TWeakObjectPtr<UUAFLayer> SelectedLayer) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347987)

<a id="sym-347870"></a>

## UE::UAF::Layering::SLayerStack::CacheLayersForList

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Widgets/SLayerStack.h, строка 39 · prototype

```
void UE::UAF::Layering::SLayerStack::CacheLayersForList()
```

[Разбор связанной реализации](symbols-0348.md#sym-347988)

<a id="sym-347871"></a>

## UUAFLayerStackWorkspaceAssetUserData::GetRootAssetExport

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Workspace/UAFLayerStackWorkspaceAssetUserData.h, строка 16 · prototype

```
void UUAFLayerStackWorkspaceAssetUserData::GetRootAssetExport(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347989)

Комментарий исходника

```
Begin UAnimNextAnimGraphWorkspaceAssetUserData Interface
```

<a id="sym-347872"></a>

## UUAFLayerStackWorkspaceAssetUserData::GetWorkspaceAssetExports

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Workspace/UAFLayerStackWorkspaceAssetUserData.h, строка 17 · prototype

```
void UUAFLayerStackWorkspaceAssetUserData::GetWorkspaceAssetExports(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347990)

<a id="sym-347873"></a>

## FUAFLayerStackWorkspaceOutlinerData::FUAFLayerStackWorkspaceOutlinerData

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Workspace/UAFLayerStackWorkspaceOutlinerData.h, строка 14 · prototype

```
FUAFLayerStackWorkspaceOutlinerData::FUAFLayerStackWorkspaceOutlinerData()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347874"></a>

## FUAFLayerStackLayerOutlinerData::FUAFLayerStackLayerOutlinerData

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Internal/Workspace/UAFLayerStackWorkspaceOutlinerData.h, строка 22 · prototype

```
FUAFLayerStackLayerOutlinerData::FUAFLayerStackLayerOutlinerData()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-347875"></a>

## UUAFBaseLayer::UUAFBaseLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFBaseLayer.cpp, строка 17 · function

```
UUAFBaseLayer::UUAFBaseLayer()
```

AST · строки 17–21

```
19 Вызывает SetLayerContentProvider(TInstancedStruct<FUAFLayerAssetProvider>::Make())
20 Вызывает LayerBlendProvider.Reset()
```

<a id="sym-347876"></a>

## UUAFBaseLayer::CreateLayerWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFBaseLayer.cpp, строка 23 · function

```
TSharedRef<SWidget> UUAFBaseLayer::CreateLayerWidget()
```

AST · строки 23–91

```
25 Возвращает SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.Background"))) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 10.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 0.0f) [ SNew(STextBlock) .Text_Lambda([this]() -> FText { return FText::FromName(LayerName); }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f) [ LayerContentProvider.IsValid() ? LayerContentProvider.GetMutable().CreateLayerContentWidget(this) : SNullWidget::NullWidget ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(20.0f, 30.0f, 10.0f, 5.0f) .AutoHeight() [ // Base Layer Cached Pose SNew(STextBlock) .Text(FText::FromString(TEXT("Base Cached Pose"))) ] +SVerticalBox::Slot() .Padding(20.0f, 2.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.0f, 2.0f) .AutoWidth() [ SNew(SImage) .Image(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.PoseIconSmall"))) ] +SHorizontalBox::Slot() .Padding(5.0f, 0.0f) [ SNew(SEditableTextBox) .Text(FText::FromString(TEXT("Base Pose Binding"))) .IsEnabled(false) ] ] ] ] ]
```

<a id="sym-347877"></a>

## UUAFBaseLayer::CreateLayerWidget::__anon09a315920102

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFBaseLayer.cpp, строка 45 · function

```
FText UUAFBaseLayer::CreateLayerWidget::__anon09a315920102()
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [this]
46 Возвращает FText::FromName(LayerName)
```

<a id="sym-347878"></a>

## UUAFLayer::UUAFLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 14 · function

```
UUAFLayer::UUAFLayer()
```

AST · строки 14–18

```
16 Вызывает SetLayerContentProvider(TInstancedStruct<FUAFLayerAssetProvider>::Make())
17 Вызывает SetLayerBlendProvider(TInstancedStruct<FUAFDefaultBlendProvider>::Make())
```

<a id="sym-347879"></a>

## UUAFLayer::CreateLayerGraphContentTraits

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 20 · function

```
URigVMPin * UUAFLayer::CreateLayerGraphContentTraits(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

AST · строки 20–47

```
22 Записывает в LayerCreationContext.Layer значение this
25 Объявляет — URigVMPin* ContentOutputPin = LayerContentProvider.IsValid() ? LayerContentProvider.GetMutable().CreateLayerContentTrait(LayerCreationContext) : nullptr;
26 Если (ContentOutputPin == nullptr)
28   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Layer content traits could not be created successfully!"))
29   Возвращает nullptr
34 Если (LayerBlendProvider.IsValid())
38   Записывает в LayerCreationContext.LayerInputs[1] значение ContentOutputPin
40   Если (URigVMPin* BlendOutputPin = LayerBlendProvider.GetMutable().CreateBlendGraphTrait(LayerCreationContext))
42     Возвращает BlendOutputPin
46 Возвращает ContentOutputPin
```

<a id="sym-347880"></a>

## UUAFLayer::TogglePreviewVisibility

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 49 · function

```
void UUAFLayer::TogglePreviewVisibility()
```

AST · строки 49–64

```
51 Выбор ветви — switch (LayerState)
53   Ветка EUAFLayerState::Enabled
54     Записывает в LayerState значение EUAFLayerState::PreviewDisabled
55     Выходит из ближайшего цикла или switch — break;
56   Ветка EUAFLayerState::PreviewDisabled
57     Записывает в LayerState значение EUAFLayerState::Enabled
58     Выходит из ближайшего цикла или switch — break;
59   Ветка EUAFLayerState::Disabled
60   Ветка default
62     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-347881"></a>

## UUAFLayer::BroadcastModified

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 66 · function

```
void UUAFLayer::BroadcastModified(EAnimNextEditorDataNotifType InType,bool bNotifyLayerLayoutChanges) const
```

AST · строки 66–72

```
68 Если (UUAFLayerStack_EditorData* OuterEditorData = Cast<UUAFLayerStack_EditorData>(GetOuter()))
70   Вызывает OuterEditorData->BroadcastLayerStackChanged(InType, bNotifyLayerLayoutChanges)
```

<a id="sym-347882"></a>

## UUAFLayer::PreEditChange

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 75 · function

```
void UUAFLayer::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 75–83

```
77 Вызывает Super::PreEditChange(PropertyAboutToChange)
79 Если (PropertyAboutToChange && PropertyAboutToChange->GetName() == GET_MEMBER_NAME_CHECKED(UUAFLayer, LayerName))
81   Записывает в PreRenameLayerName значение LayerName
```

<a id="sym-347883"></a>

## UUAFLayer::PostEditChangeChainProperty

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 85 · function

```
void UUAFLayer::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 85–118

```
87 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
89 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
91   Объявляет — bool bUpdateLayerLayout = false;
92   Если (PropertyChangedEvent.MemberProperty)
94     Если (PropertyChangedEvent.MemberProperty->GetName() == GET_MEMBER_NAME_CHECKED(UUAFLayer, LayerName))
96       Если (!IsLayerNameValid(LayerName) && !PreRenameLayerName.IsNone())
98         Вызывает UE_LOGFMT(LogAnimation, Error, "Layer Name {LayerName} is invalid, will reset to previous name {PreLayerName}", LayerName, PreRenameLayerName)
99         Записывает в LayerName значение PreRenameLayerName
104   Если (PropertyChangedEvent.PropertyChain.GetHead())
106     Если (const FProperty* const Property = PropertyChangedEvent.PropertyChain.GetHead()->GetValue())
108       Если (Property->GetName() == GET_MEMBER_NAME_CHECKED(UUAFLayer, LayerBlendProvider) || Property->GetName() == GET_MEMBER_NAME_CHECKED(UUAFLayer, LayerContentProvider))
111         Записывает в bUpdateLayerLayout значение true
116   Вызывает BroadcastModified(EAnimNextEditorDataNotifType::PropertyChanged, bUpdateLayerLayout)
```

<a id="sym-347884"></a>

## UUAFLayer::GetObjectReferences

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 120 · function

```
void UUAFLayer::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

AST · строки 120–131

```
122 Если (IsLayerBlendProviderValid())
124   Вызывает LayerBlendProvider.GetPtr()->GetObjectReferences(OutReferencedObjects)
127 Если (IsLayerContentProviderValid())
129   Вызывает LayerContentProvider.GetPtr()->GetObjectReferences(OutReferencedObjects)
```

<a id="sym-347885"></a>

## UUAFLayer::RenameLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 134 · function

```
void UUAFLayer::RenameLayer(const FName NewName)
```

Выполняет присваивание LayerName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в LayerName значение NewName
```

<a id="sym-347886"></a>

## UUAFLayer::IsLayerNameValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 139 · function

```
bool UUAFLayer::IsLayerNameValid(const FName NewName) const
```

AST · строки 139–147

```
141 Если (const UUAFLayerStack_EditorData* EditorData = Cast<UUAFLayerStack_EditorData>(GetOuter()))
143   Возвращает EditorData->IsLayerNameValid(this, NewName)
146 Возвращает false
```

<a id="sym-347887"></a>

## UUAFLayer::GetLayerState

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 149 · function

```
EUAFLayerState UUAFLayer::GetLayerState() const
```

AST · строки 149–152

```
151 Возвращает LayerState
```

<a id="sym-347888"></a>

## UUAFLayer::SetLayerState

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 154 · function

```
void UUAFLayer::SetLayerState(const EUAFLayerState InLayerState)
```

Выполняет присваивание this->LayerState из InLayerState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в this->LayerState значение InLayerState
```

<a id="sym-347889"></a>

## UUAFLayer::IsLayerContentProviderValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 159 · function

```
bool UUAFLayer::IsLayerContentProviderValid() const
```

Возвращает результат LayerContentProvider.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает LayerContentProvider.IsValid()
```

<a id="sym-347890"></a>

## UUAFLayer::GetLayerName

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 164 · function

```
FName UUAFLayer::GetLayerName() const
```

AST · строки 164–167

```
166 Возвращает LayerName
```

<a id="sym-347891"></a>

## UUAFLayer::GetLayerBlendProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 169 · function

```
TInstancedStruct<FUAFLayerBlendProviderBase> & UUAFLayer::GetLayerBlendProvider()
```

Границы Ctags · строки 169–172

```
171 Возвращает LayerBlendProvider
```

<a id="sym-347892"></a>

## UUAFLayer::SetLayerBlendProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 174 · function

```
void UUAFLayer::SetLayerBlendProvider(const TInstancedStruct<FUAFLayerBlendProviderBase> & InLayerBlendProvider)
```

Выполняет присваивание LayerBlendProvider из InLayerBlendProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–177

```
176 Записывает в LayerBlendProvider значение InLayerBlendProvider
```

<a id="sym-347893"></a>

## UUAFLayer::IsLayerBlendProviderValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 179 · function

```
bool UUAFLayer::IsLayerBlendProviderValid() const
```

Возвращает результат LayerBlendProvider.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает LayerBlendProvider.IsValid()
```

<a id="sym-347894"></a>

## UUAFLayer::GetLayerContentProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 184 · function

```
TInstancedStruct<FUAFLayerContentProviderBase> & UUAFLayer::GetLayerContentProvider()
```

Границы Ctags · строки 184–187

```
186 Возвращает LayerContentProvider
```

<a id="sym-347895"></a>

## UUAFLayer::SetLayerContentProvider

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 189 · function

```
void UUAFLayer::SetLayerContentProvider(const TInstancedStruct<FUAFLayerContentProviderBase> & InLayerContentProvider)
```

Выполняет присваивание LayerContentProvider из InLayerContentProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в LayerContentProvider значение InLayerContentProvider
```

<a id="sym-347896"></a>

## UUAFLayer::CreateLayerWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayer.cpp, строка 195 · function

```
TSharedRef<SWidget> UUAFLayer::CreateLayerWidget()
```

AST · строки 195–200

```
197 Возвращает SNew(UE::UAF::Layering::SLayer) .Layer(this)
```

<a id="sym-347897"></a>

## FUAFLayerAssetProvider::CreateLayerContentTrait

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerAssetProvider.cpp, строка 25 · function

```
URigVMPin * FUAFLayerAssetProvider::CreateLayerContentTrait(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

AST · строки 25–67

```
27 Обновляет LayerCreationContext.LastNodeLocation операцией += с FVector2D(0.0f, 500.0f)
28 Объявляет — URigVMUnitNode* ContentHostTraitStackNode = LayerCreationContext.GraphController->AddUnitNode(FRigUnit_AnimNextTraitStack::StaticStruct(), FRigVMStruct::ExecuteName, LayerCreationContext.LastNodeLocation, FString(), false);
29 Если (ContentHostTraitStackNode == nullptr)
31   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create trait stack to host layer content."))
32   Возвращает nullptr
36 Объявляет — const FName BlendStackTraitName = LayerCreationContext.GraphController->AddTraitStruct(ContentHostTraitStackNode, TInstancedStruct<FAnimNextBlendStackCoreTraitSharedData>::Make(), INDEX_NONE, false, false);
37 Если (BlendStackTraitName.IsNone())
39   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create Blend Stack Trait."))
40   Возвращает nullptr
44 Объявляет — FUAFLayerAssetDataTraitSharedData AssetDataDefaults;
45 Записывает в AssetDataDefaults.GraphAssetHandle значение AssetData
47 Объявляет — const FName AssetDataTraitName = LayerCreationContext.GraphController->AddTraitStruct(ContentHostTraitStackNode, TInstancedStruct<FUAFLayerAssetDataTraitSharedData>::Make(AssetDataDefaults), INDEX_NONE, false, false);
48 Если (AssetDataTraitName.IsNone())
50   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create LayerAssetData Trait."))
51   Возвращает nullptr
55 Объявляет — URigVMPin* TraitPin = ContentHostTraitStackNode->FindTrait(AssetDataTraitName);
56 Вызывает LayerCreationContext.GraphController->SetPinExpansion(TraitPin->GetPinPath(), true, false)
59 Объявляет — URigVMPin* BlendTraitStackResult = ContentHostTraitStackNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextTraitStack, Result));
60 Если (BlendTraitStackResult == nullptr)
62   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to retrieve Result pin from trait stack"))
63   Возвращает nullptr
66 Возвращает BlendTraitStackResult
```

<a id="sym-347898"></a>

## FUAFLayerAssetProvider::CreateLayerContentWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerAssetProvider.cpp, строка 69 · function

```
TSharedRef<SWidget> FUAFLayerAssetProvider::CreateLayerContentWidget(UUAFLayer * InLayer)
```

AST · строки 69–101

```
71 Записывает в OuterLayer значение InLayer
73 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UObject::StaticClass()) .DisplayThumbnail(true) .DisplayCompactSize(false) .OnShouldFilterAsset_Lambda([](const FAssetData& AssetData) { TArray<UClass*> AllowedClasses = UAnimNextAnimGraphSettings::GetAllowedAssetClasses(); return (AllowedClasses.Contains(AssetData.GetClass()) == false); }) .ObjectPath_Lambda([this]() { if (AssetData.IsValid()) { TArray<const UObject*> OutReferencedObjects; AssetData.GetPtr()->GetObjectReferences(OutReferencedObjects); return OutReferencedObjects.Num() > 0 ? OutReferencedObjects[0]->GetPathName() : FString(); } return FString(); }) .OnObjectChanged_Raw(this, &FUAFLayerAssetProvider::OnLayerAssetSelectionChanged) .ThumbnailPool(MakeShared<FAssetThumbnailPool>(1)) ]
```

<a id="sym-347899"></a>

## FUAFLayerAssetProvider::CreateLayerContentWidget::__anon558500420102

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerAssetProvider.cpp, строка 82 · function

```
FUAFLayerAssetProvider::CreateLayerContentWidget::__anon558500420102(const FAssetData& AssetData)
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — []
83 Объявляет — TArray<UClass*> AllowedClasses = UAnimNextAnimGraphSettings::GetAllowedAssetClasses();
84 Возвращает (AllowedClasses.Contains(AssetData.GetClass()) == false)
```

<a id="sym-347900"></a>

## FUAFLayerAssetProvider::CreateLayerContentWidget::__anon558500420202

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerAssetProvider.cpp, строка 87 · function

```
FUAFLayerAssetProvider::CreateLayerContentWidget::__anon558500420202()
```

Лямбда AST · строки 87–96

```
86 Захват лямбды — [this]
88 Если (AssetData.IsValid())
90   Объявляет — TArray<const UObject*> OutReferencedObjects;
91   Вызывает AssetData.GetPtr()->GetObjectReferences(OutReferencedObjects)
93   Возвращает OutReferencedObjects.Num() > 0 ? OutReferencedObjects[0]->GetPathName() : FString()
95 Возвращает FString()
```

<a id="sym-347901"></a>

## FUAFLayerAssetProvider::SetLayerAsset

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerAssetProvider.cpp, строка 103 · function

```
void FUAFLayerAssetProvider::SetLayerAsset(const UObject * InNewAsset)
```

AST · строки 103–124

```
105 Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnLayerAssetSelectionChangedAction", "Set Layer Asset"));
106 Если (OuterLayer.IsValid())
108   Вызывает OuterLayer->Modify()
111 Если (InNewAsset)
113   Записывает в AssetData значение UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject<FUAFGraphFactoryAsset>(InNewAsset)
115 Иначе
117   Вызывает AssetData.Reset()
120 Если (OuterLayer.IsValid())
122   Вызывает OuterLayer->BroadcastModified(EAnimNextEditorDataNotifType::PropertyChanged)
```

<a id="sym-347902"></a>

## FUAFLayerAssetProvider::OnLayerAssetSelectionChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerAssetProvider.cpp, строка 126 · function

```
void FUAFLayerAssetProvider::OnLayerAssetSelectionChanged(const FAssetData & InAssetData)
```

AST · строки 126–130

```
128 Объявляет — UObject* Obj = Cast<UObject>(InAssetData.GetAsset());
129 Вызывает SetLayerAsset(Obj)
```

<a id="sym-347903"></a>

## FUAFLayerAssetProvider::GetObjectReferences

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerAssetProvider.cpp, строка 133 · function

```
void FUAFLayerAssetProvider::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

AST · строки 133–139

```
135 Если (AssetData.IsValid())
137   Вызывает AssetData.GetPtr()->GetObjectReferences(OutReferencedObjects)
```

<a id="sym-347904"></a>

## FUAFLayerAssetProvider::PostSerialize

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerAssetProvider.cpp, строка 143 · function

```
void FUAFLayerAssetProvider::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 143–154

```
145 Если (Ar.IsLoading())
147   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (LayerAsset_DEPRECATED != nullptr && AssetData.IsValid() == false)
150   Записывает в AssetData значение UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject<FUAFGraphFactoryAsset>(LayerAsset_DEPRECATED)
152   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-347905"></a>

## FUAFDefaultBlendProvider::CreateBlendGraphTrait

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerDefaultBlendProvider.cpp, строка 31 · function

```
URigVMPin * FUAFDefaultBlendProvider::CreateBlendGraphTrait(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

AST · строки 31–260

```
38 Если (BlendMask || BlendMode == EUAFLayerBlendMode::CacheOnly)
41   Обновляет LayerCreationContext.LastNodeLocation операцией += с FVector2D(500.0f, 150.0f)
42   Объявляет — URigVMUnitNode* PreBlendTraitStack = LayerCreationContext.GraphController->AddUnitNode(FRigUnit_AnimNextTraitStack::StaticStruct(), FRigVMStruct::ExecuteName, LayerCreationContext.LastNodeLocation, FString(), false);
43   Если (PreBlendTraitStack == nullptr)
45     Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create pre-blend trait stack."))
46     Возвращает nullptr
50   Объявляет — URigVMPin* PreBlendInput = nullptr;
52   Если (BlendMask)
55     Объявляет — UE::UAF::FApplyNamedSetSharedData DefaultData;
56     Записывает в DefaultData.SetName значение SetName
57     Объявляет — const FName ApplyNamedSetTraitName = LayerCreationContext.GraphController->AddTraitStruct(PreBlendTraitStack, TInstancedStruct<UE::UAF::FApplyNamedSetSharedData>::Make(DefaultData), INDEX_NONE, false, false);
58     Если (ApplyNamedSetTraitName == NAME_None)
60       Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create Apply Named Set trait."))
61       Возвращает nullptr
65     Записывает в PreBlendInput значение PreBlendTraitStack->FindTrait(ApplyNamedSetTraitName, GET_MEMBER_NAME_STRING_CHECKED(UE::UAF::FApplyNamedSetSharedData, Input))
68   Если (BlendMode == EUAFLayerBlendMode::CacheOnly)
71     Если (PreBlendInput == nullptr)
74       Объявляет — const FName PreBlendPassThroughTraitName = LayerCreationContext.GraphController->AddTraitStruct(PreBlendTraitStack, TInstancedStruct<FAnimNextPassthroughSharedData>::Make(), INDEX_NONE, false, false);
77       Записывает в PreBlendInput значение PreBlendTraitStack->FindTrait(PreBlendPassThroughTraitName, GET_MEMBER_NAME_STRING_CHECKED(FAnimNextPassthroughSharedData, Input))
81     Объявляет — const FName CachePoseTraitName = LayerCreationContext.GraphController->AddTraitStruct(PreBlendTraitStack, TInstancedStruct<FUAFCachePoseTraitSharedData>::Make(), INDEX_NONE, false, false);
82     Если (CachePoseTraitName == NAME_None)
84       Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create Cache Pose trait."))
85       Возвращает nullptr
89   Если (PreBlendInput && PreBlendTraitStack)
92     Объявляет — const bool bLayerContentLinkCreated = LayerCreationContext.GraphController->AddLink(LayerCreationContext.LayerInputs[1], PreBlendInput, false);
93     Если (!bLayerContentLinkCreated)
95       Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to link between layer content output and pre-blend trait"))
96       Возвращает nullptr
100     Объявляет — URigVMPin* PreBlendTraitStackResult = PreBlendTraitStack->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextTraitStack, Result));
101     Записывает в LayerCreationContext.LayerInputs[1] значение PreBlendTraitStackResult
105 Объявляет — URigVMPin* ChildAInputPin = nullptr;
106 Объявляет — URigVMPin* ChildBInputPin = nullptr;
109 Обновляет LayerCreationContext.LastNodeLocation операцией += с FVector2D(500.0f, -150.0f)
110 Объявляет — URigVMUnitNode* BlendTraitStackNode = LayerCreationContext.GraphController->AddUnitNode(FRigUnit_AnimNextTraitStack::StaticStruct(), FRigVMStruct::ExecuteName, LayerCreationContext.LastNodeLocation, FString(), false);
111 Если (BlendTraitStackNode == nullptr)
113   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create trait stack for the layer default blend implementation."))
114   Возвращает nullptr
117 Объявляет — FName BlendBaseTraitName = NAME_None;
118 Объявляет — const bool bUsesPerBoneData = BlendMask || BlendProfile;
119 Если (BlendMode == EUAFLayerBlendMode::Additive)
121   Если (bUsesPerBoneData)
123     Объявляет — UE::UAF::FApplyAdditivePerBoneTraitSharedData DefaultAdditiveTraitData;
124     Записывает в DefaultAdditiveTraitData.Alpha значение LayerWeight
125     Записывает в DefaultAdditiveTraitData.BlendMask значение BlendMask
128     Записывает в BlendBaseTraitName значение LayerCreationContext.GraphController->AddTraitStruct(BlendTraitStackNode, TInstancedStruct<UE::UAF::FApplyAdditivePerBoneTraitSharedData>::Make(DefaultAdditiveTraitData), INDEX_NONE, false, false)
131     Записывает в ChildAInputPin значение BlendTraitStackNode->FindTrait(BlendBaseTraitName, GET_MEMBER_NAME_STRING_CHECKED(UE::UAF::FApplyAdditivePerBoneTraitSharedData, Base))
132     Записывает в ChildBInputPin значение BlendTraitStackNode->FindTrait(BlendBaseTraitName, GET_MEMBER_NAME_STRING_CHECKED(UE::UAF::FApplyAdditivePerBoneTraitSharedData, Additive))
134   Иначе
136     Объявляет — FAnimNextApplyAdditiveTraitSharedData DefaultAdditiveTraitData;
137     Записывает в DefaultAdditiveTraitData.Alpha значение LayerWeight
140     Записывает в BlendBaseTraitName значение LayerCreationContext.GraphController->AddTraitStruct(BlendTraitStackNode, TInstancedStruct<FAnimNextApplyAdditiveTraitSharedData>::Make(DefaultAdditiveTraitData), INDEX_NONE, false, false)
143     Записывает в ChildAInputPin значение BlendTraitStackNode->FindTrait(BlendBaseTraitName, GET_MEMBER_NAME_STRING_CHECKED(FAnimNextApplyAdditiveTraitSharedData, Base))
144     Записывает в ChildBInputPin значение BlendTraitStackNode->FindTrait(BlendBaseTraitName, GET_MEMBER_NAME_STRING_CHECKED(FAnimNextApplyAdditiveTraitSharedData, Additive))
147 Иначе
147   Если (BlendMode == EUAFLayerBlendMode::Blend)
149     Если (bUsesPerBoneData)
152       Объявляет — FUAFBlendLayerTraitSharedData DefaultTraitData;
153       Записывает в DefaultTraitData.BlendWeight значение LayerWeight
154       Записывает в DefaultTraitData.BlendMask значение BlendMask
155       Записывает в DefaultTraitData.bAlwaysUpdateChildBlend значение GetAlwaysUpdateChildren()
158       Записывает в BlendBaseTraitName значение LayerCreationContext.GraphController->AddTraitStruct(BlendTraitStackNode, TInstancedStruct<FUAFBlendLayerTraitSharedData>::Make(DefaultTraitData), INDEX_NONE, false, false)
161       Записывает в ChildAInputPin значение BlendTraitStackNode->FindTrait(BlendBaseTraitName, GET_MEMBER_NAME_STRING_CHECKED(FUAFBlendLayerTraitSharedData, ChildBase))
162       Записывает в ChildBInputPin значение BlendTraitStackNode->FindTrait(BlendBaseTraitName, GET_MEMBER_NAME_STRING_CHECKED(FUAFBlendLayerTraitSharedData, ChildBlend))
164     Иначе
167       Объявляет — FAnimNextBlendTwoWayTraitSharedData DefaultTraitData;
168       Записывает в DefaultTraitData.BlendWeight значение LayerWeight
169       Записывает в DefaultTraitData.bAlwaysUpdateChildren значение GetAlwaysUpdateChildren()
172       Записывает в BlendBaseTraitName значение LayerCreationContext.GraphController->AddTraitStruct(BlendTraitStackNode, TInstancedStruct<FAnimNextBlendTwoWayTraitSharedData>::Make(DefaultTraitData), INDEX_NONE, false, false)
175       Записывает в ChildAInputPin значение BlendTraitStackNode->FindTrait(BlendBaseTraitName, GET_MEMBER_NAME_STRING_CHECKED(FAnimNextBlendTwoWayTraitSharedData, ChildA))
176       Записывает в ChildBInputPin значение BlendTraitStackNode->FindTrait(BlendBaseTraitName, GET_MEMBER_NAME_STRING_CHECKED(FAnimNextBlendTwoWayTraitSharedData, ChildB))
179   Иначе
179     Если (BlendMode == EUAFLayerBlendMode::CacheOnly)
182       Записывает в BlendBaseTraitName значение LayerCreationContext.GraphController->AddTraitStruct(BlendTraitStackNode, TInstancedStruct<FAnimNextPassthroughSharedData>::Make(), INDEX_NONE, false, false)
184       Записывает в ChildAInputPin значение BlendTraitStackNode->FindTrait(BlendBaseTraitName, GET_MEMBER_NAME_STRING_CHECKED(FAnimNextPassthroughSharedData, Input))
187 Если (BlendBaseTraitName == NAME_None)
189   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create the base trait for the blend trait stack!"))
190   Возвращает nullptr
194 Если (const URigVMPin* TraitPin = BlendTraitStackNode->FindTrait(BlendBaseTraitName))
196   Вызывает LayerCreationContext.GraphController->SetPinExpansion(TraitPin->GetPinPath(), true, false)
202 Объявляет — UUAFLayerStack_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFLayerStack_EditorData>(LayerCreationContext.LayerStack.Get());
203 Объявляет — const int32 LayerIndex = EditorData->GetIndexForLayer(LayerCreationContext.Layer);
206 Объявляет — FUAFLayerProperties LayerProperties;
207 Записывает в LayerProperties.bLayerEnabled значение bLayerEnabled
208 Записывает в LayerProperties.DesiredLayerWeight значение LayerWeight
209 Записывает в LayerProperties.BlendInTime значение LayerBlendInTime
210 Записывает в LayerProperties.BlendOutTime значение LayerBlendOutTime
211 Записывает в LayerProperties.BlendCurve значение BlendCurve
212 Записывает в LayerProperties.BlendOption значение BlendOption
215 Объявляет — FUAFLayerDataProviderTraitSharedData DefaultTraitData;
216 Записывает в DefaultTraitData.LayerName значение LayerCreationContext.Layer->GetLayerName()
217 Записывает в DefaultTraitData.LayerIndex значение LayerIndex
218 Записывает в DefaultTraitData.bCreateCacheInput значение BlendMode == EUAFLayerBlendMode::CacheOnly
219 Записывает в DefaultTraitData.LayerStackPath значение FSoftObjectPath::ConstructFromObject(LayerCreationContext.LayerStack.Get()).ToString()
220 Записывает в DefaultTraitData.LayerProperties значение MoveTemp(LayerProperties)
222 Объявляет — const FName LayerDataProviderTraitName = LayerCreationContext.GraphController->AddTraitStruct(BlendTraitStackNode, TInstancedStruct<FUAFLayerDataProviderTraitSharedData>::Make(DefaultTraitData), INDEX_NONE, false, false);
223 Если (LayerDataProviderTraitName == NAME_None)
225   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Could not create the LayerDataProviderTrait."))
226   Возвращает nullptr
230 Объявляет — const URigVMPin* TraitPin = BlendTraitStackNode->FindTrait(LayerDataProviderTraitName);
231 Вызывает LayerCreationContext.GraphController->SetPinExpansion(TraitPin->GetPinPath(), true, false)
234 Если (BlendMode == EUAFLayerBlendMode::CacheOnly)
236   Записывает в ChildBInputPin значение BlendTraitStackNode->FindTrait(LayerDataProviderTraitName, GET_MEMBER_NAME_STRING_CHECKED(FUAFLayerDataProviderTraitSharedData, CacheOnlyInput))
242 Объявляет — const bool bLayerBaseInputLinkCreated = LayerCreationContext.GraphController->AddLink(LayerCreationContext.LayerInputs[0], ChildAInputPin, false);
244 Объявляет — const bool bLayerContentLinkCreated = LayerCreationContext.GraphController->AddLink(LayerCreationContext.LayerInputs[1], ChildBInputPin, false);
246 Если (!bLayerBaseInputLinkCreated || !bLayerContentLinkCreated)
248   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create links to blend trait!"))
249   Возвращает nullptr
252 Объявляет — URigVMPin* BlendTraitStackResult = BlendTraitStackNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextTraitStack, Result));
253 Если (BlendTraitStackResult == nullptr)
255   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to retrieve Result pin from trait stack"))
256   Возвращает nullptr
259 Возвращает BlendTraitStackResult
```

<a id="sym-347906"></a>

## FUAFDefaultBlendProvider::CreateLayerBlendWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerDefaultBlendProvider.cpp, строка 263 · function

```
TSharedRef<SWidget> FUAFDefaultBlendProvider::CreateLayerBlendWidget(UUAFLayer * InLayer)
```

AST · строки 263–267

```
265 Возвращает SNew(UE::UAF::Layering::SDefaultBlendProvider) .Layer(InLayer)
```

<a id="sym-347907"></a>

## FUAFDefaultBlendProvider::GetOverrideLayerBackground

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerDefaultBlendProvider.cpp, строка 269 · function

```
const FSlateBrush * FUAFDefaultBlendProvider::GetOverrideLayerBackground() const
```

AST · строки 269–278

```
271 Выбор ветви — switch (BlendMode)
273   Ветка EUAFLayerBlendMode::CacheOnly
274     Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.CacheOnlyBackground"))
275   Ветка default
276     Возвращает nullptr
```

<a id="sym-347908"></a>

## FUAFDefaultBlendProvider::GetOverrideIndicatorColor

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerDefaultBlendProvider.cpp, строка 280 · function

```
bool FUAFDefaultBlendProvider::GetOverrideIndicatorColor(FSlateColor & OutSlateColor) const
```

AST · строки 280–297

```
282 Выбор ветви — switch (BlendMode)
284   Ветка EUAFLayerBlendMode::Blend
285     Записывает в OutSlateColor значение FUAFLayeringStyle::Get().GetSlateColor("Layer.Colors.BlendIndictor")
286     Возвращает true
287   Ветка EUAFLayerBlendMode::Additive
288     Записывает в OutSlateColor значение FUAFLayeringStyle::Get().GetSlateColor("Layer.Colors.AdditiveIndictor")
289     Возвращает true
290   Ветка EUAFLayerBlendMode::CacheOnly
291     Записывает в OutSlateColor значение FUAFLayeringStyle::Get().GetSlateColor("Layer.Colors.CacheOnlyIndictor")
292     Возвращает true
293   Ветка EUAFLayerBlendMode::MAX
294   Ветка default
295     Возвращает false
```

<a id="sym-347909"></a>

## UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::IsValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerDefaultBlendProvider.cpp, строка 301 · function

```
bool UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::IsValid() const
```

AST · строки 301–304

```
303 Возвращает BlendProvider != nullptr && BlendProvider->IsValid()
```

<a id="sym-347910"></a>

## UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::GetBaseStructure

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerDefaultBlendProvider.cpp, строка 306 · function

```
const UStruct * UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::GetBaseStructure() const
```

Возвращает результат FUAFDefaultBlendProvider::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает FUAFDefaultBlendProvider::StaticStruct()
```

<a id="sym-347911"></a>

## UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::GetInstances

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFLayerDefaultBlendProvider.cpp, строка 311 · function

```
void UE::UAF::Layering::FDefaultLayerBlendStructureDataProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

AST · строки 311–322

```
313 Если (IsValid())
315   Объявляет — const bool bCompatibleStructType = BlendProvider->GetScriptStruct() == ExpectedBaseStructure;
316   Если (bCompatibleStructType)
318     Объявляет — uint8* Memory = BlendProvider->GetMutableMemory();
319     Вызывает OutInstances.Add(MakeShareable(new FStructOnScope(BlendProvider->GetScriptStruct(), Memory)))
```

<a id="sym-347912"></a>

## FUAFMontageProvider::CreateLayerContentTrait

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFMontageProvider.cpp, строка 20 · function

```
URigVMPin * FUAFMontageProvider::CreateLayerContentTrait(UE::UAF::Layering::FLayerCreationContext & LayerCreationContext)
```

AST · строки 20–78

```
22 Обновляет LayerCreationContext.LastNodeLocation операцией += с FVector2D(0.0f, 500.0f)
25 Объявляет — URigVMUnitNode* MontageTraitStackNode = LayerCreationContext.GraphController->AddUnitNode(FRigUnit_AnimNextTraitStack::StaticStruct(), FRigVMStruct::ExecuteName, LayerCreationContext.LastNodeLocation, FString(), false);
26 Если (MontageTraitStackNode == nullptr)
28   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create trait stack to host layer content."))
29   Возвращает nullptr
33 Объявляет — FUAFMontageTraitSharedData DataDefaults;
34 Записывает в DataDefaults.SlotName значение SlotName
35 Записывает в DataDefaults.bAlwaysUpdateSource значение bAlwaysUpdateSource
36 Записывает в DataDefaults.bDisableSynchronization значение bDisableSynchronization
38 Объявляет — const FName MontageTraitName = LayerCreationContext.GraphController->AddTraitStruct(MontageTraitStackNode, TInstancedStruct<FUAFMontageTraitSharedData>::Make(DataDefaults), INDEX_NONE, false, false);
39 Если (MontageTraitName.IsNone())
41   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create Montage Trait."))
42   Возвращает nullptr
46 Если (bAutoEnableLayerWithMontage || bAutoSetBlendTimesFromMontage)
48   Объявляет — FUAFMontageLayerTraitSharedData LayerDataDefaults;
49   Записывает в LayerDataDefaults.bAutoEnableLayer значение bAutoEnableLayerWithMontage
50   Записывает в LayerDataDefaults.bAutoSetBlendTimes значение bAutoSetBlendTimesFromMontage
51   Записывает в LayerDataDefaults.SlotName значение SlotName
52   Записывает в LayerDataDefaults.LayerName значение LayerCreationContext.Layer->GetLayerName()
53   Записывает в LayerDataDefaults.LayerStackPath значение FSoftObjectPath::ConstructFromObject(LayerCreationContext.LayerStack.Get()).ToString()
55   Объявляет — const FName MontageLayerTraitName = LayerCreationContext.GraphController->AddTraitStruct(MontageTraitStackNode, TInstancedStruct<FUAFMontageLayerTraitSharedData>::Make(LayerDataDefaults), INDEX_NONE, false, false);
56   Если (MontageLayerTraitName.IsNone())
58     Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to create Montage Layer Trait."))
59     Возвращает nullptr
62   Если (bAutoEnableLayerWithMontage && LayerCreationContext.Layer->IsLayerBlendProviderValid())
65     Вызывает LayerCreationContext.Layer->GetLayerBlendProvider().GetMutablePtr()->SetAlwaysUpdateChildren(true)
70 Объявляет — URigVMPin* BlendTraitStackResult = MontageTraitStackNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextTraitStack, Result));
71 Если (BlendTraitStackResult == nullptr)
73   Вызывает LayerCreationContext.CompileSettings.ReportError(TEXT("Failed to retrieve Result pin from trait stack"))
74   Возвращает nullptr
77 Возвращает BlendTraitStackResult
```

<a id="sym-347913"></a>

## FUAFMontageProvider::CreateLayerContentWidget

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFMontageProvider.cpp, строка 80 · function

```
TSharedRef<SWidget> FUAFMontageProvider::CreateLayerContentWidget(UUAFLayer * InLayer)
```

AST · строки 80–94

```
82 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SEditableTextBox) .ToolTipText(LOCTEXT("SlotNameLabel", "The name of the montage slot")) .Text(FText::FromName(SlotName)) .OnTextCommitted_Lambda([this](const FText& Val, ETextCommit::Type TextCommitType) { SlotName = FName(Val.ToString()); }) ]
```

<a id="sym-347914"></a>

## FUAFMontageProvider::CreateLayerContentWidget::__anon7c29ef100102

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Layers/UAFMontageProvider.cpp, строка 90 · function

```
FUAFMontageProvider::CreateLayerContentWidget::__anon7c29ef100102(const FText& Val, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [this]
91 Записывает в SlotName значение FName(Val.ToString())
```

<a id="sym-347915"></a>

## UUAFLayerStack_EditorData::UUAFLayerStack_EditorData

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 22 · function

```
UUAFLayerStack_EditorData::UUAFLayerStack_EditorData()
```

AST · строки 22–28

```
24 Если (GEditor)
26   Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-347916"></a>

## UUAFLayerStack_EditorData::~UUAFLayerStack_EditorData

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 30 · function

```
UUAFLayerStack_EditorData::~UUAFLayerStack_EditorData()
```

AST · строки 30–36

```
32 Если (GEditor)
34   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-347917"></a>

## UUAFLayerStack_EditorData::PostUndo

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 38 · function

```
void UUAFLayerStack_EditorData::PostUndo(bool bSuccess)
```

AST · строки 38–44

```
40 Если (bSuccess)
42   Вызывает BroadcastLayerStackChanged(EAnimNextEditorDataNotifType::UndoRedo, true)
```

<a id="sym-347918"></a>

## UUAFLayerStack_EditorData::PostRedo

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 46 · function

```
void UUAFLayerStack_EditorData::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает PostUndo(bSuccess)
```

<a id="sym-347919"></a>

## UUAFLayerStack_EditorData::OnPreCompileGetProgrammaticGraphs

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 51 · function

```
void UUAFLayerStack_EditorData::OnPreCompileGetProgrammaticGraphs(const FRigVMCompileSettings & InSettings,FAnimNextGetGraphCompileContext & OutCompileContext)
```

AST · строки 51–115

```
53 Вызывает Super::OnPreCompileGetProgrammaticGraphs(InSettings, OutCompileContext)
55 Если (UUAFLayerStack* LayerStack = UE::UAF::UncookedOnly::FUtils::GetAsset<UUAFLayerStack>(this))
58   Объявляет — URigVMGraph* Graph = NewObject<URigVMGraph>(this, NAME_None, RF_Transient);
59   Вызывает Graph->SetSchemaClass(UAnimNextAnimationGraphSchema::StaticClass())
62   Объявляет — UAnimNextController* Controller = CastChecked<UAnimNextController>(RigVMClient.GetOrCreateController(Graph));
65   Вызывает UE::UAF::UncookedOnly::FAnimGraphUtils::SetupAnimGraph(FRigUnit_AnimNextGraphRoot::DefaultEntryPoint, Controller, false)
67   Если (Controller->GetGraph()->GetNodes().Num() != 1)
69     Вызывает InSettings.ReportError(TEXT("Failed to setup UAFAnimGraph - Expected singular FRigUnit_AnimNextGraphRoot node"))
70     Завершает вызов без значения
73   Объявляет — URigVMNode* EntryNode = Controller->GetGraph()->GetNodes()[0];
74   Объявляет — URigVMPin* GraphResultPin = EntryNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_AnimNextGraphRoot, Result));
76   Объявляет — UE::UAF::Layering::FLayerCreationContext LayerCreationContext(InSettings);
77   Записывает в LayerCreationContext.LayerStack значение LayerStack
78   Записывает в LayerCreationContext.LastNodeLocation значение FVector2D::ZeroVector
79   Записывает в LayerCreationContext.GraphController значение Controller
81   Объявляет — URigVMPin* LayerOutputPin = nullptr;
82   Объявляет — const TArray<TObjectPtr<UUAFLayer>> AllLayers = GetAllLayers();
83   Перебор — for (UUAFLayer* LayerToCreate : AllLayers)
85     Если (!LayerToCreate || LayerToCreate->GetLayerState() == EUAFLayerState::Disabled)
87       Переходит к следующей итерации — continue;
90     Записывает в LayerOutputPin значение LayerToCreate->CreateLayerGraphContentTraits(LayerCreationContext)
91     Если (LayerOutputPin == nullptr)
93       Вызывает InSettings.ReportErrorf(TEXT("Failed to create Layer %s"), *LayerToCreate->GetLayerName().ToString())
94       Завершает вызов без значения
97     Записывает в LayerCreationContext.LayerInputs[0] значение LayerOutputPin
101   Обновляет LayerCreationContext.LastNodeLocation операцией += с FVector2D(500.0f, 0.0f)
102   Вызывает Controller->SetNodePosition(EntryNode, LayerCreationContext.LastNodeLocation, false)
105   Объявляет — const bool bLinkedResultNode = Controller->AddLink(LayerOutputPin, GraphResultPin, false);
106   Если (!bLinkedResultNode)
108     Вызывает InSettings.ReportError(TEXT("Failed to link final Layer and Graph Output pin"))
109     Завершает вызов без значения
112   Записывает в CreatedGraph значение Graph
113   Вызывает OutCompileContext.GetMutableProgrammaticGraphs().Add(Graph)
```

<a id="sym-347920"></a>

## UUAFLayerStack_EditorData::PostEditChangeChainProperty

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 117 · function

```
void UUAFLayerStack_EditorData::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 117–146

```
119 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
121 Объявляет — static const FString LayerPropertyString = GET_MEMBER_NAME_STRING_CHECKED(UUAFLayerStack_EditorData, Layers);
122 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetName() == LayerPropertyString)
125   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
127     Если (PropertyChangedEvent.PropertyChain.GetTail())
129       Если (const FProperty* const Property = PropertyChangedEvent.PropertyChain.GetTail()->GetValue())
131         Если (Property->GetName() == LayerPropertyString)
133           Объявляет — const int32 ChangedIndex = PropertyChangedEvent.GetArrayIndex(LayerPropertyString);
134           Если (Layers.IsValidIndex(ChangedIndex))
136             Вызывает OnLayerAdded(Layers[ChangedIndex])
137             Завершает вызов без значения
144   Вызывает NotifyLayerLayoutChanged()
```

<a id="sym-347921"></a>

## UUAFLayerStack_EditorData::OnLayerAdded

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 148 · function

```
void UUAFLayerStack_EditorData::OnLayerAdded(const TObjectPtr<UUAFLayer> NewLayer)
```

AST · строки 148–155

```
150 Если (NewLayer)
152   Вызывает NewLayer->RenameLayer(GetUniqueNameForLayer(NewLayer))
153   Вызывает BroadcastLayerStackChanged(EAnimNextEditorDataNotifType::PropertyChanged, true)
```

<a id="sym-347922"></a>

## UUAFLayerStack_EditorData::NotifyLayerLayoutChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 157 · function

```
void UUAFLayerStack_EditorData::NotifyLayerLayoutChanged() const
```

Передаёт управление OnLayerLayoutChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает OnLayerLayoutChanged.Broadcast()
```

<a id="sym-347923"></a>

## UUAFLayerStack_EditorData::GetAllLayers

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 162 · function

```
TArray<TObjectPtr<UUAFLayer>> UUAFLayerStack_EditorData::GetAllLayers() const
```

AST · строки 162–169

```
164 Объявляет — TArray<TObjectPtr<UUAFLayer>> AllLayers;
165 Вызывает AllLayers.Add(BaseLayer)
166 Вызывает AllLayers.Append(Layers)
168 Возвращает MoveTemp(AllLayers)
```

<a id="sym-347924"></a>

## UUAFLayerStack_EditorData::MoveLayerUp

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 171 · function

```
void UUAFLayerStack_EditorData::MoveLayerUp(const TObjectPtr<UUAFLayer> LayerToMove)
```

AST · строки 171–199

```
173 Объявляет — const int32 SourceLayerIndex = Layers.Find(LayerToMove);
174 Если (SourceLayerIndex == INDEX_NONE)
177   Завершает вызов без значения
180 Если (LayerToMove == BaseLayer)
183   Завершает вызов без значения
186 Если (SourceLayerIndex == 0)
189   Завершает вызов без значения
192 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveLayerUpAction", "Move Layer Up"));
193 Вызывает Modify()
195 Объявляет — const int32 TargetIndex = SourceLayerIndex - 1;
196 Вызывает Layers.Swap(SourceLayerIndex, TargetIndex)
198 Вызывает BroadcastLayerStackChanged(EAnimNextEditorDataNotifType::PropertyChanged, true)
```

<a id="sym-347925"></a>

## UUAFLayerStack_EditorData::MoveLayerDown

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 201 · function

```
void UUAFLayerStack_EditorData::MoveLayerDown(const TObjectPtr<UUAFLayer> LayerToMove)
```

AST · строки 201–229

```
203 Объявляет — const int32 SourceLayerIndex = Layers.Find(LayerToMove);
204 Если (SourceLayerIndex == INDEX_NONE)
207   Завершает вызов без значения
210 Если (LayerToMove == BaseLayer)
213   Завершает вызов без значения
216 Если (SourceLayerIndex == Layers.Num() -1)
219   Завершает вызов без значения
222 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveLayerDownAction", "Move Layer Down"));
223 Вызывает Modify()
225 Объявляет — const int32 TargetIndex = SourceLayerIndex + 1;
226 Вызывает Layers.Swap(SourceLayerIndex, TargetIndex)
228 Вызывает BroadcastLayerStackChanged(EAnimNextEditorDataNotifType::PropertyChanged, true)
```

<a id="sym-347926"></a>

## UUAFLayerStack_EditorData::RemoveLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 231 · function

```
void UUAFLayerStack_EditorData::RemoveLayer(const TObjectPtr<UUAFLayer> LayerToDelete)
```

AST · строки 231–248

```
233 Если (LayerToDelete)
235   Если (LayerToDelete == BaseLayer)
238     Завершает вызов без значения
241   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteLayerAction", "Delete Layer"));
242   Вызывает Modify()
244   Вызывает Layers.Remove(LayerToDelete)
246   Вызывает BroadcastLayerStackChanged(EAnimNextEditorDataNotifType::PropertyChanged, true)
```

<a id="sym-347927"></a>

## UUAFLayerStack_EditorData::SetLayerState

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 250 · function

```
void UUAFLayerStack_EditorData::SetLayerState(const TObjectPtr<UUAFLayer> Layer,EUAFLayerState LayerState)
```

AST · строки 250–262

```
252 Если (!Layer)
254   Завершает вызов без значения
257 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetLayerStateAction", "Set Layer State"));
258 Вызывает Modify()
260 Вызывает Layer->SetLayerState(LayerState)
261 Вызывает BroadcastModified(EAnimNextEditorDataNotifType::PropertyChanged, this)
```

<a id="sym-347928"></a>

## UUAFLayerStack_EditorData::SelectLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 264 · function

```
void UUAFLayerStack_EditorData::SelectLayer(const TObjectPtr<UUAFLayer> Layer) const
```

Передаёт управление OnLayerSelectionChanged.Broadcast с аргументами Layer. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает OnLayerSelectionChanged.Broadcast(Layer)
```

<a id="sym-347929"></a>

## UUAFLayerStack_EditorData::ClearSelectedLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 269 · function

```
void UUAFLayerStack_EditorData::ClearSelectedLayer() const
```

Передаёт управление OnLayerSelectionChanged.Broadcast с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает OnLayerSelectionChanged.Broadcast(nullptr)
```

<a id="sym-347930"></a>

## UUAFLayerStack_EditorData::GetIndexForLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 274 · function

```
int32 UUAFLayerStack_EditorData::GetIndexForLayer(const TObjectPtr<UUAFLayer> InLayer,const UE::UAF::Layering::EBaseLayerInclusion IncludeBaseLayer) const
```

AST · строки 274–294

```
276 Выбор ветви — switch (IncludeBaseLayer)
278   Ветка UE::UAF::Layering::EBaseLayerInclusion::Include
280     Если (InLayer == BaseLayer)
282       Возвращает 0
285     Объявляет — const int32 LayerIndex = Layers.Find(InLayer);
286     Возвращает LayerIndex == INDEX_NONE ? INDEX_NONE : LayerIndex + 1
288   Ветка UE::UAF::Layering::EBaseLayerInclusion::Exclude
289     Возвращает Layers.Find(InLayer)
290   Ветка default
292     Возвращает INDEX_NONE
```

<a id="sym-347931"></a>

## UUAFLayerStack_EditorData::GetNumLayers

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 297 · function

```
int32 UUAFLayerStack_EditorData::GetNumLayers(const UE::UAF::Layering::EBaseLayerInclusion IncludeBaseLayer) const
```

AST · строки 297–309

```
299 Выбор ветви — switch (IncludeBaseLayer)
301   Ветка UE::UAF::Layering::EBaseLayerInclusion::Include
302     Возвращает GetAllLayers().Num()
303   Ветка UE::UAF::Layering::EBaseLayerInclusion::Exclude
304     Возвращает Layers.Num()
305   Ветка default
307     Возвращает INDEX_NONE
```

<a id="sym-347932"></a>

## UUAFLayerStack_EditorData::IsBaseLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 311 · function

```
bool UUAFLayerStack_EditorData::IsBaseLayer(const TObjectPtr<UUAFLayer> InLayer) const
```

AST · строки 311–315

```
313 Объявляет — const int32 LayerIndex = GetIndexForLayer(InLayer);
314 Возвращает LayerIndex == 0
```

<a id="sym-347933"></a>

## UUAFLayerStack_EditorData::IsLastLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 317 · function

```
bool UUAFLayerStack_EditorData::IsLastLayer(const TObjectPtr<UUAFLayer> InLayer) const
```

AST · строки 317–321

```
319 Объявляет — const int32 LayerIndex = GetIndexForLayer(InLayer);
320 Возвращает LayerIndex == GetAllLayers().Num() - 1
```

<a id="sym-347934"></a>

## UUAFLayerStack_EditorData::IsLayerNameValid

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 323 · function

```
bool UUAFLayerStack_EditorData::IsLayerNameValid(const TObjectPtr<const UUAFLayer> InLayer,const FName NewLayerName) const
```

AST · строки 323–351

```
326 Если (NewLayerName == NAME_None)
328   Возвращает false
332 Если (InLayer && InLayer->GetLayerName() == NewLayerName)
334   Возвращает true
338 Перебор — for (const UUAFLayer* Layer : GetAllLayers())
340   Если (!Layer || Layer == InLayer)
342     Переходит к следующей итерации — continue;
345   Если (Layer->GetLayerName() == NewLayerName)
347     Возвращает false
350 Возвращает true
```

<a id="sym-347935"></a>

## UUAFLayerStack_EditorData::GetUniqueNameForLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 353 · function

```
FName UUAFLayerStack_EditorData::GetUniqueNameForLayer(const TObjectPtr<UUAFLayer> InLayer) const
```

AST · строки 353–384

```
355 Если (!InLayer)
357   Возвращает NAME_None
361 Если (IsLayerNameValid(InLayer, InLayer->GetLayerName()))
363   Возвращает InLayer->GetLayerName()
367 Объявляет — int32 LayerIndex = GetIndexForLayer(InLayer);
368 Если (LayerIndex == INDEX_NONE)
371   Записывает в LayerIndex значение GetAllLayers().Num()
374 Объявляет — static const FText LayerPrefix = LOCTEXT("LayerNamePrefix", "Layer");
375 Объявляет — FName NewLayerName = FName(FString::Printf(TEXT("%s%d"), *LayerPrefix.ToString(), LayerIndex));
376 Объявляет — int32 IterationIndex = 0;
377 Цикл с условием — while (!IsLayerNameValid(InLayer, NewLayerName))
379   Записывает в NewLayerName значение FName(FString::Printf(TEXT("%s%d_%d"), *LayerPrefix.ToString(), LayerIndex, IterationIndex))
380   Операция — ++IterationIndex
383 Возвращает NewLayerName
```

<a id="sym-347936"></a>

## UUAFLayerStack_EditorData::MoveLayerToIndex

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 386 · function

```
void UUAFLayerStack_EditorData::MoveLayerToIndex(const TObjectPtr<UUAFLayer> LayerToMove,int32 NewLayerIndex)
```

AST · строки 386–423

```
388 Если (LayerToMove && !Layers.IsEmpty())
390   Записывает в NewLayerIndex значение FMath::Clamp(NewLayerIndex, 0, Layers.Num() - 1)
391   Объявляет — int32 OriginalLayerIndex = GetIndexForLayer(LayerToMove, UE::UAF::Layering::EBaseLayerInclusion::Exclude);
392   Если (OriginalLayerIndex == NewLayerIndex || OriginalLayerIndex == INDEX_NONE)
394     Завершает вызов без значения
397   Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveLayerToIndexAction", "Move Layer to Index"));
398   Вызывает Modify()
400   Если (NewLayerIndex > OriginalLayerIndex)
402     Обновляет NewLayerIndex операцией += с 1
404   Иначе
406     Обновляет OriginalLayerIndex операцией += с 1
409   Если (NewLayerIndex > Layers.Num())
411     Вызывает Layers.AddZeroed()
413   Иначе
415     Вызывает Layers.InsertZeroed(NewLayerIndex)
418   Вызывает Layers.Swap(NewLayerIndex, OriginalLayerIndex)
419   Вызывает Layers.RemoveAt(OriginalLayerIndex)
421   Вызывает BroadcastLayerStackChanged(EAnimNextEditorDataNotifType::PropertyChanged, true)
```

<a id="sym-347937"></a>

## UUAFLayerStack_EditorData::AddDefaultAssetBasedLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 425 · function

```
TObjectPtr<UUAFLayer> UUAFLayerStack_EditorData::AddDefaultAssetBasedLayer(const FAssetData & InAsset)
```

AST · строки 425–453

```
427 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddLayerAction", "Add Layer"));
428 Вызывает Modify()
430 Объявляет — UUAFLayer* NewLayer = NewObject<UUAFLayer>(this);
431 Если (!NewLayer)
433   Вызывает UE_LOGF(LogAnimation, Error, "UUAFLayerStack_EditorData::AddDefaultAssetBasedLayer: Failed to create a new layer!")
434   Возвращает nullptr
437 Объявляет — const int32 NewLayerIndex = Layers.Add(NewLayer);
438 Если (NewLayerIndex == INDEX_NONE)
440   Вызывает UE_LOGF(LogAnimation, Error, " UUAFLayerStack_EditorData::AddDefaultAssetBasedLayer: Failed to add new layer to layer array")
441   Возвращает nullptr
444 Объявляет — FUAFLayerAssetProvider NewContentProvider;
445 Вызывает NewContentProvider.SetLayerAsset(InAsset.GetAsset())
447 Вызывает NewLayer->SetLayerContentProvider(TInstancedStruct<FUAFLayerAssetProvider>::Make(NewContentProvider))
448 Вызывает NewLayer->SetLayerBlendProvider(TInstancedStruct<FUAFDefaultBlendProvider>::Make())
450 Вызывает OnLayerAdded(NewLayer)
452 Возвращает NewLayer
```

<a id="sym-347938"></a>

## UUAFLayerStack_EditorData::BroadcastLayerStackChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 455 · function

```
void UUAFLayerStack_EditorData::BroadcastLayerStackChanged(EAnimNextEditorDataNotifType InType,bool bRefreshUI)
```

AST · строки 455–462

```
457 Вызывает BroadcastModified(InType, this)
458 Если (bRefreshUI)
460   Вызывает NotifyLayerLayoutChanged()
```

<a id="sym-347939"></a>

## UUAFLayerStack_EditorData::Initialize

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 464 · function

```
void UUAFLayerStack_EditorData::Initialize(bool bRecompileVM)
```

AST · строки 464–473

```
466 Вызывает Super::Initialize(bRecompileVM)
468 Если (BaseLayer == nullptr)
470   Записывает в BaseLayer значение NewObject<UUAFBaseLayer>(this)
471   Вызывает OnLayerAdded(BaseLayer)
```

<a id="sym-347940"></a>

## UUAFLayerStack_EditorData::GetAssetUserDataClass

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 475 · function

```
TSubclassOf<UAssetUserData> UUAFLayerStack_EditorData::GetAssetUserDataClass() const
```

Возвращает результат UUAFLayerStackWorkspaceAssetUserData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает UUAFLayerStackWorkspaceAssetUserData::StaticClass()
```

<a id="sym-347941"></a>

## UUAFLayerStack_EditorData::GetEntryClasses

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayerStack_EditorData.cpp, строка 480 · function

```
TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> UUAFLayerStack_EditorData::GetEntryClasses() const
```

AST · строки 480–490

```
482 Объявляет — static const TSubclassOf<UUAFRigVMAssetEntry> Classes[] = { UAnimNextVariableEntry::StaticClass(), UAnimNextAnimationGraphEntry::StaticClass(), UUAFSharedVariablesEntry::StaticClass(), };
489 Возвращает Classes
```

<a id="sym-347942"></a>

## FUAFLayeringStyle::Get

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayeringStyle.cpp, строка 11 · function

```
FUAFLayeringStyle & FUAFLayeringStyle::Get()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FUAFLayeringStyle Instance;
14 Возвращает Instance
```

<a id="sym-347943"></a>

## FUAFLayeringStyle::FUAFLayeringStyle

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayeringStyle.cpp, строка 17 · function

```
FUAFLayeringStyle::FUAFLayeringStyle()
```

AST · строки 17–91

```
18 Инициализирует — : FSlateStyleSet(TEXT("UAFLayeringStyle"))
20 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
21 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
23 Вызывает Set("Layer.Colors.BlendIndictor", FSlateColor(FColor(112, 214, 255)))
24 Вызывает Set("Layer.Colors.AdditiveIndictor", FSlateColor(FColor(255, 112, 166)))
25 Вызывает Set("Layer.Colors.CacheOnlyIndictor", FSlateColor(FLinearColor(0.1f, 0.1f, 0.1f)))
27 Вызывает Set("LayerStack.OuterBorder", new FSlateRoundedBoxBrush(FStyleColors::Panel.GetSpecifiedColor(), 25.0f))
28 Вызывает Set("LayerStack.InnerBorder", new FSlateRoundedBoxBrush(FStyleColors::Background.GetSpecifiedColor(), 10.0f))
29 Вызывает Set("Layer.Background", new FSlateRoundedBoxBrush(FStyleColors::Panel.GetSpecifiedColor(), 10.0f))
30 Вызывает Set("Layer.DisabledBackground", new FSlateRoundedBoxBrush(FStyleColors::Recessed.GetSpecifiedColor(), 10.0f))
32 Вызывает Set("Layer.WhiteBackground", new FSlateRoundedBoxBrush(FLinearColor::White, 5.0f))
33 Вызывает Set("Layer.AdvancedSettingsBackground", new FSlateRoundedBoxBrush(FStyleColors::Recessed.GetSpecifiedColor(), FVector4(0.0f, 0.0f, 10.0f, 10.0f)))
34 Вызывает Set("Layer.SelectedLayer", new FSlateRoundedBoxBrush(FLinearColor(0.5f, 0.3f, 0.8f), 5.0f))
35 Вызывает Set("Layer.DraggedLayerBackground", new FSlateBoxBrush(NAME_None,FMargin(10.0f, 10.0f), FStyleColors::Recessed.GetSpecifiedColor()))
37 Вызывает Set("LayerStack.MiddleBackground", new FSlateRoundedBoxBrush(FStyleColors::AccentGray.GetSpecifiedColor(), 10.0f))
39 Вызывает Set("LayerStack.ListView", FTableViewStyle() .SetBackgroundBrush(FSlateNoResource()))
42 Вызывает Set("AddLayerButton", FButtonStyle() .SetNormal(FSlateNoResource()) .SetHovered(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.15f), 4.0f)) .SetPressed(FSlateRoundedBoxBrush(FLinearColor(1, 1, 1, 0.25f), 4.0f)) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0)))
49 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
50 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
51 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
53 Вызывает Set("LayerStack.ListViewRow", FTableRowStyle() .SetEvenRowBackgroundBrush(FSlateNoResource()) .SetEvenRowBackgroundHoveredBrush(FSlateNoResource()) .SetOddRowBackgroundBrush(FSlateNoResource()) .SetOddRowBackgroundHoveredBrush(FSlateNoResource()) .SetActiveHighlightedBrush(FSlateNoResource()) .SetActiveBrush(FSlateRoundedBoxBrush(FStyleColors::AccentBlue.GetSpecifiedColor(), 10.0f)) .SetActiveHoveredBrush(FSlateRoundedBoxBrush(FStyleColors::AccentBlue.GetSpecifiedColor(), 10.0f)) .SetSelectorFocusedBrush(FSlateNoResource()) .SetInactiveHighlightedBrush(FSlateNoResource()) .SetInactiveBrush(FSlateRoundedBoxBrush(FStyleColors::AccentBlue.GetSpecifiedColor(), 10.0f)) .SetInactiveHoveredBrush(FSlateRoundedBoxBrush(FStyleColors::AccentBlue.GetSpecifiedColor(), 10.0f)) .SetDropIndicator_Above(CORE_BOX_BRUSH("Common/DropZoneIndicator_Above", FMargin(10.0f / 16.0f, 10.0f / 16.0f, 0, 0), FStyleColors::AccentOrange.GetSpecifiedColor())) .SetDropIndicator_Onto(CORE_BOX_BRUSH("Common/DropZoneIndicator_Onto", FMargin(4.0f / 16.0f), FStyleColors::AccentOrange.GetSpecifiedColor())) .SetDropIndicator_Below(CORE_BOX_BRUSH("Common/DropZoneIndicator_Below", FMargin(10.0f / 16.0f, 0, 0, 10.0f / 16.0f), FStyleColors::AccentOrange.GetSpecifiedColor())) )
70 Вызывает Set("ClassIcon.UAFLayerStack", new IMAGE_BRUSH("Icons/layers_16x", Icon16x16))
71 Вызывает Set("ClassIcon.UAFLayer", new IMAGE_BRUSH("Icons/layer_16x", Icon16x16))
73 Вызывает Set("Layer.VisibleLayerIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/visible", Icon16x16))
74 Вызывает Set("Layer.DisabledLayerIcon", new IMAGE_BRUSH("Icons/SourceControlOff_16x", Icon16x16))
75 Вызывает Set("Layer.NoPreviewLayerIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/hidden", Icon16x16))
77 Вызывает Set("Layer.ExpandAdvancedSettingsIcon", new IMAGE_BRUSH("Common/DownArrow", Icon16x16))
78 Вызывает Set("Layer.CloseAdvancedSettingsIcon", new IMAGE_BRUSH("Common/UpArrow", Icon16x16))
80 Вызывает Set("Layer.AddLayerIcon", new IMAGE_BRUSH("Icons/icon_levels_addlayer_16x", Icon16x16))
82 Вызывает Set("Layer.PoseIconBig", new IMAGE_BRUSH_SVG("Starship/AnimationBlueprintEditor/AnimationGraphPose", Icon32x32))
83 Вызывает Set("Layer.PoseIconSmall", new IMAGE_BRUSH_SVG("Starship/AnimationBlueprintEditor/AnimationGraphPose", Icon16x16))
85 Вызывает Set("Layer.LODThreshold", new IMAGE_BRUSH("DynamicMaterial/Icons/EditorIcons/MaskToggle_16x", Icon16x16))
87 Вызывает Set("Layer.CacheOnlyBackground", new IMAGE_BRUSH("/Graph/GraphPanel_StripesBackground", Icon64x64, FLinearColor(0.12f, 0.12f, 0.12f, 0.3f), ESlateBrushTileType::Both ))
88 Вызывает Set("Layer.AddLayerBackground", new BORDER_BRUSH("/Icons/UMG/ToggleOutlines", FMargin(4.0f/16.0f), FLinearColor::White))
90 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-347944"></a>

## FUAFLayeringStyle::~FUAFLayeringStyle

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayeringStyle.cpp, строка 93 · function

```
FUAFLayeringStyle::~FUAFLayeringStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-347945"></a>

## UE::UAF::Layering::FUAFLayeringUncookedOnlyModule::StartupModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayeringUncookedOnlyModule.cpp, строка 9 · function

```
void UE::UAF::Layering::FUAFLayeringUncookedOnlyModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-347946"></a>

## UE::UAF::Layering::FUAFLayeringUncookedOnlyModule::ShutdownModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayeringUncookedOnlyModule.cpp, строка 13 · function

```
void UE::UAF::Layering::FUAFLayeringUncookedOnlyModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-347947"></a>

## UE::UAF::Layering::FUAFLayeringUncookedOnlyModule::StartupModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayeringUncookedOnlyModule.h, строка 14 · prototype

```
void UE::UAF::Layering::FUAFLayeringUncookedOnlyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347945)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-347948"></a>

## UE::UAF::Layering::FUAFLayeringUncookedOnlyModule::ShutdownModule

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/UAFLayeringUncookedOnlyModule.h, строка 15 · prototype

```
void UE::UAF::Layering::FUAFLayeringUncookedOnlyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0348.md#sym-347946)

<a id="sym-347949"></a>

## UE::UAF::Layering::FLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/LayerDragDropOp.h, строка 20 · function

```
UE::UAF::Layering::FLayerDragDropOp::DRAG_DROP_OPERATOR_TYPE(FLayerDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 20–30

```
24 Объявляет — TSharedRef<FLayerDragDropOp> Operation = MakeShared<FLayerDragDropOp>();
25 Записывает в Operation->DraggedLayer значение InLayer
27 Вызывает Operation->Construct()
29 Возвращает Operation
```

<a id="sym-347950"></a>

## UE::UAF::Layering::FLayerDragDropOp::GetDefaultDecorator

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/LayerDragDropOp.h, строка 32 · function

```
TSharedPtr<SWidget> UE::UAF::Layering::FLayerDragDropOp::GetDefaultDecorator() const
```

AST · строки 32–60

```
34 Возвращает SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.DraggedLayerBackground"))) .Padding(10.0f) [ SNew(SBorder) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.Background"))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(20.0f, 10.0f) [ SNew(STextBlock) .Text_Lambda([this]() { return DraggedLayer.IsValid() ? FText::FromName(DraggedLayer->GetLayerName()) : LOCTEXT("InvalidDraggedLayerLabel", "Invalid Layer"); }) ] ] ] ]
```

<a id="sym-347951"></a>

## UE::UAF::Layering::FLayerDragDropOp::GetDefaultDecorator::__anon5fd346590102

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/LayerDragDropOp.h, строка 53 · function

```
UE::UAF::Layering::FLayerDragDropOp::GetDefaultDecorator::__anon5fd346590102()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Возвращает DraggedLayer.IsValid() ? FText::FromName(DraggedLayer->GetLayerName()) : LOCTEXT("InvalidDraggedLayerLabel", "Invalid Layer")
```

<a id="sym-347952"></a>

## UE::UAF::Layering::SDefaultBlendProvider::Construct

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SDefaultBlendProvider.cpp, строка 21 · function

```
void UE::UAF::Layering::SDefaultBlendProvider::Construct(const FArguments & InArgs)
```

AST · строки 21–172

```
23 Записывает в WeakLayer значение InArgs._Layer
24 Если (!ensureMsgf(WeakLayer.IsValid(), TEXT("Tried to create a SDefaultBlendProvider without a valid Layer")))
26   Завершает вызов без значения
29 Объявляет — FSinglePropertyParams DefaultPropertyArgs;
30 Записывает в DefaultPropertyArgs.NamePlacement значение EPropertyNamePlacement::Hidden
31 Записывает в DefaultPropertyArgs.bHideResetToDefault значение true
32 Записывает в DefaultPropertyArgs.bHideAssetThumbnail значение true
33 Записывает в DefaultPropertyArgs.NotifyHook значение this
35 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
36 Объявляет — TSharedRef<FDefaultLayerBlendStructureDataProvider> LayerBlendDataProvider = MakeShared<FDefaultLayerBlendStructureDataProvider>(&WeakLayer->GetLayerBlendProvider());
39 Объявляет — TSharedPtr<ISinglePropertyView> LayerBlendModePropertyView = PropertyEditorModule.CreateSingleProperty(LayerBlendDataProvider, GET_MEMBER_NAME_CHECKED(FUAFDefaultBlendProvider, BlendMode), DefaultPropertyArgs);
40 Объявляет — TSharedPtr<ISinglePropertyView> LayerWeightPropertyView = PropertyEditorModule.CreateSingleProperty(LayerBlendDataProvider, GET_MEMBER_NAME_CHECKED(FUAFDefaultBlendProvider, LayerWeight), DefaultPropertyArgs);
41 Если (LayerWeightPropertyView)
43   Вызывает LayerWeightPropertyView->SetToolTipText(LOCTEXT("LayerWeightTooltip", "The weight to use to apply this layer. 0 == this layer won't get applied at all, 1 == 100% of the layer gets applied"))
46 Объявляет — TSharedPtr<ISinglePropertyView> LayerMaskPropertyView = PropertyEditorModule.CreateSingleProperty(LayerBlendDataProvider, GET_MEMBER_NAME_CHECKED(FUAFDefaultBlendProvider, BlendMask), DefaultPropertyArgs);
47 Если (LayerMaskPropertyView)
49   Вызывает LayerMaskPropertyView->SetToolTipText(LOCTEXT("BlendMaskToolTip", "An optional blend mask to apply when blending this layers pose result with the previous layers pose"))
52 Объявляет — TSharedPtr<ISinglePropertyView> BlendCurvePropertyView = PropertyEditorModule.CreateSingleProperty(LayerBlendDataProvider, GET_MEMBER_NAME_CHECKED(FUAFDefaultBlendProvider, BlendCurve), DefaultPropertyArgs);
53 Если (BlendCurvePropertyView)
55   Вызывает BlendCurvePropertyView->SetToolTipText(LOCTEXT("BlendCurveToolTip", "The custom blend curve to use when blending this layer in or out"))
59 Записывает в DefaultPropertyArgs.NamePlacement значение EPropertyNamePlacement::Left
60 Объявляет — TSharedPtr<ISinglePropertyView> LayerEnabledPropertyView = PropertyEditorModule.CreateSingleProperty(LayerBlendDataProvider, GET_MEMBER_NAME_CHECKED(FUAFDefaultBlendProvider, bLayerEnabled), DefaultPropertyArgs);
61 Объявляет — TSharedPtr<ISinglePropertyView> LayerBlendInTimePropertyView = PropertyEditorModule.CreateSingleProperty(LayerBlendDataProvider, GET_MEMBER_NAME_CHECKED(FUAFDefaultBlendProvider, LayerBlendInTime), DefaultPropertyArgs);
62 Объявляет — TSharedPtr<ISinglePropertyView> LayerBlendOutTimePropertyView = PropertyEditorModule.CreateSingleProperty(LayerBlendDataProvider, GET_MEMBER_NAME_CHECKED(FUAFDefaultBlendProvider, LayerBlendOutTime), DefaultPropertyArgs);
64 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) + SSplitter::Slot() .Value(0.3f) [ SNew(SBox) .Padding(10.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("BlendModeLabel", "Blend Mode")) .ToolTipText(LOCTEXT("BlendModeLabelToolTip", "The blend mode this layer uses to blend its result with the pose result of the previous layer")) ] + SVerticalBox::Slot() .Padding(0.0f, 2.0f) [ LayerBlendModePropertyView ? LayerBlendModePropertyView.ToSharedRef() : SNullWidget::NullWidget ] + SVerticalBox::Slot() .Padding(0.0f, 2.0f) [ LayerMaskPropertyView ? LayerMaskPropertyView.ToSharedRef() : SNullWidget::NullWidget ] ] ] + SSplitter::Slot() .Value(0.3f) [ SNew(SBox) .Padding(10.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("WeightLabel", "Weight")) .ToolTipText(LOCTEXT("LayerWeightLabelTooltip", "The weight to use to apply this layer. 0 == this layer won't get applied at all, 1 == 100% of the layer gets applied")) ] + SVerticalBox::Slot() .Padding(0.0f, 2.0f) [ LayerWeightPropertyView ? LayerWeightPropertyView.ToSharedRef() : SNullWidget::NullWidget ] + SVerticalBox::Slot() .Padding(5.0f, 2.0f) [ SNew(SEditableTextBox) .Text(FText::FromString(TEXT("Layer Debug Weight"))) .IsEnabled(false) ] ] ] + SSplitter::Slot() .Value(0.4f) [ SNew(SBox) .Padding(10.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("BlendSettingLabel", "Blend Settings")) .ToolTipText(LOCTEXT("BlendSettingLabelTooltip", "These settings drive the discrete blend when a layer gets dynamically enabled or disabled during runtime")) ] + SVerticalBox::Slot() .Padding(0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ LayerEnabledPropertyView ? LayerEnabledPropertyView.ToSharedRef() : SNullWidget::NullWidget ] + SHorizontalBox::Slot() [ BlendCurvePropertyView ? BlendCurvePropertyView.ToSharedRef() : SNullWidget::NullWidget ] ] + SVerticalBox::Slot() .Padding(0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ LayerBlendInTimePropertyView ? LayerBlendInTimePropertyView.ToSharedRef() : SNullWidget::NullWidget ] + SHorizontalBox::Slot() [ LayerBlendOutTimePropertyView ? LayerBlendOutTimePropertyView.ToSharedRef() : SNullWidget::NullWidget ] ] ] ] ]
```

<a id="sym-347953"></a>

## UE::UAF::Layering::SDefaultBlendProvider::NotifyPreChange

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SDefaultBlendProvider.cpp, строка 174 · function

```
void UE::UAF::Layering::SDefaultBlendProvider::NotifyPreChange(class FEditPropertyChain * PropertyAboutToChange)
```

AST · строки 174–180

```
176 Если (WeakLayer.IsValid())
178   Вызывает WeakLayer->Modify()
```

<a id="sym-347954"></a>

## UE::UAF::Layering::SDefaultBlendProvider::NotifyPostChange

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SDefaultBlendProvider.cpp, строка 182 · function

```
void UE::UAF::Layering::SDefaultBlendProvider::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

AST · строки 182–188

```
184 Если (WeakLayer.IsValid())
186   Вызывает WeakLayer->BroadcastModified(EAnimNextEditorDataNotifType::PropertyChanged)
```

<a id="sym-347955"></a>

## UE::UAF::Layering::SLayer::Construct

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 25 · function

```
void UE::UAF::Layering::SLayer::Construct(const FArguments & InArgs)
```

AST · строки 25–376

```
27 Записывает в Layer значение InArgs._Layer
28 Вызывает ensure(Layer.IsValid())
30 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(this, &SLayer::GetBackgroundBrush) [ SNew(SBorder) .BorderImage(this, &SLayer::GetBackgroundOverlayBrush) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MaxWidth(5.0f) .Padding(10.0f) [ SNew(SBorder) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.WhiteBackground"))) .BorderBackgroundColor(this, &SLayer::GetIndicatorColor) .ToolTipText(LOCTEXT("ColorIndicatorTooltip", "The color indicator for this layer, signifying what operations this layer performs")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ // Grabber Button for drag and drop SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Cursor(EMouseCursor::GrabHand) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(8.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("VerticalBoxDragIndicatorShort")) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ // Visibility button SNew(SButton) .ContentPadding(FMargin(5.0f)) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText_Lambda([this]() -> FText { if (Layer.IsValid()) { switch (Layer->GetLayerState()) { case EUAFLayerState::Enabled: return LOCTEXT("LayerVisibilityTooltip_DisablePreview", "Disable this layer for preview. It will still be enabled at runtime."); case EUAFLayerState::PreviewDisabled: return LOCTEXT("LayerVisibilityTooltip_EnablePreview", "Enable this layer for preview."); case EUAFLayerState::Disabled: return LOCTEXT("LayerVisibilityTooltip_Disabled", "This layer is currently disabled for preview and runtime."); default: return FText(); } } return FText(); }) .OnClicked_Lambda([this]() -> FReply { if (Layer.IsValid()) { Layer->TogglePreviewVisibility(); } return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(this, &SLayer::GetVisibilityBrushForLayer) ] ] + SHorizontalBox::Slot() .Padding(5.0f, 10.f) .FillContentWidth(1.0f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) + SSplitter::Slot() .Value(0.2) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 10.0f, 0.0f, 0.0f) [ SNew(SInlineEditableTextBlock) .OnTextCommitted(this, &SLayer::OnLayerNameCommitted) .ToolTipText(LOCTEXT("LayerNameTooltip", "The name of this layer. The name has to be unique within the layer stack")) .Text(this, &SLayer::GetLayerName) .IsSelected(this, &SLayer::IsSelected) .OnVerifyTextChanged(this, &SLayer::VerifyLayerName) ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 5.0f) [ Layer.IsValid() && Layer->IsLayerContentProviderValid() ? Layer->GetLayerContentProvider().GetMutable().CreateLayerContentWidget(Layer.Get()) : SNullWidget::NullWidget ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.PoseIconSmall"))) .ColorAndOpacity(FLinearColor::Yellow) ] ] ] + SSplitter::Slot() .Value(0.8) [ Layer.IsValid() && Layer->IsLayerBlendProviderValid() ? Layer->GetLayerBlendProvider().GetMutable().CreateLayerBlendWidget(Layer.Get()) : SNullWidget::NullWidget ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ // Advanced Settings button SNew(SButton) .ContentPadding(FMargin(5.0f, 5.0f, 20.0f, 5.0f)) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("AdvancedLayerSettingsToolTip", "Advanced settings for this layer")) .OnClicked_Lambda([this]() -> FReply { bAdvancedSettingsExpanded = !bAdvancedSettingsExpanded; return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(this, &SLayer::GetAdvancedSettingBrushForLayer) ] ] ] + SVerticalBox::Slot() // Advanced Settings Container .AutoHeight() [ SNew(SBorder) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.AdvancedSettingsBackground"))) .Padding(10.0f) .Visibility_Lambda([this]() -> EVisibility { return bAdvancedSettingsExpanded ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SSplitter) .Orientation(Orient_Horizontal) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) + SSplitter::Slot() // Cached Output Pose .Value(0.2) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(20.0f, 10.0f) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("OutputPoseLabel", "Output Pose")) .ToolTipText(LOCTEXT("OutputPoseLabelToolTip", "The optionally cached pose output of this layer")) ] + SVerticalBox::Slot() .Padding(20.0f, 0.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f) .AutoWidth() [ SNew(SImage) .Image(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.PoseIconSmall"))) .ColorAndOpacity(FLinearColor::Yellow) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f) [ SNew(SEditableTextBox) .Text(FText::FromString(TEXT("Output Pose Binding"))) .IsEnabled(false) .ToolTipText(LOCTEXT("OutputPoseBindingToolTip", "The property binding the cached output pose of this layer is written to")) ] ] ] + SSplitter::Slot() // Cached Additive Pose .Value(0.4f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(20.0f, 10.0f, 5.0f, 0.0f) .AutoWidth() .HAlign(HAlign_Left) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AdditiveOutputPoseBindingLabel", "Output Additive Pose")) .ToolTipText(LOCTEXT("AdditiveOutputPoseLabelToolTip", "The optionally cached additive pose output of this layer and a base")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f) [ SNew(SImage) .Image(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.PoseIconSmall"))) // TODO: Change to additive icon .ColorAndOpacity(FLinearColor::Yellow) ] ] + SVerticalBox::Slot() .Padding(0.0f, 5.0f, 0.0f, 5.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("AdditiveBaseLabel", "Base")) .ToolTipText(LOCTEXT("AdditiveBaseLabelToolTip", "The base pose for the additive calculation of this layers optional additive output pose")) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ // Additive binding SNew(SEditableTextBox) .Text(FText::FromString(TEXT("Additive Pose Binding"))) .IsEnabled(false) .ToolTipText(LOCTEXT("AdditivePoseBindingToolTip", "The property binding the cached additive output pose of this layer is written to")) ] + SVerticalBox::Slot() .Padding(5.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SEditableTextBox) .Text(FText::FromString(TEXT("Base For Additive"))) .IsEnabled(false) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 5.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("AdditiveLabel", "Additive")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SEditableTextBox) .Text(FText::FromString(TEXT("Additive For Additive"))) .IsEnabled(false) ] ] ] ] + SSplitter::Slot() // LOD Threshold .Value(0.4f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(20.0f, 5.0f) .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("LODSettingLabel", "LOD Settings")) ] + SVerticalBox::Slot() .Padding(20.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ // Icon SNew(SImage) .Image(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.LODThreshold"))) ] + SHorizontalBox::Slot() .Padding(5.0f, 0.0f) .AutoWidth() [ // Binding SNew(SEditableTextBox) .Text(FText::FromString(TEXT("Mask Binding"))) .IsEnabled(false) ] ] ] ] ] ] ] ] ]
```

<a id="sym-347956"></a>

## UE::UAF::Layering::SLayer::Construct::__anon8249ccb50102

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 87 · function

```
FText UE::UAF::Layering::SLayer::Construct::__anon8249ccb50102()
```

Лямбда AST · строки 87–103

```
86 Захват лямбды — [this]
88 Если (Layer.IsValid())
90   Выбор ветви — switch (Layer->GetLayerState())
92     Ветка EUAFLayerState::Enabled
93       Возвращает LOCTEXT("LayerVisibilityTooltip_DisablePreview", "Disable this layer for preview. It will still be enabled at runtime.")
94     Ветка EUAFLayerState::PreviewDisabled
95       Возвращает LOCTEXT("LayerVisibilityTooltip_EnablePreview", "Enable this layer for preview.")
96     Ветка EUAFLayerState::Disabled
97       Возвращает LOCTEXT("LayerVisibilityTooltip_Disabled", "This layer is currently disabled for preview and runtime.")
98     Ветка default
99       Возвращает FText()
102 Возвращает FText()
```

<a id="sym-347957"></a>

## UE::UAF::Layering::SLayer::Construct::__anon8249ccb50202

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 105 · function

```
FReply UE::UAF::Layering::SLayer::Construct::__anon8249ccb50202()
```

Лямбда AST · строки 105–111

```
104 Захват лямбды — [this]
106 Если (Layer.IsValid())
108   Вызывает Layer->TogglePreviewVisibility()
110 Возвращает FReply::Handled()
```

<a id="sym-347958"></a>

## UE::UAF::Layering::SLayer::Construct::__anon8249ccb50302

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 185 · function

```
FReply UE::UAF::Layering::SLayer::Construct::__anon8249ccb50302()
```

Лямбда AST · строки 185–188

```
184 Захват лямбды — [this]
186 Записывает в bAdvancedSettingsExpanded значение !bAdvancedSettingsExpanded
187 Возвращает FReply::Handled()
```

<a id="sym-347959"></a>

## UE::UAF::Layering::SLayer::Construct::__anon8249ccb50402

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 204 · function

```
EVisibility UE::UAF::Layering::SLayer::Construct::__anon8249ccb50402()
```

Лямбда AST · строки 204–208

```
203 Захват лямбды — [this]
205 Возвращает bAdvancedSettingsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-347960"></a>

## UE::UAF::Layering::SLayer::GetVisibilityBrushForLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 378 · function

```
const FSlateBrush * UE::UAF::Layering::SLayer::GetVisibilityBrushForLayer() const
```

AST · строки 378–395

```
380 Если (Layer.IsValid())
382   Выбор ветви — switch (Layer->GetLayerState())
384     Ветка EUAFLayerState::Enabled
385       Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.VisibleLayerIcon"))
386     Ветка EUAFLayerState::PreviewDisabled
387       Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.NoPreviewLayerIcon"))
388     Ветка EUAFLayerState::Disabled
389       Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.DisabledLayerIcon"))
390     Ветка default
391       Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.VisibleLayerIcon"))
394 Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.VisibleLayerIcon"))
```

<a id="sym-347961"></a>

## UE::UAF::Layering::SLayer::GetAdvancedSettingBrushForLayer

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 397 · function

```
const FSlateBrush * UE::UAF::Layering::SLayer::GetAdvancedSettingBrushForLayer() const
```

AST · строки 397–405

```
399 Если (bAdvancedSettingsExpanded)
401   Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.CloseAdvancedSettingsIcon"))
404 Возвращает FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.ExpandAdvancedSettingsIcon"))
```

<a id="sym-347962"></a>

## UE::UAF::Layering::SLayer::GetBackgroundBrush

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 407 · function

```
const FSlateBrush * UE::UAF::Layering::SLayer::GetBackgroundBrush() const
```

AST · строки 407–410

```
409 Возвращает Layer.IsValid() && Layer->GetLayerState() == EUAFLayerState::Disabled ? FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.DisabledBackground")) : FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.Background"))
```

<a id="sym-347963"></a>

## UE::UAF::Layering::SLayer::GetBackgroundOverlayBrush

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 412 · function

```
const FSlateBrush * UE::UAF::Layering::SLayer::GetBackgroundOverlayBrush() const
```

AST · строки 412–424

```
415 Если (Layer.IsValid() && Layer->IsLayerBlendProviderValid())
417   Если (const FSlateBrush* OverrideBrush = Layer->GetLayerBlendProvider().Get().GetOverrideLayerBackground())
419     Возвращает OverrideBrush
423 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-347964"></a>

## UE::UAF::Layering::SLayer::OnLayerNameCommitted

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 426 · function

```
void UE::UAF::Layering::SLayer::OnLayerNameCommitted(const FText & NewText,ETextCommit::Type CommitInfo) const
```

AST · строки 426–432

```
428 Если (Layer.IsValid())
430   Вызывает Layer->RenameLayer(FName(NewText.ToString()))
```

<a id="sym-347965"></a>

## UE::UAF::Layering::SLayer::GetIndicatorColor

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 434 · function

```
FSlateColor UE::UAF::Layering::SLayer::GetIndicatorColor() const
```

AST · строки 434–446

```
436 Если (Layer.IsValid() && Layer->IsLayerBlendProviderValid())
438   Объявляет — FSlateColor OverrideColor;
439   Если (Layer->GetLayerBlendProvider().Get().GetOverrideIndicatorColor(OverrideColor))
441     Возвращает OverrideColor
445 Возвращает FSlateColor(FLinearColor::White)
```

<a id="sym-347966"></a>

## UE::UAF::Layering::SLayer::GetLayerName

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 448 · function

```
FText UE::UAF::Layering::SLayer::GetLayerName() const
```

AST · строки 448–455

```
450 Если (Layer.IsValid())
452   Возвращает FText::FromName(Layer->GetLayerName())
454 Возвращает FText()
```

<a id="sym-347967"></a>

## UE::UAF::Layering::SLayer::IsSelected

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 457 · function

```
bool UE::UAF::Layering::SLayer::IsSelected() const
```

AST · строки 457–465

```
459 Если (TSharedPtr<STableRow<TObjectPtr<UUAFLayer>>> OwningRow = StaticCastSharedPtr<STableRow<TObjectPtr<UUAFLayer>>>(this->GetParentWidget()))
461   Возвращает OwningRow->IsSelected()
464 Возвращает false
```

<a id="sym-347968"></a>

## UE::UAF::Layering::SLayer::VerifyLayerName

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayer.cpp, строка 467 · function

```
bool UE::UAF::Layering::SLayer::VerifyLayerName(const FText & Text,FText & OutErrorMessage) const
```

AST · строки 467–480

```
469 Если (Layer.IsValid())
471   Если (const bool bValidName = Layer->IsLayerNameValid(FName(Text.ToString())))
473     Возвращает true
476   Записывает в OutErrorMessage значение FText::FromString(TEXT("Invalid layer name. Layer names have to be unique within the layer stack and not none."))
479 Возвращает false
```

<a id="sym-347969"></a>

## UE::UAF::Layering::SLayerStack::Construct

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 26 · function

```
void UE::UAF::Layering::SLayerStack::Construct(const FArguments & InArgs)
```

AST · строки 26–208

```
29 Записывает в LayerStack значение InArgs._LayerStack
30 Записывает в WeakWorkspaceEditor значение InArgs._WorkspaceEditor
31 Вызывает ensure(LayerStack.IsValid())
33 Объявляет — UUAFLayerStack_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFLayerStack_EditorData>(LayerStack.Get());
34 Вызывает EditorData->OnLayerLayoutChanged.AddSP(this, &SLayerStack::OnLayerLayoutChanged)
35 Вызывает EditorData->OnLayerSelectionChanged.AddSP(this, &SLayerStack::OnLayerSelectionChanged)
37 Вызывает CacheLayersForList()
40 Записывает в CommandList значение MakeShareable(new FUICommandList)
43 Операция — ChildSlot [ SNew(SBorder) .Padding(10.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("LayerStack.OuterBorder"))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillContentHeight(1.0f) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("LayerStack.InnerBorder"))) ] + SOverlay::Slot() .Padding(10.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(LayerListView, SListView<TWeakObjectPtr<UUAFLayer>>) .ListViewStyle(FUAFLayeringStyle::Get(), "LayerStack.ListView") .ListItemsSource(&CachedLayerPointers) .OnGenerateRow(this, &SLayerStack::GenerateLayerRow) .ClearSelectionOnClick(true) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SLayerStack::OnListSelectionChanged) .OnContextMenuOpening(this, &SLayerStack::OnConstructContextMenu) ] + SVerticalBox::Slot() .MinHeight(50.0f) .AutoHeight() .VAlign(VAlign_Top) .Padding(20.0f) [ SNew(SAssetDropTarget) .bSupportsMultiDrop(false) .OnAreAssetsAcceptableForDrop_Lambda([](TArrayView<FAssetData> InAssets) { const TArray<UClass*> AllowedClasses = UAnimNextAnimGraphSettings::GetAllowedAssetClasses(); for (const FAssetData& AssetData : InAssets) { if (AllowedClasses.Contains(AssetData.GetClass())) { return true; } } return false; }) .OnAssetsDropped_Lambda([EditorData](const FDragDropEvent&, TArrayView<FAssetData> InAssets) { const TArray<UClass*> AllowedClasses = UAnimNextAnimGraphSettings::GetAllowedAssetClasses(); for (const FAssetData& AssetData : InAssets) { if (AllowedClasses.Contains(AssetData.GetClass())) { EditorData->AddDefaultAssetBasedLayer(AssetData); } } }) [ SNew(SBorder) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.AddLayerBackground"))) .ToolTipText(LOCTEXT("AddLayerTooltip", "Adds a new layer")) [ SNew(SButton) .ContentPadding(FMargin(10.0F)) .ButtonStyle(FUAFLayeringStyle::Get(), "AddLayerButton") .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnReleased_Lambda([EditorData]() { EditorData->AddDefaultAssetBasedLayer(FAssetData()); }) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.0f) .AutoWidth() [ SNew(SImage) .Image(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.AddLayerIcon"))) ] + SHorizontalBox::Slot() .Padding(5.0f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AddLayerLabel", "Add Layer")) ] ] ] ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Bottom) .Padding(0.0f, 20.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .Padding(10.0f) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("LayerStack.InnerBorder"))) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(10.0f) .BorderImage(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.Background"))) [ SNew(SImage) .Image(FUAFLayeringStyle::Get().GetBrush(TEXT("Layer.PoseIconBig"))) ] ] + SHorizontalBox::Slot() .Padding(10.0f, 10.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("FinalCachedPoseLabel", "Final Cached Pose")) ] ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SButton) .Text(FText::FromString(TEXT("Show Graph"))) .OnClicked_Lambda([EditorData]() { if (EditorData->CreatedGraph.IsValid()) { UE::UAF::UncookedOnly::FUtils::OpenProgrammaticGraphs(EditorData, {EditorData->CreatedGraph.Get()}); } return FReply::Handled(); }) ] ] ] ]
```

<a id="sym-347970"></a>

## UE::UAF::Layering::SLayerStack::Construct::__anonc78909cb0102

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 87 · function

```
UE::UAF::Layering::SLayerStack::Construct::__anonc78909cb0102(TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 87–97

```
86 Захват лямбды — []
88 Объявляет — const TArray<UClass*> AllowedClasses = UAnimNextAnimGraphSettings::GetAllowedAssetClasses();
89 Перебор — for (const FAssetData& AssetData : InAssets)
91   Если (AllowedClasses.Contains(AssetData.GetClass()))
93     Возвращает true
96 Возвращает false
```

<a id="sym-347971"></a>

## UE::UAF::Layering::SLayerStack::Construct::__anonc78909cb0202

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 99 · function

```
UE::UAF::Layering::SLayerStack::Construct::__anonc78909cb0202(const FDragDropEvent&, TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 99–108

```
98 Захват лямбды — [EditorData]
100 Объявляет — const TArray<UClass*> AllowedClasses = UAnimNextAnimGraphSettings::GetAllowedAssetClasses();
101 Перебор — for (const FAssetData& AssetData : InAssets)
103   Если (AllowedClasses.Contains(AssetData.GetClass()))
105     Вызывает EditorData->AddDefaultAssetBasedLayer(AssetData)
```

<a id="sym-347972"></a>

## UE::UAF::Layering::SLayerStack::Construct::__anonc78909cb0302

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 123 · function

```
UE::UAF::Layering::SLayerStack::Construct::__anonc78909cb0302()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [EditorData]
124 Вызывает EditorData->AddDefaultAssetBasedLayer(FAssetData())
```

<a id="sym-347973"></a>

## UE::UAF::Layering::SLayerStack::Construct::__anonc78909cb0402

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 196 · function

```
UE::UAF::Layering::SLayerStack::Construct::__anonc78909cb0402()
```

Лямбда AST · строки 196–203

```
195 Захват лямбды — [EditorData]
197 Если (EditorData->CreatedGraph.IsValid())
199   Вызывает UE::UAF::UncookedOnly::FUtils::OpenProgrammaticGraphs(EditorData, {EditorData->CreatedGraph.Get()})
202 Возвращает FReply::Handled()
```

<a id="sym-347974"></a>

## UE::UAF::Layering::SLayerStack::~SLayerStack

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 210 · function

```
UE::UAF::Layering::SLayerStack::~SLayerStack()
```

AST · строки 210–214

```
212 Вызывает LayerListView->ClearItemsSource()
213 Вызывает CachedLayerPointers.Empty()
```

<a id="sym-347975"></a>

## UE::UAF::Layering::SLayerStack::OnListSelectionChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 216 · function

```
void UE::UAF::Layering::SLayerStack::OnListSelectionChanged(TWeakObjectPtr<UUAFLayer> SelectedItem,ESelectInfo::Type SelectInfo) const
```

AST · строки 216–230

```
218 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin())
220   Если (SelectedItem.IsValid())
222     Вызывает SharedWorkspaceEditor->SetDetailsObjects({ SelectedItem.Get() })
224   Иначе
226     Вызывает SharedWorkspaceEditor->SetDetailsObjects({ LayerStack.Get() })
227     Вызывает LayerListView->ClearSelection()
```

<a id="sym-347976"></a>

## UE::UAF::Layering::SLayerStack::GenerateLayerRow

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 232 · function

```
TSharedRef<ITableRow> UE::UAF::Layering::SLayerStack::GenerateLayerRow(TWeakObjectPtr<UUAFLayer> Item,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 232–292

```
234 Возвращает SNew(STableRow<TWeakObjectPtr<UUAFLayer>>, OwnerTable) .Padding(3.0f) .Style(FUAFLayeringStyle::Get(), "LayerStack.ListViewRow") .ShowWires(true) .ShowSelection(true) .OnDragDetected_Lambda([Item](const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) { if (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton)) { // Check if this is a base layer, we won't allow drag and drop operations on these if (Item.IsValid() && !Item->IsA<UUAFBaseLayer>()) { const TSharedRef<FLayerDragDropOp> DragDropOp = FLayerDragDropOp::New(Item); return FReply::Handled().BeginDragDrop(DragDropOp); } } return FReply::Unhandled(); }) .OnCanAcceptDrop_Lambda([](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TWeakObjectPtr<UUAFLayer> TargetItem) -> TOptional<EItemDropZone> { TOptional<EItemDropZone> ReturnedDropZone = DropZone; const TSharedPtr<FLayerDragDropOp> LayerDragDropOp = DragDropEvent.GetOperationAs<FLayerDragDropOp>(); if (LayerDragDropOp.IsValid()) { // If the target is a base layer, we can only drop below it if (TargetItem.IsValid() && TargetItem->IsA<UUAFBaseLayer>()) { ReturnedDropZone = EItemDropZone::BelowItem; } } return ReturnedDropZone; }) .OnAcceptDrop_Lambda([this](const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TWeakObjectPtr<UUAFLayer> TargetItem) -> FReply { const TSharedPtr<FLayerDragDropOp> LayerDragDropOp = DragDropEvent.GetOperationAs<FLayerDragDropOp>(); if (LayerDragDropOp.IsValid() && LayerStack.IsValid() && LayerDragDropOp->DraggedLayer.IsValid()) { UUAFLayerStack_EditorData* EditorData = UAF::UncookedOnly::FUtils::GetEditorData<UUAFLayerStack_EditorData>(LayerStack.Get()); if (EditorData) { int32 TargetIndex = EditorData->GetIndexForLayer(TargetItem.Get(), EBaseLayerInclusion::Exclude); if (DropZone == EItemDropZone::BelowItem) { TargetIndex += 1; } EditorData->MoveLayerToIndex(LayerDragDropOp->DraggedLayer.Get(), TargetIndex); return FReply::Handled(); } } return FReply::Unhandled(); }) [ Item.IsValid() ? Item->CreateLayerWidget() : SNullWidget::NullWidget ]
```

<a id="sym-347977"></a>

## UE::UAF::Layering::SLayerStack::GenerateLayerRow::__anonc78909cb0502

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 240 · function

```
UE::UAF::Layering::SLayerStack::GenerateLayerRow::__anonc78909cb0502(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
```

Лямбда AST · строки 240–252

```
239 Захват лямбды — [Item]
241 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
244   Если (Item.IsValid() && !Item->IsA<UUAFBaseLayer>())
246     Объявляет — const TSharedRef<FLayerDragDropOp> DragDropOp = FLayerDragDropOp::New(Item);
247     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
251 Возвращает FReply::Unhandled()
```

<a id="sym-347978"></a>

## UE::UAF::Layering::SLayerStack::GenerateLayerRow::__anonc78909cb0602

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 254 · function

```
TOptional<EItemDropZone> UE::UAF::Layering::SLayerStack::GenerateLayerRow::__anonc78909cb0602(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TWeakObjectPtr<UUAFLayer> TargetItem)
```

Лямбда AST · строки 254–267

```
253 Захват лямбды — []
255 Объявляет — TOptional<EItemDropZone> ReturnedDropZone = DropZone;
256 Объявляет — const TSharedPtr<FLayerDragDropOp> LayerDragDropOp = DragDropEvent.GetOperationAs<FLayerDragDropOp>();
257 Если (LayerDragDropOp.IsValid())
260   Если (TargetItem.IsValid() && TargetItem->IsA<UUAFBaseLayer>())
262     Записывает в ReturnedDropZone значение EItemDropZone::BelowItem
266 Возвращает ReturnedDropZone
```

<a id="sym-347979"></a>

## UE::UAF::Layering::SLayerStack::GenerateLayerRow::__anonc78909cb0702

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 269 · function

```
FReply UE::UAF::Layering::SLayerStack::GenerateLayerRow::__anonc78909cb0702(const FDragDropEvent& DragDropEvent, EItemDropZone DropZone, TWeakObjectPtr<UUAFLayer> TargetItem)
```

Лямбда AST · строки 269–288

```
268 Захват лямбды — [this]
270 Объявляет — const TSharedPtr<FLayerDragDropOp> LayerDragDropOp = DragDropEvent.GetOperationAs<FLayerDragDropOp>();
271 Если (LayerDragDropOp.IsValid() && LayerStack.IsValid() && LayerDragDropOp->DraggedLayer.IsValid())
273   Объявляет — UUAFLayerStack_EditorData* EditorData = UAF::UncookedOnly::FUtils::GetEditorData<UUAFLayerStack_EditorData>(LayerStack.Get());
274   Если (EditorData)
276     Объявляет — int32 TargetIndex = EditorData->GetIndexForLayer(TargetItem.Get(), EBaseLayerInclusion::Exclude);
277     Если (DropZone == EItemDropZone::BelowItem)
279       Обновляет TargetIndex операцией += с 1
282     Вызывает EditorData->MoveLayerToIndex(LayerDragDropOp->DraggedLayer.Get(), TargetIndex)
284     Возвращает FReply::Handled()
287 Возвращает FReply::Unhandled()
```

<a id="sym-347980"></a>

## UE::UAF::Layering::SLayerStack::OnConstructContextMenu

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 294 · function

```
TSharedPtr<SWidget> UE::UAF::Layering::SLayerStack::OnConstructContextMenu() const
```

AST · строки 294–410

```
296 Объявляет — TArray<TWeakObjectPtr<UUAFLayer>> SelectedLayers = LayerListView->GetSelectedItems();
297 Если (SelectedLayers.Num() == 0 || !SelectedLayers[0].IsValid())
299   Возвращает SNullWidget::NullWidget
302 Объявляет — UUAFLayerStack_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFLayerStack_EditorData>(LayerStack.Get());
303 Если (!EditorData)
305   Возвращает SNullWidget::NullWidget
308 Объявляет — UUAFLayer* SelectedLayer = SelectedLayers[0].Get();
309 Объявляет — const int32 LayerIndex = EditorData->GetIndexForLayer(SelectedLayer);
310 Объявляет — const int32 NumLayers = EditorData->GetNumLayers();
311 Объявляет — const bool bIsBaseLayer = EditorData->IsBaseLayer(SelectedLayer);
313 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
314 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
315 Вызывает MenuBuilder.BeginSection("LayerStackLayout", LOCTEXT("LayerStackLayoutLabel", "Layer Stack Layout"))
317 Объявляет — const bool bCanMoveLayerUp = LayerIndex > 1;
318 Объявляет — const bool bCanMoveLayerDown = LayerIndex > 0 && LayerIndex < NumLayers - 1;
320 Если (bCanMoveLayerUp)
322   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MoveLayerUpLabel", "Move Layer Up"), LOCTEXT("MoveLayerUpTooltip", "Moves layer up in the execution order."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorData, SelectedLayer, this]() { EditorData->MoveLayerUp(SelectedLayer); })), NAME_None, EUserInterfaceActionType::Button)
334 Если (bCanMoveLayerDown)
336   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MoveLayerDownLabel", "Move Layer Down"), LOCTEXT("MoveLayerDownTooltip", "Moves layer down in the execution order."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([EditorData, SelectedLayer, this]() { EditorData->MoveLayerDown(SelectedLayer); })), NAME_None, EUserInterfaceActionType::Button)
349 Вызывает MenuBuilder.EndSection()
351 Вызывает MenuBuilder.BeginSection("LayerOperation", LOCTEXT("LayerOperationLabel", "Layer Operations"))
365 Если (!bIsBaseLayer)
367   Если (SelectedLayer->GetLayerState() == EUAFLayerState::Disabled)
369     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableLayerLabel", "Enable Layer"), LOCTEXT("EnableLayerTooltip", "Enables the selected layer."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorData, SelectedLayer]() { EditorData->SetLayerState(SelectedLayer, EUAFLayerState::Enabled); })), NAME_None, EUserInterfaceActionType::Button)
380   Иначе
382     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DisableLayerLabel", "Disable Layer"), LOCTEXT("DisableLayerTooltip", "Disables the selected layer."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorData, SelectedLayer]() { EditorData->SetLayerState(SelectedLayer, EUAFLayerState::Disabled); })), NAME_None, EUserInterfaceActionType::Button)
394   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteLayerLabel", "Remove Layer"), LOCTEXT("DeleteLayerTooltip", "Removes the selected layer."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([EditorData, SelectedLayer]() { EditorData->RemoveLayer(SelectedLayer); })), NAME_None, EUserInterfaceActionType::Button)
407 Вызывает MenuBuilder.EndSection()
409 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-347981"></a>

## UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0802

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 327 · function

```
UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0802()
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [EditorData, SelectedLayer, this]
328 Вызывает EditorData->MoveLayerUp(SelectedLayer)
```

<a id="sym-347982"></a>

## UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0902

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 342 · function

```
UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0902()
```

Лямбда AST · строки 342–344

```
341 Захват лямбды — [EditorData, SelectedLayer, this]
343 Вызывает EditorData->MoveLayerDown(SelectedLayer)
```

<a id="sym-347983"></a>

## UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0a02

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 374 · function

```
UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0a02()
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [EditorData, SelectedLayer]
375 Вызывает EditorData->SetLayerState(SelectedLayer, EUAFLayerState::Enabled)
```

<a id="sym-347984"></a>

## UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0b02

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 387 · function

```
UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0b02()
```

Лямбда AST · строки 387–389

```
386 Захват лямбды — [EditorData, SelectedLayer]
388 Вызывает EditorData->SetLayerState(SelectedLayer, EUAFLayerState::Disabled)
```

<a id="sym-347985"></a>

## UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0c02

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 399 · function

```
UE::UAF::Layering::SLayerStack::OnConstructContextMenu::__anonc78909cb0c02()
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [EditorData, SelectedLayer]
400 Вызывает EditorData->RemoveLayer(SelectedLayer)
```

<a id="sym-347986"></a>

## UE::UAF::Layering::SLayerStack::OnLayerLayoutChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 412 · function

```
void UE::UAF::Layering::SLayerStack::OnLayerLayoutChanged()
```

AST · строки 412–416

```
414 Вызывает CacheLayersForList()
415 Вызывает LayerListView->RebuildList()
```

<a id="sym-347987"></a>

## UE::UAF::Layering::SLayerStack::OnLayerSelectionChanged

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 418 · function

```
void UE::UAF::Layering::SLayerStack::OnLayerSelectionChanged(const TWeakObjectPtr<UUAFLayer> SelectedLayer) const
```

AST · строки 418–428

```
420 Если (SelectedLayer.IsValid())
422   Вызывает LayerListView->SetSelection(SelectedLayer)
424 Иначе
426   Вызывает LayerListView->ClearSelection()
```

<a id="sym-347988"></a>

## UE::UAF::Layering::SLayerStack::CacheLayersForList

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Widgets/SLayerStack.cpp, строка 430 · function

```
void UE::UAF::Layering::SLayerStack::CacheLayersForList()
```

AST · строки 430–451

```
432 Если (!LayerStack.IsValid())
434   Вызывает CachedLayerPointers.Empty()
435   Завершает вызов без значения
438 Объявляет — UUAFLayerStack_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFLayerStack_EditorData>(LayerStack.Get());
439 Если (!EditorData)
441   Вызывает CachedLayerPointers.Empty()
442   Завершает вызов без значения
445 Объявляет — const TArray<TObjectPtr<UUAFLayer>> Layers = EditorData->GetAllLayers();
446 Вызывает CachedLayerPointers.Reset(Layers.Num())
447 Перебор — for (const TObjectPtr<UUAFLayer>& Layer : Layers)
449   Вызывает CachedLayerPointers.Add(Layer)
```

<a id="sym-347989"></a>

## UUAFLayerStackWorkspaceAssetUserData::GetRootAssetExport

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Workspace/UAFLayerStackWorkspaceAssetUserData.cpp, строка 12 · function

```
void UUAFLayerStackWorkspaceAssetUserData::GetRootAssetExport(FAssetRegistryTagsContext Context) const
```

AST · строки 12–21

```
14 Если (UUAFLayerStack* LayerStack = CastChecked<UUAFLayerStack>(GetOuter()))
16   Объявляет — const FName LayerStackIdentifier = LayerStack->GetFName();
17   Объявляет — FWorkspaceOutlinerItemExport& RootAssetExport = CachedExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(LayerStackIdentifier, LayerStack));
18   Вызывает RootAssetExport.GetData().InitializeAsScriptStruct(FUAFLayerStackWorkspaceOutlinerData::StaticStruct())
19   Записывает в RootAssetExport.GetData().GetMutable<FUAFLayerStackWorkspaceOutlinerData>().SoftAssetPtr значение LayerStack
```

<a id="sym-347990"></a>

## UUAFLayerStackWorkspaceAssetUserData::GetWorkspaceAssetExports

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Private/Workspace/UAFLayerStackWorkspaceAssetUserData.cpp, строка 23 · function

```
void UUAFLayerStackWorkspaceAssetUserData::GetWorkspaceAssetExports(FAssetRegistryTagsContext Context) const
```

AST · строки 23–67

```
25 Вызывает Super::GetWorkspaceAssetExports(Context)
27 Если (UUAFLayerStack* LayerStack = CastChecked<UUAFLayerStack>(GetOuter()))
29   Объявляет — FWorkspaceOutlinerItemExport RootAssetExport = CachedExports.Exports.Num() > 0 ? CachedExports.Exports[0] : FWorkspaceOutlinerItemExport();
32   Объявляет — UUAFLayerStack_EditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFLayerStack_EditorData>(LayerStack);
33   Если (EditorData)
35     Объявляет — const TArray<TObjectPtr<UUAFLayer>> Layers = EditorData->GetAllLayers();
36     Перебор — for (const TObjectPtr<UUAFLayer>& Layer : Layers)
38       Если (Layer == nullptr)
40         Переходит к следующей итерации — continue;
44       Объявляет — const FSoftObjectPath LayerSoftPath = Layer;
45       Объявляет — FWorkspaceOutlinerItemExport& LayerExport = CachedExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(*LayerSoftPath.GetSubPathUtf8String(), RootAssetExport));
46       Вызывает LayerExport.GetData().InitializeAsScriptStruct(FUAFLayerStackLayerOutlinerData::StaticStruct())
48       Объявляет — FUAFLayerStackLayerOutlinerData& AssetData = LayerExport.GetData().GetMutable<FUAFLayerStackLayerOutlinerData>();
49       Записывает в AssetData.LayerName значение Layer->GetLayerName()
52       Объявляет — TArray<const UObject*> ReferencedObjects;
53       Вызывает Layer->GetObjectReferences(ReferencedObjects)
54       Перебор — for (const UObject* Object : ReferencedObjects)
56         Объявляет — FSoftObjectPath SoftObjectPath = Object;
58         Объявляет — FWorkspaceOutlinerItemExport& AssetReference = CachedExports.Exports.Add_GetRef(FWorkspaceOutlinerItemExport(FName(SoftObjectPath.ToString()), LayerExport));
60         Вызывает AssetReference.GetData().InitializeAsScriptStruct(FWorkspaceOutlinerAssetReferenceItemData::StaticStruct())
61         Объявляет — FWorkspaceOutlinerAssetReferenceItemData& ReferenceData = AssetReference.GetData().GetMutable<FWorkspaceOutlinerAssetReferenceItemData>();
62         Записывает в ReferenceData.ReferredObjectPath значение SoftObjectPath
```

<a id="sym-347991"></a>

## UE::UAF::Layering::FLayerCreationContext::FLayerCreationContext

Plugins/Experimental/UAF/UAFLayering/Source/UAFLayeringUncookedOnly/Public/LayeringUncookedOnlyTypes.h, строка 33 · function

```
UE::UAF::Layering::FLayerCreationContext::FLayerCreationContext(const FRigVMCompileSettings & InCompileSettings)
```

AST · строки 33–37

```
34 Инициализирует — : CompileSettings(InCompileSettings)
36 Вызывает LayerInputs.SetNum(2)
```

<a id="sym-347992"></a>

## FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::GetDisplayName

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/Private/Module/RigVMTrait_ModuleEventDependency_MassPhaseProcessor.cpp, строка 9 · function

```
FString FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::GetDisplayName() const
```

AST · строки 9–12

```
11 Возвращает StaticStruct()->GetDisplayNameText().ToString()
```

<a id="sym-347993"></a>

## FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::OnAddDependency

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/Private/Module/RigVMTrait_ModuleEventDependency_MassPhaseProcessor.cpp, строка 15 · function

```
void FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 15–37

```
17 Вызывает check(IsInGameThread())
18 Объявляет — UMassSimulationSubsystem* MassSimulationSubsystem = InContext.Object->GetWorld()->GetSubsystem<UMassSimulationSubsystem>();
20 Если (MassSimulationSubsystem == nullptr)
22   Завершает вызов без значения
25 Объявляет — FMassProcessingPhaseManager& MassSimulationPhaseManager = MassSimulationSubsystem->GetMutablePhaseManager();
26 Объявляет — FTickFunction& ProcessingPhaseTickFunction = MassSimulationPhaseManager.GetProcessingPhaseTickFunction(DependentMassPhase);
28 Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
30   Вызывает InContext.TickFunction.AddPrerequisite(MassSimulationSubsystem, ProcessingPhaseTickFunction)
32 Иначе
34   Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
35   Вызывает ProcessingPhaseTickFunction.AddPrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-347994"></a>

## FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::OnRemoveDependency

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/Private/Module/RigVMTrait_ModuleEventDependency_MassPhaseProcessor.cpp, строка 40 · function

```
void FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 40–57

```
42 Вызывает check(IsInGameThread())
43 Объявляет — UMassSimulationSubsystem* MassSimulationSubsystem = InContext.Object->GetWorld()->GetSubsystem<UMassSimulationSubsystem>();
45 Объявляет — FMassProcessingPhaseManager& MassSimulationPhaseManager = MassSimulationSubsystem->GetMutablePhaseManager();
46 Объявляет — FTickFunction& ProcessingPhaseTickFunction = MassSimulationPhaseManager.GetProcessingPhaseTickFunction(DependentMassPhase);
48 Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
50   Вызывает InContext.TickFunction.RemovePrerequisite(MassSimulationSubsystem, ProcessingPhaseTickFunction)
52 Иначе
54   Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
55   Вызывает ProcessingPhaseTickFunction.RemovePrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-347995"></a>

## FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::GetDisplayName

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/Private/Module/RigVMTrait_ModuleEventDependency_MassPhaseProcessor.h, строка 19 · prototype

```
FString FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0348.md#sym-347992)

<a id="sym-347996"></a>

## FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::OnAddDependency

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/Private/Module/RigVMTrait_ModuleEventDependency_MassPhaseProcessor.h, строка 23 · prototype

```
void FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347993)

Комментарий исходника

```
FAnimNextModuleEventDependency interface
```

<a id="sym-347997"></a>

## FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::OnRemoveDependency

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/Private/Module/RigVMTrait_ModuleEventDependency_MassPhaseProcessor.h, строка 24 · prototype

```
void FRigVMTrait_ModuleEventDependency_MassPhaseProcessor::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0348.md#sym-347994)

<a id="sym-347998"></a>

## UCharacterTrajectoryToUAFProcessor::UCharacterTrajectoryToUAFProcessor

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/Private/Processors/CharacterTrajectoryToUAFProcessor.cpp, строка 12 · function

```
UCharacterTrajectoryToUAFProcessor::UCharacterTrajectoryToUAFProcessor()
```

AST · строки 12–18

```
12 Инициализирует — : EntityQuery(*this)
14 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
15 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::CharacterTrajectoryToUAF
16 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::CharacterTrajectoryCollision)
17 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::CharacterTrajectoryGeneration)
```

<a id="sym-347999"></a>

## UCharacterTrajectoryToUAFProcessor::ConfigureQueries

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/Private/Processors/CharacterTrajectoryToUAFProcessor.cpp, строка 20 · function

```
void UCharacterTrajectoryToUAFProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 20–25

```
22 Вызывает EntityQuery.AddRequirement<FCharacterTrajectoryFragment>(EMassFragmentAccess::ReadOnly)
23 Вызывает EntityQuery.AddRequirement<FMassUAFComponentWrapperFragment>(EMassFragmentAccess::ReadOnly)
24 Вызывает EntityQuery.AddConstSharedRequirement<FCharacterTrajectoryUAFData>(EMassFragmentPresence::All)
```

<a id="sym-348000"></a>

## UCharacterTrajectoryToUAFProcessor::Execute

Plugins/Experimental/UAF/UAFMass/Source/UAFMass/Private/Processors/CharacterTrajectoryToUAFProcessor.cpp, строка 27 · function

```
void UCharacterTrajectoryToUAFProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST с фрагментами · строки 27–60

```
29 Вызывает EntityQuery.ParallelForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const float DeltaTime = Context.GetDeltaTimeSeconds(); const int32 NumEntities = Context.GetNumEntities(); const FCharacterTrajectoryUAFData& UAFData = Context.GetConstSharedFragment<FCharacterTrajectoryUAFData>(); const TConstArrayView<FMassUAFComponentWrapperFragment> UAFComponentList = Context.GetFragmentView<FMassUAFComponentWrapperFragment>(); const TConstArrayView<FCharacterTrajectoryFragment> TrajectoryList = Context.GetFragmentView<FCharacterTrajectoryFragment>(); for (int32 i = 0; i < NumEntities; i++) { // Write trajectory info to UAF component // Do not pin since expensive. Assume the start to end execution of mass is within a frame & thus GC is not a concern. if (UUAFComponent* Component = UAFComponentList[i].Component.Get()) { FTransformTrajectorySample PrevSample = TrajectoryList[i].Trajectory.GetSampleAtTime(0.0f); FTransformTrajectorySample CurrentSample = TrajectoryList[i].Trajectory.GetSampleAtTime(DeltaTime); FTransform DeltaTransform = CurrentSample.GetTransform() * PrevSample.GetTransform().Inverse(); PRAGMA_DISABLE_DEPRECATION_WARNINGS Component->SetVariable(FAnimNextVariableReference(UAFData.PoseVariableName), TrajectoryList[i].Trajectory); Component->SetVariable(FAnimNextVariableReference(UAFData.SteeringVariableName), TrajectoryList[i].SteeringTarget); Component->SetVariable(FAnimNextVariableReference(UAFData.RootWorldTransformVariableName), TrajectoryList[i].MeshRootWorldTransform); Component->SetVariable(FAnimNextVariableReference(UAFData.DeltaTransformVariableName), DeltaTransform); PRAGMA_ENABLE_DEPRECATION_WARNINGS } } })
```

