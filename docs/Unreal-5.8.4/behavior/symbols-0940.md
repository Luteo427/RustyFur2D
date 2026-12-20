# Записи 939001–940000

[По модулям](README.md) · [Предыдущий том](symbols-0939.md) · [Следующий том](symbols-0941.md)

<a id="sym-939001"></a>

## ICollectionSource::ICollectionSource

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 12 · prototype

```
ICollectionSource::ICollectionSource(const ICollectionSource &)
```

Явное объявление · строки 12–12

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-939002"></a>

## ICollectionSource::~ICollectionSource

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 13 · prototype

```
ICollectionSource::~ICollectionSource()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939003"></a>

## ICollectionSource::operator =

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 15 · prototype

```
ICollectionSource & ICollectionSource::operator =(const ICollectionSource &)
```

Явное объявление · строки 15–15

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-939004"></a>

## ICollectionSource::GetName

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 18 · prototype

```
FName ICollectionSource::GetName() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939005"></a>

## ICollectionSource::GetTitle

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 21 · prototype

```
FText ICollectionSource::GetTitle() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939006"></a>

## ICollectionSource::GetCollectionFolder

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 24 · prototype

```
const FString & ICollectionSource::GetCollectionFolder(const ECollectionShareType::Type InCollectionShareType) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939007"></a>

## ICollectionSource::GetEditorPerProjectIni

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 27 · prototype

```
FString ICollectionSource::GetEditorPerProjectIni() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939008"></a>

## ICollectionSource::GetSourceControlStatusHintFilename

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 30 · prototype

```
FString ICollectionSource::GetSourceControlStatusHintFilename() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939009"></a>

## ICollectionSource::GetSourceControlCheckInDescription

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 33 · prototype

```
TArray<FText> ICollectionSource::GetSourceControlCheckInDescription(FName CollectionName) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939010"></a>

## FCAQuery::FCAQuery

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 19 · function

```
FCAQuery::FCAQuery()
```

AST · строки 19–22

```
19 Инициализирует — : Params(NAME_None, FCollisionQueryParams::GetUnknownStatId())
21 Пустое тело функции.
```

<a id="sym-939011"></a>

## FCAQuery::~FCAQuery

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 23 · prototype

```
FCAQuery::~FCAQuery()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939012"></a>

## SerializeHitResult

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 26 · function

```
void SerializeHitResult(FArchive & Ar,FHitResult & Result)
```

AST · строки 26–50

```
28 Объявляет — bool bTempBlocking = Result.bBlockingHit;
29 Операция — Ar << bTempBlocking
30 Записывает в Result.bBlockingHit значение bTempBlocking
32 Объявляет — bool bTempPenetrating = Result.bStartPenetrating;
33 Операция — Ar << bTempPenetrating
34 Записывает в Result.bStartPenetrating значение bTempPenetrating
36 Операция — Ar << Result.Time
37 Операция — Ar << Result.Distance
38 Операция — Ar << Result.Location
39 Операция — Ar << Result.ImpactPoint
40 Операция — Ar << Result.Normal
41 Операция — Ar << Result.ImpactNormal
42 Операция — Ar << Result.TraceStart
43 Операция — Ar << Result.TraceEnd
44 Операция — Ar << Result.PenetrationDepth
45 Операция — Ar << Result.BoneName
46 Операция — Ar << Result.PhysMaterial
47 Операция — Ar << Result.HitObjectHandle
48 Операция — Ar << Result.Component
49 Операция — Ar << Result.FaceIndex
```

<a id="sym-939013"></a>

## operator <<

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 52 · function

```
FArchive & operator <<(FArchive & Ar,FCAQuery & Query)
```

Границы Ctags · строки 52–98

```
54 Операция — Ar << Query.Start
55 Операция — Ar << Query.End
56 Операция — Ar << Query.Rot
57 Операция — Ar << (int32&)Query.Type
58 Операция — Ar << (int32&)Query.Shape
59 Операция — Ar << (int32&)Query.Mode
60 Операция — Ar << Query.Dims
61 Операция — Ar << (int32&)Query.Channel
63 Операция — Ar << Query.Params.TraceTag
64 Операция — Ar << Query.Params.OwnerTag
66 Объявляет — bool bTraceAsyncDeprecated = false;
67 Операция — Ar << bTraceAsyncDeprecated
68 Операция — Ar << Query.Params.bTraceComplex
69 Операция — Ar << Query.Params.bFindInitialOverlaps
70 Операция — Ar << Query.Params.bReturnFaceIndex
71 Операция — Ar << Query.Params.bReturnPhysicalMaterial
73 Объявляет — int32 NumResults = 0;
75 Если (Ar.IsLoading())
78   Операция — Ar << NumResults
79   Вызывает Query.Results.SetNum(NumResults)
81 Иначе
81   Если (Ar.IsSaving())
84     Записывает в NumResults значение Query.Results.Num()
85     Операция — Ar << NumResults
88 Цикл — for (int32 i = 0; i < NumResults; i++)
90   Вызывает SerializeHitResult(Ar, Query.Results[i])
93 Операция — Ar << Query.FrameNum
94 Операция — Ar << Query.CPUTime
95 Операция — Ar << Query.ID
97 Возвращает Ar
```

<a id="sym-939014"></a>

## FCollisionAnalyzer::CaptureQuery

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 104 · function

```
void FCollisionAnalyzer::CaptureQuery(const FVector & Start,const FVector & End,const FQuat & Rot,ECAQueryType::Type QueryType,ECAQueryShape::Type QueryShape,ECAQueryMode::Type QueryMode,const FVector & Dims,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams,const TArray<FHitResult> & Results,const TArray<FHitResult> & TouchAllResults,double CPUTime)
```

AST · строки 104–143

```
119 Если (bIsRecording)
121   Объявляет — int32 NewQueryId = Queries.AddZeroed();
122   Объявляет — FCAQuery& NewQuery = Queries[NewQueryId];
123   Записывает в NewQuery.Start значение Start
124   Записывает в NewQuery.End значение End
125   Записывает в NewQuery.Rot значение Rot
126   Записывает в NewQuery.Type значение QueryType
127   Записывает в NewQuery.Shape значение QueryShape
128   Записывает в NewQuery.Mode значение QueryMode
129   Записывает в NewQuery.Dims значение Dims
130   Записывает в NewQuery.Channel значение TraceChannel
131   Записывает в NewQuery.Params значение Params
132   Записывает в NewQuery.ResponseParams значение ResponseParams
133   Записывает в NewQuery.ObjectParams значение ObjectParams
134   Записывает в NewQuery.Results значение Results
135   Записывает в NewQuery.TouchAllResults значение TouchAllResults
136   Записывает в NewQuery.FrameNum значение CurrentFrameNum
137   Записывает в NewQuery.CPUTime значение CPUTime * 1000.f
138   Записывает в NewQuery.ID значение NewQueryId
141   Вызывает QueryAddedEvent.Broadcast()
```

<a id="sym-939015"></a>

## FCollisionAnalyzer::SummonUI

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 145 · function

```
TSharedPtr<SWidget> FCollisionAnalyzer::SummonUI()
```

AST · строки 145–162

```
147 Объявляет — TSharedPtr<SWidget> ReturnWidget;
149 Вызывает UE_LOGF(LogCollisionAnalyzer, Log, "Opening CollisionAnalyzer...")
151 Если ( IsInGameThread() )
154   Записывает в ReturnWidget значение SNew(SCollisionAnalyzer, this)
156 Иначе
158   Вызывает UE_LOGF(LogCollisionAnalyzer, Warning, "FCollisionAnalyzer::DisplayUI: Not in game thread.")
161 Возвращает ReturnWidget
```

<a id="sym-939016"></a>

## FCollisionAnalyzer::IsRecording

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 164 · function

```
bool FCollisionAnalyzer::IsRecording()
```

AST · строки 164–167

```
166 Возвращает bIsRecording
```

<a id="sym-939017"></a>

## FCollisionAnalyzer::TickAnalyzer

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 169 · function

```
void FCollisionAnalyzer::TickAnalyzer(UWorld * World)
```

AST · строки 169–211

```
171 Если (bIsRecording)
174   Операция — CurrentFrameNum++
178 Цикл — for(int32 DrawIdx=0; DrawIdx<DrawQueryIndices.Num(); DrawIdx++)
180   Объявляет — int32 QueryIdx = DrawQueryIndices[DrawIdx];
181   Если (QueryIdx < Queries.Num())
183     Объявляет — FCAQuery& DrawQuery = Queries[QueryIdx];
184     Если (DrawQuery.Type == ECAQueryType::Raycast)
186       Вызывает DrawLineTraces(World, DrawQuery.Start, DrawQuery.End, DrawQuery.Results, 0.f)
188     Иначе
188       Если (DrawQuery.Type == ECAQueryType::GeomSweep)
190         Если (DrawQuery.Shape == ECAQueryShape::Sphere)
192           Вызывает DrawSphereSweeps(World, DrawQuery.Start, DrawQuery.End, DrawQuery.Dims.X, DrawQuery.Results, 0.f)
194         Иначе
194           Если (DrawQuery.Shape == ECAQueryShape::Box)
196             Вызывает DrawBoxSweeps(World, DrawQuery.Start, DrawQuery.End, DrawQuery.Dims, DrawQuery.Rot, DrawQuery.Results, 0.f)
198           Иначе
198             Если (DrawQuery.Shape == ECAQueryShape::Capsule)
200               Вызывает DrawCapsuleSweeps(World, DrawQuery.Start, DrawQuery.End, DrawQuery.Dims.Z, DrawQuery.Dims.X, DrawQuery.Rot, DrawQuery.Results, 0.f)
207 Если (DrawBox.IsValid)
209   Вызывает DrawDebugBox(World, DrawBox.GetCenter(), DrawBox.GetExtent(), FColor::White)
```

<a id="sym-939018"></a>

## FCollisionAnalyzer::SetIsRecording

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 214 · function

```
void FCollisionAnalyzer::SetIsRecording(bool bNewRecording)
```

AST · строки 214–230

```
216 Если (bNewRecording != bIsRecording)
219   Если (bNewRecording)
221     Вызывает Queries.Reset()
222     Вызывает DrawQueryIndices.Empty()
223     Записывает в CurrentFrameNum значение 0
225     Вызывает QueriesChangedEvent.Broadcast()
228   Записывает в bIsRecording значение bNewRecording
```

<a id="sym-939019"></a>

## FCollisionAnalyzer::GetNumFramesOfRecording

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 232 · function

```
int32 FCollisionAnalyzer::GetNumFramesOfRecording()
```

AST · строки 232–235

```
234 Возвращает CurrentFrameNum+1
```

<a id="sym-939020"></a>

## FCollisionAnalyzer::SaveCollisionProfileData

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 237 · function

```
void FCollisionAnalyzer::SaveCollisionProfileData(FString ProfileFileName)
```

AST · строки 237–263

```
239 Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*ProfileFileName);
241 Если (FileWriter != nullptr)
243   Объявляет — FCollisionAnalyzerProxyArchive Ar(*FileWriter);
245   Объявляет — int32 Magic = COLLISION_ANALYZER_MAGIC;
246   Объявляет — int32 Version = COLLISION_ANALYZER_VERSION;
248   Операция — Ar << Magic
249   Операция — Ar << Version
250   Операция — Ar << Queries
252   Вызывает FileWriter->Close()
254   Операция — delete FileWriter
255   Записывает в FileWriter значение NULL
257   Вызывает UE_LOGF(LogCollisionAnalyzer, Log, "Saved collision analyzer data to file '%ls'.", *ProfileFileName)
259 Иначе
261   Вызывает UE_LOGF(LogCollisionAnalyzer, Warning, "Unable to save collision analyzer data to file '%ls'.", *ProfileFileName)
```

<a id="sym-939021"></a>

## FCollisionAnalyzer::LoadCollisionProfileData

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.cpp, строка 265 · function

```
void FCollisionAnalyzer::LoadCollisionProfileData(FString ProfileFileName)
```

AST · строки 265–310

```
267 Объявляет — FArchive* FileReader = IFileManager::Get().CreateFileReader(*ProfileFileName);
269 Объявляет — bool bSuccess = false;
271 Если (FileReader != nullptr)
273   Объявляет — FCollisionAnalyzerProxyArchive Ar(*FileReader);
275   Объявляет — int32 Magic;
276   Операция — Ar << Magic
277   Если (Magic == COLLISION_ANALYZER_MAGIC)
279     Объявляет — int32 Version;
280     Операция — Ar << Version
281     Если (Version == COLLISION_ANALYZER_VERSION)
284       Вызывает Queries.Reset()
285       Вызывает DrawQueryIndices.Empty()
286       Записывает в CurrentFrameNum значение 0
289       Операция — Ar << Queries
292       Вызывает QueriesChangedEvent.Broadcast()
294       Вызывает UE_LOGF(LogCollisionAnalyzer, Log, "Loaded collision analyzer data from file '%ls'.", *ProfileFileName)
296       Записывает в bSuccess значение true
301   Вызывает FileReader->Close()
302   Операция — delete FileReader
303   Записывает в FileReader значение NULL
306 Если (!bSuccess)
308   Вызывает UE_LOGF(LogCollisionAnalyzer, Warning, "Unable to load collision analyzer data from file '%ls'.", *ProfileFileName)
```

<a id="sym-939022"></a>

## FCAQuery::FCAQuery

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 18 · prototype

```
FCAQuery::FCAQuery()
```

[Разбор связанной реализации](symbols-0940.md#sym-939010)

<a id="sym-939023"></a>

## FCAQuery::~FCAQuery

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 19 · prototype

```
FCAQuery::~FCAQuery()
```

[Разбор связанной реализации](symbols-0940.md#sym-939011)

<a id="sym-939024"></a>

## FCollisionAnalyzer::CaptureQuery

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 46 · prototype

```
void FCollisionAnalyzer::CaptureQuery(const FVector & Start,const FVector & End,const FQuat & Rot,ECAQueryType::Type QueryType,ECAQueryShape::Type QueryShape,ECAQueryMode::Type QueryMode,const FVector & Dims,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams,const TArray<FHitResult> & Results,const TArray<FHitResult> & TouchAllResults,double CPUTime)
```

[Разбор связанной реализации](symbols-0940.md#sym-939014)

Комментарий исходника

```
~ Begin ICollisionAnalyzer Interface
```

<a id="sym-939025"></a>

## FCollisionAnalyzer::SummonUI

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 63 · prototype

```
TSharedPtr<SWidget> FCollisionAnalyzer::SummonUI()
```

[Разбор связанной реализации](symbols-0940.md#sym-939015)

Комментарий исходника

```
Returns a new Collision Analyzer widget.
```

<a id="sym-939026"></a>

## FCollisionAnalyzer::TickAnalyzer

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 65 · prototype

```
void FCollisionAnalyzer::TickAnalyzer(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0940.md#sym-939017)

<a id="sym-939027"></a>

## FCollisionAnalyzer::IsRecording

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 66 · prototype

```
bool FCollisionAnalyzer::IsRecording()
```

[Разбор связанной реализации](symbols-0940.md#sym-939016)

<a id="sym-939028"></a>

## FCollisionAnalyzer::SetIsRecording

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 70 · prototype

```
void FCollisionAnalyzer::SetIsRecording(bool bNewRecording)
```

[Разбор связанной реализации](symbols-0940.md#sym-939018)

Комментарий исходника

```
Change the current recording state
```

<a id="sym-939029"></a>

## FCollisionAnalyzer::GetNumFramesOfRecording

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 72 · prototype

```
int32 FCollisionAnalyzer::GetNumFramesOfRecording()
```

[Разбор связанной реализации](symbols-0940.md#sym-939019)

Комментарий исходника

```
Get the current number of frames we have recorded
```

<a id="sym-939030"></a>

## FCollisionAnalyzer::FCollisionAnalyzer

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 74 · function

```
FCollisionAnalyzer::FCollisionAnalyzer()
```

AST · строки 74–79

```
75 Инициализирует — : DrawBox(ForceInit) , CurrentFrameNum(0) , bIsRecording(false)
78 Пустое тело функции.
```

<a id="sym-939031"></a>

## FCollisionAnalyzer::~FCollisionAnalyzer

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 81 · prototype

```
FCollisionAnalyzer::~FCollisionAnalyzer()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939032"></a>

## FCollisionAnalyzer::DECLARE_EVENT

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 90 · prototype

```
FCollisionAnalyzer::DECLARE_EVENT(FCollisionAnalyzer,FQueriesChangedEvent)
```

Явное объявление · строки 90–90

```
Объявляет событие. Аргументы объявления — (FCollisionAnalyzer,FQueriesChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-939033"></a>

## FCollisionAnalyzer::OnQueriesChanged

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 91 · function

```
FQueriesChangedEvent & FCollisionAnalyzer::OnQueriesChanged()
```

Границы Ctags · строки 91–91

```
91 Возвращает QueriesChangedEvent
```

<a id="sym-939034"></a>

## FCollisionAnalyzer::OnQueryAdded

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 92 · function

```
FQueriesChangedEvent & FCollisionAnalyzer::OnQueryAdded()
```

Границы Ctags · строки 92–92

```
92 Возвращает QueryAddedEvent
```

<a id="sym-939035"></a>

## FCollisionAnalyzer::SaveCollisionProfileData

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 95 · prototype

```
void FCollisionAnalyzer::SaveCollisionProfileData(FString ProfileFileName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939020)

Комментарий исходника

```
Save current data to a file
```

<a id="sym-939036"></a>

## FCollisionAnalyzer::LoadCollisionProfileData

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 97 · prototype

```
void FCollisionAnalyzer::LoadCollisionProfileData(FString ProfileFileName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939021)

Комментарий исходника

```
Load data from file
```

<a id="sym-939037"></a>

## FCollisionAnalyzerProxyArchive::FCollisionAnalyzerProxyArchive

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 124 · function

```
FCollisionAnalyzerProxyArchive::FCollisionAnalyzerProxyArchive(FArchive & InInnerArchive)
```

AST · строки 124–126

```
125 Инициализирует — : FNameAsStringProxyArchive(InInnerArchive)
126 Пустое тело функции.
```

<a id="sym-939038"></a>

## FCollisionAnalyzerProxyArchive::operator <<

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzer.h, строка 130 · function

```
FArchive & FCollisionAnalyzerProxyArchive::operator <<(struct FWeakObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 130–133

```
132 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Value)
```

<a id="sym-939039"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCollisionAnalyzer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-939040"></a>

## IMPLEMENT_MODULE

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FCollisionAnalyzerModule,CollisionAnalyzer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-939041"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerModule.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogCollisionAnalyzer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-939042"></a>

## FCollisionAnalyzerModule::StartupModule

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerModule.cpp, строка 24 · function

```
void FCollisionAnalyzerModule::StartupModule()
```

AST · строки 24–35

```
26 Вызывает FCollisionAnalyzerStyle::Initialize()
28 Записывает в CollisionAnalyzer значение new FCollisionAnalyzer()
30 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(CollisionAnalyzerModule::CollisionAnalyzerApp, FOnSpawnTab::CreateRaw(this, &FCollisionAnalyzerModule::SpawnCollisionAnalyzerTab)) .SetDisplayName(NSLOCTEXT("CollisionAnalyzerModule", "TabTitle", "Collision Analyzer")) .SetTooltipText(NSLOCTEXT("CollisionAnalyzerModule", "TooltipText", "Open the Collision Analyzer tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "CollisionAnalyzer.TabIcon"))
```

<a id="sym-939043"></a>

## FCollisionAnalyzerModule::ShutdownModule

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerModule.cpp, строка 37 · function

```
void FCollisionAnalyzerModule::ShutdownModule()
```

AST · строки 37–46

```
39 Если (CollisionAnalyzer != NULL)
41   Операция — delete CollisionAnalyzer
42   Записывает в CollisionAnalyzer значение NULL
45 Вызывает FCollisionAnalyzerStyle::Shutdown()
```

<a id="sym-939044"></a>

## FCollisionAnalyzerModule::SpawnCollisionAnalyzerTab

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerModule.cpp, строка 48 · function

```
TSharedRef<SDockTab> FCollisionAnalyzerModule::SpawnCollisionAnalyzerTab(const FSpawnTabArgs & Args)
```

AST · строки 48–57

```
50 Вызывает check(CollisionAnalyzer)
52 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ CollisionAnalyzer->SummonUI().ToSharedRef() ]
```

<a id="sym-939045"></a>

## FCollisionAnalyzerStyle::FStyle::FStyle

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.cpp, строка 11 · function

```
FCollisionAnalyzerStyle::FStyle::FStyle()
```

Границы Ctags · строки 11–15

```
13 Пустое тело функции.
```

<a id="sym-939046"></a>

## FCollisionAnalyzerStyle::FStyle::Initialize

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.cpp, строка 17 · function

```
void FCollisionAnalyzerStyle::FStyle::Initialize()
```

Границы Ctags · строки 17–56

```
19 Вызывает StyleInstance->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
20 Вызывает StyleInstance->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
22 Объявляет — const FLinearColor SelectionColor(0.728f, 0.364f, 0.003f);
23 Объявляет — const FLinearColor SelectionColor_Pressed(0.701f, 0.225f, 0.003f);
25 Объявляет — const FCheckBoxStyle ToggleButtonStyle = FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetUncheckedImage(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(1, 1, 1, 0.1f))) .SetUncheckedHoveredImage(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, SelectionColor)) .SetUncheckedPressedImage(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, SelectionColor_Pressed)) .SetCheckedImage(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, SelectionColor_Pressed)) .SetCheckedHoveredImage(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, SelectionColor)) .SetCheckedPressedImage(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, SelectionColor_Pressed));
33 Вызывает StyleInstance->Set("ToggleButtonCheckbox", ToggleButtonStyle)
35 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
36 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
38 Объявляет — const FButtonStyle CommonButtonStyle = FButtonStyle() .SetNormal(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(1, 1, 1, 0.1f))) .SetHovered(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, SelectionColor)) .SetPressed(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, SelectionColor_Pressed));
42 Вызывает StyleInstance->Set("CommonButton", CommonButtonStyle)
44 Вызывает StyleInstance->Set("CollisionAnalyzer.TabIcon", new IMAGE_BRUSH("Icons/icon_tab_CollisionAnalyser_16x", Icon16x16))
45 Вызывает StyleInstance->Set("CollisionAnalyzer.Record", new IMAGE_BRUSH("Icons/CA_Record", Icon24x24))
46 Вызывает StyleInstance->Set("CollisionAnalyzer.Stop", new IMAGE_BRUSH("Icons/CA_Stop", Icon24x24))
47 Вызывает StyleInstance->Set("CollisionAnalyzer.ShowRecent", new IMAGE_BRUSH("Icons/CA_ShowRecent", Icon24x24))
48 Вызывает StyleInstance->Set("CollisionAnalyzer.Group", new IMAGE_BRUSH("Icons/CA_Group", FVector2D(10, 18)))
49 Вызывает StyleInstance->Set("CollisionAnalyzer.GroupBackground", new BOX_BRUSH("Icons/CA_GroupBackground", FMargin(4.f / 16.f)))
50 Вызывает StyleInstance->Set("CollisionAnalyzer.Save", new IMAGE_BRUSH("Icons/icon_file_save_40x", Icon24x24))
51 Вызывает StyleInstance->Set("CollisionAnalyzer.Load", new IMAGE_BRUSH("Icons/icon_file_open_40x", Icon24x24))
53 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance.Get())
55 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
```

<a id="sym-939047"></a>

## FCollisionAnalyzerStyle::Initialize

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.cpp, строка 59 · function

```
void FCollisionAnalyzerStyle::Initialize()
```

AST · строки 59–63

```
61 Записывает в StyleInstance значение MakeShareable(new FCollisionAnalyzerStyle::FStyle)
62 Вызывает StyleInstance->Initialize()
```

<a id="sym-939048"></a>

## FCollisionAnalyzerStyle::Shutdown

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.cpp, строка 65 · function

```
void FCollisionAnalyzerStyle::Shutdown()
```

AST · строки 65–73

```
67 Если (StyleInstance.IsValid())
69   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance.Get())
70   Вызывает ensure(StyleInstance.IsUnique())
71   Вызывает StyleInstance.Reset()
```

<a id="sym-939049"></a>

## FCollisionAnalyzerStyle::Get

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.cpp, строка 75 · function

```
TSharedPtr<ISlateStyle> FCollisionAnalyzerStyle::Get()
```

AST · строки 75–78

```
77 Возвращает StyleInstance
```

<a id="sym-939050"></a>

## FCollisionAnalyzerStyle::FStyle::FStyle

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.h, строка 20 · prototype

```
FCollisionAnalyzerStyle::FStyle::FStyle()
```

[Разбор связанной реализации](symbols-0940.md#sym-939045)

<a id="sym-939051"></a>

## FCollisionAnalyzerStyle::FStyle::Initialize

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.h, строка 22 · prototype

```
void FCollisionAnalyzerStyle::FStyle::Initialize()
```

[Разбор связанной реализации](symbols-0940.md#sym-939046)

<a id="sym-939052"></a>

## FCollisionAnalyzerStyle::Initialize

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.h, строка 25 · prototype

```
void FCollisionAnalyzerStyle::Initialize()
```

[Разбор связанной реализации](symbols-0940.md#sym-939047)

<a id="sym-939053"></a>

## FCollisionAnalyzerStyle::Shutdown

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.h, строка 27 · prototype

```
void FCollisionAnalyzerStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0940.md#sym-939048)

<a id="sym-939054"></a>

## FCollisionAnalyzerStyle::Get

Source/Developer/CollisionAnalyzer/Private/CollisionAnalyzerStyle.h, строка 29 · prototype

```
TSharedPtr<class ISlateStyle> FCollisionAnalyzerStyle::Get()
```

[Разбор связанной реализации](symbols-0940.md#sym-939049)

<a id="sym-939055"></a>

## GetReasonForMiss

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 16 · function

```
FText GetReasonForMiss(const UPrimitiveComponent * MissedComp,const FCAQuery * Query)
```

AST · строки 16–42

```
18 Если (MissedComp != NULL && Query != NULL)
20   Если (MissedComp->GetOwner() && !MissedComp->GetOwner()->GetActorEnableCollision())
22     Возвращает FText::Format(LOCTEXT("MissReasonActorCollisionDisabledFmt", "Owning Actor '{0}' has all collision disabled (SetActorEnableCollision)"), FText::FromString(MissedComp->GetOwner()->GetName()))
25   Если (!MissedComp->IsCollisionEnabled())
27     Возвращает FText::Format(LOCTEXT("MissReasonComponentCollisionDisabledFmt", "Component '{0}' has CollisionEnabled == NoCollision"), FText::FromString(MissedComp->GetName()))
30   Если (MissedComp->GetCollisionResponseToChannel(Query->Channel) == ECR_Ignore)
32     Возвращает FText::Format(LOCTEXT("MissReasonComponentIgnoresChannelFmt", "Component '{0}' ignores this channel."), FText::FromString(MissedComp->GetName()))
35   Если (Query->ResponseParams.CollisionResponse.GetResponse(MissedComp->GetCollisionObjectType()) == ECR_Ignore)
37     Возвращает FText::Format(LOCTEXT("MissReasonQueryIgnoresComponentFmt", "Query ignores Component '{0}' movement channel."), FText::FromString(MissedComp->GetName()))
41 Возвращает LOCTEXT("MissReasonUnknown", "Unknown")
```

<a id="sym-939056"></a>

## SHitResultRow::SLATE_BEGIN_ARGS

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 49 · function

```
SHitResultRow::SLATE_BEGIN_ARGS(SHitResultRow)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-939057"></a>

## SHitResultRow::Construct

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 56 · function

```
void SHitResultRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 56–61

```
58 Записывает в Info значение InArgs._Info
59 Записывает в OwnerDetailsPtr значение InArgs._OwnerDetailsPtr
60 Вызывает SMultiColumnTableRow< TSharedPtr<FCAHitInfo> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-939058"></a>

## SHitResultRow::GenerateWidgetForColumn

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 64 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SHitResultRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 64–135

```
67 Объявляет — FSlateColor ResultColor = FSlateColor::UseForeground();
68 Объявляет — FText TooltipText = FText::GetEmpty();
69 Если (Info->bMiss)
71   Записывает в ResultColor значение FLinearColor(0.4f,0.4f,0.65f)
72   Записывает в TooltipText значение FText::Format(LOCTEXT("MissToolTipFmt", "Miss: {0}"), GetReasonForMiss(Info->Result.Component.Get(), OwnerDetailsPtr.Pin()->GetCurrentQuery()))
74 Иначе
74   Если (Info->Result.bBlockingHit && Info->Result.bStartPenetrating)
76     Записывает в ResultColor значение FLinearColor(1.f,0.25f,0.25f)
81 Если (ColumnName == TEXT("Time"))
83   Объявляет — static const FNumberFormattingOptions TimeNumberFormat = FNumberFormattingOptions() .SetMinimumFractionalDigits(3) .SetMaximumFractionalDigits(3);
87   Возвращает SNew(STextBlock) .ColorAndOpacity( ResultColor ) .ToolTipText( TooltipText ) .Text( FText::AsNumber(Info->Result.Time, &TimeNumberFormat) )
92 Иначе
92   Если (ColumnName == TEXT("Type"))
94     Объявляет — FText TypeText = FText::GetEmpty();
95     Если (Info->bMiss)
97       Записывает в TypeText значение LOCTEXT("MissLabel", "Miss")
99     Иначе
99       Если (Info->Result.bBlockingHit)
101         Записывает в TypeText значение LOCTEXT("BlockLabel", "Block")
103       Иначе
105         Записывает в TypeText значение LOCTEXT("TouchLabel", "Touch")
108     Возвращает SNew(STextBlock) .ColorAndOpacity( ResultColor ) .ToolTipText( TooltipText ) .Text( TypeText )
113   Иначе
113     Если (ColumnName == TEXT("Component"))
115       Объявляет — FText LongName = LOCTEXT("InvalidLabel", "Invalid");
116       Если (Info->Result.Component.IsValid())
118         Записывает в LongName значение FText::FromString(Info->Result.Component.Get()->GetReadableName())
121       Возвращает SNew(STextBlock) .ColorAndOpacity( ResultColor ) .ToolTipText( TooltipText ) .Text( LongName )
126     Иначе
126       Если (ColumnName == TEXT("Normal"))
128         Возвращает SNew(STextBlock) .ColorAndOpacity( ResultColor ) .ToolTipText( TooltipText ) .Text( FText::FromString(Info->Result.Normal.ToString()) )
134 Возвращает SNullWidget::NullWidget
```

<a id="sym-939059"></a>

## SCAQueryDetails::Construct

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 150 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCAQueryDetails::Construct(const FArguments & InArgs,TSharedPtr<SCollisionAnalyzer> OwningAnalyzerWidget)
```

AST · строки 150–236

```
152 Записывает в bDisplayQuery значение false
153 Записывает в bShowMisses значение false
154 Записывает в OwningAnalyzerWidgetPtr значение OwningAnalyzerWidget
156 Операция — ChildSlot [ SNew(SVerticalBox) // Top area is info on the trace +SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .BorderImage(FCollisionAnalyzerStyle::Get()->GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) // Left is start/end locations +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SGridPanel) +SGridPanel::Slot(0,0) .Padding(2) [ SNew(STextBlock) .Text(LOCTEXT("QueryStart", "Start:")) ] +SGridPanel::Slot(1,0) .Padding(2) [ SNew(STextBlock) .Text(this, &SCAQueryDetails::GetStartText) ] +SGridPanel::Slot(0,1) .Padding(2) [ SNew(STextBlock) .Text(LOCTEXT("QueryEnd", "End:")) ] +SGridPanel::Slot(1,1) .Padding(2) [ SNew(STextBlock) .Text(this, &SCAQueryDetails::GetEndText) ] ] // Right has controls +SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Top) .Padding(4,0) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SCAQueryDetails::OnToggleShowMisses) .Content() [ SNew(STextBlock) .Text(LOCTEXT("ShowMisses", "Show Misses")) ] ] ] ] // Bottom area is list of hits +SVerticalBox::Slot() .FillHeight(1) [ SNew(SBorder) .BorderImage(FCollisionAnalyzerStyle::Get()->GetBrush("Menu.Background")) .Padding(1.0) [ SAssignNew(ResultListWidget, SListView< TSharedPtr<FCAHitInfo> >) .ListItemsSource(&ResultList) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SCAQueryDetails::ResultListSelectionChanged) .OnGenerateRow(this, &SCAQueryDetails::ResultListGenerateRow) .HeaderRow( SNew(SHeaderRow) +SHeaderRow::Column("Time").DefaultLabel(LOCTEXT("ResultListTimeHeader", "Time")).FillWidth(0.7) +SHeaderRow::Column("Type").DefaultLabel(LOCTEXT("ResultListTypeHeader", "Type")).FillWidth(0.7) +SHeaderRow::Column("Component").DefaultLabel(LOCTEXT("ResultListComponentHeader", "Component")).FillWidth(3) +SHeaderRow::Column("Normal").DefaultLabel(LOCTEXT("ResultListNormalHeader", "Normal")).FillWidth(1.8) ) ] ] ]
```

<a id="sym-939060"></a>

## SCAQueryDetails::GetStartText

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 239 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SCAQueryDetails::GetStartText() const
```

AST · строки 239–242

```
241 Возвращает bDisplayQuery ? CurrentQuery.Start.ToText() : FText::GetEmpty()
```

<a id="sym-939061"></a>

## SCAQueryDetails::GetEndText

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 244 · function

```
FText SCAQueryDetails::GetEndText() const
```

AST · строки 244–247

```
246 Возвращает bDisplayQuery ? CurrentQuery.End.ToText() : FText::GetEmpty()
```

<a id="sym-939062"></a>

## SCAQueryDetails::ResultListGenerateRow

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 249 · function

```
TSharedRef<ITableRow> SCAQueryDetails::ResultListGenerateRow(TSharedPtr<FCAHitInfo> Info,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 249–254

```
251 Возвращает SNew(SHitResultRow, OwnerTable) .Info(Info) .OwnerDetailsPtr(SharedThis(this))
```

<a id="sym-939063"></a>

## SCAQueryDetails::UpdateDisplayedBox

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 256 · function

```
void SCAQueryDetails::UpdateDisplayedBox()
```

AST · строки 256–273

```
258 Объявляет — FCollisionAnalyzer* Analyzer = OwningAnalyzerWidgetPtr.Pin()->Analyzer;
259 Записывает в Analyzer->DrawBox значение FBox(ForceInit)
261 Если (bDisplayQuery)
263   Объявляет — TArray< TSharedPtr<FCAHitInfo> > SelectedInfos = ResultListWidget->GetSelectedItems();
264   Если (SelectedInfos.Num() > 0)
266     Объявляет — UPrimitiveComponent* HitComp = SelectedInfos[0]->Result.Component.Get();
267     Если (HitComp != NULL)
269       Записывает в Analyzer->DrawBox значение HitComp->Bounds.GetBox()
```

<a id="sym-939064"></a>

## SCAQueryDetails::ResultListSelectionChanged

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 276 · function

```
void SCAQueryDetails::ResultListSelectionChanged(TSharedPtr<FCAHitInfo> SelectedInfos,ESelectInfo::Type SelectInfo)
```

Передаёт управление UpdateDisplayedBox без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает UpdateDisplayedBox()
```

<a id="sym-939065"></a>

## SCAQueryDetails::OnToggleShowMisses

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 282 · function

```
void SCAQueryDetails::OnToggleShowMisses(ECheckBoxState InCheckboxState)
```

AST · строки 282–286

```
284 Записывает в bShowMisses значение (InCheckboxState == ECheckBoxState::Checked)
285 Вызывает UpdateResultList()
```

<a id="sym-939066"></a>

## SCAQueryDetails::GetShowMissesState

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 288 · function

```
ECheckBoxState SCAQueryDetails::GetShowMissesState() const
```

Выбирает возвращаемое выражение по условию bShowMisses. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 288–291

```
290 Возвращает bShowMisses ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-939067"></a>

## ResultsContainComponent

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 295 · function

```
bool ResultsContainComponent(const TArray<FHitResult> & Results,UPrimitiveComponent * Component)
```

AST · строки 295–305

```
297 Цикл — for(int32 i=0; i<Results.Num(); i++)
299   Если (Results[i].Component.Get() == Component)
301     Возвращает true
304 Возвращает false
```

<a id="sym-939068"></a>

## SCAQueryDetails::UpdateResultList

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 307 · function

```
void SCAQueryDetails::UpdateResultList()
```

AST с фрагментами · строки 307–349

```
309 Вызывает ResultList.Empty()
310 Вызывает UpdateDisplayedBox()
312 Если (bDisplayQuery)
315   Цикл — for(int32 i=0; i<CurrentQuery.Results.Num(); i++)
317     Вызывает ResultList.Add( FCAHitInfo::Make(CurrentQuery.Results[i], false) )
321   Если (bShowMisses)
323     Цикл — for(int32 i=0; i<CurrentQuery.TouchAllResults.Num(); i++)
325       Объявляет — FHitResult& MissResult = CurrentQuery.TouchAllResults[i];
326       Если (MissResult.Component.IsValid() && !ResultsContainComponent(CurrentQuery.Results, MissResult.Component.Get()))
328         Вызывает ResultList.Add( FCAHitInfo::Make(MissResult, true) )
334   Операция — struct FCompareFCAHitInfo { FORCEINLINE bool operator()( const TSharedPtr<FCAHitInfo> A, const TSharedPtr<FCAHitInfo> B ) const { check(A.IsValid()); check(B.IsValid()); return A->Result.Time < B->Result.Time; } }
344   Вызывает ResultList.Sort( FCompareFCAHitInfo() )
348 Вызывает ResultListWidget->RequestListRefresh()
```

<a id="sym-939069"></a>

## SCAQueryDetails::UpdateResultList::FCompareFCAHitInfo::operator ()

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 336 · function

```
bool SCAQueryDetails::UpdateResultList::FCompareFCAHitInfo::operator ()(const TSharedPtr<FCAHitInfo> A,const TSharedPtr<FCAHitInfo> B) const
```

AST · строки 336–341

```
338 Вызывает check(A.IsValid())
339 Вызывает check(B.IsValid())
340 Возвращает A->Result.Time < B->Result.Time
```

<a id="sym-939070"></a>

## SCAQueryDetails::SetCurrentQuery

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 351 · function

```
void SCAQueryDetails::SetCurrentQuery(const FCAQuery & NewQuery)
```

AST · строки 351–356

```
353 Записывает в bDisplayQuery значение true
354 Записывает в CurrentQuery значение NewQuery
355 Вызывает UpdateResultList()
```

<a id="sym-939071"></a>

## SCAQueryDetails::ClearCurrentQuery

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 358 · function

```
void SCAQueryDetails::ClearCurrentQuery()
```

AST · строки 358–363

```
360 Записывает в bDisplayQuery значение false
361 Вызывает ResultList.Empty()
362 Вызывает UpdateDisplayedBox()
```

<a id="sym-939072"></a>

## SCAQueryDetails::GetCurrentQuery

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.cpp, строка 365 · function

```
FCAQuery * SCAQueryDetails::GetCurrentQuery()
```

AST · строки 365–368

```
367 Возвращает bDisplayQuery ? &CurrentQuery : NULL
```

<a id="sym-939073"></a>

## FCAHitInfo::Make

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 23 · function

```
TSharedRef<FCAHitInfo> FCAHitInfo::Make(FHitResult & Result,bool bMiss)
```

AST · строки 23–27

```
25 Объявляет — TSharedRef<FCAHitInfo> NewItem = MakeShareable(new FCAHitInfo(Result, bMiss));
26 Возвращает NewItem
```

<a id="sym-939074"></a>

## FCAHitInfo::FCAHitInfo

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 30 · function

```
FCAHitInfo::FCAHitInfo(FHitResult & InResult,bool bInMiss)
```

AST · строки 30–33

```
31 Инициализирует — : Result(InResult) , bMiss(bInMiss)
33 Пустое тело функции.
```

<a id="sym-939075"></a>

## SCAQueryDetails::SLATE_BEGIN_ARGS

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 41 · function

```
SCAQueryDetails::SLATE_BEGIN_ARGS(SCAQueryDetails)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-939076"></a>

## SCAQueryDetails::Construct

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 47 · prototype

```
void SCAQueryDetails::Construct(const FArguments & InArgs,TSharedPtr<SCollisionAnalyzer> OwningAnalyzerWidget)
```

Реализация для этой записи пока не установлена.

<a id="sym-939077"></a>

## SCAQueryDetails::SetCurrentQuery

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 50 · prototype

```
void SCAQueryDetails::SetCurrentQuery(const FCAQuery & NewQuery)
```

[Разбор связанной реализации](symbols-0940.md#sym-939070)

Комментарий исходника

```
Set the current query to display
```

<a id="sym-939078"></a>

## SCAQueryDetails::ClearCurrentQuery

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 52 · prototype

```
void SCAQueryDetails::ClearCurrentQuery()
```

[Разбор связанной реализации](symbols-0940.md#sym-939071)

Комментарий исходника

```
Show no query
```

<a id="sym-939079"></a>

## SCAQueryDetails::GetCurrentQuery

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 54 · prototype

```
FCAQuery * SCAQueryDetails::GetCurrentQuery()
```

[Разбор связанной реализации](symbols-0940.md#sym-939072)

Комментарий исходника

```
Get current query
```

<a id="sym-939080"></a>

## SCAQueryDetails::GetStartText

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 57 · prototype

```
FText SCAQueryDetails::GetStartText() const
```

Комментарий исходника

```
Get delegates
```

<a id="sym-939081"></a>

## SCAQueryDetails::GetEndText

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 58 · prototype

```
FText SCAQueryDetails::GetEndText() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939061)

<a id="sym-939082"></a>

## SCAQueryDetails::GetShowMissesState

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 59 · prototype

```
ECheckBoxState SCAQueryDetails::GetShowMissesState() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939066)

<a id="sym-939083"></a>

## SCAQueryDetails::ResultListGenerateRow

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 61 · prototype

```
TSharedRef<ITableRow> SCAQueryDetails::ResultListGenerateRow(TSharedPtr<FCAHitInfo> Info,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0940.md#sym-939062)

Комментарий исходника

```
List delegates
```

<a id="sym-939084"></a>

## SCAQueryDetails::ResultListSelectionChanged

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 62 · prototype

```
void SCAQueryDetails::ResultListSelectionChanged(TSharedPtr<FCAHitInfo> SelectedInfos,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0940.md#sym-939064)

<a id="sym-939085"></a>

## SCAQueryDetails::OnToggleShowMisses

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 64 · prototype

```
void SCAQueryDetails::OnToggleShowMisses(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0940.md#sym-939065)

Комментарий исходника

```
Handler delegates
```

<a id="sym-939086"></a>

## SCAQueryDetails::UpdateResultList

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 69 · prototype

```
void SCAQueryDetails::UpdateResultList()
```

[Разбор связанной реализации](symbols-0940.md#sym-939068)

Комментарий исходника

```
Update ResultList from CurrentQuery
```

<a id="sym-939087"></a>

## SCAQueryDetails::UpdateDisplayedBox

Source/Developer/CollisionAnalyzer/Private/SCAQueryDetails.h, строка 71 · prototype

```
void SCAQueryDetails::UpdateDisplayedBox()
```

[Разбор связанной реализации](symbols-0940.md#sym-939063)

Комментарий исходника

```
Update the box we are drawing
```

<a id="sym-939088"></a>

## SCAQueryTableRow::Construct

Source/Developer/CollisionAnalyzer/Private/SCAQueryTableRow.cpp, строка 9 · function

```
void SCAQueryTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 9–19

```
11 Записывает в Item значение InArgs._Item
12 Записывает в OwnerAnalyzerWidgetPtr значение InArgs._OwnerAnalyzerWidget
13 Вызывает SMultiColumnTableRow< TSharedPtr<FQueryTreeItem> >::Construct(FSuperRowType::FArguments(), InOwnerTableView)
15 Если (Item->bIsGroup)
17   Вызывает SetBorderImage(FCollisionAnalyzerStyle::Get()->GetBrush("CollisionAnalyzer.GroupBackground"))
```

<a id="sym-939089"></a>

## SCAQueryTableRow::GenerateWidgetForColumn

Source/Developer/CollisionAnalyzer/Private/SCAQueryTableRow.cpp, строка 21 · function

```
TSharedRef<SWidget> SCAQueryTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 21–133

```
23 Объявляет — TSharedPtr<SCollisionAnalyzer> OwnerAnalyzerWidget = OwnerAnalyzerWidgetPtr.Pin();
26 Если (Item->bIsGroup)
28   Если (ColumnName == SCollisionAnalyzer::IDColumnName)
30     Возвращает SNew(SExpanderArrow, SharedThis(this))
32   Иначе
32     Если (ColumnName == SCollisionAnalyzer::FrameColumnName && OwnerAnalyzerWidget->GroupBy == EQueryGroupMode::ByFrameNum)
34       Возвращает SNew(STextBlock) .Font(FCollisionAnalyzerStyle::Get()->GetFontStyle("BoldFont")) .Text(FText::AsNumber(Item->FrameNum))
38     Иначе
38       Если (ColumnName == SCollisionAnalyzer::TagColumnName && OwnerAnalyzerWidget->GroupBy == EQueryGroupMode::ByTag)
40         Возвращает SNew(STextBlock) .Font(FCollisionAnalyzerStyle::Get()->GetFontStyle("BoldFont")) .Text(FText::FromName(Item->GroupName))
44       Иначе
44         Если (ColumnName == SCollisionAnalyzer::OwnerColumnName && OwnerAnalyzerWidget->GroupBy == EQueryGroupMode::ByOwnerTag)
46           Возвращает SNew(STextBlock) .Font(FCollisionAnalyzerStyle::Get()->GetFontStyle("BoldFont")) .Text(FText::FromName(Item->GroupName))
50         Иначе
50           Если (ColumnName == SCollisionAnalyzer::TimeColumnName)
52             Возвращает SNew(STextBlock) .Font(FCollisionAnalyzerStyle::Get()->GetFontStyle("BoldFont")) .Text(this, &SCAQueryTableRow::GetTotalTimeText)
58 Иначе
60   Объявляет — const int32 QueryId = Item->QueryIndex;
61   Если (QueryId >= OwnerAnalyzerWidget->Analyzer->Queries.Num())
63     Возвращает SNew(STextBlock) .Text( LOCTEXT("ErrorMessage", "ERROR") )
67   Объявляет — FCAQuery& Query = OwnerAnalyzerWidget->Analyzer->Queries[QueryId];
69   Если (ColumnName == SCollisionAnalyzer::IDColumnName)
71     Возвращает SNew(STextBlock) .Text( FText::AsNumber(QueryId) )
74   Иначе
74     Если (ColumnName == SCollisionAnalyzer::FrameColumnName)
76       Возвращает SNew(STextBlock) .Text( FText::AsNumber(Query.FrameNum) )
79     Иначе
79       Если (ColumnName == SCollisionAnalyzer::TypeColumnName)
81         Возвращает SNew(STextBlock) .Text(FText::FromString(SCollisionAnalyzer::QueryTypeToString(Query.Type)))
84       Иначе
84         Если (ColumnName == SCollisionAnalyzer::ShapeColumnName)
87           Объявляет — FString ShapeString;
88           Если (Query.Type != ECAQueryType::Raycast)
90             Записывает в ShapeString значение SCollisionAnalyzer::QueryShapeToString(Query.Shape)
93           Возвращает SNew(STextBlock) .Text(FText::FromString(ShapeString))
96         Иначе
96           Если (ColumnName == SCollisionAnalyzer::ModeColumnName)
98             Возвращает SNew(STextBlock) .Text(FText::FromString(SCollisionAnalyzer::QueryModeToString(Query.Mode)))
101           Иначе
101             Если (ColumnName == SCollisionAnalyzer::TagColumnName)
103               Возвращает SNew(STextBlock) .Text(FText::FromName(Query.Params.TraceTag))
106             Иначе
106               Если (ColumnName == SCollisionAnalyzer::OwnerColumnName)
108                 Возвращает SNew(STextBlock) .Text(FText::FromName(Query.Params.OwnerTag))
111               Иначе
111                 Если (ColumnName == SCollisionAnalyzer::NumBlockColumnName)
113                   Объявляет — FHitResult* FirstHit = FHitResult::GetFirstBlockingHit(Query.Results);
114                   Объявляет — bool bStartPenetrating = (FirstHit != NULL) && FirstHit->bStartPenetrating;
116                   Возвращает SNew(STextBlock) .Text(FText::AsNumber(FHitResult::GetNumBlockingHits(Query.Results))) .ColorAndOpacity(bStartPenetrating ? FLinearColor(1.f,0.25f,0.25f) : FSlateColor::UseForeground() )
120                 Иначе
120                   Если (ColumnName == SCollisionAnalyzer::NumTouchColumnName)
122                     Возвращает SNew(STextBlock) .Text(FText::AsNumber(FHitResult::GetNumOverlapHits(Query.Results)))
125                   Иначе
125                     Если (ColumnName == SCollisionAnalyzer::TimeColumnName)
127                       Возвращает SNew(STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%.3f"), Query.CPUTime)))
132 Возвращает SNullWidget::NullWidget
```

<a id="sym-939090"></a>

## SCAQueryTableRow::GetTotalTimeText

Source/Developer/CollisionAnalyzer/Private/SCAQueryTableRow.cpp, строка 135 · function

```
FText SCAQueryTableRow::GetTotalTimeText() const
```

AST с фрагментами · строки 135–139

```
137 Вызывает check(Item->bIsGroup)
138 Возвращает FText::FromString(FString::Printf(TEXT("%.3f"), Item->TotalCPUTime))
```

<a id="sym-939091"></a>

## SCAQueryTableRow::SLATE_BEGIN_ARGS

Source/Developer/CollisionAnalyzer/Private/SCAQueryTableRow.h, строка 17 · function

```
SCAQueryTableRow::SLATE_BEGIN_ARGS(SCAQueryTableRow)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-939092"></a>

## SCAQueryTableRow::Construct

Source/Developer/CollisionAnalyzer/Private/SCAQueryTableRow.h, строка 25 · prototype

```
void SCAQueryTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0940.md#sym-939088)

<a id="sym-939093"></a>

## SCAQueryTableRow::GenerateWidgetForColumn

Source/Developer/CollisionAnalyzer/Private/SCAQueryTableRow.h, строка 27 · prototype

```
TSharedRef<SWidget> SCAQueryTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939089)

<a id="sym-939094"></a>

## SCAQueryTableRow::GetTotalTimeText

Source/Developer/CollisionAnalyzer/Private/SCAQueryTableRow.h, строка 30 · prototype

```
FText SCAQueryTableRow::GetTotalTimeText() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939090)

Комментарий исходника

```
delegate
```

<a id="sym-939095"></a>

## SCollisionAnalyzer::Construct

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 33 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SCollisionAnalyzer::Construct(const FArguments & InArgs,FCollisionAnalyzer * InAnalyzer)
```

AST · строки 33–353

```
35 Записывает в Analyzer значение InAnalyzer
36 Записывает в bDrawRecentQueries значение false
37 Записывает в FrameFilterNum значение INDEX_NONE
38 Записывает в MinCPUFilterTime значение -1.f
39 Записывает в GroupBy значение EQueryGroupMode::Ungrouped
40 Записывает в SortBy значение EQuerySortMode::ByID
41 Записывает в SortDirection значение EColumnSortMode::Descending
42 Записывает в TotalNumQueries значение 0
44 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar +SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .BorderImage( FCollisionAnalyzerStyle::Get()->GetBrush( "ToolPanel.GroupBorder" ) ) [ SNew(SHorizontalBox) // Record button +SHorizontalBox::Slot() .AutoWidth() .Padding(1) [ SNew(SButton) .ButtonStyle(FCollisionAnalyzerStyle::Get(), "CommonButton") .OnClicked(this, &SCollisionAnalyzer::OnRecordButtonClicked) .ToolTipText(LOCTEXT("CAnalyzerRecord_Tooltip", "Start/stop recording collision data")) .Content() [ SNew(SImage) .Image(this, &SCollisionAnalyzer::GetRecordButtonBrush) ] ] // 'Draw most recent' toggle button +SHorizontalBox::Slot() .AutoWidth() .Padding(1) [ SNew(SCheckBox) .Style(FCollisionAnalyzerStyle::Get(), "ToggleButtonCheckbox") .ToolTipText(LOCTEXT("CAnalyzerToggleRecent_Tooltip", "Toggles drawing of recent collision data")) .OnCheckStateChanged(this, &SCollisionAnalyzer::OnDrawRecentChanged) .IsChecked(this, &SCollisionAnalyzer::GetDrawRecentState) .Content() [ SNew(SImage) .Image(FCollisionAnalyzerStyle::Get()->GetBrush("CollisionAnalyzer.ShowRecent")) ] ] // Load profile + SHorizontalBox::Slot() .AutoWidth() .Padding(1) [ SNew(SButton) .ButtonStyle(FCollisionAnalyzerStyle::Get(), "CommonButton") .OnClicked(this, &SCollisionAnalyzer::OnLoadButtonClicked) .ToolTipText(LOCTEXT("CAnalyzerLoad_Tooltip", "Load a previously recorded collision data session")) .Content() [ SNew(SImage) .Image(FCollisionAnalyzerStyle::Get()->GetBrush("CollisionAnalyzer.Load")) ] ] // Save profile + SHorizontalBox::Slot() .AutoWidth() .Padding(1) [ SNew(SButton) .ButtonStyle(FCollisionAnalyzerStyle::Get(), "CommonButton") .OnClicked(this, &SCollisionAnalyzer::OnSaveButtonClicked) .ToolTipText(LOCTEXT("CAnalyzerSave_Tooltip", "Save the current recorded collision data")) .Content() [ SNew(SImage) .Image(FCollisionAnalyzerStyle::Get()->GetBrush("CollisionAnalyzer.Save")) ] ] ] ] // List area +SVerticalBox::Slot() .FillHeight(1) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(2) [ SNew(SBorder) .BorderImage(FCollisionAnalyzerStyle::Get()->GetBrush("Menu.Background")) .Padding(1.0) [ SAssignNew(QueryTreeWidget, STreeView< TSharedPtr<FQueryTreeItem> >) .TreeItemsSource(&GroupedQueries) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SCollisionAnalyzer::QueryTreeGenerateRow) .OnSelectionChanged(this, &SCollisionAnalyzer::QueryTreeSelectionChanged) .OnGetChildren(this, &SCollisionAnalyzer::OnGetChildrenForQueryGroup) .HeaderRow( SNew(SHeaderRow) // ID +SHeaderRow::Column(IDColumnName) .SortMode(this, &SCollisionAnalyzer::GetIDSortMode) .OnSort(this, &SCollisionAnalyzer::OnSortByChanged) .HAlignCell(HAlign_Left) .FixedWidth(48) [ SNew(STextBlock) .Text(LOCTEXT("QueryListIdHeader", "ID")) ] // Frame number +SHeaderRow::Column(FrameColumnName) .FixedWidth(48) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("QueryListFrameHeader", "Frame")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) // Filter entry +SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(FrameFilterBox, SEditableTextBox) .SelectAllTextWhenFocused(true) .OnTextCommitted(this, &SCollisionAnalyzer::FilterTextCommitted) ] // Group toggle +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FCollisionAnalyzerStyle::Get(), "ToggleButtonCheckbox") .OnCheckStateChanged(this, &SCollisionAnalyzer::OnGroupByFrameChanged) .IsChecked( this, &SCollisionAnalyzer::GetGroupByFrameState) .Content() [ SNew(SImage) .Image(FCollisionAnalyzerStyle::Get()->GetBrush("CollisionAnalyzer.Group")) ] ] ] ] // Type +SHeaderRow::Column(TypeColumnName) .FillWidth(0.5) [ SNew(STextBlock) .Text(LOCTEXT("QueryListTypeHeader", "Type")) ] // Shape +SHeaderRow::Column(ShapeColumnName) .FillWidth(0.5) [ SNew(STextBlock) .Text(LOCTEXT("QueryListShapeHeader", "Shape")) ] // Shape +SHeaderRow::Column(ModeColumnName) .FillWidth(0.5) [ SNew(STextBlock) .Text(LOCTEXT("QueryListModeHeader", "Mode")) ] // Tag +SHeaderRow::Column(TagColumnName) .FillWidth(1.5) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("QueryListTagHeader", "Tag")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) // Filter entry +SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(TagFilterBox, SEditableTextBox) .SelectAllTextWhenFocused(true) .OnTextCommitted(this, &SCollisionAnalyzer::FilterTextCommitted) ] // Group toggle +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FCollisionAnalyzerStyle::Get(), "ToggleButtonCheckbox") .OnCheckStateChanged(this, &SCollisionAnalyzer::OnGroupByTagChanged) .IsChecked( this, &SCollisionAnalyzer::GetGroupByTagState) .Content() [ SNew(SImage) .Image(FCollisionAnalyzerStyle::Get()->GetBrush("CollisionAnalyzer.Group")) ] ] ] ] // Owner +SHeaderRow::Column(OwnerColumnName) .FillWidth(1.5) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("QueryListOwnerHeader", "Owner")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) // Filter entry +SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(OwnerFilterBox, SEditableTextBox) .SelectAllTextWhenFocused(true) .OnTextCommitted(this, &SCollisionAnalyzer::FilterTextCommitted) ] // Group toggle +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .Style(FCollisionAnalyzerStyle::Get(), "ToggleButtonCheckbox") .OnCheckStateChanged(this, &SCollisionAnalyzer::OnGroupByOwnerChanged) .IsChecked( this, &SCollisionAnalyzer::GetGroupByOwnerState) .Content() [ SNew(SImage) .Image(FCollisionAnalyzerStyle::Get()->GetBrush("CollisionAnalyzer.Group")) ] ] ] ] // Num blocking hits +SHeaderRow::Column(NumBlockColumnName) .FixedWidth(24) [ SNew(STextBlock) .Text( LOCTEXT("NumberOfBlockColumnHeader", "#B") ) .ToolTipText( LOCTEXT("NumberBlocksTooltip", "Number of blocking results, red means 'started penetrating'") ) ] // Num touching hits +SHeaderRow::Column(NumTouchColumnName) .FixedWidth(24) [ SNew(STextBlock) .Text( LOCTEXT("NumberOfTouchesColumnHeader", "#T") ) .ToolTipText( LOCTEXT("NumberTouchTooltip", "Number of touching results") ) ] // CPU time +SHeaderRow::Column(TimeColumnName) .SortMode(this, &SCollisionAnalyzer::GetTimeSortMode) .OnSort(this, &SCollisionAnalyzer::OnSortByChanged) .FixedWidth(48) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text( LOCTEXT("QueryMillisecondsColumnHeader", "ms") ) .ToolTipText( LOCTEXT("TimeTooltip", "How long this query took, in ms") ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SAssignNew(TimeFilterBox, SEditableTextBox) .SelectAllTextWhenFocused(true) .OnTextCommitted(this, &SCollisionAnalyzer::FilterTextCommitted) ] ] ) ] ] +SSplitter::Slot() .Value(1) [ SAssignNew(QueryDetailsWidget, SCAQueryDetails, SharedThis(this)) ] ] // Status area +SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .BorderImage(FCollisionAnalyzerStyle::Get()->GetBrush("ToolPanel.GroupBorder")) [ SNew(STextBlock) .Text(this, &SCollisionAnalyzer::GetStatusText) ] ] ]
351 Вызывает Analyzer->OnQueriesChanged().AddSP(this, &SCollisionAnalyzer::OnQueriesChanged)
352 Вызывает Analyzer->OnQueryAdded().AddSP(this, &SCollisionAnalyzer::OnQueryAdded)
```

<a id="sym-939096"></a>

## SCollisionAnalyzer::~SCollisionAnalyzer

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 356 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SCollisionAnalyzer::~SCollisionAnalyzer()
```

AST · строки 356–360

```
358 Вызывает Analyzer->OnQueriesChanged().RemoveAll(this)
359 Вызывает Analyzer->OnQueryAdded().RemoveAll(this)
```

<a id="sym-939097"></a>

## SCollisionAnalyzer::OnQueriesChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 364 · function

```
void SCollisionAnalyzer::OnQueriesChanged()
```

AST · строки 364–368

```
366 Вызывает RebuildFilteredList()
367 Вызывает UpdateDrawnQueries()
```

<a id="sym-939098"></a>

## SCollisionAnalyzer::OnQueryAdded

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 370 · function

```
void SCollisionAnalyzer::OnQueryAdded()
```

AST · строки 370–382

```
372 Объявляет — const int32 NewQueryIndex = Analyzer->Queries.Num()-1;
373 Объявляет — const FCAQuery& NewQuery = Analyzer->Queries[NewQueryIndex];
374 Если (ShouldDisplayQuery(NewQuery))
377   Вызывает AddQueryToGroupedQueries(NewQueryIndex, true)
380 Вызывает QueryTreeWidget->RequestTreeRefresh()
381 Вызывает UpdateDrawnQueries()
```

<a id="sym-939099"></a>

## SCollisionAnalyzer::UpdateDrawnQueries

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 384 · function

```
void SCollisionAnalyzer::UpdateDrawnQueries()
```

AST · строки 384–407

```
387 Вызывает Analyzer->DrawQueryIndices.Empty()
389 Объявляет — TArray< TSharedPtr<FQueryTreeItem> > SelectedItems = QueryTreeWidget->GetSelectedItems();
390 Цикл — for(int32 i=0; i<SelectedItems.Num(); i++)
392   Объявляет — TSharedPtr<FQueryTreeItem> Item = SelectedItems[i];
393   Если (!Item->bIsGroup)
395     Вызывает Analyzer->DrawQueryIndices.Add(Item->QueryIndex)
400 Если (bDrawRecentQueries)
402   Цикл — for(int32 i=0; i<RecentQueries.Num(); i++)
404     Вызывает Analyzer->DrawQueryIndices.Add(RecentQueries[i])
```

<a id="sym-939100"></a>

## SCollisionAnalyzer::QueryTreeGenerateRow

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 414 · function

```
TSharedRef<ITableRow> SCollisionAnalyzer::QueryTreeGenerateRow(TSharedPtr<FQueryTreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 414–419

```
416 Возвращает SNew(SCAQueryTableRow, OwnerTable) .Item(InItem) .OwnerAnalyzerWidget(SharedThis(this))
```

<a id="sym-939101"></a>

## SCollisionAnalyzer::QueryTreeSelectionChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 421 · function

```
void SCollisionAnalyzer::QueryTreeSelectionChanged(TSharedPtr<FQueryTreeItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 421–444

```
423 Вызывает UpdateDrawnQueries()
426 Объявляет — TArray< TSharedPtr<FQueryTreeItem> > SelectedItems = QueryTreeWidget->GetSelectedItems();
427 Если (SelectedItems.Num() == 1)
429   Объявляет — TSharedPtr<FQueryTreeItem> Item = SelectedItems[0];
430   Если (!Item->bIsGroup)
432     Объявляет — FCAQuery& ShowQuery = Analyzer->Queries[Item->QueryIndex];
433     Вызывает QueryDetailsWidget->SetCurrentQuery(ShowQuery)
435   Иначе
437     Вызывает QueryDetailsWidget->ClearCurrentQuery()
440 Иначе
442   Вызывает QueryDetailsWidget->ClearCurrentQuery()
```

<a id="sym-939102"></a>

## SCollisionAnalyzer::OnGetChildrenForQueryGroup

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 446 · function

```
void SCollisionAnalyzer::OnGetChildrenForQueryGroup(TSharedPtr<FQueryTreeItem> InItem,TArray<TSharedPtr<FQueryTreeItem>> & OutChildren)
```

AST · строки 446–452

```
448 Если (InItem->bIsGroup)
450   Записывает в OutChildren значение InItem->QueriesInGroup
```

<a id="sym-939103"></a>

## SCollisionAnalyzer::ShouldDisplayQuery

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 455 · function

```
bool SCollisionAnalyzer::ShouldDisplayQuery(const FCAQuery & Query)
```

AST · строки 455–485

```
458 Если ( FrameFilterNum != INDEX_NONE && Query.FrameNum != FrameFilterNum )
461   Возвращает false
465 Если ( TagFilterString.Len() > 0 && !Query.Params.TraceTag.ToString().Contains(TagFilterString))
468   Возвращает false
472 Если ( OwnerFilterString.Len() > 0 && !Query.Params.OwnerTag.ToString().Contains(OwnerFilterString))
475   Возвращает false
479 Если ( MinCPUFilterTime > 0.f && Query.CPUTime < MinCPUFilterTime )
481   Возвращает false
484 Возвращает true
```

<a id="sym-939104"></a>

## SCollisionAnalyzer::UpdateFilterInfo

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 487 · function

```
void SCollisionAnalyzer::UpdateFilterInfo()
```

AST · строки 487–508

```
490 Записывает в FrameFilterNum значение INDEX_NONE
492 Если (FrameFilterBox->GetText().ToString().Len() > 0)
494   Записывает в FrameFilterNum значение FCString::Atoi( *FrameFilterBox->GetText().ToString() )
498 Записывает в TagFilterString значение TagFilterBox->GetText().ToString()
500 Записывает в OwnerFilterString значение OwnerFilterBox->GetText().ToString()
502 Записывает в MinCPUFilterTime значение -1.f
503 Объявляет — FString TimeFilterString = TimeFilterBox->GetText().ToString();
504 Если (TimeFilterString.Len() > 0)
506   Записывает в MinCPUFilterTime значение FCString::Atof(*TimeFilterString)
```

<a id="sym-939105"></a>

## SCollisionAnalyzer::FindQueryGroup

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 510 · function

```
TSharedPtr<FQueryTreeItem> SCollisionAnalyzer::FindQueryGroup(FName InGroupName,int32 InFrameNum)
```

AST · строки 510–522

```
512 Цикл — for(int i=0; i<GroupedQueries.Num(); i++)
514   Объявляет — TSharedPtr<FQueryTreeItem> Item = GroupedQueries[i];
515   Если (Item->bIsGroup && ((InGroupName != NAME_None && InGroupName == Item->GroupName) || (InFrameNum != INDEX_NONE && InFrameNum == Item->FrameNum)))
517     Возвращает Item
521 Возвращает NULL
```

<a id="sym-939106"></a>

## FCompareQueryByCPUTime::FCompareQueryByCPUTime

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 529 · function

```
FCompareQueryByCPUTime::FCompareQueryByCPUTime(FCollisionAnalyzer * InAnalyzer)
```

AST · строки 529–531

```
530 Инициализирует — : Analyzer(InAnalyzer)
531 Пустое тело функции.
```

<a id="sym-939107"></a>

## FCompareQueryByCPUTime::operator ()

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 533 · function

```
bool FCompareQueryByCPUTime::operator ()(const TSharedPtr<FQueryTreeItem> A,const TSharedPtr<FQueryTreeItem> B) const
```

AST · строки 533–543

```
535 Вызывает check(A.IsValid())
536 Вызывает check(!A->bIsGroup)
537 Вызывает check(B.IsValid())
538 Вызывает check(!A->bIsGroup)
539 Объявляет — const FCAQuery& QueryA = Analyzer->Queries[A->QueryIndex];
540 Объявляет — const FCAQuery& QueryB = Analyzer->Queries[B->QueryIndex];
542 Возвращает ( QueryA.CPUTime > QueryB.CPUTime )
```

<a id="sym-939108"></a>

## FCompareQueryByID::FCompareQueryByID

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 552 · function

```
FCompareQueryByID::FCompareQueryByID(FCollisionAnalyzer * InAnalyzer,EColumnSortMode::Type InSortMode)
```

AST · строки 552–554

```
553 Инициализирует — : Analyzer(InAnalyzer), SortMode(InSortMode)
554 Пустое тело функции.
```

<a id="sym-939109"></a>

## FCompareQueryByID::operator ()

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 556 · function

```
bool FCompareQueryByID::operator ()(const TSharedPtr<FQueryTreeItem> A,const TSharedPtr<FQueryTreeItem> B) const
```

AST · строки 556–573

```
558 Вызывает check(A.IsValid())
559 Вызывает check(!A->bIsGroup)
560 Вызывает check(B.IsValid())
561 Вызывает check(!A->bIsGroup)
562 Объявляет — const FCAQuery& QueryA = Analyzer->Queries[A->QueryIndex];
563 Объявляет — const FCAQuery& QueryB = Analyzer->Queries[B->QueryIndex];
565 Если (SortMode == EColumnSortMode::Descending)
567   Возвращает (QueryA.ID < QueryB.ID)
569 Иначе
571   Возвращает (QueryA.ID > QueryB.ID)
```

<a id="sym-939110"></a>

## FCompareGroupByCPUTime::operator ()

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 580 · function

```
bool FCompareGroupByCPUTime::operator ()(const TSharedPtr<FQueryTreeItem> A,const TSharedPtr<FQueryTreeItem> B) const
```

AST · строки 580–587

```
582 Вызывает check(A.IsValid())
583 Вызывает check(A->bIsGroup)
584 Вызывает check(B.IsValid())
585 Вызывает check(B->bIsGroup)
586 Возвращает ( A->TotalCPUTime > B->TotalCPUTime )
```

<a id="sym-939111"></a>

## SCollisionAnalyzer::AddQueryToGroupedQueries

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 590 · function

```
void SCollisionAnalyzer::AddQueryToGroupedQueries(int32 NewQueryIndex,bool bPerformSort)
```

AST · строки 590–663

```
592 Объявляет — TSharedPtr<FQueryTreeItem> NewItem = FQueryTreeItem::MakeQuery(NewQueryIndex);
593 Объявляет — const FCAQuery& Query = Analyzer->Queries[NewQueryIndex];
596 Если (GroupBy == EQueryGroupMode::Ungrouped)
598   Вызывает GroupedQueries.Add(NewItem)
600   Если (bPerformSort)
602     Если (SortBy == EQuerySortMode::ByTime)
604       Вызывает GroupedQueries.Sort( FCompareQueryByCPUTime(Analyzer) )
606     Иначе
606       Если (SortBy == EQuerySortMode::ByID)
608         Вызывает GroupedQueries.Sort( FCompareQueryByID(Analyzer, SortDirection) )
613 Иначе
616   Объявляет — FName GroupName = NAME_None;
617   Объявляет — int32 FrameNum = INDEX_NONE;
618   Если (GroupBy == EQueryGroupMode::ByTag || GroupBy == EQueryGroupMode::ByOwnerTag)
620     Записывает в GroupName значение (GroupBy == EQueryGroupMode::ByTag) ? Query.Params.TraceTag : Query.Params.OwnerTag
622   Иначе
622     Если (GroupBy == EQueryGroupMode::ByFrameNum)
624       Записывает в FrameNum значение Query.FrameNum
627   Объявляет — TSharedPtr<FQueryTreeItem> AddToGroup = FindQueryGroup(GroupName, FrameNum);
629   Если (!AddToGroup.IsValid())
631     Записывает в AddToGroup значение FQueryTreeItem::MakeGroup(GroupName, FrameNum)
632     Вызывает GroupedQueries.Add(AddToGroup)
636   Вызывает AddToGroup->QueriesInGroup.Add(NewItem)
637   Вызывает AddToGroup->UpdateTotalCPUTime(Analyzer)
639   Если (bPerformSort)
641     Если (SortBy == EQuerySortMode::ByTime)
643       Вызывает GroupedQueries.Sort( FCompareGroupByCPUTime() )
644       Вызывает AddToGroup->QueriesInGroup.Sort( FCompareQueryByCPUTime(Analyzer) )
646     Иначе
646       Если (SortBy == EQuerySortMode::ByID)
648         Вызывает GroupedQueries.Sort( FCompareGroupByCPUTime() )
649         Вызывает AddToGroup->QueriesInGroup.Sort( FCompareQueryByID(Analyzer, SortDirection) )
655 Вызывает RecentQueries.Add(NewQueryIndex)
656 Если (RecentQueries.Num() > NumDrawRecentQueries)
658   Вызывает RecentQueries.RemoveAt(0)
662 Операция — TotalNumQueries++
```

<a id="sym-939112"></a>

## SCollisionAnalyzer::RebuildFilteredList

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 666 · function

```
void SCollisionAnalyzer::RebuildFilteredList()
```

AST · строки 666–727

```
668 Вызывает QueryDetailsWidget->ClearCurrentQuery()
670 Вызывает GroupedQueries.Reset()
671 Вызывает RecentQueries.Empty()
672 Записывает в TotalNumQueries значение 0.f
675 Цикл — for(int32 QueryIdx=0; QueryIdx < Analyzer->Queries.Num(); QueryIdx++)
677   Объявляет — const FCAQuery& Query = Analyzer->Queries[QueryIdx];
678   Если (ShouldDisplayQuery(Query))
681     Вызывает AddQueryToGroupedQueries(QueryIdx, false)
686 Если (SortBy == EQuerySortMode::ByTime)
689   Если (GroupBy == EQueryGroupMode::Ungrouped)
691     Вызывает GroupedQueries.Sort( FCompareQueryByCPUTime(Analyzer) )
694   Иначе
696     Вызывает GroupedQueries.Sort( FCompareGroupByCPUTime() )
697     Цикл — for(int i=0; i<GroupedQueries.Num(); i++)
699       Объявляет — TSharedPtr<FQueryTreeItem> Group = GroupedQueries[i];
700       Вызывает check(Group->bIsGroup)
701       Вызывает Group->QueriesInGroup.Sort( FCompareQueryByCPUTime(Analyzer) )
705 Иначе
705   Если (SortBy == EQuerySortMode::ByID)
708     Если (GroupBy == EQueryGroupMode::Ungrouped)
710       Вызывает GroupedQueries.Sort(FCompareQueryByID(Analyzer, SortDirection))
713     Иначе
715       Вызывает GroupedQueries.Sort(FCompareGroupByCPUTime())
716       Цикл — for (int i = 0; i < GroupedQueries.Num(); i++)
718         Объявляет — TSharedPtr<FQueryTreeItem> Group = GroupedQueries[i];
719         Вызывает check(Group->bIsGroup)
720         Вызывает Group->QueriesInGroup.Sort(FCompareQueryByID(Analyzer, SortDirection))
726 Вызывает QueryTreeWidget->RequestTreeRefresh()
```

<a id="sym-939113"></a>

## SCollisionAnalyzer::GetRecordButtonBrush

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 731 · function

```
const FSlateBrush * SCollisionAnalyzer::GetRecordButtonBrush() const
```

AST · строки 731–743

```
733 Если (Analyzer->IsRecording())
736   Возвращает FCollisionAnalyzerStyle::Get()->GetBrush("CollisionAnalyzer.Stop")
738 Иначе
741   Возвращает FCollisionAnalyzerStyle::Get()->GetBrush("CollisionAnalyzer.Record")
```

<a id="sym-939114"></a>

## SCollisionAnalyzer::GetStatusText

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 745 · function

```
FText SCollisionAnalyzer::GetStatusText() const
```

AST · строки 745–751

```
747 Возвращает FText::Format( LOCTEXT("CollisionAnalyzerStatusTextFmt", "Total: {0} queries over {1} frames. Shown: {2} queries"), FText::AsNumber(Analyzer->Queries.Num()), FText::AsNumber(Analyzer->GetNumFramesOfRecording()), FText::AsNumber(TotalNumQueries) )
```

<a id="sym-939115"></a>

## SCollisionAnalyzer::GetDrawRecentState

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 753 · function

```
ECheckBoxState SCollisionAnalyzer::GetDrawRecentState() const
```

Выбирает возвращаемое выражение по условию bDrawRecentQueries. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 753–756

```
755 Возвращает bDrawRecentQueries ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-939116"></a>

## SCollisionAnalyzer::OnRecordButtonClicked

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 759 · function

```
FReply SCollisionAnalyzer::OnRecordButtonClicked()
```

AST · строки 759–765

```
762 Вызывает Analyzer->SetIsRecording(!Analyzer->IsRecording())
764 Возвращает FReply::Handled()
```

<a id="sym-939117"></a>

## SCollisionAnalyzer::OnLoadButtonClicked

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 767 · function

```
FReply SCollisionAnalyzer::OnLoadButtonClicked()
```

AST · строки 767–794

```
769 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
770 Если (DesktopPlatform)
773   Объявляет — const FString DefaultPath = FPaths::ProfilingDir() + TEXT("CollisionAnalyzer");
776   Объявляет — TArray<FString> Filenames;
777   Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("CollisionFileOpen", "Choose collision file to load").ToString(), DefaultPath, TEXT(""), TEXT( "UCA file|*.uca" ), EFileDialogFlags::None, Filenames );
788   Если (bOpened && Filenames.Num() > 0)
790     Вызывает Analyzer->LoadCollisionProfileData(Filenames[0])
793 Возвращает FReply::Handled()
```

<a id="sym-939118"></a>

## SCollisionAnalyzer::OnSaveButtonClicked

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 796 · function

```
FReply SCollisionAnalyzer::OnSaveButtonClicked()
```

AST · строки 796–824

```
798 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
799 Если (DesktopPlatform)
802   Объявляет — const FString DefaultPath = FPaths::ProfilingDir() + TEXT("CollisionAnalyzer");
805   Объявляет — TArray<FString> Filenames;
806   Объявляет — bool bSaved = DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), LOCTEXT("CollisionFileLocation", "Choose file location").ToString(), DefaultPath, TEXT(""), TEXT( "UCA file|*.uca" ), EFileDialogFlags::None, Filenames );
817   Если (bSaved && Filenames.Num() > 0)
819     Вызывает Analyzer->SaveCollisionProfileData(Filenames[0])
823 Возвращает FReply::Handled()
```

<a id="sym-939119"></a>

## SCollisionAnalyzer::OnDrawRecentChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 826 · function

```
void SCollisionAnalyzer::OnDrawRecentChanged(ECheckBoxState NewState)
```

AST · строки 826–829

```
828 Записывает в bDrawRecentQueries значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-939120"></a>

## SCollisionAnalyzer::GetGroupByFrameState

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 833 · function

```
ECheckBoxState SCollisionAnalyzer::GetGroupByFrameState() const
```

AST · строки 833–836

```
835 Возвращает (GroupBy == EQueryGroupMode::ByFrameNum) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-939121"></a>

## SCollisionAnalyzer::OnGroupByFrameChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 838 · function

```
void SCollisionAnalyzer::OnGroupByFrameChanged(ECheckBoxState NewState)
```

AST · строки 838–842

```
840 Записывает в GroupBy значение (NewState == ECheckBoxState::Checked) ? EQueryGroupMode::ByFrameNum : EQueryGroupMode::Ungrouped
841 Вызывает RebuildFilteredList()
```

<a id="sym-939122"></a>

## SCollisionAnalyzer::GetGroupByTagState

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 847 · function

```
ECheckBoxState SCollisionAnalyzer::GetGroupByTagState() const
```

AST · строки 847–850

```
849 Возвращает (GroupBy == EQueryGroupMode::ByTag) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-939123"></a>

## SCollisionAnalyzer::OnGroupByTagChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 852 · function

```
void SCollisionAnalyzer::OnGroupByTagChanged(ECheckBoxState NewState)
```

AST · строки 852–856

```
854 Записывает в GroupBy значение (NewState == ECheckBoxState::Checked) ? EQueryGroupMode::ByTag : EQueryGroupMode::Ungrouped
855 Вызывает RebuildFilteredList()
```

<a id="sym-939124"></a>

## SCollisionAnalyzer::GetGroupByOwnerState

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 860 · function

```
ECheckBoxState SCollisionAnalyzer::GetGroupByOwnerState() const
```

AST · строки 860–863

```
862 Возвращает (GroupBy == EQueryGroupMode::ByOwnerTag) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-939125"></a>

## SCollisionAnalyzer::OnGroupByOwnerChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 865 · function

```
void SCollisionAnalyzer::OnGroupByOwnerChanged(ECheckBoxState NewState)
```

AST · строки 865–869

```
867 Записывает в GroupBy значение (NewState == ECheckBoxState::Checked) ? EQueryGroupMode::ByOwnerTag : EQueryGroupMode::Ungrouped
868 Вызывает RebuildFilteredList()
```

<a id="sym-939126"></a>

## SCollisionAnalyzer::FilterTextCommitted

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 871 · function

```
void SCollisionAnalyzer::FilterTextCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

AST · строки 871–875

```
873 Вызывает UpdateFilterInfo()
874 Вызывает RebuildFilteredList()
```

<a id="sym-939127"></a>

## SCollisionAnalyzer::OnSortByChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 877 · function

```
void SCollisionAnalyzer::OnSortByChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnName,const EColumnSortMode::Type NewSortMode)
```

AST · строки 877–901

```
879 Если (ColumnName == TimeColumnName)
882   Записывает в SortBy значение EQuerySortMode::ByTime
883   Записывает в SortDirection значение EColumnSortMode::Descending
885 Иначе
885   Если (ColumnName == IDColumnName)
888     Если (SortBy == EQuerySortMode::ByID)
890       Записывает в SortDirection значение (SortDirection == EColumnSortMode::Descending) ? EColumnSortMode::Ascending : EColumnSortMode::Descending
893     Иначе
895       Записывает в SortBy значение EQuerySortMode::ByID
896       Записывает в SortDirection значение EColumnSortMode::Descending
900 Вызывает RebuildFilteredList()
```

<a id="sym-939128"></a>

## SCollisionAnalyzer::GetIDSortMode

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 903 · function

```
EColumnSortMode::Type SCollisionAnalyzer::GetIDSortMode() const
```

AST · строки 903–906

```
905 Возвращает (SortBy == EQuerySortMode::ByID) ? SortDirection : EColumnSortMode::None
```

<a id="sym-939129"></a>

## SCollisionAnalyzer::GetTimeSortMode

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 908 · function

```
EColumnSortMode::Type SCollisionAnalyzer::GetTimeSortMode() const
```

AST · строки 908–911

```
910 Возвращает (SortBy == EQuerySortMode::ByTime) ? SortDirection : EColumnSortMode::None
```

<a id="sym-939130"></a>

## SCollisionAnalyzer::QueryTypeToString

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 913 · function

```
FString SCollisionAnalyzer::QueryTypeToString(ECAQueryType::Type QueryType)
```

AST · строки 913–926

```
915 Выбор ветви — switch (QueryType)
917   Ветка ECAQueryType::Raycast
918     Возвращает FString(TEXT("Raycast"))
919   Ветка ECAQueryType::GeomSweep
920     Возвращает FString(TEXT("Sweep"))
921   Ветка ECAQueryType::GeomOverlap
922     Возвращает FString(TEXT("Overlap"))
925 Возвращает FString(TEXT("UNKNOWNN"))
```

<a id="sym-939131"></a>

## SCollisionAnalyzer::QueryShapeToString

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 928 · function

```
FString SCollisionAnalyzer::QueryShapeToString(ECAQueryShape::Type QueryShape)
```

AST · строки 928–943

```
930 Выбор ветви — switch(QueryShape)
932   Ветка ECAQueryShape::Sphere
933     Возвращает FString(TEXT("Sphere"))
934   Ветка ECAQueryShape::Box
935     Возвращает FString(TEXT("Box"))
936   Ветка ECAQueryShape::Capsule
937     Возвращает FString(TEXT("Capsule"))
938   Ветка ECAQueryShape::Convex
939     Возвращает FString(TEXT("Convex"))
942 Возвращает FString(TEXT("UNKNOWNN"))
```

<a id="sym-939132"></a>

## SCollisionAnalyzer::QueryModeToString

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.cpp, строка 946 · function

```
FString SCollisionAnalyzer::QueryModeToString(ECAQueryMode::Type QueryMode)
```

AST · строки 946–959

```
948 Выбор ветви — switch(QueryMode)
950   Ветка ECAQueryMode::Test
951     Возвращает FString(TEXT("Test"))
952   Ветка ECAQueryMode::Single
953     Возвращает FString(TEXT("Single"))
954   Ветка ECAQueryMode::Multi
955     Возвращает FString(TEXT("Multi"))
958 Возвращает FString(TEXT("UNKNOWNN"))
```

<a id="sym-939133"></a>

## FQueryTreeItem::MakeGroup

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 32 · function

```
TSharedRef<FQueryTreeItem> FQueryTreeItem::MakeGroup(FName InGroupName,int32 InFrameNum)
```

AST · строки 32–36

```
34 Объявляет — TSharedRef<FQueryTreeItem> NewItem = MakeShareable(new FQueryTreeItem(true, InGroupName, InFrameNum, 0.f, INDEX_NONE));
35 Возвращает NewItem
```

<a id="sym-939134"></a>

## FQueryTreeItem::MakeQuery

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 38 · function

```
TSharedRef<FQueryTreeItem> FQueryTreeItem::MakeQuery(int32 InQueryIndex)
```

AST · строки 38–42

```
40 Объявляет — TSharedRef<FQueryTreeItem> NewItem = MakeShareable(new FQueryTreeItem(false, NAME_None, INDEX_NONE, 0.f, InQueryIndex));
41 Возвращает NewItem
```

<a id="sym-939135"></a>

## FQueryTreeItem::UpdateTotalCPUTime

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 45 · function

```
void FQueryTreeItem::UpdateTotalCPUTime(FCollisionAnalyzer * Analyzer)
```

AST · строки 45–62

```
47 Если (bIsGroup)
49   Записывает в TotalCPUTime значение 0.f
51   Цикл — for(int32 i=0; i<QueriesInGroup.Num(); i++)
53     Объявляет — TSharedPtr<FQueryTreeItem> ChildItem = QueriesInGroup[i];
54     Вызывает check(ChildItem.IsValid())
55     Вызывает check(!ChildItem->bIsGroup)
56     Вызывает check(ChildItem->QueryIndex < Analyzer->Queries.Num())
57     Объявляет — const FCAQuery& Query = Analyzer->Queries[ChildItem->QueryIndex];
58     Обновляет TotalCPUTime операцией += с Query.CPUTime
```

<a id="sym-939136"></a>

## FQueryTreeItem::FQueryTreeItem

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 65 · function

```
FQueryTreeItem::FQueryTreeItem(bool bInIsGroup,FName InGroupName,int32 InFrameNum,float InTotalCPUTime,int32 InQueryIndex)
```

AST · строки 65–71

```
66 Инициализирует — : bIsGroup(bInIsGroup) , GroupName(InGroupName) , FrameNum(InFrameNum) , TotalCPUTime(InTotalCPUTime) , QueryIndex(InQueryIndex)
71 Пустое тело функции.
```

<a id="sym-939137"></a>

## SCollisionAnalyzer::SLATE_BEGIN_ARGS

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 99 · function

```
SCollisionAnalyzer::SLATE_BEGIN_ARGS(SCollisionAnalyzer)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-939138"></a>

## SCollisionAnalyzer::SLATE_END_ARGS

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 101 · prototype

```
SCollisionAnalyzer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-939139"></a>

## SCollisionAnalyzer::~SCollisionAnalyzer

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 105 · prototype

```
SCollisionAnalyzer::~SCollisionAnalyzer()
```

Реализация для этой записи пока не установлена.

<a id="sym-939140"></a>

## SCollisionAnalyzer::GetRecordButtonBrush

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 108 · prototype

```
const FSlateBrush * SCollisionAnalyzer::GetRecordButtonBrush() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939113)

Комментарий исходника

```
Get delegates
```

<a id="sym-939141"></a>

## SCollisionAnalyzer::GetStatusText

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 109 · prototype

```
FText SCollisionAnalyzer::GetStatusText() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939114)

<a id="sym-939142"></a>

## SCollisionAnalyzer::GetDrawRecentState

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 110 · prototype

```
ECheckBoxState SCollisionAnalyzer::GetDrawRecentState() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939115)

<a id="sym-939143"></a>

## SCollisionAnalyzer::GetGroupByFrameState

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 111 · prototype

```
ECheckBoxState SCollisionAnalyzer::GetGroupByFrameState() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939120)

<a id="sym-939144"></a>

## SCollisionAnalyzer::GetGroupByTagState

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 112 · prototype

```
ECheckBoxState SCollisionAnalyzer::GetGroupByTagState() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939122)

<a id="sym-939145"></a>

## SCollisionAnalyzer::GetGroupByOwnerState

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 113 · prototype

```
ECheckBoxState SCollisionAnalyzer::GetGroupByOwnerState() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939124)

<a id="sym-939146"></a>

## SCollisionAnalyzer::GetIDSortMode

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 114 · prototype

```
EColumnSortMode::Type SCollisionAnalyzer::GetIDSortMode() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939128)

<a id="sym-939147"></a>

## SCollisionAnalyzer::GetTimeSortMode

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 115 · prototype

```
EColumnSortMode::Type SCollisionAnalyzer::GetTimeSortMode() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939129)

<a id="sym-939148"></a>

## SCollisionAnalyzer::OnRecordButtonClicked

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 117 · prototype

```
FReply SCollisionAnalyzer::OnRecordButtonClicked()
```

[Разбор связанной реализации](symbols-0940.md#sym-939116)

Комментарий исходника

```
Handler delegates
```

<a id="sym-939149"></a>

## SCollisionAnalyzer::OnLoadButtonClicked

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 118 · prototype

```
FReply SCollisionAnalyzer::OnLoadButtonClicked()
```

[Разбор связанной реализации](symbols-0940.md#sym-939117)

<a id="sym-939150"></a>

## SCollisionAnalyzer::OnSaveButtonClicked

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 119 · prototype

```
FReply SCollisionAnalyzer::OnSaveButtonClicked()
```

[Разбор связанной реализации](symbols-0940.md#sym-939118)

<a id="sym-939151"></a>

## SCollisionAnalyzer::OnDrawRecentChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 120 · prototype

```
void SCollisionAnalyzer::OnDrawRecentChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0940.md#sym-939119)

<a id="sym-939152"></a>

## SCollisionAnalyzer::OnGroupByFrameChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 121 · prototype

```
void SCollisionAnalyzer::OnGroupByFrameChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0940.md#sym-939121)

<a id="sym-939153"></a>

## SCollisionAnalyzer::OnGroupByTagChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 122 · prototype

```
void SCollisionAnalyzer::OnGroupByTagChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0940.md#sym-939123)

<a id="sym-939154"></a>

## SCollisionAnalyzer::OnGroupByOwnerChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 123 · prototype

```
void SCollisionAnalyzer::OnGroupByOwnerChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0940.md#sym-939125)

<a id="sym-939155"></a>

## SCollisionAnalyzer::FilterTextCommitted

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 124 · prototype

```
void SCollisionAnalyzer::FilterTextCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0940.md#sym-939126)

<a id="sym-939156"></a>

## SCollisionAnalyzer::OnSortByChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 125 · prototype

```
void SCollisionAnalyzer::OnSortByChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnName,const EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0940.md#sym-939127)

<a id="sym-939157"></a>

## SCollisionAnalyzer::QueryTreeGenerateRow

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 127 · prototype

```
TSharedRef<ITableRow> SCollisionAnalyzer::QueryTreeGenerateRow(TSharedPtr<FQueryTreeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0940.md#sym-939100)

Комментарий исходника

```
Table delegates
```

<a id="sym-939158"></a>

## SCollisionAnalyzer::OnGetChildrenForQueryGroup

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 128 · prototype

```
void SCollisionAnalyzer::OnGetChildrenForQueryGroup(TSharedPtr<FQueryTreeItem> InItem,TArray<TSharedPtr<FQueryTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0940.md#sym-939102)

<a id="sym-939159"></a>

## SCollisionAnalyzer::QueryTreeSelectionChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 129 · prototype

```
void SCollisionAnalyzer::QueryTreeSelectionChanged(TSharedPtr<FQueryTreeItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0940.md#sym-939101)

<a id="sym-939160"></a>

## SCollisionAnalyzer::QueryShapeToString

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 132 · prototype

```
FString SCollisionAnalyzer::QueryShapeToString(ECAQueryShape::Type QueryShape)
```

[Разбор связанной реализации](symbols-0940.md#sym-939131)

Комментарий исходника

```
Util to convert a query shape to a string
```

<a id="sym-939161"></a>

## SCollisionAnalyzer::QueryTypeToString

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 135 · prototype

```
FString SCollisionAnalyzer::QueryTypeToString(ECAQueryType::Type QueryType)
```

[Разбор связанной реализации](symbols-0940.md#sym-939130)

Комментарий исходника

```
Util to convert a query type to a string
```

<a id="sym-939162"></a>

## SCollisionAnalyzer::QueryModeToString

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 138 · prototype

```
FString SCollisionAnalyzer::QueryModeToString(ECAQueryMode::Type QueryMode)
```

[Разбор связанной реализации](symbols-0940.md#sym-939132)

Комментарий исходника

```
Util to convert a query mode to a string
```

<a id="sym-939163"></a>

## SCollisionAnalyzer::OnQueriesChanged

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 151 · prototype

```
void SCollisionAnalyzer::OnQueriesChanged()
```

[Разбор связанной реализации](symbols-0940.md#sym-939097)

Комментарий исходника

```
Called when the queries array in the CollisionAnalyzer change
```

<a id="sym-939164"></a>

## SCollisionAnalyzer::OnQueryAdded

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 153 · prototype

```
void SCollisionAnalyzer::OnQueryAdded()
```

[Разбор связанной реализации](symbols-0940.md#sym-939098)

Комментарий исходника

```
Called when a single query is added
```

<a id="sym-939165"></a>

## SCollisionAnalyzer::RebuildFilteredList

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 155 · prototype

```
void SCollisionAnalyzer::RebuildFilteredList()
```

[Разбор связанной реализации](symbols-0940.md#sym-939112)

Комментарий исходника

```
Regenerate the VisibleQueries list based on current filter
```

<a id="sym-939166"></a>

## SCollisionAnalyzer::AddQueryToGroupedQueries

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 157 · prototype

```
void SCollisionAnalyzer::AddQueryToGroupedQueries(int32 NewQueryIndex,bool bPerformSort)
```

[Разбор связанной реализации](symbols-0940.md#sym-939111)

Комментарий исходника

```
Add a Query to
```

<a id="sym-939167"></a>

## SCollisionAnalyzer::FindQueryGroup

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 159 · prototype

```
TSharedPtr<FQueryTreeItem> SCollisionAnalyzer::FindQueryGroup(FName InGroupName,int32 InFrameNum)
```

[Разбор связанной реализации](symbols-0940.md#sym-939105)

Комментарий исходника

```
Find a group by name or framenum
```

<a id="sym-939168"></a>

## SCollisionAnalyzer::UpdateDrawnQueries

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 161 · prototype

```
void SCollisionAnalyzer::UpdateDrawnQueries()
```

[Разбор связанной реализации](symbols-0940.md#sym-939099)

Комментарий исходника

```
Update list of queries to draw in 3D
```

<a id="sym-939169"></a>

## SCollisionAnalyzer::UpdateFilterInfo

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 163 · prototype

```
void SCollisionAnalyzer::UpdateFilterInfo()
```

[Разбор связанной реализации](symbols-0940.md#sym-939104)

Комментарий исходника

```
Update filtering members from entry widgets
```

<a id="sym-939170"></a>

## SCollisionAnalyzer::ShouldDisplayQuery

Source/Developer/CollisionAnalyzer/Private/SCollisionAnalyzer.h, строка 166 · prototype

```
bool SCollisionAnalyzer::ShouldDisplayQuery(const FCAQuery & Query)
```

[Разбор связанной реализации](symbols-0940.md#sym-939103)

Комментарий исходника

```
See if a particular query passes the current filter
```

<a id="sym-939171"></a>

## FCollisionAnalyzerModule::StartupModule

Source/Developer/CollisionAnalyzer/Public/CollisionAnalyzerModule.h, строка 16 · prototype

```
void FCollisionAnalyzerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0940.md#sym-939042)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-939172"></a>

## FCollisionAnalyzerModule::ShutdownModule

Source/Developer/CollisionAnalyzer/Public/CollisionAnalyzerModule.h, строка 17 · prototype

```
void FCollisionAnalyzerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0940.md#sym-939043)

<a id="sym-939173"></a>

## FCollisionAnalyzerModule::Get

Source/Developer/CollisionAnalyzer/Public/CollisionAnalyzerModule.h, строка 21 · function

```
ICollisionAnalyzer * FCollisionAnalyzerModule::Get()
```

AST · строки 21–26

```
23 Объявляет — static FName CollisionAnalyzerModuleName("CollisionAnalyzer");
24 Объявляет — FCollisionAnalyzerModule& DebuggerModule = FModuleManager::Get().LoadModuleChecked<FCollisionAnalyzerModule>(CollisionAnalyzerModuleName);
25 Возвращает DebuggerModule.GetSingleton()
```

<a id="sym-939174"></a>

## FCollisionAnalyzerModule::GetSingleton

Source/Developer/CollisionAnalyzer/Public/CollisionAnalyzerModule.h, строка 29 · function

```
ICollisionAnalyzer * FCollisionAnalyzerModule::GetSingleton() const
```

AST · строки 29–32

```
31 Возвращает CollisionAnalyzer
```

<a id="sym-939175"></a>

## FCollisionAnalyzerModule::SpawnCollisionAnalyzerTab

Source/Developer/CollisionAnalyzer/Public/CollisionAnalyzerModule.h, строка 35 · prototype

```
TSharedRef<class SDockTab> FCollisionAnalyzerModule::SpawnCollisionAnalyzerTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0940.md#sym-939044)

Комментарий исходника

```
Spawns the Collision Analyzer tab in an SDockTab
```

<a id="sym-939176"></a>

## ICollisionAnalyzer::~ICollisionAnalyzer

Source/Developer/CollisionAnalyzer/Public/ICollisionAnalyzer.h, строка 51 · prototype

```
ICollisionAnalyzer::~ICollisionAnalyzer()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939177"></a>

## ICollisionAnalyzer::CaptureQuery

Source/Developer/CollisionAnalyzer/Public/ICollisionAnalyzer.h, строка 54 · prototype

```
void ICollisionAnalyzer::CaptureQuery(const FVector & Start,const FVector & End,const FQuat & Rot,ECAQueryType::Type QueryType,ECAQueryShape::Type QueryShape,ECAQueryMode::Type QueryMode,const FVector & Dims,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params,const FCollisionResponseParams & ResponseParams,const FCollisionObjectQueryParams & ObjectParams,const TArray<FHitResult> & Results,const TArray<FHitResult> & TouchAllResults,double CPUTime)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939178"></a>

## ICollisionAnalyzer::SummonUI

Source/Developer/CollisionAnalyzer/Public/ICollisionAnalyzer.h, строка 71 · prototype

```
TSharedPtr<SWidget> ICollisionAnalyzer::SummonUI()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939179"></a>

## ICollisionAnalyzer::TickAnalyzer

Source/Developer/CollisionAnalyzer/Public/ICollisionAnalyzer.h, строка 74 · prototype

```
void ICollisionAnalyzer::TickAnalyzer(UWorld * InWorld)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939180"></a>

## ICollisionAnalyzer::IsRecording

Source/Developer/CollisionAnalyzer/Public/ICollisionAnalyzer.h, строка 77 · prototype

```
bool ICollisionAnalyzer::IsRecording()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939181"></a>

## UE::Cook::GetCookMetadataFilename

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 16 · function

```
const FString & UE::Cook::GetCookMetadataFilename()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static const FString CookMetadataFilename(TEXT("CookMetadata.ucookmeta"));
19 Возвращает CookMetadataFilename
```

<a id="sym-939182"></a>

## UE::Cook::operator <<

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 41 · function

```
FArchive & UE::Cook::operator <<(FArchive & Ar,FCookMetadataPluginEntry_ActualAddShaderPseudoHierarchy & Entry)
```

Границы Ctags · строки 41–47

```
43 Операция — Ar << Entry.Name << Entry.DependencyIndexStart << Entry.DependencyIndexEnd
44 Операция — Ar << Entry.InclusiveSizes << Entry.ExclusiveSizes
45 Операция — Ar << Entry.CustomBoolFields << Entry.CustomStringFields << Entry.Type
46 Возвращает Ar
```

<a id="sym-939183"></a>

## UE::Cook::operator <<

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 57 · function

```
FArchive & UE::Cook::operator <<(FArchive & Ar,FCookMetadataPluginHierarchy_ActualAddShaderPseudoHierarchy & Hierarchy)
```

Границы Ctags · строки 57–62

```
59 Операция — Ar << Hierarchy.PluginsEnabledAtCook << Hierarchy.PluginDependencies
60 Операция — Ar << Hierarchy.RootPlugins << Hierarchy.CustomFieldNames
61 Возвращает Ar
```

<a id="sym-939184"></a>

## UE::Cook::FCookMetadataPluginHierarchy_ActualAddShaderPseudoHierarchy_To_AdjustCustomFieldLayout

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 65 · function

```
void UE::Cook::FCookMetadataPluginHierarchy_ActualAddShaderPseudoHierarchy_To_AdjustCustomFieldLayout(FCookMetadataPluginHierarchy_ActualAddShaderPseudoHierarchy & From,FCookMetadataPluginHierarchy & To)
```

AST · строки 65–123

```
69 Записывает в To.PluginDependencies значение MoveTemp(From.PluginDependencies)
70 Записывает в To.RootPlugins значение MoveTemp(From.RootPlugins)
73 Объявляет — TMap<uint8, bool> TypeIsBool;
74 Перебор — for (FCookMetadataPluginEntry_ActualAddShaderPseudoHierarchy& OldEntry : From.PluginsEnabledAtCook)
76   Объявляет — FCookMetadataPluginEntry& NewEntry = To.PluginsEnabledAtCook.AddDefaulted_GetRef();
77   Записывает в NewEntry.Name значение MoveTemp(OldEntry.Name)
78   Записывает в NewEntry.Type значение OldEntry.Type
80   Перебор — for (TPair<uint8, bool>& Bools : OldEntry.CustomBoolFields)
82     Объявляет — FCookMetadataPluginEntry::CustomFieldVariantType V;
83     Вызывает V.Set<bool>(Bools.Value)
84     Вызывает NewEntry.CustomFields.Add(Bools.Key, MoveTemp(V))
85     Вызывает TypeIsBool.Add(Bools.Key, true)
87   Перебор — for (TPair<uint8, FString>& Strings : OldEntry.CustomStringFields)
89     Объявляет — FCookMetadataPluginEntry::CustomFieldVariantType V;
90     Вызывает V.Emplace<FString>(MoveTemp(Strings.Value))
91     Вызывает NewEntry.CustomFields.Add(Strings.Key, MoveTemp(V))
92     Вызывает TypeIsBool.Add(Strings.Key, false)
95   Записывает в NewEntry.DependencyIndexStart значение OldEntry.DependencyIndexStart
96   Записывает в NewEntry.DependencyIndexEnd значение OldEntry.DependencyIndexEnd
97   Записывает в NewEntry.InclusiveSizes значение OldEntry.InclusiveSizes
98   Записывает в NewEntry.ExclusiveSizes значение OldEntry.ExclusiveSizes
101 Объявляет — uint8 EntryIndex = 0;
102 Перебор — for (FString& FieldName : From.CustomFieldNames)
104   Объявляет — FCookMetadataPluginHierarchy::FCustomFieldEntry Field = To.CustomFieldEntries.AddDefaulted_GetRef();
105   Записывает в Field.Name значение MoveTemp(FieldName)
106   Записывает в Field.Type значение ECookMetadataCustomFieldType::Unknown
108   Объявляет — const bool* bIsBool = TypeIsBool.Find(EntryIndex);
109   Если (bIsBool)
111     Если (*bIsBool)
113       Записывает в Field.Type значение ECookMetadataCustomFieldType::Bool
115     Иначе
117       Записывает в Field.Type значение ECookMetadataCustomFieldType::String
121   Операция — EntryIndex++
```

<a id="sym-939185"></a>

## UE::Cook::FCookMetadataState::Serialize

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 125 · function

```
bool UE::Cook::FCookMetadataState::Serialize(FArchive & Ar)
```

AST · строки 125–190

```
127 Объявляет — uint32 MagicHeader = 0;
128 Если (Ar.IsLoading())
130   Операция — Ar << MagicHeader
131   Если (MagicHeader != COOK_METADATA_HEADER_MAGIC)
133     Возвращает false
136 Иначе
138   Записывает в MagicHeader значение COOK_METADATA_HEADER_MAGIC
139   Операция — Ar << MagicHeader
141   Записывает в Version значение ECookMetadataStateVersion::LatestVersion
144 Объявляет — bool bSerializeShaderHierarchy = true;
145 Операция — Ar << Version
146 Если (Ar.IsLoading())
148   Если (Version < ECookMetadataStateVersion::AddedPluginEntryType)
150     Вызывает UE_LOGF(LogCookedMetadata, Error, "Cook metadata version too old: found %d, we can load %d, latest is %d", EnumToUnderlyingType(Version), EnumToUnderlyingType(ECookMetadataStateVersion::AddedPluginEntryType), EnumToUnderlyingType(ECookMetadataStateVersion::LatestVersion))
151     Возвращает false
153   Если (Version > ECookMetadataStateVersion::LatestVersion)
155     Вызывает UE_LOGF(LogCookedMetadata, Error, "Cook metadata version too new: found %d, latest is %d", EnumToUnderlyingType(Version), EnumToUnderlyingType(ECookMetadataStateVersion::LatestVersion))
156     Возвращает false
159   Записывает в bSerializeShaderHierarchy значение Version >= ECookMetadataStateVersion::ActualAddShaderPseudoHierarchy
163 Если (Ar.IsLoading() && Version <= ECookMetadataStateVersion::ActualAddShaderPseudoHierarchy)
166   Объявляет — FCookMetadataPluginHierarchy_ActualAddShaderPseudoHierarchy OldHierarchy;
167   Операция — Ar << OldHierarchy
169   Вызывает FCookMetadataPluginHierarchy_ActualAddShaderPseudoHierarchy_To_AdjustCustomFieldLayout( OldHierarchy, PluginHierarchy)
172 Иначе
175   Операция — Ar << PluginHierarchy
178 Операция — Ar << AssociatedDevelopmentAssetRegistryHash
179 Операция — Ar << AssociatedDevelopmentAssetRegistryHashPostWriteback
180 Операция — Ar << Platform
181 Операция — Ar << BuildVersion
182 Операция — Ar << HordeJobId
183 Операция — Ar << SizesPresent
185 Если (bSerializeShaderHierarchy)
187   Операция — Ar << ShaderPseudoHierarchy
189 Возвращает true
```

<a id="sym-939186"></a>

## UE::Cook::FCookMetadataState::ReadFromFile

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 192 · function

```
bool UE::Cook::FCookMetadataState::ReadFromFile(const FString & FilePath)
```

AST · строки 192–217

```
194 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*FilePath));
195 Если (FileReader)
197   Объявляет — TArray64<uint8> Data;
198   Вызывает Data.SetNumUninitialized(FileReader->TotalSize())
199   Вызывает FileReader->Serialize(Data.GetData(), Data.Num())
200   Вызывает check(!FileReader->IsError())
202   Объявляет — FLargeMemoryReader MemoryReader(Data.GetData(), Data.Num());
203   Если (Serialize(MemoryReader))
205     Возвращает true
207   Иначе
209     Вызывает UE_LOGF(LogCookedMetadata, Error, "Failed to serialize cook metadata from file (%ls)", *FilePath)
212 Иначе
214   Вызывает UE_LOGF(LogCookedMetadata, Error, "Failed to make file reader from (%ls)", *FilePath)
216 Возвращает false
```

<a id="sym-939187"></a>

## UE::Cook::FCookMetadataState::SaveToFile

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 219 · function

```
bool UE::Cook::FCookMetadataState::SaveToFile(const FString & FilePath)
```

AST · строки 219–232

```
221 Объявляет — FArrayWriter SerializedCookMetadata;
222 Вызывает Serialize(SerializedCookMetadata)
223 Если (FFileHelper::SaveArrayToFile(SerializedCookMetadata, *FilePath))
225   Возвращает true
227 Иначе
229   Вызывает UE_LOGF(LogCookedMetadata, Error, "Failed to write cook metadata file (%ls)", *FilePath)
230   Возвращает false
```

<a id="sym-939188"></a>

## UE::Cook::FCookMetadataState::ComputeHashOfDevelopmentAssetRegistry

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 235 · function

```
uint64 UE::Cook::FCookMetadataState::ComputeHashOfDevelopmentAssetRegistry(FMemoryView InSerializedDevelopmentAssetRegistry)
```

AST · строки 235–238

```
237 Возвращает FXxHash64::HashBufferChunked(InSerializedDevelopmentAssetRegistry.GetData(), InSerializedDevelopmentAssetRegistry.GetSize(), 1ULL << 19).Hash
```

<a id="sym-939189"></a>

## UE::Cook::FCookMetadataState::GetSizesPresentAsText

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 240 · function

```
FText UE::Cook::FCookMetadataState::GetSizesPresentAsText() const
```

AST · строки 240–252

```
243 Объявляет — static FText CookMetadataSizesPresentStrings[] = { NSLOCTEXT("CookMetadata", "CookMetadataNotPresent", "not present"), NSLOCTEXT("CookMetadata", "CookMetadataCompressed", "compressed"), NSLOCTEXT("CookMetadata", "CookMetadataUncompressed", "uncompressed") };
250 Операция — static_assert(sizeof(CookMetadataSizesPresentStrings) / sizeof(CookMetadataSizesPresentStrings[0]) == static_cast<size_t>(ECookMetadataSizesPresent::Count));
251 Возвращает CookMetadataSizesPresentStrings[static_cast<size_t>(SizesPresent)]
```

<a id="sym-939190"></a>

## UE::Cook::FCookMetadataPluginEntry::GetPluginTypeAsText

Source/Developer/CookMetadata/Private/CookMetadata.cpp, строка 254 · function

```
FText UE::Cook::FCookMetadataPluginEntry::GetPluginTypeAsText() const
```

AST · строки 254–269

```
257 Объявляет — static FText CookMetadataPluginEntryTypeStrings[] = { NSLOCTEXT("CookMetadataPluginEntryType", "PluginTypeUnassigned", "unknown"), NSLOCTEXT("CookMetadataPluginEntryType", "PluginTypeNormal", "normal"), NSLOCTEXT("CookMetadataPluginEntryType", "PluginTypeRoot", "root"), NSLOCTEXT("CookMetadataPluginEntryType", "PluginTypeEnginePseudo", "engine pseudoplugin"), NSLOCTEXT("CookMetadataPluginEntryType", "PluginTypeGamePseudo", "game pseudoplugin"), NSLOCTEXT("CookMetadataPluginEntryType", "PluginTypeShaderPseudo", "shader pseudoplugin") };
267 Операция — static_assert(sizeof(CookMetadataPluginEntryTypeStrings) / sizeof(CookMetadataPluginEntryTypeStrings[0]) == static_cast<size_t>(ECookMetadataPluginType::Count));
268 Возвращает CookMetadataPluginEntryTypeStrings[static_cast<size_t>(Type)]
```

<a id="sym-939191"></a>

## UE::Cook::FPluginSizeInfo::Zero

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 71 · function

```
void UE::Cook::FPluginSizeInfo::Zero()
```

AST · строки 71–71

```
71 Вызывает FMemory::Memzero(this, sizeof(*this))
```

<a id="sym-939192"></a>

## UE::Cook::FPluginSizeInfo::AddSizes

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 72 · function

```
void UE::Cook::FPluginSizeInfo::AddSizes(uint64 SizesPerType[EPluginSizeTypesCount])
```

AST · строки 72–78

```
74 Цикл — for (uint8 Type = 0; Type < EPluginSizeTypesCount; Type++)
76   Обновляет Sizes[Type] операцией += с SizesPerType[Type]
```

<a id="sym-939193"></a>

## UE::Cook::FPluginSizeInfo::Add

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 79 · function

```
void UE::Cook::FPluginSizeInfo::Add(const FPluginSizeInfo & Other)
```

AST · строки 79–85

```
81 Цикл — for (uint8 Type = 0; Type < EPluginSizeTypesCount; Type++)
83   Обновляет Sizes[Type] операцией += с Other.Sizes[Type]
```

<a id="sym-939194"></a>

## UE::Cook::FPluginSizeInfo::TotalSize

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 86 · function

```
uint64 UE::Cook::FPluginSizeInfo::TotalSize() const
```

AST · строки 86–94

```
88 Объявляет — uint64 Total = 0;
89 Цикл — for (uint8 Type = 0; Type < EPluginSizeTypesCount; Type++)
91   Обновляет Total операцией += с Sizes[Type]
93 Возвращает Total
```

<a id="sym-939195"></a>

## UE::Cook::operator <<

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 96 · function

```
FArchive & UE::Cook::operator <<(FArchive & Ar,FPluginSizeInfo & SizeInfo)
```

Границы Ctags · строки 96–103

```
98 Цикл — for (uint8 i = 0; i < EPluginSizeTypesCount; i++)
100   Операция — Ar << SizeInfo.Sizes[i]
102 Возвращает Ar
```

<a id="sym-939196"></a>

## UE::Cook::FPluginSizeInfo::operator []

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 105 · function

```
uint64 & UE::Cook::FPluginSizeInfo::operator [](EPluginSizeTypes InType)
```

Границы Ctags · строки 105–105

```
105 Возвращает Sizes[(uint8)InType]
```

<a id="sym-939197"></a>

## UE::Cook::FPluginSizeInfo::operator []

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 106 · function

```
const uint64 & UE::Cook::FPluginSizeInfo::operator [](EPluginSizeTypes InType) const
```

Границы Ctags · строки 106–106

```
106 Возвращает Sizes[(uint8)InType]
```

<a id="sym-939198"></a>

## UE::Cook::FCookMetadataPluginEntry::DependencyCount

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 195 · function

```
uint32 UE::Cook::FCookMetadataPluginEntry::DependencyCount() const
```

AST · строки 195–195

```
195 Возвращает DependencyIndexEnd - DependencyIndexStart
```

<a id="sym-939199"></a>

## UE::Cook::FCookMetadataPluginEntry::GetPluginTypeAsText

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 197 · prototype

```
UE_API FText UE::Cook::FCookMetadataPluginEntry::GetPluginTypeAsText() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939190)

<a id="sym-939200"></a>

## UE::Cook::operator <<

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 200 · function

```
FArchive & UE::Cook::operator <<(FArchive & Ar,FCookMetadataPluginEntry & Entry)
```

Границы Ctags · строки 200–206

```
202 Операция — Ar << Entry.Name << Entry.DependencyIndexStart << Entry.DependencyIndexEnd
203 Операция — Ar << Entry.InclusiveSizes << Entry.ExclusiveSizes
204 Операция — Ar << Entry.CustomFields << Entry.Type
205 Возвращает Ar
```

<a id="sym-939201"></a>

## UE::Cook::FCookMetadataPluginHierarchy::operator <<

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 256 · function

```
FArchive & UE::Cook::FCookMetadataPluginHierarchy::operator <<(FArchive & Ar,FCustomFieldEntry & Entry)
```

Границы Ctags · строки 256–259

```
258 Возвращает Ar << Entry.Name << Entry.Type
```

<a id="sym-939202"></a>

## UE::Cook::operator <<

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 264 · function

```
FArchive & UE::Cook::operator <<(FArchive & Ar,FCookMetadataPluginHierarchy & Hierarchy)
```

Границы Ctags · строки 264–269

```
266 Операция — Ar << Hierarchy.PluginsEnabledAtCook << Hierarchy.PluginDependencies
267 Операция — Ar << Hierarchy.RootPlugins << Hierarchy.CustomFieldEntries
268 Возвращает Ar
```

<a id="sym-939203"></a>

## UE::Cook::operator <<

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 291 · function

```
FArchive & UE::Cook::operator <<(FArchive & Ar,FCookMetadataShaderPseudoAsset & PseudoAsset)
```

Границы Ctags · строки 291–295

```
293 Операция — Ar << PseudoAsset.Name << PseudoAsset.CompressedSize
294 Возвращает Ar
```

<a id="sym-939204"></a>

## UE::Cook::operator <<

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 310 · function

```
FArchive & UE::Cook::operator <<(FArchive & Ar,FCookMetadataShaderPseudoHierarchy & PseudoHierarchy)
```

Границы Ctags · строки 310–314

```
312 Операция — Ar << PseudoHierarchy.ShaderAssets << PseudoHierarchy.DependencyList << PseudoHierarchy.PackageShaderDependencyMap
313 Возвращает Ar
```

<a id="sym-939205"></a>

## UE::Cook::FCookMetadataState::FCookMetadataState

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 325 · prototype

```
UE::Cook::FCookMetadataState::FCookMetadataState()
```

Явное объявление · строки 325–325

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939206"></a>

## UE::Cook::FCookMetadataState::FCookMetadataState

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 326 · prototype

```
UE::Cook::FCookMetadataState::FCookMetadataState(const FCookMetadataState &)
```

Явное объявление · строки 326–326

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939207"></a>

## UE::Cook::FCookMetadataState::FCookMetadataState

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 327 · prototype

```
UE::Cook::FCookMetadataState::FCookMetadataState(FCookMetadataState && Rhs)
```

Явное объявление · строки 327–327

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939208"></a>

## UE::Cook::FCookMetadataState::~FCookMetadataState

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 328 · prototype

```
UE::Cook::FCookMetadataState::~FCookMetadataState()
```

Явное объявление · строки 328–328

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939209"></a>

## UE::Cook::FCookMetadataState::operator =

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 330 · prototype

```
FCookMetadataState & UE::Cook::FCookMetadataState::operator =(const FCookMetadataState &)
```

Явное объявление · строки 330–330

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-939210"></a>

## UE::Cook::FCookMetadataState::operator =

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 331 · prototype

```
FCookMetadataState & UE::Cook::FCookMetadataState::operator =(FCookMetadataState && O)
```

Явное объявление · строки 331–331

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-939211"></a>

## UE::Cook::FCookMetadataState::IsValid

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 333 · function

```
bool UE::Cook::FCookMetadataState::IsValid() const
```

Результат определяет оператор == для левого операнда Version и правого операнда ECookMetadataStateVersion::LatestVersion.

AST · строки 333–333

```
333 Возвращает Version == ECookMetadataStateVersion::LatestVersion
```

<a id="sym-939212"></a>

## UE::Cook::FCookMetadataState::Reset

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 334 · function

```
void UE::Cook::FCookMetadataState::Reset()
```

AST · строки 334–334

```
334 Записывает в *this значение FCookMetadataState()
```

<a id="sym-939213"></a>

## UE::Cook::FCookMetadataState::Serialize

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 336 · prototype

```
UE_API bool UE::Cook::FCookMetadataState::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0940.md#sym-939185)

<a id="sym-939214"></a>

## UE::Cook::FCookMetadataState::ReadFromFile

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 337 · prototype

```
UE_API bool UE::Cook::FCookMetadataState::ReadFromFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0940.md#sym-939186)

<a id="sym-939215"></a>

## UE::Cook::FCookMetadataState::SaveToFile

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 338 · prototype

```
UE_API bool UE::Cook::FCookMetadataState::SaveToFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0940.md#sym-939187)

<a id="sym-939216"></a>

## UE::Cook::FCookMetadataState::SetPluginHierarchyInfo

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 342 · function

```
void UE::Cook::FCookMetadataState::SetPluginHierarchyInfo(FCookMetadataPluginHierarchy && InPluginHierarchy)
```

AST · строки 342–342

```
342 Записывает в PluginHierarchy значение MoveTemp(InPluginHierarchy)
```

<a id="sym-939217"></a>

## UE::Cook::FCookMetadataState::GetPluginHierarchy

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 343 · function

```
const FCookMetadataPluginHierarchy & UE::Cook::FCookMetadataState::GetPluginHierarchy() const
```

Границы Ctags · строки 343–343

```
343 Возвращает PluginHierarchy
```

<a id="sym-939218"></a>

## UE::Cook::FCookMetadataState::GetMutablePluginHierarchy

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 346 · function

```
FCookMetadataPluginHierarchy & UE::Cook::FCookMetadataState::GetMutablePluginHierarchy()
```

Границы Ctags · строки 346–346

```
346 Возвращает PluginHierarchy
```

<a id="sym-939219"></a>

## UE::Cook::FCookMetadataState::SetAssociatedDevelopmentAssetRegistryHash

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 365 · function

```
void UE::Cook::FCookMetadataState::SetAssociatedDevelopmentAssetRegistryHash(uint64 InHash)
```

Выполняет присваивание AssociatedDevelopmentAssetRegistryHash из InHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–365

```
365 Записывает в AssociatedDevelopmentAssetRegistryHash значение InHash
```

<a id="sym-939220"></a>

## UE::Cook::FCookMetadataState::SetAssociatedDevelopmentAssetRegistryHashPostWriteback

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 366 · function

```
void UE::Cook::FCookMetadataState::SetAssociatedDevelopmentAssetRegistryHashPostWriteback(uint64 InHash)
```

Выполняет присваивание AssociatedDevelopmentAssetRegistryHashPostWriteback из InHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 366–366

```
366 Записывает в AssociatedDevelopmentAssetRegistryHashPostWriteback значение InHash
```

<a id="sym-939221"></a>

## UE::Cook::FCookMetadataState::GetAssociatedDevelopmentAssetRegistryHash

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 368 · function

```
uint64 UE::Cook::FCookMetadataState::GetAssociatedDevelopmentAssetRegistryHash() const
```

AST · строки 368–368

```
368 Возвращает AssociatedDevelopmentAssetRegistryHash
```

<a id="sym-939222"></a>

## UE::Cook::FCookMetadataState::GetAssociatedDevelopmentAssetRegistryHashPostWriteback

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 369 · function

```
uint64 UE::Cook::FCookMetadataState::GetAssociatedDevelopmentAssetRegistryHashPostWriteback() const
```

AST · строки 369–369

```
369 Возвращает AssociatedDevelopmentAssetRegistryHashPostWriteback
```

<a id="sym-939223"></a>

## UE::Cook::FCookMetadataState::SetPlatformAndBuildVersion

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 371 · function

```
void UE::Cook::FCookMetadataState::SetPlatformAndBuildVersion(const FString & InPlatform,const TCHAR * InBuildVersion)
```

AST · строки 371–371

```
371 Записывает в Platform значение InPlatform
371 Записывает в BuildVersion значение FString(InBuildVersion)
```

<a id="sym-939224"></a>

## UE::Cook::FCookMetadataState::GetPlatform

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 372 · function

```
const FString & UE::Cook::FCookMetadataState::GetPlatform() const
```

Границы Ctags · строки 372–372

```
372 Возвращает Platform
```

<a id="sym-939225"></a>

## UE::Cook::FCookMetadataState::GetBuildVersion

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 373 · function

```
const FString UE::Cook::FCookMetadataState::GetBuildVersion() const
```

AST · строки 373–373

```
373 Возвращает BuildVersion
```

<a id="sym-939226"></a>

## UE::Cook::FCookMetadataState::SetHordeJobId

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 375 · function

```
void UE::Cook::FCookMetadataState::SetHordeJobId(FString && InHordeJobId)
```

AST · строки 375–375

```
375 Записывает в HordeJobId значение MoveTemp(InHordeJobId)
```

<a id="sym-939227"></a>

## UE::Cook::FCookMetadataState::GetHordeJobId

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 376 · function

```
const FString & UE::Cook::FCookMetadataState::GetHordeJobId() const
```

Границы Ctags · строки 376–376

```
376 Возвращает HordeJobId
```

<a id="sym-939228"></a>

## UE::Cook::FCookMetadataState::ComputeHashOfDevelopmentAssetRegistry

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 378 · prototype

```
UE_API uint64 UE::Cook::FCookMetadataState::ComputeHashOfDevelopmentAssetRegistry(FMemoryView InSerializedDevelopmentAssetRegistry)
```

[Разбор связанной реализации](symbols-0940.md#sym-939188)

<a id="sym-939229"></a>

## UE::Cook::FCookMetadataState::GetSizesPresentAsText

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 382 · prototype

```
UE_API FText UE::Cook::FCookMetadataState::GetSizesPresentAsText() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939189)

Комментарий исходника

```
Returns what size information is present in FCookMetadataPluginEntry. This varies based on the platform
and settings.
```

<a id="sym-939230"></a>

## UE::Cook::FCookMetadataState::GetSizesPresent

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 383 · function

```
ECookMetadataSizesPresent UE::Cook::FCookMetadataState::GetSizesPresent() const
```

AST · строки 383–383

```
383 Возвращает SizesPresent
```

<a id="sym-939231"></a>

## UE::Cook::FCookMetadataState::SetSizesPresent

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 384 · function

```
void UE::Cook::FCookMetadataState::SetSizesPresent(ECookMetadataSizesPresent InSizesPresent)
```

Выполняет присваивание SizesPresent из InSizesPresent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–384

```
384 Записывает в SizesPresent значение InSizesPresent
```

<a id="sym-939232"></a>

## UE::Cook::FCookMetadataState::SetShaderPseudoHieararchy

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 386 · function

```
void UE::Cook::FCookMetadataState::SetShaderPseudoHieararchy(FCookMetadataShaderPseudoHierarchy && InHierarchy)
```

AST · строки 386–386

```
386 Записывает в ShaderPseudoHierarchy значение MoveTemp(InHierarchy)
```

<a id="sym-939233"></a>

## UE::Cook::FCookMetadataState::GetShaderPseudoHierarchy

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 387 · function

```
const FCookMetadataShaderPseudoHierarchy & UE::Cook::FCookMetadataState::GetShaderPseudoHierarchy() const
```

Границы Ctags · строки 387–387

```
387 Возвращает ShaderPseudoHierarchy
```

<a id="sym-939234"></a>

## UE::Cook::GetCookMetadataFilename

Source/Developer/CookMetadata/Public/CookMetadata.h, строка 413 · prototype

```
const FString & UE::Cook::GetCookMetadataFilename()
```

[Разбор связанной реализации](symbols-0940.md#sym-939181)

<a id="sym-939235"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCookOnTheFlyNetworkServer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-939236"></a>

## UE::Cook::ICookOnTheFlyClientConnection::~ICookOnTheFlyClientConnection

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 41 · prototype

```
UE::Cook::ICookOnTheFlyClientConnection::~ICookOnTheFlyClientConnection()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939237"></a>

## UE::Cook::ICookOnTheFlyClientConnection::GetPlatformName

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 43 · prototype

```
FName UE::Cook::ICookOnTheFlyClientConnection::GetPlatformName() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939238"></a>

## UE::Cook::ICookOnTheFlyClientConnection::GetTargetPlatform

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 44 · prototype

```
const ITargetPlatform * UE::Cook::ICookOnTheFlyClientConnection::GetTargetPlatform() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939239"></a>

## UE::Cook::ICookOnTheFlyClientConnection::GetIsSingleThreaded

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 45 · prototype

```
bool UE::Cook::ICookOnTheFlyClientConnection::GetIsSingleThreaded() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939240"></a>

## UE::Cook::ICookOnTheFlyClientConnection::SendMessage

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 46 · prototype

```
bool UE::Cook::ICookOnTheFlyClientConnection::SendMessage(const FCookOnTheFlyMessage & Message)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939241"></a>

## UE::Cook::ICookOnTheFlyClientConnection::SetZenInfo

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 47 · prototype

```
void UE::Cook::ICookOnTheFlyClientConnection::SetZenInfo(const FString & InProjectId,const FString & InOplogId,const FString & InHostName,uint16 InHostPort)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939242"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::~ICookOnTheFlyNetworkServer

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 53 · prototype

```
UE::Cook::ICookOnTheFlyNetworkServer::~ICookOnTheFlyNetworkServer()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939243"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::DECLARE_EVENT_OneParam

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 55 · prototype

```
UE::Cook::ICookOnTheFlyNetworkServer::DECLARE_EVENT_OneParam(ICookOnTheFlyNetworkServer,FClientConnectionEvent,ICookOnTheFlyClientConnection &)
```

Явное объявление · строки 55–55

```
Объявляет событие. Аргументы объявления — (ICookOnTheFlyNetworkServer,FClientConnectionEvent,ICookOnTheFlyClientConnection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-939244"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::OnClientConnected

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 56 · prototype

```
FClientConnectionEvent & UE::Cook::ICookOnTheFlyNetworkServer::OnClientConnected()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939245"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::OnClientDisconnected

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 57 · prototype

```
FClientConnectionEvent & UE::Cook::ICookOnTheFlyNetworkServer::OnClientDisconnected()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939246"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 59 · prototype

```
UE::Cook::ICookOnTheFlyNetworkServer::DECLARE_DELEGATE_RetVal_TwoParams(bool,FHandleRequestDelegate,ICookOnTheFlyClientConnection &,const FCookOnTheFlyRequest &)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FHandleRequestDelegate,ICookOnTheFlyClientConnection &,const FCookOnTheFlyRequest &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-939247"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::OnRequest

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 60 · prototype

```
FHandleRequestDelegate & UE::Cook::ICookOnTheFlyNetworkServer::OnRequest(ECookOnTheFlyMessage MessageType)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939248"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::Start

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 62 · prototype

```
bool UE::Cook::ICookOnTheFlyNetworkServer::Start()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939249"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::IsReadyToAcceptConnections

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 63 · prototype

```
bool UE::Cook::ICookOnTheFlyNetworkServer::IsReadyToAcceptConnections(void) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939250"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::GetAddressList

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 64 · prototype

```
bool UE::Cook::ICookOnTheFlyNetworkServer::GetAddressList(TArray<TSharedPtr<FInternetAddr>> & OutAddresses) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939251"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::GetSupportedProtocol

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 65 · prototype

```
FString UE::Cook::ICookOnTheFlyNetworkServer::GetSupportedProtocol() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939252"></a>

## UE::Cook::ICookOnTheFlyNetworkServer::NumConnections

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 66 · prototype

```
int32 UE::Cook::ICookOnTheFlyNetworkServer::NumConnections() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939253"></a>

## UE::Cook::ICookOnTheFlyNetworkServerModule::~ICookOnTheFlyNetworkServerModule

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 73 · prototype

```
UE::Cook::ICookOnTheFlyNetworkServerModule::~ICookOnTheFlyNetworkServerModule()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939254"></a>

## UE::Cook::ICookOnTheFlyNetworkServerModule::CreateServer

Source/Developer/CookOnTheFlyNetServer/Internal/CookOnTheFlyNetServer.h, строка 75 · prototype

```
TSharedPtr<ICookOnTheFlyNetworkServer> UE::Cook::ICookOnTheFlyNetworkServerModule::CreateServer(const FCookOnTheFlyNetworkServerOptions & Options)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939255"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServer.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogCookOnTheFlyNetworkServer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-939256"></a>

## FCookOnTheFlyNetworkServerModule::CreateServer

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServer.cpp, строка 14 · function

```
TSharedPtr<UE::Cook::ICookOnTheFlyNetworkServer> FCookOnTheFlyNetworkServerModule::CreateServer(const UE::Cook::FCookOnTheFlyNetworkServerOptions & Options)
```

AST · строки 14–28

```
16 Объявляет — using namespace UE::Cook;
18 Выбор ветви — switch (Options.Protocol)
20   Ветка ECookOnTheFlyNetworkServerProtocol::Tcp
21     Возвращает MakeShared<FCookOnTheFlyServerTCP>(Options.Port, Options.TargetPlatforms)
22   Ветка ECookOnTheFlyNetworkServerProtocol::Platform
23     Возвращает MakeShared<FCookOnTheFlyServerPlatformProtocol>(Options.TargetPlatforms)
24   Ветка default
25     Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Fatal, "Unsupported protocol: %d", int(Options.Protocol))
26     Возвращает nullptr
```

<a id="sym-939257"></a>

## IMPLEMENT_MODULE

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServer.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FCookOnTheFlyNetworkServerModule,CookOnTheFlyNetServer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-939258"></a>

## FCookOnTheFlyClientConnectionBase::FCookOnTheFlyClientConnectionBase

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.cpp, строка 11 · function

```
FCookOnTheFlyClientConnectionBase::FCookOnTheFlyClientConnectionBase(FCookOnTheFlyNetworkServerBase & InOwner)
```

AST · строки 11–14

```
12 Инициализирует — : Owner(InOwner)
13 Пустое тело функции.
```

<a id="sym-939259"></a>

## FCookOnTheFlyClientConnectionBase::~FCookOnTheFlyClientConnectionBase

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.cpp, строка 16 · function

```
FCookOnTheFlyClientConnectionBase::~FCookOnTheFlyClientConnectionBase()
```

AST · строки 16–26

```
18 Если (WorkerThread)
20   Операция — delete WorkerThread
22 Если (bClientConnectedBroadcasted && Owner.ClientDisconnectedEvent.IsBound())
24   Вызывает Owner.ClientDisconnectedEvent.Broadcast(*this)
```

<a id="sym-939260"></a>

## FCookOnTheFlyClientConnectionBase::Initialize

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.cpp, строка 28 · function

```
bool FCookOnTheFlyClientConnectionBase::Initialize()
```

AST · строки 28–137

```
30 Объявляет — FArrayReader HandshakeRequestPayload;
31 Если (!ReceivePayload(HandshakeRequestPayload))
33   Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Warning, "Failed to receive handshake payload")
34   Возвращает false
37 Объявляет — TArray<FString> TargetPlatformNames;
38 Операция — HandshakeRequestPayload << TargetPlatformNames
39 Операция — HandshakeRequestPayload << bIsSingleThreaded
41 Объявляет — bool bIsOk = true;
42 Объявляет — FString PlatformNameString;
43 Если (!TargetPlatformNames.IsEmpty())
46   Цикл — for (int32 TPIndex = 0; TPIndex < TargetPlatformNames.Num() && !TargetPlatform; TPIndex++)
48     Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Verbose, "    Possible Target Platform from client: %ls", *TargetPlatformNames[TPIndex])
51     Цикл — for (int32 ActiveTPIndex = 0; ActiveTPIndex < Owner.ActiveTargetPlatforms.Num(); ActiveTPIndex++)
53       Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Verbose, "   Checking against: %ls", *Owner.ActiveTargetPlatforms[ActiveTPIndex]->PlatformName())
54       Если (Owner.ActiveTargetPlatforms[ActiveTPIndex]->PlatformName() == TargetPlatformNames[TPIndex])
56         Записывает в TargetPlatform значение Owner.ActiveTargetPlatforms[ActiveTPIndex]
57         Записывает в PlatformNameString значение TargetPlatform->PlatformName()
58         Записывает в PlatformName значение FName(PlatformNameString)
59         Выходит из ближайшего цикла или switch — break;
65   Если (!TargetPlatform)
68     Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Warning, "Unable to find target platform for client, terminating client connection!")
70     Цикл — for (int32 TPIndex = 0; TPIndex < TargetPlatformNames.Num(); TPIndex++)
72       Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Warning, "    Target platforms from client: %ls", *TargetPlatformNames[TPIndex])
74     Цикл — for (int32 ActiveTPIndex = 0; ActiveTPIndex < Owner.ActiveTargetPlatforms.Num(); ActiveTPIndex++)
76       Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Warning, "    Active target platforms on server: %ls", *Owner.ActiveTargetPlatforms[ActiveTPIndex]->PlatformName())
78     Записывает в bIsOk значение false
82 Если (!bIsOk)
84   Возвращает false
87 Если (Owner.ClientConnectedEvent.IsBound())
89   Вызывает Owner.ClientConnectedEvent.Broadcast(*this)
90   Записывает в bClientConnectedBroadcasted значение true
93 Объявляет — FBufferArchive HandshakeResponsePayload;
94 Операция — HandshakeResponsePayload << bIsOk
95 Операция — HandshakeResponsePayload << PlatformNameString
96 Операция — HandshakeResponsePayload << ZenProjectId
97 Операция — HandshakeResponsePayload << ZenHostName
98 Операция — HandshakeResponsePayload << ZenHostPort
100 Если (ZenHostName == "localhost")
102   Объявляет — TArray<FString> RemoteHostNames;
103   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
104   Если (SocketSubsystem != nullptr)
106     Объявляет — TArray<TSharedPtr<FInternetAddr>> Addresses;
107     Если (SocketSubsystem->GetLocalAdapterAddresses(Addresses))
109       Перебор — for (const TSharedPtr<FInternetAddr>& Address : Addresses)
111         Вызывает RemoteHostNames.Add(Address->ToString(false))
115   Объявляет — int32 RemoteHostNameCount = RemoteHostNames.Num();
116   Операция — HandshakeResponsePayload << RemoteHostNameCount
117   Перебор — for (FString RemoteHostName : RemoteHostNames)
119     Операция — HandshakeResponsePayload << RemoteHostName
123 Если (!SendPayload(HandshakeResponsePayload))
125   Возвращает false
128 Ветка препроцессора — #if UE_BUILD_DEBUG
130   Объявляет — const static uint32 ThreadSize = 2 * 1024 * 1024;
131   Ветка препроцессора — #else
132     Объявляет — const static uint32 ThreadSize = 1 * 1024 * 1024;
134 Записывает в WorkerThread значение FRunnableThread::Create(this, TEXT("FCookOnTheFlyClientConnection"), ThreadSize, TPri_AboveNormal)
136 Возвращает true
```

<a id="sym-939261"></a>

## FCookOnTheFlyClientConnectionBase::Run

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.cpp, строка 139 · function

```
uint32 FCookOnTheFlyClientConnectionBase::Run()
```

AST · строки 139–153

```
141 Цикл с условием — while (!bStopRequested)
144   Объявляет — FArrayReader Payload;
145   Если (!ReceivePayload(Payload))
147     Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Warning, "ReceivePayload failed")
148     Выходит из ближайшего цикла или switch — break;
150   Вызывает ProcessPayload(Payload)
152 Возвращает 0
```

<a id="sym-939262"></a>

## FCookOnTheFlyClientConnectionBase::ProcessPayload

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.cpp, строка 156 · function

```
bool FCookOnTheFlyClientConnectionBase::ProcessPayload(FArchive & Payload)
```

AST · строки 156–164

```
158 Объявляет — using namespace UE::Cook;
160 Объявляет — FCookOnTheFlyRequest Request;
161 Операция — Payload << Request
163 Возвращает Owner.ProcessRequest(*this, Request)
```

<a id="sym-939263"></a>

## FCookOnTheFlyClientConnectionBase::SendMessage

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.cpp, строка 166 · function

```
bool FCookOnTheFlyClientConnectionBase::SendMessage(const UE::Cook::FCookOnTheFlyMessage & Message)
```

AST · строки 166–172

```
168 Объявляет — FBufferArchive Payload;
169 Вызывает Payload.Reserve(IntCastChecked<int32>(Message.TotalSize()))
170 Операция — Payload << const_cast<UE::Cook::FCookOnTheFlyMessage&>(Message)
171 Возвращает SendPayload(Payload)
```

<a id="sym-939264"></a>

## FCookOnTheFlyNetworkServerBase::FCookOnTheFlyNetworkServerBase

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.cpp, строка 174 · function

```
FCookOnTheFlyNetworkServerBase::FCookOnTheFlyNetworkServerBase(const TArray<ITargetPlatform * > & InActiveTargetPlatforms)
```

AST · строки 174–178

```
175 Инициализирует — : ActiveTargetPlatforms(InActiveTargetPlatforms)
176 Пустое тело функции.
```

<a id="sym-939265"></a>

## FCookOnTheFlyNetworkServerBase::ProcessRequest

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.cpp, строка 180 · function

```
bool FCookOnTheFlyNetworkServerBase::ProcessRequest(FCookOnTheFlyClientConnectionBase & Connection,const UE::Cook::FCookOnTheFlyRequest & Request)
```

AST · строки 180–195

```
182 Объявляет — using namespace UE::Cook;
184 Объявляет — ECookOnTheFlyMessage RequestType = Request.GetMessageType();
185 Объявляет — FHandleRequestDelegate* Handler = Handlers.Find(RequestType);
186 Если (!Handler)
188   Возвращает false
190 Если (!Handler->IsBound())
192   Возвращает false
194 Возвращает Handler->Execute(Connection, Request)
```

<a id="sym-939266"></a>

## FCookOnTheFlyNetworkServerBase::OnRequest

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.cpp, строка 197 · function

```
UE::Cook::ICookOnTheFlyNetworkServer::FHandleRequestDelegate & FCookOnTheFlyNetworkServerBase::OnRequest(UE::Cook::ECookOnTheFlyMessage MessageType)
```

Границы Ctags · строки 197–201

```
199 Объявляет — FHandleRequestDelegate& Handler = Handlers.FindOrAdd(MessageType);
200 Возвращает Handler
```

<a id="sym-939267"></a>

## FCookOnTheFlyClientConnectionBase::FCookOnTheFlyClientConnectionBase

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 15 · prototype

```
FCookOnTheFlyClientConnectionBase::FCookOnTheFlyClientConnectionBase(FCookOnTheFlyNetworkServerBase & InOwner)
```

[Разбор связанной реализации](symbols-0940.md#sym-939258)

<a id="sym-939268"></a>

## FCookOnTheFlyClientConnectionBase::~FCookOnTheFlyClientConnectionBase

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 16 · prototype

```
FCookOnTheFlyClientConnectionBase::~FCookOnTheFlyClientConnectionBase()
```

[Разбор связанной реализации](symbols-0940.md#sym-939259)

<a id="sym-939269"></a>

## FCookOnTheFlyClientConnectionBase::GetPlatformName

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 18 · function

```
FName FCookOnTheFlyClientConnectionBase::GetPlatformName() const
```

AST · строки 18–21

```
20 Возвращает PlatformName
```

<a id="sym-939270"></a>

## FCookOnTheFlyClientConnectionBase::GetTargetPlatform

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 23 · function

```
const ITargetPlatform * FCookOnTheFlyClientConnectionBase::GetTargetPlatform() const
```

AST · строки 23–26

```
25 Возвращает TargetPlatform
```

<a id="sym-939271"></a>

## FCookOnTheFlyClientConnectionBase::GetIsSingleThreaded

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 28 · function

```
bool FCookOnTheFlyClientConnectionBase::GetIsSingleThreaded() const
```

AST · строки 28–31

```
30 Возвращает bIsSingleThreaded
```

<a id="sym-939272"></a>

## FCookOnTheFlyClientConnectionBase::SetZenInfo

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 33 · function

```
void FCookOnTheFlyClientConnectionBase::SetZenInfo(const FString & InProjectId,const FString & InOplogId,const FString & InHostName,uint16 InHostPort)
```

AST · строки 33–39

```
35 Записывает в ZenProjectId значение InProjectId
36 Вызывает check(InOplogId == PlatformName)
37 Записывает в ZenHostName значение InHostName
38 Записывает в ZenHostPort значение InHostPort
```

<a id="sym-939273"></a>

## FCookOnTheFlyClientConnectionBase::Initialize

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 41 · prototype

```
bool FCookOnTheFlyClientConnectionBase::Initialize()
```

[Разбор связанной реализации](symbols-0940.md#sym-939260)

<a id="sym-939274"></a>

## FCookOnTheFlyClientConnectionBase::SendMessage

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 43 · prototype

```
bool FCookOnTheFlyClientConnectionBase::SendMessage(const UE::Cook::FCookOnTheFlyMessage & Message)
```

[Разбор связанной реализации](symbols-0940.md#sym-939263)

<a id="sym-939275"></a>

## FCookOnTheFlyClientConnectionBase::IsRunning

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 45 · function

```
bool FCookOnTheFlyClientConnectionBase::IsRunning()
```

AST · строки 45–48

```
47 Возвращает bRunning
```

<a id="sym-939276"></a>

## FCookOnTheFlyClientConnectionBase::Disconnect

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 50 · function

```
void FCookOnTheFlyClientConnectionBase::Disconnect()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Stop()
```

<a id="sym-939277"></a>

## FCookOnTheFlyClientConnectionBase::OnInit

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 56 · function

```
void FCookOnTheFlyClientConnectionBase::OnInit()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-939278"></a>

## FCookOnTheFlyClientConnectionBase::Init

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 58 · function

```
bool FCookOnTheFlyClientConnectionBase::Init()
```

AST · строки 58–62

```
60 Вызывает OnInit()
61 Возвращает true
```

<a id="sym-939279"></a>

## FCookOnTheFlyClientConnectionBase::Run

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 64 · prototype

```
uint32 FCookOnTheFlyClientConnectionBase::Run()
```

[Разбор связанной реализации](symbols-0940.md#sym-939261)

<a id="sym-939280"></a>

## FCookOnTheFlyClientConnectionBase::Stop

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 66 · function

```
void FCookOnTheFlyClientConnectionBase::Stop()
```

Выполняет присваивание bStopRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в bStopRequested значение true
```

<a id="sym-939281"></a>

## FCookOnTheFlyClientConnectionBase::OnExit

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 71 · function

```
void FCookOnTheFlyClientConnectionBase::OnExit()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-939282"></a>

## FCookOnTheFlyClientConnectionBase::Exit

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 73 · function

```
void FCookOnTheFlyClientConnectionBase::Exit()
```

AST · строки 73–77

```
75 Вызывает OnExit()
76 Записывает в bRunning значение false
```

<a id="sym-939283"></a>

## FCookOnTheFlyClientConnectionBase::ProcessPayload

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 79 · prototype

```
bool FCookOnTheFlyClientConnectionBase::ProcessPayload(FArchive & Payload)
```

[Разбор связанной реализации](symbols-0940.md#sym-939262)

<a id="sym-939284"></a>

## FCookOnTheFlyClientConnectionBase::ReceivePayload

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 80 · prototype

```
bool FCookOnTheFlyClientConnectionBase::ReceivePayload(FArrayReader & Payload)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939285"></a>

## FCookOnTheFlyClientConnectionBase::SendPayload

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 81 · prototype

```
bool FCookOnTheFlyClientConnectionBase::SendPayload(const TArray<uint8> & Out)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939286"></a>

## FCookOnTheFlyNetworkServerBase::FCookOnTheFlyNetworkServerBase

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 103 · prototype

```
FCookOnTheFlyNetworkServerBase::FCookOnTheFlyNetworkServerBase(const TArray<ITargetPlatform * > & InActiveTargetPlatforms)
```

[Разбор связанной реализации](symbols-0940.md#sym-939264)

<a id="sym-939287"></a>

## FCookOnTheFlyNetworkServerBase::ProcessRequest

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 105 · prototype

```
bool FCookOnTheFlyNetworkServerBase::ProcessRequest(FCookOnTheFlyClientConnectionBase & Connection,const UE::Cook::FCookOnTheFlyRequest & Request)
```

[Разбор связанной реализации](symbols-0940.md#sym-939265)

<a id="sym-939288"></a>

## FCookOnTheFlyNetworkServerBase::DECLARE_DERIVED_EVENT

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 107 · prototype

```
FCookOnTheFlyNetworkServerBase::DECLARE_DERIVED_EVENT(FCookOnTheFlyNetworkServerBase,UE::Cook::ICookOnTheFlyNetworkServer::FClientConnectionEvent,FClientConnectionEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-939289"></a>

## FCookOnTheFlyNetworkServerBase::OnClientConnected

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 108 · function

```
FClientConnectionEvent & FCookOnTheFlyNetworkServerBase::OnClientConnected()
```

Границы Ctags · строки 108–111

```
110 Возвращает ClientConnectedEvent
```

<a id="sym-939290"></a>

## FCookOnTheFlyNetworkServerBase::OnClientDisconnected

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 113 · function

```
FClientConnectionEvent & FCookOnTheFlyNetworkServerBase::OnClientDisconnected()
```

Границы Ctags · строки 113–116

```
115 Возвращает ClientDisconnectedEvent
```

<a id="sym-939291"></a>

## FCookOnTheFlyNetworkServerBase::OnRequest

Source/Developer/CookOnTheFlyNetServer/Private/CookOnTheFlyNetServerBase.h, строка 118 · prototype

```
FHandleRequestDelegate & FCookOnTheFlyNetworkServerBase::OnRequest(UE::Cook::ECookOnTheFlyMessage MessageType)
```

[Разбор связанной реализации](symbols-0940.md#sym-939266)

<a id="sym-939292"></a>

## __anonc85540450111::FSimpleAbstractSocket_PlatformProtocol::FSimpleAbstractSocket_PlatformProtocol

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 20 · function

```
__anonc85540450111::FSimpleAbstractSocket_PlatformProtocol::FSimpleAbstractSocket_PlatformProtocol(ITargetDeviceSocketPtr InSocket)
```

AST · строки 20–24

```
21 Инициализирует — : Socket(InSocket)
23 Вызывает check(Socket != nullptr)
```

<a id="sym-939293"></a>

## __anonc85540450111::FSimpleAbstractSocket_PlatformProtocol::Receive

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 26 · function

```
bool __anonc85540450111::FSimpleAbstractSocket_PlatformProtocol::Receive(uint8 * Results,int32 Size) const
```

Возвращает результат Socket->Receive с аргументами Results, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Socket->Receive(Results, Size)
```

<a id="sym-939294"></a>

## __anonc85540450111::FSimpleAbstractSocket_PlatformProtocol::Send

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 31 · function

```
bool __anonc85540450111::FSimpleAbstractSocket_PlatformProtocol::Send(const uint8 * Buffer,int32 Size) const
```

Возвращает результат Socket->Send с аргументами Buffer, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Socket->Send(Buffer, Size)
```

<a id="sym-939295"></a>

## __anonc85540450111::FSimpleAbstractSocket_PlatformProtocol::GetMagic

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 36 · function

```
uint32 __anonc85540450111::FSimpleAbstractSocket_PlatformProtocol::GetMagic() const
```

AST · строки 36–39

```
38 Возвращает 0x9E2B83C7
```

<a id="sym-939296"></a>

## FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::FConnectionThreaded

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 53 · function

```
FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::FConnectionThreaded(FCookOnTheFlyServerPlatformProtocol & InOwner,ITargetDevicePtr InDevice,ITargetDeviceSocketPtr InSocket)
```

AST · строки 53–58

```
54 Инициализирует — : FCookOnTheFlyClientConnectionBase(InOwner) , Device(InDevice) , Socket(InSocket)
57 Пустое тело функции.
```

<a id="sym-939297"></a>

## FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::~FConnectionThreaded

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 60 · function

```
FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::~FConnectionThreaded()
```

AST · строки 60–64

```
62 Вызывает Device->CloseConnection(Socket)
63 Записывает в Socket значение nullptr
```

<a id="sym-939298"></a>

## FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::OnInit

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 67 · function

```
void FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::OnInit()
```

AST · строки 67–72

```
69 Ветка препроцессора — #if PLATFORM_WINDOWS
70   Вызывает FWindowsPlatformMisc::CoInitialize(ECOMModel::Multithreaded)
```

<a id="sym-939299"></a>

## FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::OnExit

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 74 · function

```
void FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::OnExit()
```

AST · строки 74–79

```
76 Ветка препроцессора — #if PLATFORM_WINDOWS
77   Вызывает FWindowsPlatformMisc::CoUninitialize()
```

<a id="sym-939300"></a>

## FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::ReceivePayload

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 81 · function

```
bool FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::ReceivePayload(FArrayReader & Payload)
```

AST · строки 81–84

```
83 Возвращает FNFSMessageHeader::ReceivePayload(Payload, FSimpleAbstractSocket_PlatformProtocol(Socket))
```

<a id="sym-939301"></a>

## FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::SendPayload

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 86 · function

```
bool FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::SendPayload(const TArray<uint8> & Out)
```

AST · строки 86–89

```
88 Возвращает FNFSMessageHeader::WrapAndSendPayload(Out, FSimpleAbstractSocket_PlatformProtocol(Socket))
```

<a id="sym-939302"></a>

## FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::GetName

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 91 · function

```
FString FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::GetName() const
```

AST · строки 91–94

```
93 Возвращает FString::Printf(TEXT("%s (%s)"), *Device->GetName(), *Device->GetPlatformControls().PlatformName())
```

<a id="sym-939303"></a>

## FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::GetDevice

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 96 · function

```
ITargetDevicePtr FCookOnTheFlyServerPlatformProtocol::FConnectionThreaded::GetDevice() const
```

AST · строки 96–99

```
98 Возвращает Device
```

<a id="sym-939304"></a>

## FCookOnTheFlyServerPlatformProtocol::FCookOnTheFlyServerPlatformProtocol

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 107 · function

```
FCookOnTheFlyServerPlatformProtocol::FCookOnTheFlyServerPlatformProtocol(const TArray<ITargetPlatform * > & InTargetPlatforms)
```

AST · строки 107–113

```
108 Инициализирует — : FCookOnTheFlyNetworkServerBase(InTargetPlatforms) , TargetPlatforms(InTargetPlatforms)
111 Записывает в Running значение false
112 Записывает в StopRequested значение false
```

<a id="sym-939305"></a>

## FCookOnTheFlyServerPlatformProtocol::Start

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 115 · function

```
bool FCookOnTheFlyServerPlatformProtocol::Start()
```

AST · строки 115–132

```
117 Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Display, "Unreal Network File Server (custom protocol) starting up...")
120 Перебор — for (ITargetPlatform* TargetPlatform : TargetPlatforms)
122   Если (!TargetPlatform->SupportsFeature(ETargetPlatformFeatures::DirectDataExchange))
124     Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Error, "Platform '%ls' does not support direct communication with targets (it will be ignored).", *TargetPlatform->PlatformName())
129 Записывает в Thread значение FRunnableThread::Create(this, TEXT("FNetworkFileServerCustomProtocol"), 8 * 1024, TPri_AboveNormal)
131 Возвращает true
```

<a id="sym-939306"></a>

## FCookOnTheFlyServerPlatformProtocol::~FCookOnTheFlyServerPlatformProtocol

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 135 · function

```
FCookOnTheFlyServerPlatformProtocol::~FCookOnTheFlyServerPlatformProtocol()
```

AST · строки 135–145

```
138 Если (Thread != nullptr)
140   Вызывает Thread->Kill(true)
142   Операция — delete Thread
143   Записывает в Thread значение nullptr
```

<a id="sym-939307"></a>

## FCookOnTheFlyServerPlatformProtocol::Run

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 148 · function

```
uint32 FCookOnTheFlyServerPlatformProtocol::Run()
```

AST · строки 148–169

```
150 Ветка препроцессора — #if PLATFORM_WINDOWS
151   Вызывает FWindowsPlatformMisc::CoInitialize(ECOMModel::Multithreaded)
154 Записывает в Running значение true
157 Цикл с условием — while (!StopRequested)
159   Вызывает UpdateConnections()
161   Вызывает FPlatformProcess::Sleep(1.0f)
164 Ветка препроцессора — #if PLATFORM_WINDOWS
165   Вызывает FWindowsPlatformMisc::CoUninitialize()
168 Возвращает 0
```

<a id="sym-939308"></a>

## FCookOnTheFlyServerPlatformProtocol::Stop

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 172 · function

```
void FCookOnTheFlyServerPlatformProtocol::Stop()
```

Выполняет присваивание StopRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в StopRequested значение true
```

<a id="sym-939309"></a>

## FCookOnTheFlyServerPlatformProtocol::Exit

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 178 · function

```
void FCookOnTheFlyServerPlatformProtocol::Exit()
```

AST · строки 178–187

```
181 Перебор — for (auto* Connection : Connections)
183   Операция — delete Connection
186 Вызывает Connections.Empty()
```

<a id="sym-939310"></a>

## FCookOnTheFlyServerPlatformProtocol::GetSupportedProtocol

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 190 · function

```
FString FCookOnTheFlyServerPlatformProtocol::GetSupportedProtocol() const
```

Возвращает результат FString с аргументами "custom". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FString("custom")
```

<a id="sym-939311"></a>

## FCookOnTheFlyServerPlatformProtocol::GetAddressList

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 196 · function

```
bool FCookOnTheFlyServerPlatformProtocol::GetAddressList(TArray<TSharedPtr<FInternetAddr>> & OutAddresses) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–199

```
198 Возвращает true
```

<a id="sym-939312"></a>

## FCookOnTheFlyServerPlatformProtocol::IsReadyToAcceptConnections

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 202 · function

```
bool FCookOnTheFlyServerPlatformProtocol::IsReadyToAcceptConnections() const
```

AST · строки 202–205

```
204 Возвращает Running
```

<a id="sym-939313"></a>

## FCookOnTheFlyServerPlatformProtocol::NumConnections

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 208 · function

```
int32 FCookOnTheFlyServerPlatformProtocol::NumConnections() const
```

Возвращает результат Connections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает Connections.Num()
```

<a id="sym-939314"></a>

## FCookOnTheFlyServerPlatformProtocol::UpdateConnections

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 213 · function

```
void FCookOnTheFlyServerPlatformProtocol::UpdateConnections()
```

AST · строки 213–218

```
215 Вызывает RemoveClosedConnections()
217 Вызывает AddConnectionsForNewDevices()
```

<a id="sym-939315"></a>

## FCookOnTheFlyServerPlatformProtocol::RemoveClosedConnections

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 221 · function

```
void FCookOnTheFlyServerPlatformProtocol::RemoveClosedConnections()
```

AST · строки 221–234

```
223 Цикл — for (int32 ConnectionIndex = 0; ConnectionIndex < Connections.Num(); ++ConnectionIndex)
225   Объявляет — FConnectionThreaded* Connection = Connections[ConnectionIndex];
227   Если (!Connection->IsRunning())
229     Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Display, "Client %ls disconnected.", *Connection->GetName())
230     Вызывает Connections.RemoveAtSwap(ConnectionIndex)
231     Операция — delete Connection
```

<a id="sym-939316"></a>

## FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 237 · function

```
void FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices()
```

AST · строки 237–246

```
239 Перебор — for (ITargetPlatform* TargetPlatform : TargetPlatforms)
241   Если (TargetPlatform->SupportsFeature(ETargetPlatformFeatures::DirectDataExchange))
243     Вызывает AddConnectionsForNewDevices(TargetPlatform)
```

<a id="sym-939317"></a>

## FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 249 · function

```
void FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices(ITargetPlatform * TargetPlatform)
```

AST · строки 249–302

```
251 Объявляет — TArray<ITargetDevicePtr> TargetDevices;
253 Вызывает TargetPlatform->RefreshAllDevices()
254 Вызывает TargetPlatform->GetAllDevices(TargetDevices)
256 Перебор — for (ITargetDevicePtr Device : TargetDevices)
258   Если (Device->IsConnected())
260     Объявляет — FConnectionThreaded** ExistingConnection = Connections.FindByPredicate( [&Device](const FConnectionThreaded* Connection) { return Connection->GetDevice() == Device; } );
272     Если (!ExistingConnection)
274       Если (Device->IsProtocolAvailable(EHostProtocol::CookOnTheFly))
276         Объявляет — ITargetDeviceSocketPtr Socket = Device->OpenConnection(EHostProtocol::CookOnTheFly);
278         Если (Socket)
280           Если (Socket->Connected())
282             Объявляет — FConnectionThreaded* Connection = new FConnectionThreaded(*this, Device, Socket);
283             Если (Connection->Initialize())
285               Вызывает Connections.Add(Connection)
286               Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Display, "Client %ls connected.", *Connection->GetName())
288             Иначе
290               Операция — delete Connection
293           Иначе
295             Вызывает Device->CloseConnection(Socket)
```

<a id="sym-939318"></a>

## FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices::__anonc85540450202

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.cpp, строка 263 · function

```
FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices::__anonc85540450202(const FConnectionThreaded* Connection)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [&Device]
264 Возвращает Connection->GetDevice() == Device
```

<a id="sym-939319"></a>

## FCookOnTheFlyServerPlatformProtocol::FCookOnTheFlyServerPlatformProtocol

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 33 · prototype

```
FCookOnTheFlyServerPlatformProtocol::FCookOnTheFlyServerPlatformProtocol(const TArray<ITargetPlatform * > & TargetPlatforms)
```

[Разбор связанной реализации](symbols-0940.md#sym-939304)

Комментарий исходника

```
Creates and initializes a new instance.

@param InFileServerOptions Network file server options
```

<a id="sym-939320"></a>

## FCookOnTheFlyServerPlatformProtocol::~FCookOnTheFlyServerPlatformProtocol

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 38 · prototype

```
FCookOnTheFlyServerPlatformProtocol::~FCookOnTheFlyServerPlatformProtocol()
```

[Разбор связанной реализации](symbols-0940.md#sym-939306)

Комментарий исходника

```
Destructor.
```

<a id="sym-939321"></a>

## FCookOnTheFlyServerPlatformProtocol::Run

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 44 · prototype

```
uint32 FCookOnTheFlyServerPlatformProtocol::Run()
```

[Разбор связанной реализации](symbols-0940.md#sym-939307)

<a id="sym-939322"></a>

## FCookOnTheFlyServerPlatformProtocol::Stop

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 45 · prototype

```
void FCookOnTheFlyServerPlatformProtocol::Stop()
```

[Разбор связанной реализации](symbols-0940.md#sym-939308)

<a id="sym-939323"></a>

## FCookOnTheFlyServerPlatformProtocol::Exit

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 46 · prototype

```
void FCookOnTheFlyServerPlatformProtocol::Exit()
```

[Разбор связанной реализации](symbols-0940.md#sym-939309)

<a id="sym-939324"></a>

## FCookOnTheFlyServerPlatformProtocol::IsReadyToAcceptConnections

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 54 · prototype

```
bool FCookOnTheFlyServerPlatformProtocol::IsReadyToAcceptConnections() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939312)

<a id="sym-939325"></a>

## FCookOnTheFlyServerPlatformProtocol::GetAddressList

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 55 · prototype

```
bool FCookOnTheFlyServerPlatformProtocol::GetAddressList(TArray<TSharedPtr<FInternetAddr>> & OutAddresses) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939311)

<a id="sym-939326"></a>

## FCookOnTheFlyServerPlatformProtocol::GetSupportedProtocol

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 56 · prototype

```
FString FCookOnTheFlyServerPlatformProtocol::GetSupportedProtocol() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939310)

<a id="sym-939327"></a>

## FCookOnTheFlyServerPlatformProtocol::NumConnections

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 57 · prototype

```
int32 FCookOnTheFlyServerPlatformProtocol::NumConnections() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939313)

<a id="sym-939328"></a>

## FCookOnTheFlyServerPlatformProtocol::Start

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 58 · prototype

```
bool FCookOnTheFlyServerPlatformProtocol::Start()
```

[Разбор связанной реализации](symbols-0940.md#sym-939305)

<a id="sym-939329"></a>

## FCookOnTheFlyServerPlatformProtocol::UpdateConnections

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 63 · prototype

```
void FCookOnTheFlyServerPlatformProtocol::UpdateConnections()
```

[Разбор связанной реализации](symbols-0940.md#sym-939314)

<a id="sym-939330"></a>

## FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 64 · prototype

```
void FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices()
```

[Разбор связанной реализации](symbols-0940.md#sym-939316)

<a id="sym-939331"></a>

## FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 65 · prototype

```
void FCookOnTheFlyServerPlatformProtocol::AddConnectionsForNewDevices(ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0940.md#sym-939317)

<a id="sym-939332"></a>

## FCookOnTheFlyServerPlatformProtocol::RemoveClosedConnections

Source/Developer/CookOnTheFlyNetServer/Private/PlatformProtocolServer.h, строка 66 · prototype

```
void FCookOnTheFlyServerPlatformProtocol::RemoveClosedConnections()
```

[Разбор связанной реализации](symbols-0940.md#sym-939315)

<a id="sym-939333"></a>

## FCookOnTheFlyClientConnectionTCP::FCookOnTheFlyClientConnectionTCP

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 16 · function

```
FCookOnTheFlyClientConnectionTCP::FCookOnTheFlyClientConnectionTCP(FCookOnTheFlyServerTCP & InOwner,FSocket * InSocket)
```

AST · строки 16–20

```
17 Инициализирует — : FCookOnTheFlyClientConnectionBase(InOwner) , Socket(InSocket)
19 Пустое тело функции.
```

<a id="sym-939334"></a>

## FCookOnTheFlyClientConnectionTCP::~FCookOnTheFlyClientConnectionTCP

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 22 · function

```
FCookOnTheFlyClientConnectionTCP::~FCookOnTheFlyClientConnectionTCP()
```

AST · строки 22–25

```
24 Вызывает ISocketSubsystem::Get()->DestroySocket(Socket)
```

<a id="sym-939335"></a>

## FCookOnTheFlyClientConnectionTCP::ReceivePayload

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 27 · function

```
bool FCookOnTheFlyClientConnectionTCP::ReceivePayload(FArrayReader & Payload)
```

AST · строки 27–30

```
29 Возвращает FNFSMessageHeader::ReceivePayload(Payload, FSimpleAbstractSocket_FSocket(Socket))
```

<a id="sym-939336"></a>

## FCookOnTheFlyClientConnectionTCP::SendPayload

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 32 · function

```
bool FCookOnTheFlyClientConnectionTCP::SendPayload(const TArray<uint8> & Payload)
```

AST · строки 32–35

```
34 Возвращает FNFSMessageHeader::WrapAndSendPayload(Payload, FSimpleAbstractSocket_FSocket(Socket))
```

<a id="sym-939337"></a>

## FCookOnTheFlyClientConnectionTCP::OnExit

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 37 · function

```
void FCookOnTheFlyClientConnectionTCP::OnExit()
```

Передаёт управление Socket->Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Socket->Close()
```

<a id="sym-939338"></a>

## FCookOnTheFlyClientConnectionTCP::GetAddress

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 42 · function

```
void FCookOnTheFlyClientConnectionTCP::GetAddress(FInternetAddr & Addr)
```

Передаёт управление Socket->GetAddress с аргументами Addr. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Socket->GetAddress(Addr)
```

<a id="sym-939339"></a>

## FCookOnTheFlyClientConnectionTCP::GetPeerAddress

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 47 · function

```
void FCookOnTheFlyClientConnectionTCP::GetPeerAddress(FInternetAddr & Addr)
```

Передаёт управление Socket->GetPeerAddress с аргументами Addr. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Socket->GetPeerAddress(Addr)
```

<a id="sym-939340"></a>

## FCookOnTheFlyServerTCP::FCookOnTheFlyServerTCP

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 61 · function

```
FCookOnTheFlyServerTCP::FCookOnTheFlyServerTCP(int32 InPort,const TArray<ITargetPlatform * > & InTargetPlatforms)
```

AST · строки 61–72

```
62 Инициализирует — : FCookOnTheFlyNetworkServerBase(InTargetPlatforms) , Port(InPort)
65 Если (Port < 0)
67   Записывает в Port значение DEFAULT_TCP_FILE_SERVING_PORT
70 Вызывает Running.Set(false)
71 Вызывает StopRequested.Set(false)
```

<a id="sym-939341"></a>

## FCookOnTheFlyServerTCP::~FCookOnTheFlyServerTCP

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 74 · function

```
FCookOnTheFlyServerTCP::~FCookOnTheFlyServerTCP()
```

AST · строки 74–89

```
77 Если (Thread != NULL)
79   Вызывает Thread->Kill(true)
81   Операция — delete Thread
82   Записывает в Thread значение NULL
86 Вызывает Socket->Close()
87 Вызывает ISocketSubsystem::Get()->DestroySocket(Socket)
88 Записывает в Socket значение NULL
```

<a id="sym-939342"></a>

## FCookOnTheFlyServerTCP::Start

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 91 · function

```
bool FCookOnTheFlyServerTCP::Start()
```

AST · строки 91–142

```
94 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get();
96 Если (!SocketSubsystem)
98   Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Error, "Could not get socket subsystem.")
100 Иначе
103   Записывает в ListenAddr значение SocketSubsystem->GetLocalBindAddr(*GLog)
104   Вызывает ListenAddr->SetPort(Port)
107   Записывает в Socket значение SocketSubsystem->CreateSocket(NAME_Stream, TEXT("FCookOnTheFlyServerTCP-listen"), ListenAddr->GetProtocolType())
109   Если (!Socket)
111     Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Error, "Could not create listen socket.")
113   Иначе
115     Вызывает Socket->SetReuseAddr()
116     Вызывает Socket->SetNoDelay()
119     Если (!Socket->Bind(*ListenAddr))
121       Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Warning, "Failed to bind listen socket %ls in FCookOnTheFlyServerTCP", *ListenAddr->ToString(true))
124     Иначе
124       Если (!Socket->Listen(16))
126         Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Warning, "Failed to listen on socket %ls in FCookOnTheFlyServerTCP", *ListenAddr->ToString(true))
128       Иначе
131         Объявляет — int32 port = Socket->GetPortNo();
132         Вызывает check((Port == 0 && port != 0) || port == Port)
133         Вызывает ListenAddr->SetPort(port)
136         Записывает в Thread значение FRunnableThread::Create(this, TEXT("FCookOnTheFlyServerTCP"), 8 * 1024, TPri_AboveNormal)
137         Возвращает true
141 Возвращает false
```

<a id="sym-939343"></a>

## FCookOnTheFlyServerTCP::Run

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 147 · function

```
uint32 FCookOnTheFlyServerTCP::Run()
```

AST · строки 147–217

```
149 Вызывает Running.Set(true)
151 Цикл с условием — while (!StopRequested.GetValue())
153   Объявляет — bool bReadReady = false;
156   Цикл — for (int32 ConnectionIndex = 0; ConnectionIndex < Connections.Num(); ++ConnectionIndex)
158     Объявляет — FCookOnTheFlyClientConnectionTCP* Connection = Connections[ConnectionIndex];
160     Если (!Connection->IsRunning())
162       Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Display, "Client disconnected.")
163       Вызывает Connections.RemoveAtSwap(ConnectionIndex)
164       Операция — delete Connection
169   Если (Socket->WaitForPendingConnection(bReadReady, FTimespan::FromSeconds(0.25f)))
171     Если (bReadReady)
173       Объявляет — FSocket* ClientSocket = Socket->Accept(TEXT("Remote Console Connection"));
175       Если (ClientSocket != NULL)
177         Объявляет — TSharedPtr<FInternetAddr> Addr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
178         Вызывает ClientSocket->GetAddress(*Addr)
179         Объявляет — TSharedPtr<FInternetAddr> PeerAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
180         Вызывает ClientSocket->GetPeerAddress(*PeerAddr)
182         Перебор — for (auto PreviousConnection : Connections)
184           Объявляет — TSharedPtr<FInternetAddr> PreviousAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
184           Операция — ;
185           Вызывает PreviousConnection->GetAddress(*PreviousAddr)
186           Объявляет — TSharedPtr<FInternetAddr> PreviousPeerAddr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
186           Операция — ;
187           Вызывает PreviousConnection->GetPeerAddress(*PreviousPeerAddr)
188           Если ((*Addr == *PreviousAddr) && (*PeerAddr == *PreviousPeerAddr))
192             Вызывает PreviousConnection->Disconnect()
193             Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Warning, "Killing client connection because new client connected from same address.")
197         Объявляет — FCookOnTheFlyClientConnectionTCP* Connection = new FCookOnTheFlyClientConnectionTCP(*this, ClientSocket);
198         Если (Connection->Initialize())
200           Вызывает Connections.Add(Connection)
201           Вызывает UE_LOGF(LogCookOnTheFlyNetworkServer, Display, "Client connected.")
203         Иначе
205           Операция — delete Connection
210   Иначе
212     Вызывает FPlatformProcess::Sleep(0.25f)
216 Возвращает 0
```

<a id="sym-939344"></a>

## FCookOnTheFlyServerTCP::Exit

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 220 · function

```
void FCookOnTheFlyServerTCP::Exit()
```

AST · строки 220–230

```
223 Цикл — for (int32 ConnectionIndex = 0; ConnectionIndex < Connections.Num(); ConnectionIndex++)
226   Операция — delete Connections[ConnectionIndex]
229 Вызывает Connections.Empty()
```

<a id="sym-939345"></a>

## FCookOnTheFlyServerTCP::GetSupportedProtocol

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 236 · function

```
FString FCookOnTheFlyServerTCP::GetSupportedProtocol() const
```

Возвращает результат FString с аргументами "tcp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает FString("tcp")
```

<a id="sym-939346"></a>

## FCookOnTheFlyServerTCP::GetAddressList

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 242 · function

```
bool FCookOnTheFlyServerTCP::GetAddressList(TArray<TSharedPtr<FInternetAddr>> & OutAddresses) const
```

AST · строки 242–265

```
244 Если (ListenAddr.IsValid())
246   Объявляет — FString ListenAddressString = ListenAddr->ToString(true);
248   Если (ListenAddressString.StartsWith(TEXT("0.0.0.0")))
250     Если (ISocketSubsystem::Get()->GetLocalAdapterAddresses(OutAddresses))
252       Цикл — for (int32 AddressIndex = 0; AddressIndex < OutAddresses.Num(); ++AddressIndex)
254         Вызывает OutAddresses[AddressIndex]->SetPort(ListenAddr->GetPort())
258   Иначе
260     Вызывает OutAddresses.Add(ListenAddr)
264 Возвращает (OutAddresses.Num() > 0)
```

<a id="sym-939347"></a>

## FCookOnTheFlyServerTCP::IsReadyToAcceptConnections

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 268 · function

```
bool FCookOnTheFlyServerTCP::IsReadyToAcceptConnections(void) const
```

AST · строки 268–271

```
270 Возвращает (Running.GetValue() != 0)
```

<a id="sym-939348"></a>

## FCookOnTheFlyServerTCP::NumConnections

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.cpp, строка 273 · function

```
int32 FCookOnTheFlyServerTCP::NumConnections(void) const
```

Возвращает результат Connections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает Connections.Num()
```

<a id="sym-939349"></a>

## FCookOnTheFlyServerTCP::FCookOnTheFlyServerTCP

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 27 · prototype

```
FCookOnTheFlyServerTCP::FCookOnTheFlyServerTCP(int32 InPort,const TArray<ITargetPlatform * > & InTargetPlatforms)
```

[Разбор связанной реализации](symbols-0940.md#sym-939340)

Комментарий исходника

```
Creates and initializes a new instance.

@param InFileServerOptions Network file server options
```

<a id="sym-939350"></a>

## FCookOnTheFlyServerTCP::~FCookOnTheFlyServerTCP

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 32 · prototype

```
FCookOnTheFlyServerTCP::~FCookOnTheFlyServerTCP()
```

[Разбор связанной реализации](symbols-0940.md#sym-939341)

Комментарий исходника

```
Destructor.
```

<a id="sym-939351"></a>

## FCookOnTheFlyServerTCP::Init

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 38 · function

```
bool FCookOnTheFlyServerTCP::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-939352"></a>

## FCookOnTheFlyServerTCP::Run

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 43 · prototype

```
uint32 FCookOnTheFlyServerTCP::Run()
```

[Разбор связанной реализации](symbols-0940.md#sym-939343)

<a id="sym-939353"></a>

## FCookOnTheFlyServerTCP::Stop

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 45 · function

```
void FCookOnTheFlyServerTCP::Stop()
```

Передаёт управление StopRequested.Set с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает StopRequested.Set(true)
```

<a id="sym-939354"></a>

## FCookOnTheFlyServerTCP::Exit

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 50 · prototype

```
void FCookOnTheFlyServerTCP::Exit()
```

[Разбор связанной реализации](symbols-0940.md#sym-939344)

<a id="sym-939355"></a>

## FCookOnTheFlyServerTCP::IsReadyToAcceptConnections

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 54 · prototype

```
bool FCookOnTheFlyServerTCP::IsReadyToAcceptConnections(void) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939347)

<a id="sym-939356"></a>

## FCookOnTheFlyServerTCP::GetAddressList

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 55 · prototype

```
bool FCookOnTheFlyServerTCP::GetAddressList(TArray<TSharedPtr<FInternetAddr>> & OutAddresses) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939346)

<a id="sym-939357"></a>

## FCookOnTheFlyServerTCP::GetSupportedProtocol

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 56 · prototype

```
FString FCookOnTheFlyServerTCP::GetSupportedProtocol() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939345)

<a id="sym-939358"></a>

## FCookOnTheFlyServerTCP::NumConnections

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 57 · prototype

```
int32 FCookOnTheFlyServerTCP::NumConnections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-939359"></a>

## FCookOnTheFlyServerTCP::Start

Source/Developer/CookOnTheFlyNetServer/Private/TCPServer.h, строка 58 · prototype

```
bool FCookOnTheFlyServerTCP::Start()
```

[Разбор связанной реализации](symbols-0940.md#sym-939342)

<a id="sym-939360"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 15 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogCookedEditorTargetPlatform,Log,All)
```

Границы Ctags · строки 15–25

```
20 Если (FGameDelegates::Get().GetCookedEditorPackageManagerFactoryDelegate().IsBound())
22   Возвращает FGameDelegates::Get().GetCookedEditorPackageManagerFactoryDelegate().Execute()
24 Возвращает TUniquePtr<ICookedEditorPackageManager>(new FIniCookedEditorPackageManager(bIsCookedCooker))
```

<a id="sym-939361"></a>

## ICookedEditorPackageManager::AddPackagesFromPath

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 29 · function

```
void ICookedEditorPackageManager::AddPackagesFromPath(TArray<FName> & Packages,const TCHAR * Path,EPackageSearchMode SearchMode) const
```

AST · строки 29–52

```
31 Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
32 Объявляет — IAssetRegistry& AssetRegistry = AssetManager.GetAssetRegistry();
34 Объявляет — TArray<FAssetData> AssetDatas;
36 Вызывает AssetRegistry.GetAssetsByPath(Path, AssetDatas, SearchMode == EPackageSearchMode::Recurse, true)
37 Перебор — for (const FAssetData& AssetData : AssetDatas)
39   Если (AssetData.IsUAsset() && AssetManager.VerifyCanCookPackage(nullptr, AssetData.PackageName, false))
41     Если (AllowAssetToBeGathered(AssetData))
43       Вызывает Packages.Add(AssetData.PackageName)
44       Вызывает UE_LOGF(LogCookedEditorTargetPlatform, Verbose, "  Adding asset %ls to be cooked", *AssetData.PackageName.ToString())
47   Иначе
49     Вызывает UE_LOGF(LogCookedEditorTargetPlatform, Verbose, "  skipping asset package %ls", *AssetData.PackageName.ToString())
```

<a id="sym-939362"></a>

## ICookedEditorPackageManager::GatherAllPackagesExceptDisabled

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 54 · function

```
void ICookedEditorPackageManager::GatherAllPackagesExceptDisabled(TArray<FName> & PackageNames,const TArray<FString> & DisabledPlugins) const
```

AST · строки 54–82

```
56 Вызывает GetEnginePackagesToCook(PackageNames)
57 Вызывает GetProjectPackagesToCook(PackageNames)
60 Объявляет — TSet<FString> CookedEditorDisabledPlugins;
61 Вызывает CookedEditorDisabledPlugins.Append(DisabledPlugins)
64 Перебор — for (TSharedRef<IPlugin> Plugin : IPluginManager::Get().GetEnabledPluginsWithContent())
66   Если (!CookedEditorDisabledPlugins.Contains(Plugin->GetName()))
69     Объявляет — bool bShouldCook = (Plugin->GetLoadedFrom() == EPluginLoadedFrom::Engine) ? AllowEnginePluginContentToBeCooked(Plugin) : AllowProjectPluginContentToBeCooked(Plugin);
72     Если (bShouldCook)
74       Вызывает UE_LOGF(LogCookedEditorTargetPlatform, Display, "Adding enabled plugin with content: %ls", *Plugin->GetName())
75       Вызывает AddPackagesFromPath(PackageNames, *Plugin->GetMountedAssetPath(), EPackageSearchMode::Recurse)
81 Вызывает FilterGatheredPackages(PackageNames)
```

<a id="sym-939363"></a>

## ICookedEditorPackageManager::FilterGatheredPackages

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 84 · function

```
void ICookedEditorPackageManager::FilterGatheredPackages(TArray<FName> & PackageNames) const
```

AST · строки 84–87

```
85 Пустое тело функции.
```

<a id="sym-939364"></a>

## FIniCookedEditorPackageManager::FIniCookedEditorPackageManager

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 91 · function

```
FIniCookedEditorPackageManager::FIniCookedEditorPackageManager(bool bInIsCookedCooker)
```

AST · строки 91–98

```
92 Инициализирует — : bIsCookedCooker(bInIsCookedCooker)
94 Записывает в EngineAssetPaths значение GetConfigArray(TEXT("EngineAssetPaths"))
95 Записывает в ProjectAssetPaths значение GetConfigArray(TEXT("ProjectAssetPaths"))
96 Записывает в DisallowedPathsToGather значение GetConfigArray(TEXT("DisallowedPathsToGather"))
97 Записывает в DisabledPlugins значение GetConfigArray(TEXT("DisabledPlugins"))
```

<a id="sym-939365"></a>

## FIniCookedEditorPackageManager::InitializeClasses

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 100 · function

```
void FIniCookedEditorPackageManager::InitializeClasses()
```

AST · строки 100–185

```
102 Если (bClassesInitialized)
104   Завершает вызов без значения
106 Записывает в bClassesInitialized значение true
108 Если (const IConsoleVariable* DisplayModeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("cook.displaymode")))
110   Записывает в CookProgressDisplayMode значение DisplayModeCVar->GetInt()
113 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
115 Вызывает AssetRegistry.SearchAllAssets(true /* bSynchronousSearch */)
117 Объявляет — constexpr TCHAR WildcardCharacter = '*';
119 Объявляет — TArray<FString> DisallowedObjectClassWildcards;
120 Объявляет — TArray<FString> DisallowedObjectClassNamesToLoad = GetConfigArray(TEXT("DisallowedObjectClassesToLoad"));
120 Операция — ;
121 Цикл — for (TArray<FString>::TIterator Iter(DisallowedObjectClassNamesToLoad); Iter; ++Iter)
123   Объявляет — FString& ClassName = *Iter;
124   Объявляет — int32 UnusedIndex;
125   Если (ClassName.FindChar(WildcardCharacter, UnusedIndex))
127     Вызывает DisallowedObjectClassWildcards.Add(MoveTemp(ClassName))
128     Вызывает Iter.RemoveCurrentSwap()
131 Если (!DisallowedObjectClassWildcards.IsEmpty())
134   Объявляет — TArray<FTopLevelAssetPath> ClassNamesUObject;
135   Вызывает ClassNamesUObject.Add(FTopLevelAssetPath(UObject::StaticClass()))
136   Объявляет — TSet<FTopLevelAssetPath> AllClasses;
137   Вызывает AssetRegistry.GetDerivedClassNames(ClassNamesUObject, TSet<FTopLevelAssetPath>(), AllClasses)
140   Объявляет — TSet<FString> MatchingClassPaths;
141   Объявляет — FString ClassPathStr;
142   Перебор — for (FTopLevelAssetPath& ClassPath : AllClasses)
144     Вызывает ClassPath.ToString(ClassPathStr)
145     Объявляет — bool bMatches = false;
146     Перебор — for (const FString& Wildcard : DisallowedObjectClassWildcards)
148       Если (ClassPathStr.MatchesWildcard(Wildcard, ESearchCase::IgnoreCase))
150         Записывает в bMatches значение true
151         Выходит из ближайшего цикла или switch — break;
154     Если (bMatches)
156       Вызывает DisallowedObjectClassNamesToLoad.Add(ClassPathStr)
160 Вызывает Algo::Sort(DisallowedObjectClassNamesToLoad)
161 Вызывает DisallowedObjectClassNamesToLoad.SetNum(Algo::Unique(DisallowedObjectClassNamesToLoad))
162 Объявляет — TArray<FTopLevelAssetPath> DisallowedObjectBaseClassPaths;
163 Вызывает DisallowedObjectBaseClassPaths.Reserve(DisallowedObjectClassNamesToLoad.Num())
164 Перебор — for (const FString& ClassName : DisallowedObjectClassNamesToLoad)
166   Вызывает check(FPackageName::IsValidObjectPath(ClassName))
167   Объявляет — FTopLevelAssetPath ClassPath(ClassName);
168   Вызывает check(ClassPath.IsValid())
169   Вызывает DisallowedObjectBaseClassPaths.Add(ClassPath)
172 Вызывает DisallowedObjectClassesToLoad.Reset()
173 Вызывает AssetRegistry.GetDerivedClassNames(DisallowedObjectBaseClassPaths, TSet<FTopLevelAssetPath>(), DisallowedObjectClassesToLoad)
176 Объявляет — TArray<FString> DisallowedAssetClassNamesToGather = GetConfigArray(TEXT("DisallowedAssetClassesToGather"));
176 Операция — ;
177 Перебор — for (const FString& ClassName : DisallowedAssetClassNamesToGather)
179   Вызывает check(FPackageName::IsValidObjectPath(ClassName))
180   Объявляет — UClass* Class = FindObject<UClass>(nullptr, *ClassName);
181   Вызывает check(Class)
183   Вызывает DisallowedAssetClassesToGather.Add(Class)
```

<a id="sym-939366"></a>

## FIniCookedEditorPackageManager::GetConfigArray

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 187 · function

```
TArray<FString> FIniCookedEditorPackageManager::GetConfigArray(const TCHAR * Key) const
```

Возвращает результат GetConfigArray с аргументами Key, bIsCookedCooker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает GetConfigArray(Key, bIsCookedCooker)
```

<a id="sym-939367"></a>

## FIniCookedEditorPackageManager::GetConfigArray

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 192 · function

```
TArray<FString> FIniCookedEditorPackageManager::GetConfigArray(const TCHAR * Key,bool bIsCookedCooker)
```

AST · строки 192–205

```
194 Объявляет — const TCHAR* SharedIniSection = TEXT("CookedEditorSettings");
195 Объявляет — const TCHAR* SpecificiIniSection = bIsCookedCooker ? TEXT("CookedEditorSettings_CookedCooker") : TEXT("CookedEditorSettings_CookedEditor");
197 Объявляет — TArray<FString> TempArray;
198 Объявляет — TArray<FString> ResultArray;
200 Вызывает GConfig->GetArray(SpecificiIniSection, Key, ResultArray, GGameIni)
201 Вызывает GConfig->GetArray(SharedIniSection, Key, TempArray, GGameIni)
202 Вызывает ResultArray.Append(TempArray)
204 Возвращает ResultArray
```

<a id="sym-939368"></a>

## FIniCookedEditorPackageManager::GatherAllPackages

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 207 · function

```
void FIniCookedEditorPackageManager::GatherAllPackages(TArray<FName> & PackageNames) const
```

AST · строки 207–211

```
209 Вызывает check(bClassesInitialized)
210 Вызывает GatherAllPackagesExceptDisabled(PackageNames, DisabledPlugins)
```

<a id="sym-939369"></a>

## FIniCookedEditorPackageManager::FilterGatheredPackages

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 213 · function

```
void FIniCookedEditorPackageManager::FilterGatheredPackages(TArray<FName> & PackageNames) const
```

AST · строки 213–230

```
216 Вызывает PackageNames.RemoveAll([this](FName& AssetPath) { FNameBuilder AssetPathBuilder(AssetPath); const FStringView AssetPathView(AssetPathBuilder); for (const FString& Path : DisallowedPathsToGather) { if (AssetPathView.StartsWith(Path)) { return true; } } return false; })
229 Вызывает PackageNames.Remove(NAME_None)
```

<a id="sym-939370"></a>

## FIniCookedEditorPackageManager::FilterGatheredPackages::__anonac107d830102

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 217 · function

```
FIniCookedEditorPackageManager::FilterGatheredPackages::__anonac107d830102(FName& AssetPath)
```

Лямбда AST · строки 217–228

```
216 Захват лямбды — [this]
218 Объявляет — FNameBuilder AssetPathBuilder(AssetPath);
219 Объявляет — const FStringView AssetPathView(AssetPathBuilder);
220 Перебор — for (const FString& Path : DisallowedPathsToGather)
222   Если (AssetPathView.StartsWith(Path))
224     Возвращает true
227 Возвращает false
```

<a id="sym-939371"></a>

## FIniCookedEditorPackageManager::InitializeForCook

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 232 · function

```
void FIniCookedEditorPackageManager::InitializeForCook()
```

Передаёт управление InitializeClasses без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает InitializeClasses()
```

<a id="sym-939372"></a>

## FIniCookedEditorPackageManager::GetEnginePackagesToCook

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 237 · function

```
void FIniCookedEditorPackageManager::GetEnginePackagesToCook(TArray<FName> & PackagesToCook) const
```

AST · строки 237–246

```
239 Перебор — for (const FString& Path : EngineAssetPaths)
241   Вызывает AddPackagesFromPath(PackagesToCook, *Path, EPackageSearchMode::Recurse)
245 Вызывает PackagesToCook.Append(GetConfigArray(TEXT("EngineSpecificAssetsToCook")))
```

<a id="sym-939373"></a>

## FIniCookedEditorPackageManager::GetProjectPackagesToCook

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 248 · function

```
void FIniCookedEditorPackageManager::GetProjectPackagesToCook(TArray<FName> & PackagesToCook) const
```

AST · строки 248–264

```
250 Перебор — for (const FString& Path : ProjectAssetPaths)
252   Вызывает AddPackagesFromPath(PackagesToCook, *Path, EPackageSearchMode::Recurse)
256 Объявляет — FString EditorStartupMap;
257 Если (GConfig->GetString(TEXT("/Script/EngineSettings.GameMapsSettings"), TEXT("EditorStartupMap"), EditorStartupMap, GEngineIni))
259   Вызывает PackagesToCook.Add(*EditorStartupMap)
263 Вызывает PackagesToCook.Append(GetConfigArray(TEXT("ProjectSpecificAssetsToCook")))
```

<a id="sym-939374"></a>

## FIniCookedEditorPackageManager::AllowObjectToBeCooked

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 266 · function

```
bool FIniCookedEditorPackageManager::AllowObjectToBeCooked(const class UObject * Obj) const
```

AST · строки 266–287

```
268 Вызывает check(bClassesInitialized)
269 Объявляет — const UClass* ObjAsClass = Cast<UClass>(Obj);
274 Если (!ObjAsClass || !ObjAsClass->IsNative())
276   Объявляет — const UClass* ClassToCheck = ObjAsClass ? ObjAsClass : Obj->GetClass();
277   Если (DisallowedObjectClassesToLoad.Contains(ClassToCheck->GetClassPathName()))
279     Если (CookProgressDisplayMode != (int32)ECookProgressDisplayMode::Nothing)
281       Вызывает UE_LOGF(LogCookedEditorTargetPlatform, Log, "Object: %ls will not cook due to disallowed class: %ls", *Obj->GetFName().ToString(), *ClassToCheck->GetClassPathName().ToString())
283     Возвращает false
286 Возвращает true
```

<a id="sym-939375"></a>

## FIniCookedEditorPackageManager::AllowAssetToBeGathered

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 289 · function

```
bool FIniCookedEditorPackageManager::AllowAssetToBeGathered(const struct FAssetData & AssetData) const
```

AST · строки 289–305

```
291 Вызывает check(bClassesInitialized)
292 Перебор — for (UClass* Class : DisallowedAssetClassesToGather)
294   Если (AssetData.IsInstanceOf(Class))
296     Если (CookProgressDisplayMode != (int32)ECookProgressDisplayMode::Nothing)
298       Вызывает UE_LOGF(LogCookedEditorTargetPlatform, Log, "Asset: %ls will not be gathered due to disallowed class: %ls", *AssetData.PackageName.ToString(), *Class->GetClassPathName().ToString())
300     Возвращает false
304 Возвращает true
```

<a id="sym-939376"></a>

## FIniCookedEditorPackageManager::AllowEnginePluginContentToBeCooked

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 307 · function

```
bool FIniCookedEditorPackageManager::AllowEnginePluginContentToBeCooked(const TSharedRef<IPlugin>) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 307–310

```
309 Возвращает true
```

<a id="sym-939377"></a>

## FIniCookedEditorPackageManager::AllowProjectPluginContentToBeCooked

Source/Developer/CookedEditor/Private/CookedEditorPackageManager.cpp, строка 312 · function

```
bool FIniCookedEditorPackageManager::AllowProjectPluginContentToBeCooked(const TSharedRef<IPlugin>) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 312–315

```
314 Возвращает true
```

<a id="sym-939378"></a>

## ICookedEditorPackageManager::FactoryForTargetPlatform

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 81 · prototype

```
TUniquePtr<ICookedEditorPackageManager> ICookedEditorPackageManager::FactoryForTargetPlatform(bool bIsCookedCooker)
```

Комментарий исходника

```
Construct a package manager for the given TP
```

<a id="sym-939379"></a>

## ICookedEditorPackageManager::~ICookedEditorPackageManager

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 83 · prototype

```
ICookedEditorPackageManager::~ICookedEditorPackageManager()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939380"></a>

## ICookedEditorPackageManager::InitializeForCook

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 89 · prototype

```
void ICookedEditorPackageManager::InitializeForCook()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939381"></a>

## ICookedEditorPackageManager::GetEnginePackagesToCook

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 94 · prototype

```
void ICookedEditorPackageManager::GetEnginePackagesToCook(TArray<FName> & PackagesToCook) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939382"></a>

## ICookedEditorPackageManager::GetProjectPackagesToCook

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 99 · prototype

```
void ICookedEditorPackageManager::GetProjectPackagesToCook(TArray<FName> & PackagesToCook) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939383"></a>

## ICookedEditorPackageManager::AllowObjectToBeCooked

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 105 · prototype

```
bool ICookedEditorPackageManager::AllowObjectToBeCooked(const class UObject * Obj) const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939384"></a>

## ICookedEditorPackageManager::AllowAssetToBeGathered

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 112 · prototype

```
bool ICookedEditorPackageManager::AllowAssetToBeGathered(const struct FAssetData & AssetData) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939385"></a>

## ICookedEditorPackageManager::AllowEnginePluginContentToBeCooked

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 117 · prototype

```
bool ICookedEditorPackageManager::AllowEnginePluginContentToBeCooked(const TSharedRef<IPlugin>) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939386"></a>

## ICookedEditorPackageManager::AllowProjectPluginContentToBeCooked

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 122 · prototype

```
bool ICookedEditorPackageManager::AllowProjectPluginContentToBeCooked(const TSharedRef<IPlugin>) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939387"></a>

## ICookedEditorPackageManager::GatherAllPackages

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 127 · prototype

```
void ICookedEditorPackageManager::GatherAllPackages(TArray<FName> & PackageNames) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939388"></a>

## ICookedEditorPackageManager::AddPackagesFromPath

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 143 · prototype

```
void ICookedEditorPackageManager::AddPackagesFromPath(TArray<FName> & Packages,const TCHAR * Path,EPackageSearchMode SearchMode) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939361)

Комментарий исходника

```
Use the asset registry to find packages to be cooked
@param Packages output array of paths
@param Path rooted path to look in ("/Engine", etc)
@param SeachMode Recurse or TopDirectoryOnly
```

<a id="sym-939389"></a>

## ICookedEditorPackageManager::FilterGatheredPackages

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 148 · prototype

```
void ICookedEditorPackageManager::FilterGatheredPackages(TArray<FName> & PackageNames) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939363)

Комментарий исходника

```
Allow a subclass to remove packages found in GatherAllPackages
```

<a id="sym-939390"></a>

## ICookedEditorPackageManager::GatherAllPackagesExceptDisabled

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 155 · prototype

```
void ICookedEditorPackageManager::GatherAllPackagesExceptDisabled(TArray<FName> & PackageNames,const TArray<FString> & DisabledPlugins) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939362)

Комментарий исходника

```
Meat of this class, this calls other functions that generally will be overridden - subclass needs to pass in disabled plugins
```

<a id="sym-939391"></a>

## FIniCookedEditorPackageManager::GetConfigArray

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 183 · prototype

```
TArray<FString> FIniCookedEditorPackageManager::GetConfigArray(const TCHAR * Key) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939366)

Комментарий исходника

```
gets an array from two sections, depending on bIsCookedCooker setting
```

<a id="sym-939392"></a>

## FIniCookedEditorPackageManager::InitializeClasses

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 186 · prototype

```
void FIniCookedEditorPackageManager::InitializeClasses()
```

[Разбор связанной реализации](symbols-0940.md#sym-939365)

Комментарий исходника

```
Load the classes specified from config settings that we need to reference
```

<a id="sym-939393"></a>

## FIniCookedEditorPackageManager::FIniCookedEditorPackageManager

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 189 · prototype

```
FIniCookedEditorPackageManager::FIniCookedEditorPackageManager(bool bIsCookedCooker)
```

[Разбор связанной реализации](symbols-0940.md#sym-939364)

<a id="sym-939394"></a>

## FIniCookedEditorPackageManager::GetConfigArray

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 192 · prototype

```
TArray<FString> FIniCookedEditorPackageManager::GetConfigArray(const TCHAR * Key,bool bIsCookedCooker)
```

[Разбор связанной реализации](symbols-0940.md#sym-939367)

Комментарий исходника

```
gets an array from two sections, depending on bIsCookedCooker setting
```

<a id="sym-939395"></a>

## FIniCookedEditorPackageManager::FilterGatheredPackages

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 194 · prototype

```
void FIniCookedEditorPackageManager::FilterGatheredPackages(TArray<FName> & PackageNames) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939369)

<a id="sym-939396"></a>

## FIniCookedEditorPackageManager::InitializeForCook

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 195 · prototype

```
void FIniCookedEditorPackageManager::InitializeForCook()
```

[Разбор связанной реализации](symbols-0940.md#sym-939371)

<a id="sym-939397"></a>

## FIniCookedEditorPackageManager::GetEnginePackagesToCook

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 196 · prototype

```
void FIniCookedEditorPackageManager::GetEnginePackagesToCook(TArray<FName> & PackagesToCook) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939372)

<a id="sym-939398"></a>

## FIniCookedEditorPackageManager::GetProjectPackagesToCook

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 197 · prototype

```
void FIniCookedEditorPackageManager::GetProjectPackagesToCook(TArray<FName> & PackagesToCook) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939373)

<a id="sym-939399"></a>

## FIniCookedEditorPackageManager::AllowObjectToBeCooked

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 198 · prototype

```
bool FIniCookedEditorPackageManager::AllowObjectToBeCooked(const class UObject * Obj) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939374)

<a id="sym-939400"></a>

## FIniCookedEditorPackageManager::AllowAssetToBeGathered

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 199 · prototype

```
bool FIniCookedEditorPackageManager::AllowAssetToBeGathered(const struct FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939375)

<a id="sym-939401"></a>

## FIniCookedEditorPackageManager::AllowEnginePluginContentToBeCooked

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 200 · prototype

```
bool FIniCookedEditorPackageManager::AllowEnginePluginContentToBeCooked(const TSharedRef<IPlugin>) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939376)

<a id="sym-939402"></a>

## FIniCookedEditorPackageManager::AllowProjectPluginContentToBeCooked

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 201 · prototype

```
bool FIniCookedEditorPackageManager::AllowProjectPluginContentToBeCooked(const TSharedRef<IPlugin>) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939377)

<a id="sym-939403"></a>

## FIniCookedEditorPackageManager::GatherAllPackages

Source/Developer/CookedEditor/Public/CookedEditorPackageManager.h, строка 203 · prototype

```
void FIniCookedEditorPackageManager::GatherAllPackages(TArray<FName> & PackageNames) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939368)

<a id="sym-939404"></a>

## TCookedEditorTargetPlatformControls::TCookedEditorTargetPlatformControls

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 22 · function

```
TCookedEditorTargetPlatformControls::TCookedEditorTargetPlatformControls(ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 22–26

```
23 Инициализирует — :Base(TargetPlatformSettings)
25 Записывает в PackageManager значение ICookedEditorPackageManager::FactoryForTargetPlatform(false)
```

<a id="sym-939405"></a>

## TCookedEditorTargetPlatformControls::TCookedEditorTargetPlatformControls

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 30 · function

```
TCookedEditorTargetPlatformControls::TCookedEditorTargetPlatformControls(TUniquePtr<ICookedEditorPackageManager> && ExistingManager,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 30–34

```
31 Инициализирует — :Base(TargetPlatformSettings)
33 Записывает в PackageManager значение MoveTemp(ExistingManager)
```

<a id="sym-939406"></a>

## TCookedEditorTargetPlatformControls::~TCookedEditorTargetPlatformControls

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 36 · prototype

```
TCookedEditorTargetPlatformControls::~TCookedEditorTargetPlatformControls()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939407"></a>

## TCookedEditorTargetPlatformControls::PlatformName

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 38 · function

```
FString TCookedEditorTargetPlatformControls::PlatformName() const
```

AST · строки 38–42

```
40 Объявляет — static FString CachedPlatformName = this->GetTargetPlatformSettings()->IniPlatformName() + TEXT("CookedEditor");
41 Возвращает CachedPlatformName
```

<a id="sym-939408"></a>

## TCookedEditorTargetPlatformControls::CookingDeviceProfileName

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 44 · function

```
FString TCookedEditorTargetPlatformControls::CookingDeviceProfileName() const
```

Возвращает результат Base::PlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Base::PlatformName()
```

<a id="sym-939409"></a>

## TCookedEditorTargetPlatformControls::AllowsEditorObjects

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 52 · function

```
bool TCookedEditorTargetPlatformControls::AllowsEditorObjects() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-939410"></a>

## TCookedEditorTargetPlatformControls::AllowObject

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 57 · function

```
bool TCookedEditorTargetPlatformControls::AllowObject(const class UObject * Obj) const
```

AST · строки 57–66

```
60 Если (!AllowsEditorObjects())
62   Возвращает true
65 Возвращает PackageManager->AllowObjectToBeCooked(Obj)
```

<a id="sym-939411"></a>

## TCookedEditorTargetPlatformControls::InitializeForCook

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 68 · function

```
void TCookedEditorTargetPlatformControls::InitializeForCook()
```

Передаёт управление PackageManager->InitializeForCook без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает PackageManager->InitializeForCook()
```

<a id="sym-939412"></a>

## TCookedEditorTargetPlatformControls::GetExtraPackagesToCook

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 73 · function

```
void TCookedEditorTargetPlatformControls::GetExtraPackagesToCook(TArray<FName> & PackageNames) const
```

AST · строки 73–79

```
75 Если (AllowsEditorObjects())
77   Вызывает PackageManager->GatherAllPackages(PackageNames)
```

<a id="sym-939413"></a>

## TCookedEditorTargetPlatformControls::GetVariantPriority

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 81 · function

```
float TCookedEditorTargetPlatformControls::GetVariantPriority() const
```

AST · строки 81–86

```
85 Возвращает -1.0f
```

<a id="sym-939414"></a>

## TCookedEditorTargetPlatformControls::GetAllDevices

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 88 · function

```
void TCookedEditorTargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-939415"></a>

## TCookedEditorTargetPlatformControls::GetDefaultDevice

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 92 · function

```
ITargetDevicePtr TCookedEditorTargetPlatformControls::GetDefaultDevice() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 92–95

```
94 Возвращает nullptr
```

<a id="sym-939416"></a>

## TCookedCookerTargetPlatformControls::TCookedCookerTargetPlatformControls

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 110 · function

```
TCookedCookerTargetPlatformControls::TCookedCookerTargetPlatformControls(ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 110–114

```
111 Инициализирует — : Base(TargetPlatformSettings)
113 Записывает в PackageManager значение ICookedEditorPackageManager::FactoryForTargetPlatform(true)
```

<a id="sym-939417"></a>

## TCookedCookerTargetPlatformControls::TCookedCookerTargetPlatformControls

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 116 · function

```
TCookedCookerTargetPlatformControls::TCookedCookerTargetPlatformControls(TUniquePtr<ICookedEditorPackageManager> && ExistingManager,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 116–120

```
117 Инициализирует — : Base(TargetPlatformSettings)
119 Записывает в PackageManager значение MoveTemp(ExistingManager)
```

<a id="sym-939418"></a>

## TCookedCookerTargetPlatformControls::~TCookedCookerTargetPlatformControls

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 122 · prototype

```
TCookedCookerTargetPlatformControls::~TCookedCookerTargetPlatformControls()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939419"></a>

## TCookedCookerTargetPlatformControls::PlatformName

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 125 · function

```
FString TCookedCookerTargetPlatformControls::PlatformName() const
```

AST · строки 125–129

```
127 Объявляет — static FString CachedPlatformName = this->GetTargetPlatformSettings()->IniPlatformName() + TEXT("CookedCooker");
128 Возвращает CachedPlatformName
```

<a id="sym-939420"></a>

## TCookedCookerTargetPlatformControls::CookingDeviceProfileName

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 131 · function

```
FString TCookedCookerTargetPlatformControls::CookingDeviceProfileName() const
```

Возвращает результат Base::PlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Base::PlatformName()
```

<a id="sym-939421"></a>

## TCookedCookerTargetPlatformControls::AllowsEditorObjects

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 136 · function

```
bool TCookedCookerTargetPlatformControls::AllowsEditorObjects() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–139

```
138 Возвращает true
```

<a id="sym-939422"></a>

## TCookedCookerTargetPlatformControls::AllowsDevelopmentObjects

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 141 · function

```
bool TCookedCookerTargetPlatformControls::AllowsDevelopmentObjects() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–144

```
143 Возвращает false
```

<a id="sym-939423"></a>

## TCookedCookerTargetPlatformControls::AllowObject

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 146 · function

```
bool TCookedCookerTargetPlatformControls::AllowObject(const UObject * Obj) const
```

AST · строки 146–155

```
149 Если (!AllowsEditorObjects())
151   Возвращает true
154 Возвращает PackageManager->AllowObjectToBeCooked(Obj)
```

<a id="sym-939424"></a>

## TCookedCookerTargetPlatformControls::InitializeForCook

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 157 · function

```
void TCookedCookerTargetPlatformControls::InitializeForCook()
```

Передаёт управление PackageManager->InitializeForCook без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает PackageManager->InitializeForCook()
```

<a id="sym-939425"></a>

## TCookedCookerTargetPlatformControls::GetExtraPackagesToCook

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 162 · function

```
void TCookedCookerTargetPlatformControls::GetExtraPackagesToCook(TArray<FName> & PackageNames) const
```

AST · строки 162–168

```
164 Если (AllowsEditorObjects())
166   Вызывает PackageManager->GatherAllPackages(PackageNames)
```

<a id="sym-939426"></a>

## TCookedCookerTargetPlatformControls::GetTextureFormats

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 176 · function

```
void TCookedCookerTargetPlatformControls::GetTextureFormats(const class UTexture * InTexture,TArray<TArray<FName>> & OutFormats) const
```

AST · строки 176–179

```
177 Пустое тело функции.
```

<a id="sym-939427"></a>

## TCookedCookerTargetPlatformControls::SupportsVariants

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 181 · function

```
bool TCookedCookerTargetPlatformControls::SupportsVariants() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 181–184

```
183 Возвращает false
```

<a id="sym-939428"></a>

## TCookedCookerTargetPlatformControls::AllowAudioVisualData

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 186 · function

```
bool TCookedCookerTargetPlatformControls::AllowAudioVisualData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–189

```
188 Возвращает false
```

<a id="sym-939429"></a>

## TCookedCookerTargetPlatformControls::GetVariantPriority

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 191 · function

```
float TCookedCookerTargetPlatformControls::GetVariantPriority() const
```

AST · строки 191–196

```
195 Возвращает -1.0f
```

<a id="sym-939430"></a>

## TCookedCookerTargetPlatformControls::GetAllDevices

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 198 · function

```
void TCookedCookerTargetPlatformControls::GetAllDevices(TArray<ITargetDevicePtr> & OutDevices) const
```

AST · строки 198–200

```
199 Пустое тело функции.
```

<a id="sym-939431"></a>

## TCookedCookerTargetPlatformControls::GetDefaultDevice

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformControls.h, строка 202 · function

```
ITargetDevicePtr TCookedCookerTargetPlatformControls::GetDefaultDevice() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 202–205

```
204 Возвращает nullptr
```

<a id="sym-939432"></a>

## TCookedEditorTargetPlatformSettings::TCookedEditorTargetPlatformSettings

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 22 · function

```
TCookedEditorTargetPlatformSettings::TCookedEditorTargetPlatformSettings()
```

AST · строки 22–25

```
24 Записывает в PackageManager значение ICookedEditorPackageManager::FactoryForTargetPlatform(false)
```

<a id="sym-939433"></a>

## TCookedEditorTargetPlatformSettings::TCookedEditorTargetPlatformSettings

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 29 · function

```
TCookedEditorTargetPlatformSettings::TCookedEditorTargetPlatformSettings(TUniquePtr<ICookedEditorPackageManager> && ExistingManager)
```

AST · строки 29–32

```
31 Записывает в PackageManager значение MoveTemp(ExistingManager)
```

<a id="sym-939434"></a>

## TCookedEditorTargetPlatformSettings::~TCookedEditorTargetPlatformSettings

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 34 · prototype

```
TCookedEditorTargetPlatformSettings::~TCookedEditorTargetPlatformSettings()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939435"></a>

## TCookedEditorTargetPlatformSettings::GetReflectionCaptureFormats

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 36 · function

```
void TCookedEditorTargetPlatformSettings::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

AST · строки 36–43

```
38 Вызывает Base::GetReflectionCaptureFormats(OutFormats)
42 Вызывает OutFormats.AddUnique(TEXT("EncodedHDR"))
```

<a id="sym-939436"></a>

## TCookedCookerTargetPlatformSettings::TCookedCookerTargetPlatformSettings

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 59 · function

```
TCookedCookerTargetPlatformSettings::TCookedCookerTargetPlatformSettings()
```

AST · строки 59–62

```
61 Записывает в PackageManager значение ICookedEditorPackageManager::FactoryForTargetPlatform(true)
```

<a id="sym-939437"></a>

## TCookedCookerTargetPlatformSettings::TCookedCookerTargetPlatformSettings

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 64 · function

```
TCookedCookerTargetPlatformSettings::TCookedCookerTargetPlatformSettings(TUniquePtr<ICookedEditorPackageManager> && ExistingManager)
```

AST · строки 64–67

```
66 Записывает в PackageManager значение MoveTemp(ExistingManager)
```

<a id="sym-939438"></a>

## TCookedCookerTargetPlatformSettings::~TCookedCookerTargetPlatformSettings

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 69 · prototype

```
TCookedCookerTargetPlatformSettings::~TCookedCookerTargetPlatformSettings()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939439"></a>

## TCookedCookerTargetPlatformSettings::GetAllPossibleShaderFormats

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 75 · function

```
void TCookedCookerTargetPlatformSettings::GetAllPossibleShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 75–78

```
76 Пустое тело функции.
```

<a id="sym-939440"></a>

## TCookedCookerTargetPlatformSettings::GetAllTargetedShaderFormats

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 80 · function

```
void TCookedCookerTargetPlatformSettings::GetAllTargetedShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 80–83

```
81 Пустое тело функции.
```

<a id="sym-939441"></a>

## TCookedCookerTargetPlatformSettings::SupportsFeature

Source/Developer/CookedEditor/Public/CookedEditorTargetPlatformSettings.h, строка 85 · function

```
bool TCookedCookerTargetPlatformSettings::SupportsFeature(ETargetPlatformFeatures Feature) const
```

AST · строки 85–100

```
87 Выбор ветви — switch (Feature)
89   Ветка ETargetPlatformFeatures::AudioStreaming
90   Ветка ETargetPlatformFeatures::MemoryMappedAudio
91     Возвращает false
93   Ветка ETargetPlatformFeatures::CanCookPackages
94   Ветка ETargetPlatformFeatures::Packaging
95     Возвращает true
97   Ветка default
98     Возвращает Base::SupportsFeature(Feature)
```

<a id="sym-939442"></a>

## FCrashDebugHelperAndroid::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/Android/CrashDebugHelperAndroid.cpp, строка 5 · function

```
bool FCrashDebugHelperAndroid::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5–8

```
7 Возвращает true
```

<a id="sym-939443"></a>

## FCrashDebugHelperAndroid::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/Android/CrashDebugHelperAndroid.h, строка 20 · prototype

```
bool FCrashDebugHelperAndroid::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939442)

Комментарий исходника

```
Parse the given crash dump, and generate a report. 

@param	InCrashDumpName		The crash dump file to process

@return	bool				true if successful, false if not
```

<a id="sym-939444"></a>

## ICrashDebugHelper::Init

Source/Developer/CrashDebugHelper/Private/CrashDebugHelper.cpp, строка 19 · function

```
bool ICrashDebugHelper::Init()
```

AST · строки 19–88

```
21 Записывает в bInitialized значение true
24 Объявляет — FString CmdEngineVersion;
25 Объявляет — const bool bHasEngineVersion = FParse::Value( FCommandLine::Get(), TEXT( "EngineVersion=" ), CmdEngineVersion );
26 Если ( bHasEngineVersion )
28   Объявляет — FEngineVersion EngineVersion;
29   Вызывает FEngineVersion::Parse( CmdEngineVersion, EngineVersion )
32   Записывает в CrashInfo.DepotName значение EngineVersion.GetBranch()
33   Записывает в CrashInfo.BuiltFromCL значение (int32)EngineVersion.GetChangelist()
35   Записывает в CrashInfo.EngineVersion значение CmdEngineVersion
37 Иначе
40   Объявляет — const FEngineVersion& EngineVersion = FEngineVersion::Current();
41   Записывает в CrashInfo.DepotName значение EngineVersion.GetBranch()
42   Записывает в CrashInfo.BuiltFromCL значение (int32)EngineVersion.GetChangelist()
43   Записывает в CrashInfo.EngineVersion значение EngineVersion.ToString()
47 Объявляет — FString CmdBuildVersion;
48 Объявляет — const bool bHasBuildVersion = FParse::Value(FCommandLine::Get(), TEXT("BuildVersion="), CmdBuildVersion);
49 Если (bHasBuildVersion)
51   Записывает в CrashInfo.BuildVersion значение CmdBuildVersion
53 Иначе
55   Записывает в CrashInfo.BuildVersion значение FApp::GetBuildVersion()
58 Объявляет — FString PlatformName;
59 Объявляет — const bool bHasPlatformName = FParse::Value(FCommandLine::Get(), TEXT("PlatformName="), PlatformName);
60 Если (bHasPlatformName)
62   Записывает в CrashInfo.PlatformName значение PlatformName
64 Иначе
67   Записывает в CrashInfo.PlatformName значение FPlatformProperties::PlatformName()
70 Объявляет — FString PlatformVariantName;
71 Объявляет — const bool bHasPlatformVariantName = FParse::Value(FCommandLine::Get(), TEXT("PlatformVariantName="), PlatformVariantName);
72 Если (bHasPlatformVariantName)
74   Записывает в CrashInfo.PlatformVariantName значение PlatformVariantName
76 Иначе
79   Записывает в CrashInfo.PlatformVariantName значение CrashInfo.PlatformName
82 Вызывает UE_LOGF( LogCrashDebugHelper, Log, "DepotName: %ls", *CrashInfo.DepotName )
83 Вызывает UE_LOGF( LogCrashDebugHelper, Log, "BuiltFromCL: %i", CrashInfo.BuiltFromCL )
84 Вызывает UE_LOGF( LogCrashDebugHelper, Log, "EngineVersion: %ls", *CrashInfo.EngineVersion )
85 Вызывает UE_LOGF( LogCrashDebugHelper, Log, "BuildVersion: %ls", *CrashInfo.BuildVersion )
87 Возвращает bInitialized
```

<a id="sym-939445"></a>

## ICrashDebugHelper::ReadSourceFile

Source/Developer/CrashDebugHelper/Private/CrashDebugHelper.cpp, строка 90 · function

```
bool ICrashDebugHelper::ReadSourceFile(TArray<FString> & OutStrings)
```

AST · строки 90–107

```
92 Объявляет — const FString FilePath = FPaths::RootDir() / CrashInfo.SourceFile;
94 Объявляет — FString Line;
95 Если (FFileHelper::LoadFileToString( Line, *FilePath ))
97   Записывает в Line значение Line.Replace( TEXT( "\r" ), TEXT( "" ) )
98   Вызывает Line.ParseIntoArray( OutStrings, TEXT( "\n" ), false )
99   Вызывает UE_LOGF( LogCrashDebugHelper, Log, "Reading a single source file: %ls", *FilePath )
100   Возвращает true
102 Иначе
104   Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "Failed to open source file: %ls", *FilePath )
105   Возвращает false
```

<a id="sym-939446"></a>

## ICrashDebugHelper::AddSourceToReport

Source/Developer/CrashDebugHelper/Private/CrashDebugHelper.cpp, строка 109 · function

```
void ICrashDebugHelper::AddSourceToReport()
```

AST · строки 109–131

```
111 Если ( CrashInfo.SourceFile.Len() > 0 && CrashInfo.SourceLineNumber != 0 )
113   Объявляет — TArray<FString> Lines;
114   Вызывает ReadSourceFile( Lines )
116   Объявляет — const uint32 MinLine = FMath::Clamp( CrashInfo.SourceLineNumber - 15, (uint32)1, (uint32)Lines.Num() );
117   Объявляет — const uint32 MaxLine = FMath::Clamp( CrashInfo.SourceLineNumber + 15, (uint32)1, (uint32)Lines.Num() );
119   Цикл — for( uint32 Line = MinLine; Line < MaxLine; Line++ )
121     Если ( Line == CrashInfo.SourceLineNumber - 1 )
123       Вызывает CrashInfo.SourceContext.Add( FString::Printf( TEXT( "%5u ***** %s" ), Line, *Lines[Line] ) )
125     Иначе
127       Вызывает CrashInfo.SourceContext.Add( FString::Printf( TEXT( "%5u       %s" ), Line, *Lines[Line] ) )
```

<a id="sym-939447"></a>

## FCrashInfo::Log

Source/Developer/CrashDebugHelper/Private/CrashDebugHelper.cpp, строка 133 · function

```
void FCrashInfo::Log(FString Line)
```

AST · строки 133–137

```
135 Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "%ls", *Line )
136 Обновляет Report операцией += с Line + LINE_TERMINATOR
```

<a id="sym-939448"></a>

## FCrashInfo::GetProcessorArchitecture

Source/Developer/CrashDebugHelper/Private/CrashDebugHelper.cpp, строка 139 · function

```
const TCHAR * FCrashInfo::GetProcessorArchitecture(EProcessorArchitecture PA)
```

AST · строки 139–152

```
141 Выбор ветви — switch( PA )
143   Ветка PA_X86
144     Возвращает TEXT( "x86" )
145   Ветка PA_X64
146     Возвращает TEXT( "x64" )
147   Ветка PA_ARM
148     Возвращает TEXT( "ARM" )
151 Возвращает TEXT( "Unknown" )
```

<a id="sym-939449"></a>

## FCrashInfo::WriteLine

Source/Developer/CrashDebugHelper/Private/CrashDebugHelper.cpp, строка 154 · function

```
void FCrashInfo::WriteLine(FArchive * ReportFile,const TCHAR * Line)
```

AST · строки 154–162

```
156 Если (Line)
158   Объявляет — FTCHARToUTF8 UTF8Line(Line);
159   Вызывает ReportFile->Serialize((void*)UTF8Line.Get(), UTF8Line.Length())
161 Вызывает ReportFile->Serialize(TCHAR_TO_UTF8(LINE_TERMINATOR), FCStringWide::Strlen(LINE_TERMINATOR))
```

<a id="sym-939450"></a>

## FCrashInfo::WriteLine

Source/Developer/CrashDebugHelper/Private/CrashDebugHelper.cpp, строка 164 · function

```
void FCrashInfo::WriteLine(FArchive * ReportFile,const FString & Line)
```

AST · строки 164–169

```
166 Объявляет — FTCHARToUTF8 UTF8Line(*Line, Line.Len());
167 Вызывает ReportFile->Serialize((void*)UTF8Line.Get(), UTF8Line.Length())
168 Вызывает ReportFile->Serialize(TCHAR_TO_UTF8(LINE_TERMINATOR), FCStringWide::Strlen(LINE_TERMINATOR))
```

<a id="sym-939451"></a>

## FCrashInfo::GenerateReport

Source/Developer/CrashDebugHelper/Private/CrashDebugHelper.cpp, строка 171 · function

```
void FCrashInfo::GenerateReport(const FString & DiagnosticsPath)
```

AST · строки 171–269

```
173 Объявляет — FArchive* ReportFile = IFileManager::Get().CreateFileWriter( *DiagnosticsPath );
174 Если ( ReportFile != NULL )
176   Объявляет — FString Line;
178   Вызывает WriteLine( ReportFile, TEXT( "Generating report for minidump" ) )
179   Вызывает WriteLine( ReportFile )
181   Если ( EngineVersion.Len() > 0 )
183     Записывает в Line значение FString::Printf( TEXT( "Application version %s" ), *EngineVersion )
184     Вызывает WriteLine( ReportFile, Line )
186   Иначе
186     Если ( Modules.Num() > 0 )
188       Записывает в Line значение FString::Printf( TEXT( "Application version %d.%d.%d" ), Modules[0].Major, Modules[0].Minor, Modules[0].Patch )
189       Вызывает WriteLine( ReportFile, Line )
192   Записывает в Line значение FString::Printf( TEXT( " ... built from changelist %d" ), BuiltFromCL )
193   Вызывает WriteLine( ReportFile, Line )
194   Если ( LabelName.Len() > 0 )
196     Записывает в Line значение FString::Printf( TEXT( " ... based on label %s" ), *LabelName )
197     Вызывает WriteLine( ReportFile, Line )
199   Вызывает WriteLine( ReportFile )
201   Записывает в Line значение FString::Printf( TEXT( "OS version %d.%d.%d.%d" ), SystemInfo.OSMajor, SystemInfo.OSMinor, SystemInfo.OSBuild, SystemInfo.OSRevision )
202   Вызывает WriteLine( ReportFile, Line )
204   Записывает в Line значение FString::Printf( TEXT( "Running %d %s processors" ), SystemInfo.ProcessorCount, GetProcessorArchitecture( SystemInfo.ProcessorArchitecture ) )
205   Вызывает WriteLine( ReportFile, Line )
207   Записывает в Line значение FString::Printf( TEXT( "Exception was \"%s\"" ), *Exception.ExceptionString )
208   Вызывает WriteLine( ReportFile, Line )
209   Вызывает WriteLine( ReportFile )
211   Записывает в Line значение FString::Printf( TEXT( "Source context from \"%s\"" ), *SourceFile )
212   Вызывает WriteLine( ReportFile, Line )
213   Вызывает WriteLine( ReportFile )
215   Записывает в Line значение FString::Printf( TEXT( "<SOURCE START>" ) )
216   Вызывает WriteLine( ReportFile, Line )
217   Цикл — for( int32 LineIndex = 0; LineIndex < SourceContext.Num(); LineIndex++ )
219     Записывает в Line значение FString::Printf( TEXT( "%s" ), *SourceContext[LineIndex] )
220     Вызывает WriteLine( ReportFile, Line )
222   Записывает в Line значение FString::Printf( TEXT( "<SOURCE END>" ) )
223   Вызывает WriteLine( ReportFile, Line )
224   Вызывает WriteLine( ReportFile )
226   Записывает в Line значение FString::Printf( TEXT( "<CALLSTACK START>" ) )
227   Вызывает WriteLine( ReportFile, Line )
229   Цикл — for( int32 StackIndex = 0; StackIndex < Exception.CallStackString.Num(); StackIndex++ )
231     Записывает в Line значение FString::Printf( TEXT( "%s" ), *Exception.CallStackString[StackIndex] )
232     Вызывает WriteLine( ReportFile, Line )
235   Записывает в Line значение FString::Printf( TEXT( "<CALLSTACK END>" ) )
236   Вызывает WriteLine( ReportFile, Line )
237   Вызывает WriteLine( ReportFile )
239   Записывает в Line значение FString::Printf( TEXT( "%d loaded modules" ), Modules.Num() )
240   Вызывает WriteLine( ReportFile, Line )
242   Цикл — for( int32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ModuleIndex++ )
244     Объявляет — FCrashModuleInfo& Module = Modules[ModuleIndex];
246     Объявляет — FString ModuleDirectory = FPaths::GetPath(Module.Name);
247     Объявляет — FString ModuleName = FPaths::GetBaseFilename( Module.Name, true ) + FPaths::GetExtension( Module.Name, true );
249     Объявляет — FString ModuleDetail = FString::Printf( TEXT( "%40s" ), *ModuleName );
250     Объявляет — FString Version = FString::Printf( TEXT( " (%d.%d.%d.%d)" ), Module.Major, Module.Minor, Module.Patch, Module.Revision );
251     Обновляет ModuleDetail операцией += с FString::Printf( TEXT( " %22s" ), *Version )
252     Обновляет ModuleDetail операцией += с FString::Printf( TEXT( " 0x%016llx 0x%08x" ), Module.BaseOfImage, Module.SizeOfImage )
253     Обновляет ModuleDetail операцией += с FString::Printf( TEXT( " %s" ), *ModuleDirectory )
255     Вызывает WriteLine( ReportFile, ModuleDetail )
258   Вызывает WriteLine( ReportFile )
261   Вызывает WriteLine( ReportFile, Report )
263   Записывает в Line значение FString::Printf( TEXT( "Report end!" ) )
264   Вызывает WriteLine( ReportFile, Line )
266   Вызывает ReportFile->Close()
267   Операция — delete ReportFile
```

<a id="sym-939452"></a>

## IMPLEMENT_MODULE

Source/Developer/CrashDebugHelper/Private/CrashDebugHelperModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FCrashDebugHelperModule,CrashDebugHelper)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-939453"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/CrashDebugHelper/Private/CrashDebugHelperModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogCrashDebugHelper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-939454"></a>

## FCrashDebugHelperModule::StartupModule

Source/Developer/CrashDebugHelper/Private/CrashDebugHelperModule.cpp, строка 30 · function

```
void FCrashDebugHelperModule::StartupModule()
```

AST · строки 30–37

```
32 Записывает в CrashDebugHelper значение new FCrashDebugHelper()
33 Если (CrashDebugHelper != nullptr)
35   Вызывает CrashDebugHelper->Init()
```

<a id="sym-939455"></a>

## FCrashDebugHelperModule::ShutdownModule

Source/Developer/CrashDebugHelper/Private/CrashDebugHelperModule.cpp, строка 39 · function

```
void FCrashDebugHelperModule::ShutdownModule()
```

AST · строки 39–46

```
41 Если (CrashDebugHelper != nullptr)
43   Операция — delete CrashDebugHelper
44   Записывает в CrashDebugHelper значение nullptr
```

<a id="sym-939456"></a>

## FCrashDebugHelperModule::Get

Source/Developer/CrashDebugHelper/Private/CrashDebugHelperModule.cpp, строка 48 · function

```
ICrashDebugHelper * FCrashDebugHelperModule::Get()
```

AST · строки 48–51

```
50 Возвращает CrashDebugHelper
```

<a id="sym-939457"></a>

## FCrashDebugHelperModule::GetNew

Source/Developer/CrashDebugHelper/Private/CrashDebugHelperModule.cpp, строка 53 · function

```
ICrashDebugHelper * FCrashDebugHelperModule::GetNew()
```

AST · строки 53–66

```
55 Если (CrashDebugHelper != nullptr)
57   Операция — delete CrashDebugHelper
58   Записывает в CrashDebugHelper значение nullptr
60 Записывает в CrashDebugHelper значение new FCrashDebugHelper()
61 Если (CrashDebugHelper != nullptr)
63   Вызывает CrashDebugHelper->Init()
65 Возвращает CrashDebugHelper
```

<a id="sym-939458"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/CrashDebugHelper/Private/CrashDebugHelperPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCrashDebugHelper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-939459"></a>

## ExtractRelativePath

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 22 · function

```
FString ExtractRelativePath(const TCHAR * BaseName,TCHAR const * FullName)
```

AST · строки 22–51

```
24 Объявляет — FString FullPath = FString( FullName ).ToLower();
25 Вызывает FullPath.ReplaceInline( TEXT( "\\" ), TEXT( "/" ) )
27 Объявляет — TArray<FString> Components;
28 Объявляет — int32 Count = FullPath.ParseIntoArray( Components, TEXT( "/" ), true );
29 Записывает в FullPath значение TEXT( "" )
31 Цикл — for( int32 Index = 0; Index < Count; Index++ )
33   Если ( Components[Index] == BaseName )
35     Если ( Index > 0 )
37       Цикл — for( int32 Inner = Index - 1; Inner < Count; Inner++ )
39         Обновляет FullPath операцией += с Components[Inner]
40         Если ( Inner < Count - 1 )
42           Обновляет FullPath операцией += с TEXT( "/" )
46     Выходит из ближайшего цикла или switch — break;
50 Возвращает FullPath
```

<a id="sym-939460"></a>

## ParseReportVersion

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 53 · function

```
int32 ParseReportVersion(TCHAR const * CrashLog,int32 & OutVersion)
```

AST · строки 53–62

```
55 Объявляет — int32 Found = 0;
56 Объявляет — TCHAR const* VersionLine = FCStringWide::Strstr(CrashLog, TEXT("Report Version:"));
57 Если (VersionLine)
59   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(VersionLine), WTEXT("%*ls %*ls %d"), &OutVersion)
61 Возвращает Found
```

<a id="sym-939461"></a>

## ParseVersion

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 64 · function

```
int32 ParseVersion(TCHAR const * CrashLog,int32 & OutMajor,int32 & OutMinor,int32 & OutBuild,int32 & OutChangeList,FString & OutBranch)
```

AST · строки 64–83

```
66 Объявляет — int32 Found = 0;
67 Объявляет — TCHAR const* VersionLine = FCStringWide::Strstr(CrashLog, TEXT("Version:"));
68 Если (VersionLine)
70   Объявляет — TCHAR Branch[257] = {0};
71   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(VersionLine), WTEXT("%*s %d.%d.%d (%*d.%*d.%*d-%d+%256ls)"), &OutMajor, &OutMinor, &OutBuild, &OutChangeList, Branch)
72   Если (Found == 5)
74     Объявляет — TCHAR* BranchEnd = FCStringWide::Strchr(Branch, TEXT(')'));
75     Если (BranchEnd)
77       Записывает в *BranchEnd значение TEXT('\0')
79     Записывает в OutBranch значение Branch
82 Возвращает Found
```

<a id="sym-939462"></a>

## ParseOS

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 85 · function

```
int32 ParseOS(TCHAR const * CrashLog,uint16 & OutMajor,uint16 & OutMinor,uint16 & OutPatch,uint16 & OutBuild)
```

AST · строки 85–99

```
87 Объявляет — int32 Found = 0;
88 Объявляет — TCHAR const* VersionLine = FCStringWide::Strstr(CrashLog, TEXT("OS Version:"));
89 Если (VersionLine)
91   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(VersionLine), WTEXT("%*s %*s iPhone OS %hd.%hd.%hd (%hxd)"), &OutMajor, &OutMinor, &OutPatch, &OutBuild)
92   Если ( Found == 2 )
94     Записывает в OutPatch значение 0
95     Обновляет Found операцией += с swscanf(TCHAR_TO_WCHAR(VersionLine), WTEXT("%*s %*s iPhone OS %*hd.%*hd (%hxd)"), &OutBuild) + 1
98 Возвращает Found
```

<a id="sym-939463"></a>

## ParseModel

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 101 · function

```
bool ParseModel(TCHAR const * CrashLog,FString & OutModelDetails,uint32 & OutProcessorNum)
```

AST · строки 101–141

```
103 Объявляет — bool bFound = false;
104 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Model:"));
105 Если (Line)
107   Обновляет Line операцией += с FCStringWide::Strlen(TEXT("Model: "))
108   Объявляет — TCHAR const* End = FCStringWide::Strchr(Line, TEXT('\r'));
109   Если (!End)
111     Записывает в End значение FCStringWide::Strchr(Line, TEXT('\n'))
113   Вызывает check(End)
115   Объявляет — int32 Length = FMath::Min(256, (int32)((uintptr_t)(End - Line)));
116   Вызывает OutModelDetails.Append(Line, Length)
118   Записывает в OutProcessorNum значение 1
119   Объявляет — int32 ProcessorPos = OutModelDetails.Find(TEXT(" processors"));
120   Если ( ProcessorPos != INDEX_NONE )
122     Объявляет — int32 NumStart = ProcessorPos;
123     Цикл с условием — while(NumStart && OutModelDetails[NumStart] != TEXT(','))
125       Операция — NumStart--
127     Если (NumStart >= 0 && OutModelDetails[NumStart] == TEXT(','))
129       Обновляет NumStart операцией += с 2
130       Объявляет — FString NumProc = OutModelDetails.Mid(NumStart, ProcessorPos-NumStart);
131       Если (NumProc.IsNumeric())
133         Вызывает TTypeFromString<uint32>::FromString(OutProcessorNum, *NumProc)
138   Записывает в bFound значение true
140 Возвращает bFound
```

<a id="sym-939464"></a>

## ParseGraphics

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 143 · function

```
int32 ParseGraphics(TCHAR const * CrashLog,FString & OutGPUDetails)
```

AST · строки 143–167

```
145 Объявляет — bool bFound = false;
146 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Graphics:"));
147 Объявляет — int32 Output = 0;
148 Цикл с условием — while (Line)
150   Обновляет Line операцией += с FCStringWide::Strlen(TEXT("Graphics:"))
151   Объявляет — TCHAR const* End = FCStringWide::Strchr(Line, TEXT('\r'));
152   Если (!End)
154     Записывает в End значение FCStringWide::Strchr(Line, TEXT('\n'))
156   Вызывает check(End)
158   Вызывает OutGPUDetails.Append(TEXT(", "))
159   Объявляет — int32 Length = FMath::Min((256 - Output), (int32)((uintptr_t)(End - Line)));
160   Вызывает OutGPUDetails.Append(Line, Length)
162   Записывает в Line значение FCStringWide::Strstr(Line, TEXT("Graphics:"))
164   Записывает в bFound значение true
166 Возвращает bFound
```

<a id="sym-939465"></a>

## ParseError

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 169 · function

```
int32 ParseError(TCHAR const * CrashLog,FString & OutErrorDetails)
```

AST · строки 169–209

```
171 Объявляет — bool bFound = false;
172 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Exception Codes:"));
173 Если (Line)
175   Обновляет Line операцией += с FCStringWide::Strlen(TEXT("Exception Codes:"))
176   Вызывает check(Line)
177   Объявляет — TCHAR const* End = FCStringWide::Strchr(Line, TEXT('\r'));
178   Если (!End)
180     Записывает в End значение FCStringWide::Strchr(Line, TEXT('\n'))
182   Вызывает check(End)
184   Объявляет — int32 Length = FMath::Min(PATH_MAX, (int32)((uintptr_t)(End - Line)));
185   Вызывает OutErrorDetails.Append(Line, Length)
187   Записывает в bFound значение true
189 Записывает в Line значение FCStringWide::Strstr(CrashLog, TEXT("Application Specific Information:"))
190 Если (Line)
192   Записывает в Line значение FCStringWide::Strchr(Line, TEXT('\n'))
193   Вызывает check(Line)
194   Обновляет Line операцией += с 1
195   Объявляет — TCHAR const* End = FCStringWide::Strchr(Line, TEXT('\r'));
196   Если (!End)
198     Записывает в End значение FCStringWide::Strchr(Line, TEXT('\n'))
200   Вызывает check(End)
202   Объявляет — int32 Length = FMath::Min(PATH_MAX, (int32)((uintptr_t)(End - Line)));
203   Обновляет OutErrorDetails операцией += с TEXT(" ")
204   Вызывает OutErrorDetails.Append(Line, Length)
206   Записывает в bFound значение true
208 Возвращает bFound
```

<a id="sym-939466"></a>

## ParseExceptionCode

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 211 · function

```
int32 ParseExceptionCode(TCHAR const * CrashLog,uint32 & OutExceptionCode)
```

AST · строки 211–278

```
213 Объявляет — int32 Found = 0;
214 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Exception Type:"));
215 Если (Line)
217   Объявляет — wchar_t BufferW[257] = {0};
218   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(Line), WTEXT("%*s %*s %*s (%256ls)"), BufferW)
219   Если (!Found)
221     Записывает в Found значение swscanf(TCHAR_TO_WCHAR(Line), WTEXT("%*s %*s %256ls"), BufferW)
223   Если (Found)
225     Объявляет — TCHAR* End = FCStringWide::Strchr(WCHAR_TO_TCHAR(BufferW), TEXT(')'));
226     Если (End)
228       Записывает в *End значение TEXT('\0')
230     Если (FCStringWide::Strcmp(WCHAR_TO_TCHAR(BufferW), TEXT("SIGQUIT")) == 0)
232       Записывает в OutExceptionCode значение SIGQUIT
234     Иначе
234       Если (FCStringWide::Strcmp(WCHAR_TO_TCHAR(BufferW), TEXT("SIGILL")) == 0)
236         Записывает в OutExceptionCode значение SIGILL
238       Иначе
238         Если (FCStringWide::Strcmp(WCHAR_TO_TCHAR(BufferW), TEXT("SIGEMT")) == 0)
240           Записывает в OutExceptionCode значение SIGEMT
242         Иначе
242           Если (FCStringWide::Strcmp(WCHAR_TO_TCHAR(BufferW), TEXT("SIGFPE")) == 0)
244             Записывает в OutExceptionCode значение SIGFPE
246           Иначе
246             Если (FCStringWide::Strcmp(WCHAR_TO_TCHAR(BufferW), TEXT("SIGBUS")) == 0)
248               Записывает в OutExceptionCode значение SIGBUS
250             Иначе
250               Если (FCStringWide::Strcmp(WCHAR_TO_TCHAR(BufferW), TEXT("SIGSEGV")) == 0)
252                 Записывает в OutExceptionCode значение SIGSEGV
254               Иначе
254                 Если (FCStringWide::Strcmp(WCHAR_TO_TCHAR(BufferW), TEXT("SIGSYS")) == 0)
256                   Записывает в OutExceptionCode значение SIGSYS
258                 Иначе
258                   Если (FCStringWide::Strcmp(WCHAR_TO_TCHAR(BufferW), TEXT("SIGABRT")) == 0)
260                     Записывает в OutExceptionCode значение SIGABRT
262                   Иначе
262                     Если (FCStringWide::Strcmp(WCHAR_TO_TCHAR(BufferW), TEXT("SIGTRAP")) == 0)
264                       Записывает в OutExceptionCode значение SIGTRAP
266                     Иначе
266                       Если (FString(WCHAR_TO_TCHAR(BufferW)).IsNumeric())
268                         Записывает в Found значение swscanf(BufferW, WTEXT("%u"), &OutExceptionCode)
270                       Иначе
272                         Вызывает ensure(false)
273                         Записывает в OutExceptionCode значение SIGUSR1
277 Возвращает Found
```

<a id="sym-939467"></a>

## ParseCrashedThread

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 280 · function

```
int32 ParseCrashedThread(TCHAR const * CrashLog,uint32 & OutThreadNumber)
```

AST · строки 280–289

```
282 Объявляет — int32 Found = 0;
283 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Crashed Thread:"));
284 Если (Line)
286   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(Line), WTEXT("%*s %*s %u"), &OutThreadNumber)
288 Возвращает Found
```

<a id="sym-939468"></a>

## ParseProcessID

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 291 · function

```
int32 ParseProcessID(TCHAR const * CrashLog,uint32 & OutPID)
```

AST · строки 291–300

```
293 Объявляет — int32 Found = 0;
294 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Process:"));
295 Если (Line)
297   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(Line), WTEXT("%*s %*s [%u]"), &OutPID)
299 Возвращает Found
```

<a id="sym-939469"></a>

## FindThreadStack

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 302 · function

```
TCHAR const * FindThreadStack(TCHAR const * CrashLog,uint32 const ThreadNumber)
```

AST · строки 302–314

```
304 Объявляет — int32 Found = 0;
305 Объявляет — FString Format = FString::Printf(TEXT("Thread %u"), ThreadNumber);
306 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, *Format);
307 Если (Line)
309   Записывает в Line значение FCStringWide::Strchr(Line, TEXT('\n'))
310   Вызывает check(Line)
311   Обновляет Line операцией += с 1
313 Возвращает Line
```

<a id="sym-939470"></a>

## FindCrashedThreadStack

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 316 · function

```
TCHAR const * FindCrashedThreadStack(TCHAR const * CrashLog)
```

AST · строки 316–326

```
318 Объявляет — TCHAR const* Line = nullptr;
319 Объявляет — uint32 ThreadNumber = 0;
320 Объявляет — int32 Found = ParseCrashedThread(CrashLog, ThreadNumber);
321 Если (Found)
323   Записывает в Line значение FindThreadStack(CrashLog, ThreadNumber)
325 Возвращает Line
```

<a id="sym-939471"></a>

## ParseThreadStackLine

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 328 · function

```
int32 ParseThreadStackLine(TCHAR const * StackLine,FString & OutModuleName,uint64 & OutProgramCounter,FString & OutFunctionName,FString & OutFileName,int32 & OutLineNumber,uint64 & OutFuncAddress,uint64 & OutFuncOffset)
```

AST с фрагментами · строки 328–386

```
330 Объявляет — wchar_t ModuleNameW[257];
331 Объявляет — wchar_t FunctionNameW[1025];
332 Объявляет — wchar_t FileNameW[257];
334 Объявляет — int32 Found = swscanf(TCHAR_TO_WCHAR(StackLine), WTEXT("%*d %256ls 0x%lx"), ModuleNameW, &OutProgramCounter);
335 Если (Found == 2)
337   Записывает в OutFuncAddress значение 0
338   Записывает в OutFuncOffset значение 0
339   Если (swscanf(TCHAR_TO_WCHAR(StackLine), WTEXT("%*d %*ls 0x%*lx 0x%lx + %d"), &OutFuncAddress, &OutFuncOffset) == 0)
341     Обновляет Found операцией += с swscanf(TCHAR_TO_WCHAR(StackLine), WTEXT("%*d %*ls 0x%*lx %1024ls + %*d (%256ls:%d)"), FunctionNameW, FileNameW, &OutLineNumber)
345 Выбор ветви — switch(Found)
347   Ветка 5
348   Ветка 4
350     Записывает в OutFileName значение WCHAR_TO_TCHAR(FileNameW)
352   Ветка 3
354     Ветка препроцессора — #if PLATFORM_IOS
355       Объявляет — int32 Status = -1;
356       Объявляет — ANSICHAR* DemangledName = abi::__cxa_demangle(TCHAR_TO_UTF8(WCHAR_TO_TCHAR(FunctionNameW)), nullptr, nullptr, &Status);
357       Если (DemangledName && Status == 0)
360         Записывает в OutFunctionName значение FString::Printf(TEXT("%ls "), UTF8_TO_TCHAR(DemangledName))
362       Фрагмент с неоднозначным синтаксисом — else
364     Если (FCStringWide::Strlen(WCHAR_TO_TCHAR(FunctionNameW)) > 0 && FCStringWide::Strchr(WCHAR_TO_TCHAR(FunctionNameW), ']'))
367       Записывает в OutFunctionName значение FString::Printf(TEXT("%ls "), WCHAR_TO_TCHAR(FunctionNameW))
369     Иначе
369       Если (FCStringWide::Strlen(WCHAR_TO_TCHAR(FunctionNameW)) > 0)
372         Записывает в OutFunctionName значение FString::Printf(TEXT("%ls() "), WCHAR_TO_TCHAR(FunctionNameW))
375   Ветка 2
376   Ветка 1
378     Записывает в OutModuleName значение WCHAR_TO_TCHAR(ModuleNameW)
380   Ветка default
382     Выходит из ближайшего цикла или switch — break;
385 Возвращает Found
```

<a id="sym-939472"></a>

## SymboliseStackInfo

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 388 · function

```
int32 SymboliseStackInfo(FPlatformSymbolDatabaseSet & SymbolCache,TArray<FCrashModuleInfo> const & ModuleInfo,FString ModuleName,uint64 const ProgramCounter,FString & OutFunctionName,FString & OutFileName,int32 & OutLineNumber)
```

AST · строки 388–441

```
390 Объявляет — FProgramCounterSymbolInfo Info;
391 Объявляет — int32 ValuesSymbolised = 0;
393 Объявляет — FCrashModuleInfo Module;
394 Перебор — for (auto Iterator : ModuleInfo)
396   Если (Iterator.Name.EndsWith(ModuleName))
398     Записывает в Module значение Iterator
399     Выходит из ближайшего цикла или switch — break;
403 Объявляет — FApplePlatformSymbolDatabase* Db = SymbolCache.Find(Module.Report);
404 Если (!Db)
406   Объявляет — FApplePlatformSymbolDatabase Database;
407   Если (FPlatformSymbolication::LoadSymbolDatabaseForBinary(TEXT(""), Module.Name, Module.Report, {}, Database))
409     Вызывает SymbolCache.Add(Database)
410     Записывает в Db значение SymbolCache.Find(Module.Report)
412   Иначе
415     Объявляет — FApplePlatformSymbolDatabase DB;
416     Записывает в DB.GenericDB->Signature значение Module.Report
417     Вызывает SymbolCache.Add(DB)
418     Записывает в Db значение SymbolCache.Find(Module.Report)
421 Если ((Module.Name.Len() > 0) && Db && FPlatformSymbolication::SymbolInfoForStrippedSymbol(*Db, ProgramCounter, Module.BaseOfImage, Module.Report, Info))
423   Если (FCStringAnsi::Strlen(Info.FunctionName) > 0)
425     Записывает в OutFunctionName значение Info.FunctionName
426     Операция — ValuesSymbolised++
428   Если (ValuesSymbolised == 1 && FCStringAnsi::Strlen(Info.Filename) > 0)
430     Записывает в OutFileName значение Info.Filename
431     Операция — ValuesSymbolised++
433   Если (ValuesSymbolised == 2 && Info.LineNumber > 0)
435     Записывает в OutLineNumber значение Info.LineNumber
436     Операция — ValuesSymbolised++
440 Возвращает ValuesSymbolised
```

<a id="sym-939473"></a>

## FindModules

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 443 · function

```
TCHAR const * FindModules(TCHAR const * CrashLog)
```

AST · строки 443–453

```
445 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Binary Images:"));
446 Если (Line)
448   Записывает в Line значение FCStringWide::Strchr(Line, TEXT('\n'))
449   Вызывает check(Line)
450   Обновляет Line операцией += с 1
452 Возвращает Line
```

<a id="sym-939474"></a>

## ParseModuleVersion

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 455 · function

```
int32 ParseModuleVersion(TCHAR const * Version,uint16 & OutMajor,uint16 & OutMinor,uint16 & OutPatch,uint16 & OutBuild)
```

AST · строки 455–468

```
457 Записывает в OutMajor значение OutMinor = OutPatch = OutBuild = 0
458 Объявляет — int32 Found = swscanf(TCHAR_TO_WCHAR(Version), WTEXT("%hu.%hu.%hu"), &OutMajor, &OutMinor, &OutPatch);
459 Объявляет — TCHAR const* CurrentStart = FCStringWide::Strchr(Version, TEXT('-'));
460 Если (CurrentStart)
462   Объявляет — int32 Components[3] = {0, 0, 0};
463   Объявляет — int32 Result = swscanf(TCHAR_TO_WCHAR(CurrentStart), WTEXT("%*ls %d.%d.%d"), &Components[0], &Components[1], &Components[2]);
464   Записывает в OutBuild значение (uint16)(Components[0] * 10000) + (Components[1] * 100) + (Components[2])
465   Записывает в Found значение 4
467 Возвращает Found
```

<a id="sym-939475"></a>

## ParseModuleLine

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 470 · function

```
bool ParseModuleLine(TCHAR const * ModuleLine,FCrashModuleInfo & OutModule)
```

AST · строки 470–539

```
472 Объявляет — bool bOK = false;
473 Объявляет — TCHAR ModuleName[257] = {0};
474 Объявляет — uint64 ModuleBase = 0;
475 Объявляет — uint64 ModuleEnd = 0;
477 Объявляет — int32 Found = swscanf(TCHAR_TO_WCHAR(ModuleLine), WTEXT("%lx %*ls %lx %256ls"), &ModuleBase, &ModuleEnd, ModuleName);
478 Выбор ветви — switch (Found)
480   Ветка 3
482     Объявляет — TCHAR const* VersionStart = FCStringWide::Strchr(ModuleLine, TEXT('('));
483     Объявляет — TCHAR const* VersionEnd = FCStringWide::Strchr(ModuleLine, TEXT(')'));
484     Если (VersionStart && VersionEnd)
486       Операция — ++VersionStart
487       Обновляет Found операцией += с ParseModuleVersion(VersionStart, OutModule.Major, OutModule.Minor, OutModule.Patch, OutModule.Revision)
490     Объявляет — TCHAR const* UUIDStart = FCStringWide::Strchr(ModuleLine, TEXT('<'));
491     Объявляет — TCHAR const* UUIDEnd = FCStringWide::Strchr(ModuleLine, TEXT('>'));
492     Если (UUIDStart && UUIDEnd)
494       Операция — ++UUIDStart
495       Объявляет — int32 Length = FMath::Min(64, (int32)((uintptr_t)(UUIDEnd - UUIDStart)));
496       Вызывает OutModule.Report.Append(UUIDStart, Length)
497       Если (!OutModule.Report.Contains(TEXT("-")))
499         Вызывает OutModule.Report.InsertAt(8, TEXT('-'))
500         Вызывает OutModule.Report.InsertAt(13, TEXT('-'))
501         Вызывает OutModule.Report.InsertAt(18, TEXT('-'))
502         Вызывает OutModule.Report.InsertAt(23, TEXT('-'))
504       Записывает в OutModule.Report значение OutModule.Report.ToUpper()
505       Операция — Found++
508     Объявляет — TCHAR const* Path = FCStringWide::Strchr(ModuleLine, TEXT('/'));
509     Если (Path)
511       Объявляет — TCHAR const* End = FCStringWide::Strchr(Path, TEXT('\r'));
512       Если (!End)
514         Записывает в End значение FCStringWide::Strchr(Path, TEXT('\n'))
516       Вызывает check(End)
518       Объявляет — int32 Length = FMath::Min(PATH_MAX, (int32)((uintptr_t)(End - Path)));
519       Вызывает OutModule.Name.Append(Path, Length)
520       Операция — Found++
521       Записывает в bOK значение true
524   Ветка 2
526     Записывает в OutModule.SizeOfImage значение (ModuleBase - ModuleEnd)
528   Ветка 1
530     Записывает в OutModule.BaseOfImage значение ModuleBase
531     Выходит из ближайшего цикла или switch — break;
533   Ветка default
535     Выходит из ближайшего цикла или switch — break;
538 Возвращает bOK
```

<a id="sym-939476"></a>

## FCrashDebugHelperIOS::FCrashDebugHelperIOS

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 541 · function

```
FCrashDebugHelperIOS::FCrashDebugHelperIOS()
```

AST · строки 541–543

```
542 Пустое тело функции.
```

<a id="sym-939477"></a>

## FCrashDebugHelperIOS::~FCrashDebugHelperIOS

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 545 · function

```
FCrashDebugHelperIOS::~FCrashDebugHelperIOS()
```

AST · строки 545–547

```
546 Пустое тело функции.
```

<a id="sym-939478"></a>

## FCrashDebugHelperIOS::ParseCrashDump

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 549 · function

```
bool FCrashDebugHelperIOS::ParseCrashDump(const FString & InCrashDumpName,FCrashDebugInfo & OutCrashDebugInfo)
```

AST · строки 549–597

```
551 Если (bInitialized == false)
553   Вызывает UE_LOGF(LogCrashDebugHelper, Warning, "ParseCrashDump: CrashDebugHelper not initialized")
554   Возвращает false
557 Объявляет — FString CrashDump;
558 Если ( FFileHelper::LoadFileToString( CrashDump, *InCrashDumpName ) )
561   Объявляет — int32 ReportVersion = 0;
562   Объявляет — int32 Result = ParseReportVersion(*CrashDump, ReportVersion);
563   Если (Result == 1 && (ReportVersion == 11 || ReportVersion == 104))
565     Объявляет — int32 Major = 0;
566     Объявляет — int32 Minor = 0;
567     Объявляет — int32 Build = 0;
568     Объявляет — int32 CLNumber = 0;
569     Объявляет — FString Branch;
570     Записывает в Result значение ParseVersion(*CrashDump, Major, Minor, Build, CLNumber, Branch)
571     Если (Result >= 1)
573       Если (Result < 3)
575         Записывает в OutCrashDebugInfo.EngineVersion значение Major
577       Иначе
577         Если (Result < 5)
579           Записывает в OutCrashDebugInfo.EngineVersion значение Build
581         Иначе
583           Записывает в OutCrashDebugInfo.EngineVersion значение CLNumber
585       Если (Result == 5)
587         Записывает в OutCrashDebugInfo.SourceControlLabel значение Branch
589       Записывает в OutCrashDebugInfo.PlatformName значение TEXT("IOS")
590       Записывает в OutCrashDebugInfo.CrashDumpName значение InCrashDumpName
591       Возвращает true
596 Возвращает false
```

<a id="sym-939479"></a>

## FCrashDebugHelperIOS::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.cpp, строка 599 · function

```
bool FCrashDebugHelperIOS::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

AST · строки 599–818

```
601 Объявляет — bool bOK = false;
603 Объявляет — FString CrashDump;
604 Если ( FFileHelper::LoadFileToString( CrashDump, *InCrashDumpName ) )
606   Объявляет — int32 ReportVersion = 0;
607   Объявляет — int32 Result = ParseReportVersion(*CrashDump, ReportVersion);
608   Если (Result == 1 && (ReportVersion == 11 || ReportVersion == 104))
610     Объявляет — FString Error;
611     Объявляет — FString ModulePath;
612     Объявляет — FString ModuleName;
613     Объявляет — FString FunctionName;
614     Объявляет — FString FileName;
615     Объявляет — FString Branch;
616     Объявляет — FString Model;
617     Объявляет — FString Gpu;
619     Объявляет — uint64 ProgramCounter = 0;
620     Объявляет — uint64 FunctionAddress = 0;
621     Объявляет — uint64 FunctionOffset = 0;
622     Объявляет — int32 Major = 0;
623     Объявляет — int32 Minor = 0;
624     Объявляет — int32 Build = 0;
625     Объявляет — int32 CLNumber = 0;
626     Объявляет — int32 LineNumber = 0;
626     Операция — ;
628     Записывает в Result значение ParseVersion(*CrashDump, Major, Minor, Build, CLNumber, Branch)
629     Если (Result >= 3)
631       Записывает в CrashInfo.EngineVersion значение FEngineVersion(Major, Minor, Build, CLNumber, Branch).ToString()
634     Если (Result >= 4)
636       Записывает в CrashInfo.BuiltFromCL значение CLNumber
639     Если (Result == 5 && Branch.Len() > 0)
641       Записывает в CrashInfo.LabelName значение Branch
644     Записывает в Result значение ParseOS(*CrashDump, CrashInfo.SystemInfo.OSMajor, CrashInfo.SystemInfo.OSMinor, CrashInfo.SystemInfo.OSBuild, CrashInfo.SystemInfo.OSRevision)
645     Вызывает check(Result == 4)
647     Записывает в CrashInfo.SystemInfo.ProcessorArchitecture значение PA_X64
649     Вызывает ParseModel(*CrashDump, Model, CrashInfo.SystemInfo.ProcessorCount)
650     Вызывает ParseGraphics(*CrashDump, Gpu)
651     Записывает в CrashInfo.SystemInfo.Report значение Model + Gpu
653     Записывает в Result значение ParseError(*CrashDump, CrashInfo.Exception.ExceptionString)
654     Вызывает check(Result == 1)
656     Записывает в Result значение ParseProcessID(*CrashDump, CrashInfo.Exception.ProcessId)
657     Вызывает check(Result == 1)
659     Записывает в Result значение ParseCrashedThread(*CrashDump, CrashInfo.Exception.ThreadId)
660     Вызывает check(Result == 1)
662     Записывает в Result значение ParseExceptionCode(*CrashDump, CrashInfo.Exception.Code)
663     Вызывает check(Result == 1)
666     Объявляет — TCHAR const* ModuleLine = FindModules(*CrashDump);
667     Цикл с условием — while(ModuleLine)
669       Объявляет — FCrashModuleInfo Module;
670       Если (ParseModuleLine(ModuleLine, Module))
672         Вызывает CrashInfo.Modules.Push(Module)
673         Вызывает CrashInfo.ModuleNames.Push(FPaths::GetBaseFilename(Module.Name))
675         Записывает в ModuleLine значение FCStringWide::Strchr(ModuleLine, TEXT('\n'))
676         Вызывает check(ModuleLine)
677         Обновляет ModuleLine операцией += с 1
679       Иначе
681         Записывает в ModuleLine значение nullptr
686     Объявляет — FPlatformSymbolDatabaseSet SymbolCache;
689     Объявляет — uint32 CrashedThreadNumber = 0;
690     Вызывает ParseCrashedThread(*CrashDump, CrashedThreadNumber)
692     Цикл — for (int ThreadNumber = 0; true; ++ThreadNumber)
694       Объявляет — TCHAR const* ThreadStackLine = FindThreadStack(*CrashDump, ThreadNumber);
695       Если (!ThreadStackLine)
697         Выходит из ближайшего цикла или switch — break;
700       Объявляет — FCrashThreadInfo ThreadInfo;
701       Записывает в ThreadInfo.SuspendCount значение 0
702       Записывает в ThreadInfo.IsCrashing значение (CrashedThreadNumber == ThreadNumber)
703       Записывает в ThreadInfo.ThreadId значение ThreadNumber
704       Записывает в ThreadInfo.ThreadName значение FString::Printf(TEXT("Thread %d"), ThreadInfo.ThreadId)
706       Объявляет — bool bIsCrashLocation = true;
707       Объявляет — uint32 Index = 0;
708       Цикл с условием — while(ThreadStackLine)
710         Если (ThreadInfo.IsCrashing && CrashInfo.Exception.Code == SIGTRAP)
713           Если (Index < 3)
715             Записывает в ThreadStackLine значение FCStringWide::Strchr(ThreadStackLine, TEXT('\n'))
716             Если (ThreadStackLine)
718               Обновляет ThreadStackLine операцией += с 1
720             Операция — ++Index
721             Переходит к следующей итерации — continue;
725           Записывает в bIsCrashLocation значение (Index == 5)
728         Записывает в Result значение ParseThreadStackLine(ThreadStackLine, ModuleName, ProgramCounter, FunctionName, FileName, LineNumber, FunctionAddress, FunctionOffset)
731         Если (Result > 1 && Result < 4)
734           Обновляет Result операцией += с SymboliseStackInfo(SymbolCache, CrashInfo.Modules, ModuleName, ProgramCounter, FunctionName, FileName, LineNumber)
737         Если (ThreadInfo.IsCrashing)
740           Вызывает CrashInfo.Exception.PortableCallStackString.Push( FString::Printf(TEXT("%-*s 0x%016llx + %-16llx"), 40, *ModuleName, FunctionAddress, FunctionOffset))
742         Обновляет ThreadInfo.PortableCallStackString операцией += с FString::Printf(TEXT("%-*s 0x%016llx + %-16llx\n"), 40, *ModuleName, FunctionAddress, FunctionOffset)
744         Выбор ветви — switch (Result)
746           Ветка 2
747             Если (ThreadInfo.IsCrashing)
749               Вызывает CrashInfo.Exception.CallStackString.Push( FString::Printf( TEXT( "Unknown() Address = 0x%lx (filename not found) [in %s]" ), ProgramCounter, *ModuleName ) )
751             Вызывает ThreadInfo.CallStack.Push(ProgramCounter)
753             Записывает в ThreadStackLine значение FCStringWide::Strchr(ThreadStackLine, TEXT('\n'))
754             Вызывает check(ThreadStackLine)
755             Обновляет ThreadStackLine операцией += с 1
756             Выходит из ближайшего цикла или switch — break;
758           Ветка 3
759           Ветка 4
760             Если (ThreadInfo.IsCrashing)
762               Вызывает CrashInfo.Exception.CallStackString.Push( FString::Printf( TEXT( "%s Address = 0x%lx (filename not found) [in %s]" ), *FunctionName, ProgramCounter, *ModuleName ) )
764             Вызывает ThreadInfo.CallStack.Push(ProgramCounter)
766             Записывает в ThreadStackLine значение FCStringWide::Strchr(ThreadStackLine, TEXT('\n'))
767             Вызывает check(ThreadStackLine)
768             Обновляет ThreadStackLine операцией += с 1
769             Выходит из ближайшего цикла или switch — break;
771           Ветка 5
772           Ветка 6
773             Если (ThreadInfo.IsCrashing && bIsCrashLocation)
775               Если ( FileName.Len() > 0 && LineNumber > 0 )
778                 Записывает в CrashInfo.SourceFile значение ExtractRelativePath( TEXT( "source" ), *FileName )
779                 Записывает в CrashInfo.SourceLineNumber значение LineNumber
782                 Вызывает AddSourceToReport()
786             Если (ThreadInfo.IsCrashing)
788               Вызывает CrashInfo.Exception.CallStackString.Push( FString::Printf( TEXT( "%s Address = 0x%lx [%s, line %d] [in %s]" ), *FunctionName, ProgramCounter, *FileName, LineNumber, *ModuleName ) )
790             Вызывает ThreadInfo.CallStack.Push(ProgramCounter)
792             Записывает в ThreadStackLine значение FCStringWide::Strchr(ThreadStackLine, TEXT('\n'))
793             Вызывает check(ThreadStackLine)
794             Обновляет ThreadStackLine операцией += с 1
795             Выходит из ближайшего цикла или switch — break;
797           Ветка default
798             Записывает в ThreadStackLine значение nullptr
799             Выходит из ближайшего цикла или switch — break;
802         Операция — ++Index
803         Записывает в bIsCrashLocation значение false
806       Вызывает CrashInfo.Threads.Push(ThreadInfo)
809     Объявляет — TCHAR const* ThreadStackLine = FindCrashedThreadStack(*CrashDump);
813     Записывает в bOK значение true
817 Возвращает bOK
```

<a id="sym-939480"></a>

## FCrashDebugHelperIOS::FCrashDebugHelperIOS

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.h, строка 10 · prototype

```
FCrashDebugHelperIOS::FCrashDebugHelperIOS()
```

[Разбор связанной реализации](symbols-0940.md#sym-939476)

<a id="sym-939481"></a>

## FCrashDebugHelperIOS::~FCrashDebugHelperIOS

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.h, строка 11 · prototype

```
FCrashDebugHelperIOS::~FCrashDebugHelperIOS()
```

[Разбор связанной реализации](symbols-0940.md#sym-939477)

<a id="sym-939482"></a>

## FCrashDebugHelperIOS::ParseCrashDump

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.h, строка 21 · prototype

```
bool FCrashDebugHelperIOS::ParseCrashDump(const FString & InCrashDumpName,FCrashDebugInfo & OutCrashDebugInfo)
```

[Разбор связанной реализации](symbols-0940.md#sym-939478)

Комментарий исходника

```
Parse the given crash dump, determining EngineVersion of the build that produced it - if possible. 

@param	InCrashDumpName		The crash dump file to process
@param	OutCrashDebugInfo	The crash dump info extracted from the file

@return	bool				true if successful, false if not
```

<a id="sym-939483"></a>

## FCrashDebugHelperIOS::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/IOS/CrashDebugHelperIOS.h, строка 31 · prototype

```
bool FCrashDebugHelperIOS::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939479)

Комментарий исходника

```
Parse the given crash dump, and generate a report. 

@param	InCrashDumpName		The crash dump file to process

@return	bool				true if successful, false if not
```

<a id="sym-939484"></a>

## FCrashDebugHelperLinux::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/Linux/CrashDebugHelperLinux.cpp, строка 5 · function

```
bool FCrashDebugHelperLinux::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5–8

```
7 Возвращает true
```

<a id="sym-939485"></a>

## FCrashDebugHelperLinux::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/Linux/CrashDebugHelperLinux.h, строка 20 · prototype

```
bool FCrashDebugHelperLinux::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939484)

Комментарий исходника

```
Parse the given crash dump, and generate a report. 

@param	InCrashDumpName		The crash dump file to process

@return	bool				true if successful, false if not
```

<a id="sym-939486"></a>

## ExtractRelativePath

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 22 · function

```
FString ExtractRelativePath(const TCHAR * BaseName,TCHAR const * FullName)
```

AST · строки 22–51

```
24 Объявляет — FString FullPath = FString( FullName ).ToLower();
25 Вызывает FullPath.ReplaceInline( TEXT( "\\" ), TEXT( "/" ) )
27 Объявляет — TArray<FString> Components;
28 Объявляет — int32 Count = FullPath.ParseIntoArray( Components, TEXT( "/" ), true );
29 Записывает в FullPath значение TEXT( "" )
31 Цикл — for( int32 Index = 0; Index < Count; Index++ )
33   Если ( Components[Index] == BaseName )
35     Если ( Index > 0 )
37       Цикл — for( int32 Inner = Index - 1; Inner < Count; Inner++ )
39         Обновляет FullPath операцией += с Components[Inner]
40         Если ( Inner < Count - 1 )
42           Обновляет FullPath операцией += с TEXT( "/" )
46     Выходит из ближайшего цикла или switch — break;
50 Возвращает FullPath
```

<a id="sym-939487"></a>

## ParseReportVersion

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 53 · function

```
int32 ParseReportVersion(TCHAR const * CrashLog,int32 & OutVersion)
```

AST · строки 53–62

```
55 Объявляет — int32 Found = 0;
56 Объявляет — TCHAR const* VersionLine = FCStringWide::Strstr(CrashLog, TEXT("Report Version:"));
57 Если (VersionLine)
59   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(VersionLine), WTEXT("%*ls %*ls %d"), &OutVersion)
61 Возвращает Found
```

<a id="sym-939488"></a>

## ParseVersion

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 64 · function

```
int32 ParseVersion(TCHAR const * CrashLog,int32 & OutMajor,int32 & OutMinor,int32 & OutBuild,int32 & OutChangeList,FString & OutBranch)
```

AST · строки 64–83

```
66 Объявляет — int32 Found = 0;
67 Объявляет — TCHAR const* VersionLine = FCStringWide::Strstr(CrashLog, TEXT("Version:"));
68 Если (VersionLine)
70   Объявляет — wchar_t RawBranch[257] = {0};
71   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(VersionLine), WTEXT("%*s %d.%d.%d (%*d.%*d.%*d-%d+%256ls)"), &OutMajor, &OutMinor, &OutBuild, &OutChangeList, RawBranch)
72   Если (Found == 5)
74     Объявляет — TCHAR* BranchEnd = FCStringWide::Strchr(WCHAR_TO_TCHAR(RawBranch), TEXT(')'));
75     Если (BranchEnd)
77       Записывает в *BranchEnd значение TEXT('\0')
79     Записывает в OutBranch значение FString(WCHAR_TO_TCHAR(RawBranch))
82 Возвращает Found
```

<a id="sym-939489"></a>

## ParseOS

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 85 · function

```
int32 ParseOS(TCHAR const * CrashLog,uint16 & OutMajor,uint16 & OutMinor,uint16 & OutPatch,uint16 & OutBuild)
```

AST · строки 85–99

```
87 Объявляет — int32 Found = 0;
88 Объявляет — TCHAR const* VersionLine = FCStringWide::Strstr(CrashLog, TEXT("OS Version:"));
89 Если (VersionLine)
91   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(VersionLine), WTEXT("%*s %*s Mac OS X %hd.%hd.%hd (%hxd)"), &OutMajor, &OutMinor, &OutPatch, &OutBuild)
92   Если ( Found == 2 )
94     Записывает в OutPatch значение 0
95     Обновляет Found операцией += с swscanf(TCHAR_TO_WCHAR(VersionLine), WTEXT("%*s %*s Mac OS X %*hd.%*hd (%hxd)"), &OutBuild) + 1
98 Возвращает Found
```

<a id="sym-939490"></a>

## ParseModel

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 101 · function

```
bool ParseModel(TCHAR const * CrashLog,FString & OutModelDetails,uint32 & OutProcessorNum)
```

AST · строки 101–141

```
103 Объявляет — bool bFound = false;
104 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Model:"));
105 Если (Line)
107   Обновляет Line операцией += с FCStringWide::Strlen(TEXT("Model: "))
108   Объявляет — TCHAR const* End = FCStringWide::Strchr(Line, TEXT('\r'));
109   Если (!End)
111     Записывает в End значение FCStringWide::Strchr(Line, TEXT('\n'))
113   Вызывает check(End)
115   Объявляет — int32 Length = FMath::Min(256, (int32)((uintptr_t)(End - Line)));
116   Вызывает OutModelDetails.Append(Line, Length)
118   Записывает в OutProcessorNum значение 1
119   Объявляет — int32 ProcessorPos = OutModelDetails.Find(TEXT(" processors"));
120   Если ( ProcessorPos != INDEX_NONE )
122     Объявляет — int32 NumStart = ProcessorPos;
123     Цикл с условием — while(NumStart && OutModelDetails[NumStart] != TEXT(','))
125       Операция — NumStart--
127     Если (NumStart >= 0 && OutModelDetails[NumStart] == TEXT(','))
129       Обновляет NumStart операцией += с 2
130       Объявляет — FString NumProc = OutModelDetails.Mid(NumStart, ProcessorPos-NumStart);
131       Если (NumProc.IsNumeric())
133         Вызывает TTypeFromString<uint32>::FromString(OutProcessorNum, *NumProc)
138   Записывает в bFound значение true
140 Возвращает bFound
```

<a id="sym-939491"></a>

## ParseGraphics

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 143 · function

```
int32 ParseGraphics(TCHAR const * CrashLog,FString & OutGPUDetails)
```

AST · строки 143–167

```
145 Объявляет — bool bFound = false;
146 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Graphics:"));
147 Объявляет — int32 Output = 0;
148 Цикл с условием — while (Line)
150   Обновляет Line операцией += с FCStringWide::Strlen(TEXT("Graphics:"))
151   Объявляет — TCHAR const* End = FCStringWide::Strchr(Line, TEXT('\r'));
152   Если (!End)
154     Записывает в End значение FCStringWide::Strchr(Line, TEXT('\n'))
156   Вызывает check(End)
158   Вызывает OutGPUDetails.Append(TEXT(", "))
159   Объявляет — int32 Length = FMath::Min((256 - Output), (int32)((uintptr_t)(End - Line)));
160   Вызывает OutGPUDetails.Append(Line, Length)
162   Записывает в Line значение FCStringWide::Strstr(Line, TEXT("Graphics:"))
164   Записывает в bFound значение true
166 Возвращает bFound
```

<a id="sym-939492"></a>

## ParseArchitecture

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 169 · function

```
int32 ParseArchitecture(TCHAR const * CrashLog,FString & Architecture)
```

AST · строки 169–191

```
171 Объявляет — bool bFound = false;
172 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Code Type:"));
173 Объявляет — int32 Output = 0;
174 Цикл с условием — while (Line)
176   Обновляет Line операцией += с FCStringWide::Strlen(TEXT("Code Type:"))
177   Объявляет — TCHAR const* End = FCStringWide::Strchr(Line, TEXT('\r'));
178   Если (!End)
180     Записывает в End значение FCStringWide::Strchr(Line, TEXT('\n'))
182   Вызывает check(End)
184   Объявляет — int32 Length = FMath::Min(PATH_MAX, (int32)((uintptr_t)(End - Line)));
185   Вызывает Architecture.Append(Line, Length)
186   Записывает в Architecture значение Architecture.TrimStartAndEnd()
187   Записывает в Line значение nullptr
188   Записывает в bFound значение true
190 Возвращает bFound
```

<a id="sym-939493"></a>

## ParseError

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 193 · function

```
int32 ParseError(TCHAR const * CrashLog,FString & OutErrorDetails)
```

AST · строки 193–233

```
195 Объявляет — bool bFound = false;
196 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Exception Codes:"));
197 Если (Line)
199   Обновляет Line операцией += с FCStringWide::Strlen(TEXT("Exception Codes:"))
200   Вызывает check(Line)
201   Объявляет — TCHAR const* End = FCStringWide::Strchr(Line, TEXT('\r'));
202   Если (!End)
204     Записывает в End значение FCStringWide::Strchr(Line, TEXT('\n'))
206   Вызывает check(End)
208   Объявляет — int32 Length = FMath::Min(PATH_MAX, (int32)((uintptr_t)(End - Line)));
209   Вызывает OutErrorDetails.Append(Line, Length)
211   Записывает в bFound значение true
213 Записывает в Line значение FCStringWide::Strstr(CrashLog, TEXT("Application Specific Information:"))
214 Если (Line)
216   Записывает в Line значение FCStringWide::Strchr(Line, TEXT('\n'))
217   Вызывает check(Line)
218   Обновляет Line операцией += с 1
219   Объявляет — TCHAR const* End = FCStringWide::Strchr(Line, TEXT('\r'));
220   Если (!End)
222     Записывает в End значение FCStringWide::Strchr(Line, TEXT('\n'))
224   Вызывает check(End)
226   Объявляет — int32 Length = FMath::Min(PATH_MAX, (int32)((uintptr_t)(End - Line)));
227   Обновляет OutErrorDetails операцией += с TEXT(" ")
228   Вызывает OutErrorDetails.Append(Line, Length)
230   Записывает в bFound значение true
232 Возвращает bFound
```

<a id="sym-939494"></a>

## ParseExceptionCode

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 235 · function

```
int32 ParseExceptionCode(TCHAR const * CrashLog,uint32 & OutExceptionCode)
```

AST · строки 235–312

```
237 Объявляет — int32 Found = 0;
238 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Exception Type:"));
239 Если (Line)
241   Объявляет — wchar_t RawBuffer[257] = {0};
242   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(Line), WTEXT("%*s %*s %*s (%256ls)"), RawBuffer)
243   Если (!Found)
245     Записывает в Found значение swscanf(TCHAR_TO_WCHAR(Line), WTEXT("%*s %*s %256ls"), RawBuffer)
247   Если (Found)
249     Объявляет — FString Buffer = FString(WCHAR_TO_TCHAR(RawBuffer));
251     Объявляет — int End = Buffer.Find(TEXT(")"));
252     Если (End != INDEX_NONE)
254       Записывает в Buffer значение Buffer.LeftChop(End)
256     Если (Buffer.Find(TEXT("SIGQUIT")) != INDEX_NONE)
258       Записывает в OutExceptionCode значение SIGQUIT
260     Иначе
260       Если (Buffer.Find(TEXT("SIGILL")) != INDEX_NONE)
262         Записывает в OutExceptionCode значение SIGILL
264       Иначе
264         Если (Buffer.Find(TEXT("SIGEMT")) != INDEX_NONE)
266           Записывает в OutExceptionCode значение SIGEMT
268         Иначе
268           Если (Buffer.Find(TEXT("SIGFPE")) != INDEX_NONE)
270             Записывает в OutExceptionCode значение SIGFPE
272           Иначе
272             Если (Buffer.Find(TEXT("SIGBUS")) != INDEX_NONE)
274               Записывает в OutExceptionCode значение SIGBUS
276             Иначе
276               Если (Buffer.Find(TEXT("SIGSEGV")) != INDEX_NONE)
278                 Записывает в OutExceptionCode значение SIGSEGV
280               Иначе
280                 Если (Buffer.Find(TEXT("SIGSYS")) != INDEX_NONE)
282                   Записывает в OutExceptionCode значение SIGSYS
284                 Иначе
284                   Если (Buffer.Find(TEXT("SIGABRT")) != INDEX_NONE)
286                     Записывает в OutExceptionCode значение SIGABRT
288                   Иначе
288                     Если (Buffer.Find(TEXT("SIGTRAP")) != INDEX_NONE)
290                       Записывает в OutExceptionCode значение SIGTRAP
292                     Иначе
292                       Если (Buffer.Find(TEXT("SIGUSR1")) != INDEX_NONE)
294                         Записывает в OutExceptionCode значение SIGUSR1
296                       Иначе
296                         Если (Buffer.Find(TEXT("SIGUSR2")) != INDEX_NONE)
298                           Записывает в OutExceptionCode значение SIGUSR2
300                         Иначе
300                           Если (Buffer.IsNumeric())
302                             Записывает в Found значение swscanf(TCHAR_TO_WCHAR(*Buffer), WTEXT("%u"), &OutExceptionCode)
304                           Иначе
306                             Вызывает UE_LOGF(LogCrashDebugHelper, Warning, "Unrecognized exception code: %ls", *Buffer)
307                             Записывает в OutExceptionCode значение SIGUSR1
311 Возвращает Found
```

<a id="sym-939495"></a>

## ParseCrashedThread

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 314 · function

```
int32 ParseCrashedThread(TCHAR const * CrashLog,uint32 & OutThreadNumber)
```

AST · строки 314–323

```
316 Объявляет — int32 Found = 0;
317 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Crashed Thread:"));
318 Если (Line)
320   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(Line), WTEXT("%*s %*s %u"), &OutThreadNumber)
322 Возвращает Found
```

<a id="sym-939496"></a>

## ParseProcessID

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 325 · function

```
int32 ParseProcessID(TCHAR const * CrashLog,uint32 & OutPID)
```

AST · строки 325–334

```
327 Объявляет — int32 Found = 0;
328 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Process:"));
329 Если (Line)
331   Записывает в Found значение swscanf(TCHAR_TO_WCHAR(Line), WTEXT("%*s %*s [%u]"), &OutPID)
333 Возвращает Found
```

<a id="sym-939497"></a>

## FindThreadStack

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 336 · function

```
TCHAR const * FindThreadStack(TCHAR const * CrashLog,uint32 const ThreadNumber)
```

AST · строки 336–348

```
338 Объявляет — int32 Found = 0;
339 Объявляет — FString Format = FString::Printf(TEXT("Thread %u"), ThreadNumber);
340 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, *Format);
341 Если (Line)
343   Записывает в Line значение FCStringWide::Strchr(Line, TEXT('\n'))
344   Вызывает check(Line)
345   Обновляет Line операцией += с 1
347 Возвращает Line
```

<a id="sym-939498"></a>

## FindCrashedThreadStack

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 350 · function

```
TCHAR const * FindCrashedThreadStack(TCHAR const * CrashLog)
```

AST · строки 350–360

```
352 Объявляет — TCHAR const* Line = nullptr;
353 Объявляет — uint32 ThreadNumber = 0;
354 Объявляет — int32 Found = ParseCrashedThread(CrashLog, ThreadNumber);
355 Если (Found)
357   Записывает в Line значение FindThreadStack(CrashLog, ThreadNumber)
359 Возвращает Line
```

<a id="sym-939499"></a>

## ParseThreadStackLine

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 362 · function

```
int32 ParseThreadStackLine(TCHAR const * StackLine,FString & OutModuleName,uint64 & OutProgramCounter,FString & OutFunctionName,FString & OutFileName,int32 & OutLineNumber)
```

AST · строки 362–419

```
364 Объявляет — wchar_t RawModuleName[257];
365 Объявляет — wchar_t RawFunctionName[1025];
366 Объявляет — wchar_t RawFileName[257];
368 Объявляет — int32 Found = swscanf(TCHAR_TO_WCHAR(StackLine), WTEXT("%*d %256ls 0x%lx"), RawModuleName, &OutProgramCounter);
369 Если (Found == 2)
371   Объявляет — uint64 FunctionAddress = 0;
372   Объявляет — uint32 FunctionOffset = 0;
373   Если (swscanf(TCHAR_TO_WCHAR(StackLine), WTEXT("%*d %*ls %*lx 0x%lx + %d"), &FunctionAddress, &FunctionOffset) == 0)
375     Обновляет Found операцией += с swscanf(TCHAR_TO_WCHAR(StackLine), WTEXT("%*d %*ls %*lx %1024ls + %*d (%256ls:%d)"), RawFunctionName, RawFileName, &OutLineNumber)
379 Выбор ветви — switch(Found)
381   Ветка 5
382   Ветка 4
384     Записывает в OutFileName значение WCHAR_TO_TCHAR(RawFileName)
386   Ветка 3
388     Объявляет — int32 Status = -1;
389     Объявляет — FString FunctionName = FString(WCHAR_TO_TCHAR(RawFunctionName));
390     Объявляет — ANSICHAR* DemangledName = abi::__cxa_demangle(TCHAR_TO_UTF8(*FunctionName), nullptr, nullptr, &Status);
391     Если (DemangledName && Status == 0)
394       Записывает в OutFunctionName значение FString::Printf(TEXT("%ls "), UTF8_TO_TCHAR(DemangledName))
396     Иначе
396       Если (FCStringWide::Strlen(*FunctionName) > 0 && FCStringWide::Strchr(*FunctionName, ']'))
399         Записывает в OutFunctionName значение FString::Printf(TEXT("%ls "), *FunctionName)
401       Иначе
401         Если (FCStringWide::Strlen(*FunctionName) > 0)
404           Записывает в OutFunctionName значение FString::Printf(TEXT("%ls() "), *FunctionName)
407   Ветка 2
408   Ветка 1
410     Записывает в OutModuleName значение WCHAR_TO_TCHAR(RawModuleName)
412   Ветка default
414     Выходит из ближайшего цикла или switch — break;
418 Возвращает Found
```

<a id="sym-939500"></a>

## SymboliseStackInfo

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 421 · function

```
int32 SymboliseStackInfo(FPlatformSymbolDatabaseSet & SymbolCache,TArray<FCrashModuleInfo> const & ModuleInfo,FString ModuleName,FString Architecture,uint64 const ProgramCounter,FString & OutFunctionName,FString & OutFileName,int32 & OutLineNumber)
```

AST · строки 421–466

```
423 Объявляет — FProgramCounterSymbolInfo Info;
424 Объявляет — int32 ValuesSymbolised = 0;
426 Объявляет — FCrashModuleInfo Module;
427 Перебор — for (auto Iterator : ModuleInfo)
429   Если (Iterator.Name.EndsWith(ModuleName))
431     Записывает в Module значение Iterator
432     Выходит из ближайшего цикла или switch — break;
436 Объявляет — FApplePlatformSymbolDatabase* Db = SymbolCache.Find(Module.Report);
437 Если (!Db)
439   Объявляет — FApplePlatformSymbolDatabase Database;
440   Если (FPlatformSymbolication::LoadSymbolDatabaseForBinary(TEXT(""), Module.Name, Module.Report, Architecture, Database))
442     Вызывает SymbolCache.Add(Database)
443     Записывает в Db значение SymbolCache.Find(Module.Report)
446 Если ((Module.Name.Len() > 0) && Db && FPlatformSymbolication::SymbolInfoForStrippedSymbol(*Db, ProgramCounter, Module.BaseOfImage, Module.Report, Info))
448   Если (FCStringAnsi::Strlen(Info.FunctionName) > 0)
450     Записывает в OutFunctionName значение Info.FunctionName
451     Операция — ValuesSymbolised++
453   Если (ValuesSymbolised == 1 && FCStringAnsi::Strlen(Info.Filename) > 0)
455     Записывает в OutFileName значение Info.Filename
456     Операция — ValuesSymbolised++
458   Если (ValuesSymbolised == 2 && Info.LineNumber > 0)
460     Записывает в OutLineNumber значение Info.LineNumber
461     Операция — ValuesSymbolised++
465 Возвращает ValuesSymbolised
```

<a id="sym-939501"></a>

## FindModules

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 468 · function

```
TCHAR const * FindModules(TCHAR const * CrashLog)
```

AST · строки 468–478

```
470 Объявляет — TCHAR const* Line = FCStringWide::Strstr(CrashLog, TEXT("Binary Images:"));
471 Если (Line)
473   Записывает в Line значение FCStringWide::Strchr(Line, TEXT('\n'))
474   Вызывает check(Line)
475   Обновляет Line операцией += с 1
477 Возвращает Line
```

<a id="sym-939502"></a>

## ParseModuleVersion

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 480 · function

```
int32 ParseModuleVersion(TCHAR const * Version,uint16 & OutMajor,uint16 & OutMinor,uint16 & OutPatch,uint16 & OutBuild)
```

AST · строки 480–493

```
482 Записывает в OutMajor значение OutMinor = OutPatch = OutBuild = 0
483 Объявляет — int32 Found = swscanf(TCHAR_TO_WCHAR(Version), WTEXT("%hu.%hu.%hu"), &OutMajor, &OutMinor, &OutPatch);
484 Объявляет — TCHAR const* CurrentStart = FCStringWide::Strchr(Version, TEXT('-'));
485 Если (CurrentStart)
487   Объявляет — int32 Components[3] = {0, 0, 0};
488   Объявляет — int32 Result = swscanf(TCHAR_TO_WCHAR(CurrentStart), WTEXT("%*ls %d.%d.%d"), &Components[0], &Components[1], &Components[2]);
489   Записывает в OutBuild значение (uint16)(Components[0] * 10000) + (Components[1] * 100) + (Components[2])
490   Записывает в Found значение 4
492 Возвращает Found
```

<a id="sym-939503"></a>

## ParseModuleLine

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 495 · function

```
bool ParseModuleLine(TCHAR const * ModuleLine,FCrashModuleInfo & OutModule)
```

AST · строки 495–564

```
497 Объявляет — bool bOK = false;
498 Объявляет — wchar_t RawModuleName[257] = {0};
499 Объявляет — uint64 ModuleBase = 0;
500 Объявляет — uint64 ModuleEnd = 0;
502 Объявляет — int32 Found = swscanf(TCHAR_TO_WCHAR(ModuleLine), WTEXT("%lx %*ls %lx %256ls"), &ModuleBase, &ModuleEnd, RawModuleName);
503 Выбор ветви — switch (Found)
505   Ветка 3
507     Объявляет — TCHAR const* VersionStart = FCStringWide::Strchr(ModuleLine, TEXT('('));
508     Объявляет — TCHAR const* VersionEnd = FCStringWide::Strchr(ModuleLine, TEXT(')'));
509     Если (VersionStart && VersionEnd)
511       Операция — ++VersionStart
512       Обновляет Found операцией += с ParseModuleVersion(VersionStart, OutModule.Major, OutModule.Minor, OutModule.Patch, OutModule.Revision)
515     Объявляет — TCHAR const* UUIDStart = FCStringWide::Strchr(ModuleLine, TEXT('<'));
516     Объявляет — TCHAR const* UUIDEnd = FCStringWide::Strchr(ModuleLine, TEXT('>'));
517     Если (UUIDStart && UUIDEnd)
519       Операция — ++UUIDStart
520       Объявляет — int32 Length = FMath::Min(64, (int32)((uintptr_t)(UUIDEnd - UUIDStart)));
521       Вызывает OutModule.Report.Append(UUIDStart, Length)
522       Если (!OutModule.Report.Contains(TEXT("-")))
524         Вызывает OutModule.Report.InsertAt(8, TEXT('-'))
525         Вызывает OutModule.Report.InsertAt(13, TEXT('-'))
526         Вызывает OutModule.Report.InsertAt(18, TEXT('-'))
527         Вызывает OutModule.Report.InsertAt(23, TEXT('-'))
529       Записывает в OutModule.Report значение OutModule.Report.ToUpper()
530       Операция — Found++
533     Объявляет — TCHAR const* Path = FCStringWide::Strchr(ModuleLine, TEXT('/'));
534     Если (Path)
536       Объявляет — TCHAR const* End = FCStringWide::Strchr(Path, TEXT('\r'));
537       Если (!End)
539         Записывает в End значение FCStringWide::Strchr(Path, TEXT('\n'))
541       Вызывает check(End)
543       Объявляет — int32 Length = FMath::Min(PATH_MAX, (int32)((uintptr_t)(End - Path)));
544       Вызывает OutModule.Name.Append(Path, Length)
545       Операция — Found++
546       Записывает в bOK значение true
549   Ветка 2
551     Записывает в OutModule.SizeOfImage значение (ModuleBase - ModuleEnd)
553   Ветка 1
555     Записывает в OutModule.BaseOfImage значение ModuleBase
556     Выходит из ближайшего цикла или switch — break;
558   Ветка default
560     Выходит из ближайшего цикла или switch — break;
563 Возвращает bOK
```

<a id="sym-939504"></a>

## FCrashDebugHelperMac::FCrashDebugHelperMac

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 566 · function

```
FCrashDebugHelperMac::FCrashDebugHelperMac()
```

AST · строки 566–568

```
567 Пустое тело функции.
```

<a id="sym-939505"></a>

## FCrashDebugHelperMac::~FCrashDebugHelperMac

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 570 · function

```
FCrashDebugHelperMac::~FCrashDebugHelperMac()
```

AST · строки 570–572

```
571 Пустое тело функции.
```

<a id="sym-939506"></a>

## FCrashDebugHelperMac::ParseCrashDump

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 574 · function

```
bool FCrashDebugHelperMac::ParseCrashDump(const FString & InCrashDumpName,FCrashDebugInfo & OutCrashDebugInfo)
```

AST с фрагментами · строки 574–638

```
576 Операция — SCOPED_AUTORELEASE_POOL
578 Если (bInitialized == false)
580   Вызывает UE_LOGF(LogCrashDebugHelper, Warning, "ParseCrashDump: CrashDebugHelper not initialized")
581   Возвращает false
584 Объявляет — FString CrashDump;
586 Объявляет — NSString* CrashDumpPath = InCrashDumpName.GetNSString();
587 Объявляет — NSError* Error = nil;
588 Объявляет — NSData* Data = [NSData dataWithContentsOfFile: CrashDumpPath options: NSMappedRead error: &Error];
589 Если (Data && !Error)
591   Объявляет — PLCrashReport* CrashLog = [[PLCrashReport alloc] initWithData: Data error: &Error]; if(CrashLog && !Error) { NSString* Report = [PLCrashReportTextFormatter stringValueForCrashReport: CrashLog withTextFormat: PLCrashReportTextFormatiOS]; CrashDump = FString(Report);
598   Вызывает FFileHelper::SaveStringToFile(CrashDump, *InCrashDumpName)
600 Фрагмент с неоднозначным синтаксисом — [CrashLog release]
600 Операция — ;
```

<a id="sym-939507"></a>

## FCrashDebugHelperMac::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.cpp, строка 640 · function

```
bool FCrashDebugHelperMac::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

AST с фрагментами · строки 640–848

```
642 Объявляет — bool bOK = false;
644 Объявляет — FString CrashDump;
647 Объявляет — NSString* CrashDumpPath = InCrashDumpName.GetNSString();
648 Объявляет — NSError* Error = nil;
649 Объявляет — NSData* Data = [NSData dataWithContentsOfFile: CrashDumpPath options: NSMappedRead error: &Error];
650 Если (Data && !Error)
652   Фрагмент с неоднозначным синтаксисом — PLCrashReport* CrashLog = [[PLCrashReport alloc] initWithData: Data error: &Error];
653   Если (CrashLog && !Error)
655     Объявляет — NSString* Report = [PLCrashReportTextFormatter stringValueForCrashReport: CrashLog withTextFormat: PLCrashReportTextFormatiOS]; CrashDump = FString(Report);
659     Вызывает FFileHelper::SaveStringToFile(CrashDump, *InCrashDumpName)
661   Фрагмент с неоднозначным синтаксисом — [CrashLog release]
661   Операция — ;
665 Если ( !CrashDump.IsEmpty() || FFileHelper::LoadFileToString( CrashDump, *InCrashDumpName ) )
667   Объявляет — int32 ReportVersion = 0;
668   Объявляет — int32 Result = ParseReportVersion(*CrashDump, ReportVersion);
669   Если (Result == 1 && (ReportVersion == 11 || ReportVersion == 104))
671     Объявляет — FString Error;
672     Объявляет — FString ModulePath;
673     Объявляет — FString ModuleName;
674     Объявляет — FString FunctionName;
675     Объявляет — FString FileName;
676     Объявляет — FString Branch;
677     Объявляет — FString Model;
678     Объявляет — FString Gpu;
680     Объявляет — uint64 ProgramCounter = 0;
681     Объявляет — int32 Major = 0;
682     Объявляет — int32 Minor = 0;
683     Объявляет — int32 Build = 0;
684     Объявляет — int32 CLNumber = 0;
685     Объявляет — int32 LineNumber = 0;
685     Операция — ;
687     Записывает в Result значение ParseVersion(*CrashDump, Major, Minor, Build, CLNumber, Branch)
688     Если (Result >= 3)
690       Записывает в CrashInfo.EngineVersion значение FEngineVersion(Major, Minor, Build, CLNumber, Branch).ToString()
693     Если (Result >= 4)
695       Записывает в CrashInfo.BuiltFromCL значение CLNumber
698     Если (Result == 5 && Branch.Len() > 0)
700       Записывает в CrashInfo.LabelName значение Branch
703     Записывает в Result значение ParseOS(*CrashDump, CrashInfo.SystemInfo.OSMajor, CrashInfo.SystemInfo.OSMinor, CrashInfo.SystemInfo.OSBuild, CrashInfo.SystemInfo.OSRevision)
704     Вызывает check(Result == 4)
706     Записывает в CrashInfo.SystemInfo.ProcessorArchitecture значение PA_X64
708     Вызывает ParseModel(*CrashDump, Model, CrashInfo.SystemInfo.ProcessorCount)
709     Вызывает ParseGraphics(*CrashDump, Gpu)
710     Записывает в CrashInfo.SystemInfo.Report значение Model + Gpu
712     Записывает в Result значение ParseError(*CrashDump, CrashInfo.Exception.ExceptionString)
713     Вызывает check(Result == 1)
715     Записывает в Result значение ParseProcessID(*CrashDump, CrashInfo.Exception.ProcessId)
716     Вызывает check(Result == 1)
718     Записывает в Result значение ParseCrashedThread(*CrashDump, CrashInfo.Exception.ThreadId)
719     Вызывает check(Result == 1)
721     Записывает в Result значение ParseExceptionCode(*CrashDump, CrashInfo.Exception.Code)
722     Вызывает check(Result == 1)
724     Объявляет — FString Architecture;
725     Записывает в Result значение ParseArchitecture(*CrashDump, Architecture)
726     Вызывает check(Result == 1)
728     Объявляет — FCrashThreadInfo ThreadInfo;
729     Записывает в ThreadInfo.ThreadId значение CrashInfo.Exception.ThreadId
730     Записывает в ThreadInfo.SuspendCount значение 0
733     Объявляет — TCHAR const* ModuleLine = FindModules(*CrashDump);
734     Цикл с условием — while(ModuleLine)
736       Объявляет — FCrashModuleInfo Module;
737       Если (ParseModuleLine(ModuleLine, Module))
739         Вызывает CrashInfo.Modules.Push(Module)
740         Вызывает CrashInfo.ModuleNames.Push(FPaths::GetBaseFilename(Module.Name))
742         Записывает в ModuleLine значение FCStringWide::Strchr(ModuleLine, TEXT('\n'))
743         Вызывает check(ModuleLine)
744         Обновляет ModuleLine операцией += с 1
746       Иначе
748         Записывает в ModuleLine значение nullptr
753     Объявляет — FPlatformSymbolDatabaseSet SymbolCache;
755     Объявляет — bool bIsCrashLocation = true;
756     Объявляет — TCHAR const* ThreadStackLine = FindCrashedThreadStack(*CrashDump);
757     Объявляет — uint32 Index = 0;
758     Цикл с условием — while(ThreadStackLine)
760       Если (CrashInfo.Exception.Code == SIGTRAP)
763         Если (Index < 3)
765           Записывает в ThreadStackLine значение FCStringWide::Strchr(ThreadStackLine, TEXT('\n'))
766           Если (ThreadStackLine)
768             Обновляет ThreadStackLine операцией += с 1
770           Операция — ++Index
771           Переходит к следующей итерации — continue;
775         Записывает в bIsCrashLocation значение (Index == 5)
778       Записывает в Result значение ParseThreadStackLine(ThreadStackLine, ModuleName, ProgramCounter, FunctionName, FileName, LineNumber)
781       Если (Result > 1 && Result < 4)
784         Обновляет Result операцией += с SymboliseStackInfo(SymbolCache, CrashInfo.Modules, ModuleName, Architecture, ProgramCounter, FunctionName, FileName, LineNumber)
788       Выбор ветви — switch (Result)
790         Ветка 2
791           Вызывает CrashInfo.Exception.CallStackString.Push( FString::Printf( TEXT( "Unknown() Address = 0x%lx (filename not found) [in %s]" ), ProgramCounter, *ModuleName ) )
792           Вызывает ThreadInfo.CallStack.Push(ProgramCounter)
794           Записывает в ThreadStackLine значение FCStringWide::Strchr(ThreadStackLine, TEXT('\n'))
795           Вызывает check(ThreadStackLine)
796           Обновляет ThreadStackLine операцией += с 1
797           Выходит из ближайшего цикла или switch — break;
799         Ветка 3
800         Ветка 4
801           Вызывает CrashInfo.Exception.CallStackString.Push( FString::Printf( TEXT( "%s Address = 0x%lx (filename not found) [in %s]" ), *FunctionName, ProgramCounter, *ModuleName ) )
802           Вызывает ThreadInfo.CallStack.Push(ProgramCounter)
804           Записывает в ThreadStackLine значение FCStringWide::Strchr(ThreadStackLine, TEXT('\n'))
805           Вызывает check(ThreadStackLine)
806           Обновляет ThreadStackLine операцией += с 1
807           Выходит из ближайшего цикла или switch — break;
809         Ветка 5
810         Ветка 6
811           Если (bIsCrashLocation)
813             Если ( FileName.Len() > 0 && LineNumber > 0 )
816               Записывает в CrashInfo.SourceFile значение ExtractRelativePath( TEXT( "source" ), *FileName )
817               Записывает в CrashInfo.SourceLineNumber значение LineNumber
820               Вызывает AddSourceToReport()
824           Вызывает CrashInfo.Exception.CallStackString.Push( FString::Printf( TEXT( "%s Address = 0x%lx [%s, line %d] [in %s]" ), *FunctionName, ProgramCounter, *FileName, LineNumber, *ModuleName ) )
825           Вызывает ThreadInfo.CallStack.Push(ProgramCounter)
827           Записывает в ThreadStackLine значение FCStringWide::Strchr(ThreadStackLine, TEXT('\n'))
828           Вызывает check(ThreadStackLine)
829           Обновляет ThreadStackLine операцией += с 1
830           Выходит из ближайшего цикла или switch — break;
832         Ветка default
833           Записывает в ThreadStackLine значение nullptr
834           Выходит из ближайшего цикла или switch — break;
837       Операция — ++Index
838       Записывает в bIsCrashLocation значение false
841     Вызывает CrashInfo.Threads.Push(ThreadInfo)
843     Записывает в bOK значение true
847 Возвращает bOK
```

<a id="sym-939508"></a>

## FCrashDebugHelperMac::FCrashDebugHelperMac

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.h, строка 10 · prototype

```
FCrashDebugHelperMac::FCrashDebugHelperMac()
```

[Разбор связанной реализации](symbols-0940.md#sym-939504)

<a id="sym-939509"></a>

## FCrashDebugHelperMac::~FCrashDebugHelperMac

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.h, строка 11 · prototype

```
FCrashDebugHelperMac::~FCrashDebugHelperMac()
```

[Разбор связанной реализации](symbols-0940.md#sym-939505)

<a id="sym-939510"></a>

## FCrashDebugHelperMac::ParseCrashDump

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.h, строка 21 · prototype

```
bool FCrashDebugHelperMac::ParseCrashDump(const FString & InCrashDumpName,FCrashDebugInfo & OutCrashDebugInfo)
```

[Разбор связанной реализации](symbols-0940.md#sym-939506)

Комментарий исходника

```
Parse the given crash dump, determining EngineVersion of the build that produced it - if possible. 

@param	InCrashDumpName		The crash dump file to process
@param	OutCrashDebugInfo	The crash dump info extracted from the file

@return	bool				true if successful, false if not
```

<a id="sym-939511"></a>

## FCrashDebugHelperMac::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/Mac/CrashDebugHelperMac.h, строка 31 · prototype

```
bool FCrashDebugHelperMac::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939507)

Комментарий исходника

```
Parse the given crash dump, and generate a report. 

@param	InCrashDumpName		The crash dump file to process

@return	bool				true if successful, false if not
```

<a id="sym-939512"></a>

## FCrashDebugHelperWindows::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/Windows/CrashDebugHelperWindows.cpp, строка 14 · function

```
bool FCrashDebugHelperWindows::CreateMinidumpDiagnosticReport(const FString & InCrashDumpFilename)
```

AST · строки 14–67

```
16 Объявляет — FWindowsPlatformStackWalkExt WindowsStackWalkExt( CrashInfo );
18 Объявляет — const bool bReady = WindowsStackWalkExt.InitStackWalking();
20 Объявляет — bool bResult = false;
21 Если ( bReady && WindowsStackWalkExt.OpenDumpFile( InCrashDumpFilename ) )
23   Если (CrashInfo.BuiltFromCL != FCrashInfo::INVALID_CHANGELIST)
26     Объявляет — FCrashModuleInfo ExeFileVersion;
27     Вызывает WindowsStackWalkExt.GetExeFileVersionAndModuleList(ExeFileVersion)
30     Вызывает WindowsStackWalkExt.InitSymbols()
33     Вызывает WindowsStackWalkExt.SetSymbolPathsFromModules()
36     Вызывает WindowsStackWalkExt.GetModuleInfoDetailed()
39     Вызывает WindowsStackWalkExt.GetSystemInfo()
42     Вызывает WindowsStackWalkExt.GetThreadInfo()
45     Вызывает WindowsStackWalkExt.GetExceptionInfo()
48     Вызывает WindowsStackWalkExt.GetCallstacks()
51     Вызывает AddSourceToReport()
54     Записывает в bResult значение true
56   Иначе
58     Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "Invalid built from changelist" )
61 Иначе
63   Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "Failed to open crash dump file: %ls", *InCrashDumpFilename )
66 Возвращает bResult
```

<a id="sym-939513"></a>

## FCrashDebugHelperWindows::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Private/Windows/CrashDebugHelperWindows.h, строка 17 · prototype

```
bool FCrashDebugHelperWindows::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939512)

Комментарий исходника

```
Parse the given crash dump, and generate a report. 

@param	InCrashDumpName		The crash dump file to process

@return	bool				true if successful, false if not
```

<a id="sym-939514"></a>

## FWindowsPlatformStackWalkExt::FWindowsPlatformStackWalkExt

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 35 · function

```
FWindowsPlatformStackWalkExt::FWindowsPlatformStackWalkExt(FCrashInfo & InCrashInfo)
```

AST · строки 35–37

```
36 Инициализирует — : CrashInfo( InCrashInfo )
37 Пустое тело функции.
```

<a id="sym-939515"></a>

## FWindowsPlatformStackWalkExt::~FWindowsPlatformStackWalkExt

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 39 · function

```
FWindowsPlatformStackWalkExt::~FWindowsPlatformStackWalkExt()
```

Передаёт управление ShutdownStackWalking без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает ShutdownStackWalking()
```

<a id="sym-939516"></a>

## FWindowsPlatformStackWalkExt::InitStackWalking

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 44 · function

```
bool FWindowsPlatformStackWalkExt::InitStackWalking()
```

AST · строки 44–58

```
46 Если (!FWindowsPlatformMisc::CoInitialize())
48   Возвращает false
51 Вызывает check( DebugCreate( __uuidof( IDebugClient5 ), ( void** )&Client ) == S_OK )
53 Вызывает check( Client->QueryInterface( __uuidof( IDebugControl4 ), ( void** )&Control ) == S_OK )
54 Вызывает check( Client->QueryInterface( __uuidof( IDebugSymbols3 ), ( void** )&Symbol ) == S_OK )
55 Вызывает check( Client->QueryInterface( __uuidof( IDebugAdvanced3 ), ( void** )&Advanced ) == S_OK )
57 Возвращает true
```

<a id="sym-939517"></a>

## FWindowsPlatformStackWalkExt::ShutdownStackWalking

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 60 · function

```
void FWindowsPlatformStackWalkExt::ShutdownStackWalking()
```

AST · строки 60–69

```
62 Вызывает Advanced->Release()
63 Вызывает Symbol->Release()
64 Вызывает Control->Release()
66 Вызывает Client->Release()
68 Вызывает FWindowsPlatformMisc::CoUninitialize()
```

<a id="sym-939518"></a>

## FWindowsPlatformStackWalkExt::InitSymbols

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 74 · function

```
void FWindowsPlatformStackWalkExt::InitSymbols()
```

AST · строки 74–96

```
76 Объявляет — ULONG SymOpts = 0;
79 Обновляет SymOpts операцией |= с SYMOPT_LOAD_LINES
80 Обновляет SymOpts операцией |= с SYMOPT_OMAP_FIND_NEAREST
82 Обновляет SymOpts операцией |= с SYMOPT_FAIL_CRITICAL_ERRORS
84 Обновляет SymOpts операцией |= с SYMOPT_DEFERRED_LOADS
86 Обновляет SymOpts операцией |= с SYMOPT_EXACT_SYMBOLS
88 Обновляет SymOpts операцией |= с SYMOPT_UNDNAME
90 Ветка препроцессора — #ifdef _DEBUG
92   Обновляет SymOpts операцией |= с SYMOPT_DEBUG
95 Вызывает Symbol->SetSymbolOptions( SymOpts )
```

<a id="sym-939519"></a>

## FWindowsPlatformStackWalkExt::ExtractRelativePath

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 98 · function

```
FString FWindowsPlatformStackWalkExt::ExtractRelativePath(const TCHAR * BaseName,TCHAR * FullName)
```

AST · строки 98–127

```
100 Объявляет — FString FullPath = FString( FullName ).ToLower();
101 Вызывает FullPath.ReplaceInline( TEXT( "\\" ), TEXT( "/" ) )
103 Объявляет — TArray<FString> Components;
104 Объявляет — int32 Count = FullPath.ParseIntoArray( Components, TEXT( "/" ), true );
105 Записывает в FullPath значение TEXT( "" )
107 Цикл — for( int32 Index = 0; Index < Count; Index++ )
109   Если ( Components[Index] == BaseName )
111     Если ( Index > 0 )
113       Цикл — for( int32 Inner = Index - 1; Inner < Count; Inner++ )
115         Обновляет FullPath операцией += с Components[Inner]
116         Если ( Inner < Count - 1 )
118           Обновляет FullPath операцией += с TEXT( "/" )
122     Выходит из ближайшего цикла или switch — break;
126 Возвращает FullPath
```

<a id="sym-939520"></a>

## FWindowsPlatformStackWalkExt::GetExeFileVersionAndModuleList

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 129 · function

```
void FWindowsPlatformStackWalkExt::GetExeFileVersionAndModuleList(FCrashModuleInfo & out_ExeFileVersion)
```

AST · строки 129–181

```
132 Объявляет — ULONG LoadedModuleCount = 0;
133 Объявляет — ULONG UnloadedModuleCount = 0;
134 Вызывает Symbol->GetNumberModules( &LoadedModuleCount, &UnloadedModuleCount )
136 Вызывает UE_LOGF( LogCrashDebugHelper, Log, "Modules loaded: %i, unloaded: %i", LoadedModuleCount, UnloadedModuleCount )
139 Объявляет — int ExecutableIndex = -1;
140 Цикл — for( uint32 ModuleIndex = 0; ModuleIndex < LoadedModuleCount; ModuleIndex++ )
142   Объявляет — ULONG64 ModuleBase = 0;
143   Вызывает Symbol->GetModuleByIndex( ModuleIndex, &ModuleBase )
146   Объявляет — TCHAR ModuleName[MAX_PATH] = {0};
147   Вызывает Symbol->GetModuleNameStringWide( DEBUG_MODNAME_IMAGE, ModuleIndex, ModuleBase, ModuleName, MAX_PATH, NULL )
149   Объявляет — const FString RelativeModuleName = ExtractRelativePath( TEXT( "binaries" ), ModuleName );
151   Если (RelativeModuleName.Len() > 0 && RelativeModuleName.EndsWith( TEXT( ".exe" ) ))
153     Записывает в ExecutableIndex значение ModuleIndex
157   Если (RelativeModuleName.Len() > 0)
159     Вызывает CrashInfo.ModuleNames.Add( ModuleName )
161   Иначе
163     Вызывает SystemModuleNames.Add(ModuleName)
168 Если ( ExecutableIndex > -1 )
170   Объявляет — VS_FIXEDFILEINFO VersionInfo = {0};
171   Вызывает Symbol->GetModuleVersionInformationWide( ExecutableIndex, 0, TEXT( "\\" ), &VersionInfo, sizeof( VS_FIXEDFILEINFO ), NULL )
173   Записывает в out_ExeFileVersion.Major значение HIWORD( VersionInfo.dwProductVersionMS )
174   Записывает в out_ExeFileVersion.Minor значение LOWORD( VersionInfo.dwProductVersionMS )
175   Записывает в out_ExeFileVersion.Patch значение HIWORD( VersionInfo.dwProductVersionLS )
177 Иначе
179   Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "Unable to locate the executable" )
```

<a id="sym-939521"></a>

## FWindowsPlatformStackWalkExt::SetSymbolPathsFromModules

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 183 · function

```
void FWindowsPlatformStackWalkExt::SetSymbolPathsFromModules()
```

AST · строки 183–290

```
185 Объявляет — FString CombinedPath = TEXT( "" );
189 Объявляет — FString DebugSymbols;
190 Если (FParse::Value(FCommandLine::Get(), TEXT("DebugSymbols="), DebugSymbols))
192   Обновляет CombinedPath операцией += с TEXT("SRV*")
193   Обновляет CombinedPath операцией += с DebugSymbols
194   Обновляет CombinedPath операцией += с TEXT(";")
198 Объявляет — TSet<FString> SymbolPaths;
199 Перебор — for (const FString& Filename : CrashInfo.ModuleNames)
201   Объявляет — const FString Path = FPaths::GetPath(Filename);
202   Если (Path.Len() > 0)
204     Вызывает SymbolPaths.Add(Path)
208 Перебор — for (const FString& SymbolPath : SymbolPaths)
210   Обновляет CombinedPath операцией += с SymbolPath
211   Обновляет CombinedPath операцией += с TEXT(";")
214 Ветка препроцессора — #if ALLOW_UNREAL_ACCESS_TO_NT_SYMBOL_PATH
215   Объявляет — FString SymbolPathEnvironmentVariable = FPlatformMisc::GetEnvironmentVariable(L"_NT_SYMBOL_PATH");
216   Если (!SymbolPathEnvironmentVariable.IsEmpty())
218     Обновляет CombinedPath операцией += с SymbolPathEnvironmentVariable
219     Обновляет CombinedPath операцией += с ";"
224 Объявляет — TSet<FString> ImagePathSet;
225 Объявляет — FString ImagePathnames(CombinedPath);
226 Перебор — for (const FString& SysImagePathname : SystemModuleNames)
228   Объявляет — FString Path = FPaths::GetPath(SysImagePathname);
229   Если (Path.Len() > 0)
231     Вызывает ImagePathSet.Add(Path)
235 Перебор — for (const FString& SysImgPath : ImagePathSet)
237   Обновляет ImagePathnames операцией += с SysImgPath
238   Обновляет ImagePathnames операцией += с TEXT(";")
242 Вызывает Symbol->SetImagePathWide( *ImagePathnames )
243 Вызывает Symbol->SetSymbolPathWide( *CombinedPath )
246 Если ( FParse::Param( FCommandLine::Get(), TEXT( "SyncMicrosoftSymbols" ) ) )
248   Объявляет — FString BinariesDir = FString(FPlatformProcess::BaseDir());
249   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY && !PLATFORM_WINDOWS_ARM64EC
250     Записывает в BinariesDir значение FPaths::Combine(BinariesDir, TEXT("arm64"))
252   Если ( !FPaths::FileExists( FPaths::Combine(*BinariesDir, TEXT("symsrv.dll")) ) )
254     Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "Error: symsrv.dll was not detected in: %ls. Microsoft symbols will not be downloaded!", *BinariesDir )
256   Если ( !FPaths::FileExists( FPaths::Combine(*BinariesDir, TEXT("symsrv.yes")) ) )
258     Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "symsrv.yes was not detected in: %ls. This will cause a popup to confirm the license.", *BinariesDir )
260   Если ( !FPaths::FileExists( FPaths::Combine(*BinariesDir, TEXT("dbghelp.dll")) ) )
262     Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "Error: dbghelp.dll was not detected in: %ls. Microsoft symbols will not be downloaded!", *BinariesDir )
265   Вызывает Symbol->AppendImagePathWide( TEXT( "SRV*..\\..\\Intermediate\\SymbolCache*http://msdl.microsoft.com/download/symbols" ) )
266   Вызывает Symbol->AppendSymbolPathWide( TEXT( "SRV*..\\..\\Intermediate\\SymbolCache*http://msdl.microsoft.com/download/symbols" ) )
269 Объявляет — TCHAR SymbolPath[16384 * 2] = { 0 };
271 Вызывает Symbol->GetSymbolPathWide( SymbolPath, UE_ARRAY_COUNT(SymbolPath), NULL )
272 Объявляет — TArray<FString> SymbolPaths;
273 Вызывает FString( SymbolPath ).ParseIntoArray(SymbolPaths, TEXT(";"), true )
275 Вызывает UE_LOGF( LogCrashDebugHelper, Log, "Symbol paths" )
276 Перебор — for( const auto& It : SymbolPaths )
278   Вызывает UE_LOGF( LogCrashDebugHelper, Log, "    %ls", *It )
281 Вызывает Symbol->GetImagePathWide( SymbolPath, UE_ARRAY_COUNT( SymbolPath ), NULL )
282 Объявляет — TArray<FString> ImagePaths;
283 Вызывает FString( SymbolPath ).ParseIntoArray( ImagePaths, TEXT( ";" ), true )
285 Вызывает UE_LOGF( LogCrashDebugHelper, Log, "Image paths" )
286 Перебор — for( const auto& It : ImagePaths )
288   Вызывает UE_LOGF( LogCrashDebugHelper, Log, "    %ls", *It )
```

<a id="sym-939522"></a>

## FSortModulesByName::operator ()

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 296 · function

```
bool FSortModulesByName::operator ()(const FCrashModuleInfo & A,const FCrashModuleInfo & B) const
```

AST · строки 296–311

```
298 Если ( A.Extension == TEXT( ".exe" ) )
300   Возвращает true
303 Если ( A.Extension != B.Extension )
306   Возвращает ( A.Extension > B.Extension )
310 Возвращает ( A.Name < B.Name )
```

<a id="sym-939523"></a>

## FWindowsPlatformStackWalkExt::GetModuleInfoDetailed

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 314 · function

```
void FWindowsPlatformStackWalkExt::GetModuleInfoDetailed()
```

AST · строки 314–369

```
317 Объявляет — ULONG LoadedModuleCount = 0;
318 Объявляет — ULONG UnloadedModuleCount = 0;
319 Вызывает Symbol->GetNumberModules( &LoadedModuleCount, &UnloadedModuleCount )
321 Вызывает CrashInfo.Modules.Empty( LoadedModuleCount )
322 Цикл — for( uint32 ModuleIndex = 0; ModuleIndex < LoadedModuleCount; ModuleIndex++ )
324   Объявляет — FCrashModuleInfo* CrashModule = new ( CrashInfo.Modules ) FCrashModuleInfo();
326   Объявляет — ULONG64 ModuleBase = 0;
327   Вызывает Symbol->GetModuleByIndex( ModuleIndex, &ModuleBase )
330   Объявляет — TCHAR ModuleName[MAX_PATH] = { 0 };
331   Вызывает Symbol->GetModuleNameStringWide( DEBUG_MODNAME_IMAGE, ModuleIndex, ModuleBase, ModuleName, MAX_PATH, NULL )
333   Объявляет — FString RelativeModuleName = ExtractRelativePath( TEXT( "binaries" ), ModuleName );
334   Если ( RelativeModuleName.Len() > 0 )
336     Записывает в CrashModule->Name значение RelativeModuleName
338   Иначе
340     Записывает в CrashModule->Name значение ModuleName
342   Записывает в CrashModule->Extension значение CrashModule->Name.Right( 4 ).ToLower()
343   Записывает в CrashModule->BaseOfImage значение ModuleBase
345   Объявляет — DEBUG_MODULE_PARAMETERS ModuleParameters = { 0 };
346   Вызывает Symbol->GetModuleParameters( 1, NULL, ModuleIndex, &ModuleParameters )
347   Записывает в CrashModule->SizeOfImage значение ModuleParameters.Size
349   Объявляет — VS_FIXEDFILEINFO VersionInfo = { 0 };
350   Вызывает Symbol->GetModuleVersionInformationWide( ModuleIndex, ModuleBase, TEXT( "\\" ), &VersionInfo, sizeof( VS_FIXEDFILEINFO ), NULL )
352   Записывает в CrashModule->Major значение HIWORD( VersionInfo.dwProductVersionMS )
353   Записывает в CrashModule->Minor значение LOWORD( VersionInfo.dwProductVersionMS )
354   Записывает в CrashModule->Patch значение HIWORD( VersionInfo.dwProductVersionLS )
355   Записывает в CrashModule->Revision значение LOWORD( VersionInfo.dwProductVersionLS )
368 Вызывает CrashInfo.Modules.Sort( FSortModulesByName() )
```

<a id="sym-939524"></a>

## FWindowsPlatformStackWalkExt::IsOffsetWithinModules

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 371 · function

```
bool FWindowsPlatformStackWalkExt::IsOffsetWithinModules(uint64 Offset)
```

AST · строки 371–383

```
373 Цикл — for( int ModuleIndex = 0; ModuleIndex < CrashInfo.Modules.Num(); ModuleIndex++ )
375   Объявляет — FCrashModuleInfo& CrashModule = CrashInfo.Modules[ModuleIndex];
376   Если ( Offset >= CrashModule.BaseOfImage && Offset < CrashModule.BaseOfImage + CrashModule.SizeOfImage )
378     Возвращает true
382 Возвращает false
```

<a id="sym-939525"></a>

## FWindowsPlatformStackWalkExt::GetSystemInfo

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 385 · function

```
void FWindowsPlatformStackWalkExt::GetSystemInfo()
```

AST · строки 385–428

```
387 Объявляет — FCrashSystemInfo& SystemInfo = CrashInfo.SystemInfo;
389 Объявляет — ULONG PlatformId = 0;
390 Объявляет — ULONG Major = 0;
391 Объявляет — ULONG Minor = 0;
392 Объявляет — ULONG Build = 0;
393 Объявляет — ULONG Revision = 0;
394 Вызывает Control->GetSystemVersionValues( &PlatformId, &Major, &Minor, &Build, &Revision )
396 Записывает в SystemInfo.OSMajor значение ( uint16 )Major
397 Записывает в SystemInfo.OSMinor значение ( uint16 )Minor
398 Записывает в SystemInfo.OSBuild значение ( uint16 )Build
399 Записывает в SystemInfo.OSRevision значение ( uint16 )Revision
401 Объявляет — ULONG ProcessorType = 0;
402 Вызывает Control->GetActualProcessorType( &ProcessorType )
404 Выбор ветви — switch( ProcessorType )
406   Ветка IMAGE_FILE_MACHINE_I386
408     Записывает в CrashInfo.SystemInfo.ProcessorArchitecture значение PA_X86
409     Выходит из ближайшего цикла или switch — break;
411   Ветка IMAGE_FILE_MACHINE_ARM
413     Записывает в CrashInfo.SystemInfo.ProcessorArchitecture значение PA_ARM
414     Выходит из ближайшего цикла или switch — break;
416   Ветка IMAGE_FILE_MACHINE_AMD64
418     Записывает в CrashInfo.SystemInfo.ProcessorArchitecture значение PA_X64
419     Выходит из ближайшего цикла или switch — break;
421   Ветка default
422     Выходит из ближайшего цикла или switch — break;
423 Операция — ;
425 Объявляет — ULONG ProcessorCount = 0;
426 Вызывает Control->GetNumberProcessors( &ProcessorCount )
427 Записывает в SystemInfo.ProcessorCount значение ProcessorCount
```

<a id="sym-939526"></a>

## FWindowsPlatformStackWalkExt::GetExceptionInfo

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 430 · function

```
void FWindowsPlatformStackWalkExt::GetExceptionInfo()
```

AST · строки 430–444

```
432 Объявляет — FCrashExceptionInfo& Exception = CrashInfo.Exception;
434 Объявляет — ULONG ExceptionType = 0;
435 Объявляет — ULONG ProcessID = 0;
436 Объявляет — ULONG ThreadId = 0;
437 Объявляет — TCHAR Description[MAX_PATH] = { 0 };
438 Вызывает Control->GetLastEventInformationWide( &ExceptionType, &ProcessID, &ThreadId, NULL, 0, NULL, Description, UE_ARRAY_COUNT( Description ), NULL )
440 Записывает в Exception.Code значение ExceptionType
441 Записывает в Exception.ProcessId значение ProcessID
442 Записывает в Exception.ThreadId значение ThreadId
443 Записывает в Exception.ExceptionString значение Description
```

<a id="sym-939527"></a>

## FWindowsPlatformStackWalkExt::GetCallstacks

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 447 · function

```
void FWindowsPlatformStackWalkExt::GetCallstacks()
```

AST · строки 447–549

```
449 Объявляет — const int32 MAX_NAME_LENGTH = FProgramCounterSymbolInfo::MAX_NAME_LENGTH;
451 Объявляет — FCrashExceptionInfo& Exception = CrashInfo.Exception;
453 Объявляет — FMemMark Mark(FMemStack::Get());
456 Объявляет — const int32 ContextSize = 4096;
457 Объявляет — byte* Context = new(FMemStack::Get()) byte[ContextSize];
458 Объявляет — ULONG DebugEvent = 0;
459 Объявляет — ULONG ProcessID = 0;
460 Объявляет — ULONG ThreadID = 0;
461 Объявляет — ULONG ContextUsed = 0;
464 Объявляет — HRESULT hr = Control->GetStoredEventInformation(&DebugEvent, &ProcessID, &ThreadID, Context, ContextSize, &ContextUsed, NULL, 0, 0);
465 Если ( FAILED(hr) )
467   Завершает вызов без значения
471 Если ( ContextUsed == 716 )
473   Вызывает UE_LOGF( LogCrashDebugHelper, Log, "Context size matches x86 sizeof( CONTEXT )" )
475 Иначе
475   Если ( ContextUsed == 1232 )
477     Вызывает UE_LOGF( LogCrashDebugHelper, Log, "Context size matches x64 sizeof( CONTEXT )" )
481 Объявляет — const uint32 MaxFrames = 8192;
482 Объявляет — const uint32 MaxFramesSize = MaxFrames * ContextUsed;
484 Объявляет — DEBUG_STACK_FRAME* StackFrames = new(FMemStack::Get()) DEBUG_STACK_FRAME[MaxFrames];
485 Объявляет — ULONG Count = 0;
486 Объявляет — bool bFoundSourceFile = false;
487 Объявляет — void* ContextData = FMemStack::Get().PushBytes( MaxFramesSize, 0 );
488 Вызывает FMemory::Memzero( ContextData, MaxFramesSize )
489 Вызывает UE_LOGF(LogCrashDebugHelper, Log, "Running GetContextStackTrace()")
490 Объявляет — HRESULT HR = Control->GetContextStackTrace( Context, ContextUsed, StackFrames, MaxFrames, ContextData, MaxFramesSize, ContextUsed, &Count );
491 Вызывает UE_LOGF(LogCrashDebugHelper, Log, "GetContextStackTrace() got %d frames", Count)
493 Объявляет — int32 AssertOrEnsureIndex = -1;
495 Цикл — for( uint32 StackIndex = 0; StackIndex < Count; StackIndex++ )
497   Объявляет — const uint64 Offset = StackFrames[StackIndex].InstructionOffset;
499   Если ( IsOffsetWithinModules( Offset ) )
502     Объявляет — uint64 Displacement = 0;
503     Объявляет — TCHAR NameByOffset[MAX_PATH] = {0};
504     Вызывает Symbol->GetNameByOffsetWide( Offset, NameByOffset, ARRAYSIZE( NameByOffset ) - 1, NULL, &Displacement )
505     Объявляет — FString ModuleAndFunction = NameByOffset;
508     Если (ModuleAndFunction.Contains( TEXT( "tmainCRTStartup" ) ) || ModuleAndFunction.Contains( TEXT( "FRunnableThreadWin::GuardedRun" ) ))
510       Выходит из ближайшего цикла или switch — break;
514     Объявляет — TCHAR SourceName[MAX_PATH] = { 0 };
515     Объявляет — ULONG LineNumber = 0;
516     Вызывает Symbol->GetLineByOffsetWide( Offset, &LineNumber, SourceName, ARRAYSIZE( SourceName ) - 1, NULL, NULL )
519     Если ( !bFoundSourceFile && FCString::Strlen( SourceName ) > 0 && LineNumber > 0 )
521       Записывает в CrashInfo.SourceFile значение ExtractRelativePath( TEXT( "source" ), SourceName )
522       Записывает в CrashInfo.SourceLineNumber значение LineNumber
523       Записывает в bFoundSourceFile значение true
526     Объявляет — FString ModuleName;
527     Объявляет — FString FunctionName;
530     Если ( ModuleAndFunction.Contains( TEXT( "!" ) ) )
532       Вызывает ModuleAndFunction.Split( TEXT( "!" ), &ModuleName, &FunctionName )
533       Обновляет FunctionName операцией += с TEXT( "()" )
535     Иначе
537       Записывает в ModuleName значение ModuleAndFunction
541     Объявляет — FProgramCounterSymbolInfoEx SymbolInfo( ModuleName, FunctionName, SourceName, LineNumber, Displacement, Offset, 0 );
542     Объявляет — FString GenericFormattedCallstackLine;
543     Вызывает FGenericPlatformStackWalk::SymbolInfoToHumanReadableStringEx( SymbolInfo, GenericFormattedCallstackLine )
544     Вызывает Exception.CallStackString.Add( GenericFormattedCallstackLine )
546     Вызывает UE_LOGF( LogCrashDebugHelper, Log, "%3u: %ls", StackIndex, *GenericFormattedCallstackLine )
```

<a id="sym-939528"></a>

## FWindowsPlatformStackWalkExt::OpenDumpFile

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.cpp, строка 552 · function

```
bool FWindowsPlatformStackWalkExt::OpenDumpFile(const FString & InCrashDumpFilename)
```

AST · строки 552–576

```
554 Объявляет — const bool bFound = IFileManager::Get().FileSize( *InCrashDumpFilename ) != INDEX_NONE;
555 Если ( !bFound )
557   Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "Failed to find minidump file: %ls", *InCrashDumpFilename )
558   Возвращает false
561 Объявляет — HRESULT hr = Client->OpenDumpFileWide(*InCrashDumpFilename, NULL);
562 Если (FAILED(hr) )
564   Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "Failed to open minidump file: %ls", *InCrashDumpFilename )
565   Возвращает false
568 Если ( Control->WaitForEvent( 0, INFINITE ) != S_OK )
570   Вызывает UE_LOGF( LogCrashDebugHelper, Warning, "Failed while waiting for minidump to load: %ls", *InCrashDumpFilename )
571   Возвращает false
574 Вызывает UE_LOGF( LogCrashDebugHelper, Log, "Successfully opened minidump: %ls", *InCrashDumpFilename )
575 Возвращает true
```

<a id="sym-939529"></a>

## FWindowsPlatformStackWalkExt::FWindowsPlatformStackWalkExt

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 16 · prototype

```
FWindowsPlatformStackWalkExt::FWindowsPlatformStackWalkExt(FCrashInfo & InCrashInfo)
```

[Разбор связанной реализации](symbols-0940.md#sym-939514)

Комментарий исходника

```
Default constructor.
```

<a id="sym-939530"></a>

## FWindowsPlatformStackWalkExt::~FWindowsPlatformStackWalkExt

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 19 · prototype

```
FWindowsPlatformStackWalkExt::~FWindowsPlatformStackWalkExt()
```

[Разбор связанной реализации](symbols-0940.md#sym-939515)

Комментарий исходника

```
Destructor.
```

<a id="sym-939531"></a>

## FWindowsPlatformStackWalkExt::InitStackWalking

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 22 · prototype

```
bool FWindowsPlatformStackWalkExt::InitStackWalking()
```

[Разбор связанной реализации](symbols-0940.md#sym-939516)

Комментарий исходника

```
Initializes the COM interface to grab stacks.
```

<a id="sym-939532"></a>

## FWindowsPlatformStackWalkExt::ShutdownStackWalking

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 25 · prototype

```
void FWindowsPlatformStackWalkExt::ShutdownStackWalking()
```

[Разбор связанной реализации](symbols-0940.md#sym-939517)

Комментарий исходника

```
Shutdowns COM.
```

<a id="sym-939533"></a>

## FWindowsPlatformStackWalkExt::InitSymbols

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 28 · prototype

```
void FWindowsPlatformStackWalkExt::InitSymbols()
```

[Разбор связанной реализации](symbols-0940.md#sym-939518)

Комментарий исходника

```
Sets the options we want for symbol lookup.
```

<a id="sym-939534"></a>

## FWindowsPlatformStackWalkExt::ExtractRelativePath

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 31 · prototype

```
FString FWindowsPlatformStackWalkExt::ExtractRelativePath(const TCHAR * BaseName,TCHAR * FullName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939519)

Комментарий исходника

```
Grabs the branch relative path of the binary.
```

<a id="sym-939535"></a>

## FWindowsPlatformStackWalkExt::GetExeFileVersionAndModuleList

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 34 · prototype

```
void FWindowsPlatformStackWalkExt::GetExeFileVersionAndModuleList(FCrashModuleInfo & out_ExeFileVersion)
```

[Разбор связанной реализации](symbols-0940.md#sym-939520)

Комментарий исходника

```
Gets the exe file versions and lists all modules.
```

<a id="sym-939536"></a>

## FWindowsPlatformStackWalkExt::SetSymbolPathsFromModules

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 37 · prototype

```
void FWindowsPlatformStackWalkExt::SetSymbolPathsFromModules()
```

[Разбор связанной реализации](symbols-0940.md#sym-939521)

Комментарий исходника

```
Set the symbol paths based on the module paths.
```

<a id="sym-939537"></a>

## FWindowsPlatformStackWalkExt::GetModuleInfoDetailed

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 40 · prototype

```
void FWindowsPlatformStackWalkExt::GetModuleInfoDetailed()
```

[Разбор связанной реализации](symbols-0940.md#sym-939523)

Комментарий исходника

```
Gets detailed info about each module.
```

<a id="sym-939538"></a>

## FWindowsPlatformStackWalkExt::IsOffsetWithinModules

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 43 · prototype

```
bool FWindowsPlatformStackWalkExt::IsOffsetWithinModules(uint64 Offset)
```

[Разбор связанной реализации](symbols-0940.md#sym-939524)

Комментарий исходника

```
Check to see if the stack address resides within one of the loaded modules i.e. is it valid?.
```

<a id="sym-939539"></a>

## FWindowsPlatformStackWalkExt::GetSystemInfo

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 46 · prototype

```
void FWindowsPlatformStackWalkExt::GetSystemInfo()
```

[Разбор связанной реализации](symbols-0940.md#sym-939525)

Комментарий исходника

```
Extract the system info of the crash from the minidump.
```

<a id="sym-939540"></a>

## FWindowsPlatformStackWalkExt::GetThreadInfo

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 49 · function

```
void FWindowsPlatformStackWalkExt::GetThreadInfo()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-939541"></a>

## FWindowsPlatformStackWalkExt::GetExceptionInfo

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 52 · prototype

```
void FWindowsPlatformStackWalkExt::GetExceptionInfo()
```

[Разбор связанной реализации](symbols-0940.md#sym-939526)

Комментарий исходника

```
Extracts info about the exception that caused the crash.
```

<a id="sym-939542"></a>

## FWindowsPlatformStackWalkExt::GetCallstacks

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 55 · prototype

```
void FWindowsPlatformStackWalkExt::GetCallstacks()
```

[Разбор связанной реализации](symbols-0940.md#sym-939527)

Комментарий исходника

```
Gets the callstack of the crash.
```

<a id="sym-939543"></a>

## FWindowsPlatformStackWalkExt::OpenDumpFile

Source/Developer/CrashDebugHelper/Private/Windows/WindowsPlatformStackWalkExt.h, строка 58 · prototype

```
bool FWindowsPlatformStackWalkExt::OpenDumpFile(const FString & DumpFileName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939528)

Комментарий исходника

```
Opens a minidump as a new session.
```

<a id="sym-939544"></a>

## FCrashInfo::GenerateReport

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 143 · prototype

```
void FCrashInfo::GenerateReport(const FString & DiagnosticsPath)
```

[Разбор связанной реализации](symbols-0940.md#sym-939451)

Комментарий исходника

```
Generate a report for the crash in the requested path
```

<a id="sym-939545"></a>

## FCrashInfo::Log

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 148 · prototype

```
void FCrashInfo::Log(FString Line)
```

[Разбор связанной реализации](symbols-0940.md#sym-939447)

Комментарий исходника

```
Handle logging
```

<a id="sym-939546"></a>

## FCrashInfo::GetProcessorArchitecture

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 154 · prototype

```
const TCHAR * FCrashInfo::GetProcessorArchitecture(EProcessorArchitecture PA)
```

[Разбор связанной реализации](symbols-0940.md#sym-939448)

Комментарий исходника

```
Convert the processor architecture to a human readable string
```

<a id="sym-939547"></a>

## FCrashInfo::WriteLine

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 159 · prototype

```
void FCrashInfo::WriteLine(FArchive * ReportFile,const TCHAR * Line=nullptr)
```

[Разбор связанной реализации](symbols-0940.md#sym-939449)

Комментарий исходника

```
Write a line as UTF-8 to a file
```

<a id="sym-939548"></a>

## FCrashInfo::WriteLine

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 160 · prototype

```
void FCrashInfo::WriteLine(FArchive * ReportFile,const FString & Line)
```

[Разбор связанной реализации](symbols-0940.md#sym-939450)

<a id="sym-939549"></a>

## ICrashDebugHelper::~ICrashDebugHelper

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 181 · prototype

```
ICrashDebugHelper::~ICrashDebugHelper()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939550"></a>

## ICrashDebugHelper::Init

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 188 · prototype

```
bool ICrashDebugHelper::Init()
```

[Разбор связанной реализации](symbols-0940.md#sym-939444)

Комментарий исходника

```
Initialize the helper

@return	bool		true if successful, false if not
```

<a id="sym-939551"></a>

## ICrashDebugHelper::ParseCrashDump

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 200 · function

```
bool ICrashDebugHelper::ParseCrashDump(const FString & InCrashDumpName,FCrashDebugInfo & OutCrashDebugInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–203

```
202 Возвращает false
```

<a id="sym-939552"></a>

## ICrashDebugHelper::CreateMinidumpDiagnosticReport

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 212 · function

```
bool ICrashDebugHelper::CreateMinidumpDiagnosticReport(const FString & InCrashDumpName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 212–215

```
214 Возвращает false
```

<a id="sym-939553"></a>

## ICrashDebugHelper::AddSourceToReport

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 220 · prototype

```
void ICrashDebugHelper::AddSourceToReport()
```

[Разбор связанной реализации](symbols-0940.md#sym-939446)

Комментарий исходника

```
Extract lines from a source file, and add to the crash report.
```

<a id="sym-939554"></a>

## ICrashDebugHelper::ReadSourceFile

Source/Developer/CrashDebugHelper/Public/CrashDebugHelper.h, строка 231 · prototype

```
bool ICrashDebugHelper::ReadSourceFile(TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-0940.md#sym-939445)

Комментарий исходника

```
Load the given ANSI text file to an array of strings - one FString per line of the file.
Intended for use in simple text parsing actions

@param	OutStrings			The array of FStrings to fill in

@return	bool				true if successful, false if not
```

<a id="sym-939555"></a>

## FCrashDebugHelperModule::StartupModule

Source/Developer/CrashDebugHelper/Public/CrashDebugHelperModule.h, строка 13 · prototype

```
void FCrashDebugHelperModule::StartupModule()
```

[Разбор связанной реализации](symbols-0940.md#sym-939454)

<a id="sym-939556"></a>

## FCrashDebugHelperModule::ShutdownModule

Source/Developer/CrashDebugHelper/Public/CrashDebugHelperModule.h, строка 14 · prototype

```
void FCrashDebugHelperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0940.md#sym-939455)

<a id="sym-939557"></a>

## FCrashDebugHelperModule::Get

Source/Developer/CrashDebugHelper/Public/CrashDebugHelperModule.h, строка 17 · prototype

```
ICrashDebugHelper * FCrashDebugHelperModule::Get()
```

[Разбор связанной реализации](symbols-0940.md#sym-939456)

Комментарий исходника

```
Gets the crash debug helper singleton or returns NULL
```

<a id="sym-939558"></a>

## FCrashDebugHelperModule::GetNew

Source/Developer/CrashDebugHelper/Public/CrashDebugHelperModule.h, строка 20 · prototype

```
ICrashDebugHelper * FCrashDebugHelperModule::GetNew()
```

[Разбор связанной реализации](symbols-0940.md#sym-939457)

Комментарий исходника

```
Gets a new crash debug helper singleton for use with multiple report sending
```

<a id="sym-939559"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogDatasmithDirectLinkExporterAPI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-939560"></a>

## FDatasmithDirectLinkImpl::FDatasmithDirectLinkImpl

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 24 · function

```
FDatasmithDirectLinkImpl::FDatasmithDirectLinkImpl()
```

AST · строки 24–30

```
25 Инициализирует — : Endpoint(MakeShared<DirectLink::FEndpoint, ESPMode::ThreadSafe>(TEXT("DatasmithExporter")))
27 Вызывает check(DirectLink::ValidateCommunicationStatus() == DirectLink::ECommunicationStatus::NoIssue)
28 Вызывает Endpoint->SetVerbose()
```

<a id="sym-939561"></a>

## FDatasmithDirectLinkImpl::InitializeForScene

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 32 · function

```
bool FDatasmithDirectLinkImpl::InitializeForScene(const TSharedRef<IDatasmithScene> & Scene)
```

AST · строки 32–47

```
34 Вызывает UE_LOGF(LogDatasmithDirectLinkExporterAPI, Log, "InitializeForScene")
36 Вызывает Endpoint->RemoveSource(Source)
39 Объявляет — const TCHAR* SourceName = FCString::Strlen(Scene->GetLabel()) == 0 ? TEXT("unnamed") : Scene->GetLabel();
41 Записывает в Source значение Endpoint->AddSource(SourceName, DirectLink::EVisibility::Public)
42 Объявляет — bool bSnapshotNow = false;
43 Вызывает Endpoint->SetSourceRoot(Source, &*Scene, bSnapshotNow)
44 Записывает в CurrentScene значение Scene
46 Возвращает true
```

<a id="sym-939562"></a>

## FDatasmithDirectLinkImpl::UpdateScene

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 49 · function

```
bool FDatasmithDirectLinkImpl::UpdateScene(const TSharedRef<IDatasmithScene> & Scene)
```

AST · строки 49–60

```
51 Вызывает UE_LOGF(LogDatasmithDirectLinkExporterAPI, Log, "UpdateScene")
52 Если (CurrentScene != Scene)
54   Вызывает InitializeForScene(Scene)
57 Вызывает Endpoint->SnapshotSource(Source)
58 Вызывает DumpDatasmithScene(Scene, TEXT("send"))
59 Возвращает true
```

<a id="sym-939563"></a>

## FDatasmithDirectLinkImpl::CloseCurrentSource

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 62 · function

```
void FDatasmithDirectLinkImpl::CloseCurrentSource()
```

AST · строки 62–66

```
64 Вызывает Endpoint->RemoveSource(Source)
65 Вызывает CurrentScene.Reset()
```

<a id="sym-939564"></a>

## FDatasmithDirectLinkImpl::GetEnpoint

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 68 · function

```
TSharedRef<DirectLink::FEndpoint,ESPMode::ThreadSafe> FDatasmithDirectLinkImpl::GetEnpoint() const
```

AST · строки 68–71

```
70 Возвращает Endpoint
```

<a id="sym-939565"></a>

## FDatasmithDirectLink::ValidateCommunicationSetup

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 82 · function

```
int32 FDatasmithDirectLink::ValidateCommunicationSetup()
```

AST · строки 82–83

```
83 Возвращает (int32)DirectLink::ValidateCommunicationStatus()
```

<a id="sym-939566"></a>

## FDatasmithDirectLink::Shutdown

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 85 · function

```
bool FDatasmithDirectLink::Shutdown()
```

AST · строки 85–89

```
87 Вызывает DirectLinkImpl.Reset()
88 Возвращает true
```

<a id="sym-939567"></a>

## FDatasmithDirectLink::FDatasmithDirectLink

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 91 · function

```
FDatasmithDirectLink::FDatasmithDirectLink()
```

AST · строки 91–97

```
93 Если (!DirectLinkImpl)
95   Записывает в DirectLinkImpl значение MakeUnique<FDatasmithDirectLinkImpl>()
```

<a id="sym-939568"></a>

## FDatasmithDirectLink::InitializeForScene

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 100 · function

```
bool FDatasmithDirectLink::InitializeForScene(const TSharedRef<IDatasmithScene> & Scene)
```

Возвращает результат DirectLinkImpl->InitializeForScene с аргументами Scene. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–101

```
101 Возвращает DirectLinkImpl->InitializeForScene(Scene)
```

<a id="sym-939569"></a>

## FDatasmithDirectLink::UpdateScene

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 103 · function

```
bool FDatasmithDirectLink::UpdateScene(const TSharedRef<IDatasmithScene> & Scene)
```

Возвращает результат DirectLinkImpl->UpdateScene с аргументами Scene. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–104

```
104 Возвращает DirectLinkImpl->UpdateScene(Scene)
```

<a id="sym-939570"></a>

## FDatasmithDirectLink::CloseCurrentSource

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 106 · function

```
void FDatasmithDirectLink::CloseCurrentSource()
```

Передаёт управление DirectLinkImpl->CloseCurrentSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает DirectLinkImpl->CloseCurrentSource()
```

<a id="sym-939571"></a>

## FDatasmithDirectLink::GetEnpoint

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithDirectLink.cpp, строка 111 · function

```
TSharedRef<DirectLink::FEndpoint,ESPMode::ThreadSafe> FDatasmithDirectLink::GetEnpoint()
```

AST · строки 111–119

```
113 Если (!DirectLinkImpl)
115   Записывает в DirectLinkImpl значение MakeUnique<FDatasmithDirectLinkImpl>()
118 Возвращает DirectLinkImpl->GetEnpoint()
```

<a id="sym-939572"></a>

## FDatasmithGameThread::FDatasmithGameThread

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 48 · prototype

```
FDatasmithGameThread::FDatasmithGameThread(FString && InPreInitCommandArgs,const FDatasmithExporterManager::FInitOptions & InForeignEngineDir)
```

[Разбор связанной реализации](symbols-0940.md#sym-939584)

<a id="sym-939573"></a>

## FDatasmithGameThread::Run

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 49 · prototype

```
uint32 FDatasmithGameThread::Run()
```

[Разбор связанной реализации](symbols-0940.md#sym-939585)

<a id="sym-939574"></a>

## FDatasmithGameThread::GetOnInitDoneFuture

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 50 · prototype

```
TFuture<bool> FDatasmithGameThread::GetOnInitDoneFuture()
```

[Разбор связанной реализации](symbols-0940.md#sym-939586)

<a id="sym-939575"></a>

## FDatasmithGameThread::RequestExit

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 52 · prototype

```
void FDatasmithGameThread::RequestExit()
```

[Разбор связанной реализации](symbols-0940.md#sym-939587)

<a id="sym-939576"></a>

## FDatasmithGameThread::WasInitializedWithMessaging

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 54 · function

```
bool FDatasmithGameThread::WasInitializedWithMessaging() const
```

AST · строки 54–54

```
54 Возвращает bUseMessaging
```

<a id="sym-939577"></a>

## FDatasmithGameThread::OnInit

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 61 · prototype

```
void FDatasmithGameThread::OnInit()
```

[Разбор связанной реализации](symbols-0940.md#sym-939589)

<a id="sym-939578"></a>

## FDatasmithGameThread::Shutdown

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 62 · prototype

```
void FDatasmithGameThread::Shutdown()
```

[Разбор связанной реализации](symbols-0940.md#sym-939590)

<a id="sym-939579"></a>

## FDatasmithExportOutputDevice::FDatasmithExportOutputDevice

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 80 · function

```
FDatasmithExportOutputDevice::FDatasmithExportOutputDevice()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-939580"></a>

## FDatasmithExportOutputDevice::~FDatasmithExportOutputDevice

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 84 · function

```
FDatasmithExportOutputDevice::~FDatasmithExportOutputDevice()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-939581"></a>

## FDatasmithExportOutputDevice::Serialize

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 88 · function

```
void FDatasmithExportOutputDevice::Serialize(const TCHAR *,ELogVerbosity::Type,const class FName &)
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-939582"></a>

## DatasmithGameThread::InitializeInCurrentThread

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 96 · function

```
bool DatasmithGameThread::InitializeInCurrentThread(const FString & PreInitCommandArgs,bool bSuppressLogs)
```

AST · строки 96–126

```
98 Объявляет — bool bEngineInitialized = GEngineLoop.PreInit(*PreInitCommandArgs) == 0;
102 Вызывает IPluginManager::Get().LoadModulesForEnabledPlugins(ELoadingPhase::PostDefault)
105 Вызывает ProcessNewlyLoadedUObjects()
108 Вызывает FModuleManager::Get().StartProcessingNewlyLoadedObjects()
110 Если ( GLog )
113   Вызывает GLog->SetCurrentThreadAsPrimaryThread()
115   Если ( bSuppressLogs )
118     Вызывает GLog->TearDown()
121     Вызывает GLog->AddOutputDevice(new FDatasmithExportOutputDevice())
125 Возвращает bEngineInitialized
```

<a id="sym-939583"></a>

## DatasmithGameThread::ShutdownInCurrentThread

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 128 · function

```
void DatasmithGameThread::ShutdownInCurrentThread()
```

AST · строки 128–154

```
131 Если (GGameThreadId != FPlatformTLS::GetCurrentThreadId())
134   Записывает в GGameThreadId значение FPlatformTLS::GetCurrentThreadId()
136   Если ( GLog )
138     Вызывает GLog->SetCurrentThreadAsPrimaryThread()
142   Вызывает FTaskGraphInterface::Get().AttachToThread(ENamedThreads::GameThread)
146 Если ( GLog )
148   Вызывает GLog->TearDown()
152 Вызывает GEngineLoop.AppPreExit()
153 Вызывает GEngineLoop.AppExit()
```

<a id="sym-939584"></a>

## FDatasmithGameThread::FDatasmithGameThread

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 157 · function

```
FDatasmithGameThread::FDatasmithGameThread(FString && InPreInitCommandArgs,const FDatasmithExporterManager::FInitOptions & InitOptions)
```

AST · строки 157–166

```
158 Инициализирует — : FRunnable() , bKeepRunning(true) , bUseMessaging(InitOptions.bEnableMessaging) , bSuppressLogs(InitOptions.bSuppressLogs) , InitDone(MakeUnique<TPromise<bool>>()) , PreInitCommandArgs(MoveTemp(InPreInitCommandArgs)) , ForeignEngineDir(InitOptions.RemoteEngineDirPath)
165 Пустое тело функции.
```

<a id="sym-939585"></a>

## FDatasmithGameThread::Run

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 168 · function

```
uint32 FDatasmithGameThread::Run()
```

AST · строки 168–216

```
171 Объявляет — FTaskTagScope Scope(ETaskTag::EGameThread);
174 Записывает в bKeepRunning значение true
175 Вызывает OnInit()
178 Цикл с условием — while (bKeepRunning)
180   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
181   Вызывает UE::Stats::FStats::AdvanceFrame(false)
182   Вызывает FTSTicker::GetCoreTicker().Tick(FApp::GetDeltaTime())
183   Вызывает FSlateApplication::Get().PumpMessages()
184   Вызывает FSlateApplication::Get().Tick()
186   Объявляет — double LastSlateUpdateTime = FPlatformTime::Seconds();
188   Объявляет — FSimpleDelegate Command;
189   Цикл с условием — while (CommandQueue.Dequeue( Command ) && bKeepRunning)
191     Вызывает Command.ExecuteIfBound()
195   Объявляет — constexpr double FrameTime = 1.0 / 60;
196   Объявляет — double TimeSinceLastUpdate = FPlatformTime::Seconds() - LastSlateUpdateTime;
197   Цикл с условием — while (TimeSinceLastUpdate < FrameTime && bKeepRunning)
199     Цикл с условием — while (CommandQueue.Dequeue( Command ) && bKeepRunning)
201       Вызывает Command.ExecuteIfBound()
204     Если (bKeepRunning)
206       Объявляет — double CurrentTime = FPlatformTime::Seconds();
207       Вызывает SyncEvent->Wait( FTimespan::FromSeconds(FrameTime - TimeSinceLastUpdate) )
208       Обновляет TimeSinceLastUpdate операцией += с FPlatformTime::Seconds() - CurrentTime
214 Вызывает Shutdown()
215 Возвращает 0
```

<a id="sym-939586"></a>

## FDatasmithGameThread::GetOnInitDoneFuture

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 218 · function

```
TFuture<bool> FDatasmithGameThread::GetOnInitDoneFuture()
```

AST · строки 218–228

```
220 Если ( InitDone )
222   Возвращает InitDone->GetFuture()
226 Вызывает checkNoEntry()
227 Возвращает {}
```

<a id="sym-939587"></a>

## FDatasmithGameThread::RequestExit

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 230 · function

```
void FDatasmithGameThread::RequestExit()
```

AST · строки 230–238

```
232 Объявляет — FSimpleDelegate RunOnGameThread;
233 Вызывает RunOnGameThread.BindLambda([this]() { bKeepRunning = false; })
237 Вызывает FDatasmithExporterManager::PushCommandIntoGameThread(MoveTemp(RunOnGameThread), true)
```

<a id="sym-939588"></a>

## FDatasmithGameThread::RequestExit::__anond49b5c7d0102

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 234 · function

```
FDatasmithGameThread::RequestExit::__anond49b5c7d0102()
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — [this]
235 Записывает в bKeepRunning значение false
```

<a id="sym-939589"></a>

## FDatasmithGameThread::OnInit

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 240 · function

```
void FDatasmithGameThread::OnInit()
```

AST с фрагментами · строки 240–288

```
243 Вызывает FPaths::NormalizeDirectoryName(ForeignEngineDir)
244 Если (!ForeignEngineDir.IsEmpty() && ForeignEngineDir[ForeignEngineDir.Len() - 1] != TEXT('/'))
246   Обновляет ForeignEngineDir операцией += с TEXT("/")
249 Записывает в GForeignEngineDir значение *ForeignEngineDir
250 Объявляет — bool bInitSucceded = DatasmithGameThread::InitializeInCurrentThread(PreInitCommandArgs, bSuppressLogs);
253 Вызывает check(ForeignEngineDir == FGenericPlatformMisc::EngineDir())
255 Вызывает PreInitCommandArgs.Empty()
256 Если (bInitSucceded)
258   Записывает в SyncEvent значение FPlatformProcess::GetSynchEventFromPool()
260   Вызывает PreInitCommandArgs.Empty()
263   Вызывает FSlateApplication::InitializeAsStandaloneApplication( GetStandardStandaloneRenderer() )
266   Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
268   Вызывает ModuleManager.LoadModuleChecked(FName(TEXT("DatasmithExporterUI")))
270   Если (bUseMessaging)
273     Вызывает FDirectLinkModule::Get()
276 Иначе
278   Вызывает checkf(false, TEXT("Couldn't pre-init engine in the custom datasmith game thread."))
281 Вызывает InitDone->SetValue(bInitSucceded)
287 Вызывает InitDone.Reset()
```

<a id="sym-939590"></a>

## FDatasmithGameThread::Shutdown

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 290 · function

```
void FDatasmithGameThread::Shutdown()
```

AST · строки 290–298

```
292 Вызывает FSlateApplication::Get().CloseAllWindowsImmediately()
293 Вызывает FSlateApplication::Shutdown()
295 Вызывает FPlatformProcess::ReturnSynchEventToPool( SyncEvent )
297 Вызывает DatasmithGameThread::ShutdownInCurrentThread()
```

<a id="sym-939591"></a>

## FDatasmithExporterManager::Initialize

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 302 · function

```
bool FDatasmithExporterManager::Initialize()
```

AST · строки 302–305

```
304 Возвращает Initialize(FInitOptions())
```

<a id="sym-939592"></a>

## FDatasmithExporterManager::Initialize

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 307 · function

```
bool FDatasmithExporterManager::Initialize(const FInitOptions & InitOptions)
```

AST · строки 307–359

```
309 Ветка препроцессора — #if IS_PROGRAM
310   Если ( bEngineInitialized )
312     Возвращает false
315   Если (!bEngineInitialized)
317     Объявляет — FString CmdLine;
319     Записывает в bUseMessaging значение InitOptions.bEnableMessaging
321     Если (InitOptions.bEnableMessaging)
323       Обновляет CmdLine операцией += с TEXT(" -Messaging")
326     Если (InitOptions.bSaveLogToUserDir)
328       Обновляет CmdLine операцией += с TEXT(" -SaveToUserDir")
331     Если (InitOptions.bSuppressLogs)
333       Обновляет CmdLine операцией += с TEXT(" -logcmds=\"Global None\"")
336     Если (InitOptions.bUseDatasmithExporterUI)
338       Вызывает checkf(InitOptions.RemoteEngineDirPath != nullptr, TEXT("Datasmith exporter UI need a path to its minimal engine folder"))
341       Записывает в GDatasmithGameThread значение MakeShared<FDatasmithGameThread>(MoveTemp(CmdLine), InitOptions)
342       Объявляет — TFuture<bool> OnInitDoneFuture = GDatasmithGameThread->GetOnInitDoneFuture();
343       Записывает в GMainThreadAsRunnable значение FRunnableThread::Create(GDatasmithGameThread.Get(), TEXT("DatasmithMainThread"))
344       Записывает в bEngineInitialized значение OnInitDoneFuture.Get()
347       Вызывает FTaskTagScope::SetTagNone()
349     Иначе
351       Объявляет — FTaskTagScope Scope(ETaskTag::EGameThread);
352       Записывает в bEngineInitialized значение DatasmithGameThread::InitializeInCurrentThread(CmdLine, InitOptions.bSuppressLogs)
355     Возвращает bEngineInitialized
358 Возвращает true
```

<a id="sym-939593"></a>

## FDatasmithExporterManager::Shutdown

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 361 · function

```
void FDatasmithExporterManager::Shutdown()
```

AST · строки 361–381

```
363 Ветка препроцессора — #if IS_PROGRAM
364   Если (bEngineInitialized)
366     Если (GDatasmithGameThread)
368       Вызывает GDatasmithGameThread->RequestExit()
369       Вызывает GMainThreadAsRunnable->WaitForCompletion()
370       Операция — delete GMainThreadAsRunnable
371       Вызывает GDatasmithGameThread.Reset()
373     Иначе
375       Вызывает DatasmithGameThread::ShutdownInCurrentThread()
378     Записывает в bEngineInitialized значение false
```

<a id="sym-939594"></a>

## FDatasmithExporterManager::RunGarbageCollection

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 383 · function

```
bool FDatasmithExporterManager::RunGarbageCollection()
```

AST · строки 383–412

```
385 Ветка препроцессора — #if IS_PROGRAM
386   Если (GDatasmithGameThread)
388     Объявляет — FSimpleDelegate Command;
389     Объявляет — TSharedRef<TPromise<void>> SharedPromise = MakeShared<TPromise<void>>();
390     Объявляет — TFuture<void> GarbageCollectionDoneFuture = SharedPromise->GetFuture();
391     Вызывает Command.BindLambda([SharedPromise]() { CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS); SharedPromise->SetValue(); })
396     Вызывает PushCommandIntoGameThread(MoveTemp(Command), true)
398     Вызывает GarbageCollectionDoneFuture.Wait()
399     Возвращает true
401   Иначе
401     Если (IsInGameThread())
403       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
404       Возвращает true
407   Возвращает false
408   Ветка препроцессора — #else
409     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
410     Возвращает true
```

<a id="sym-939595"></a>

## FDatasmithExporterManager::RunGarbageCollection::__anond49b5c7d0202

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 392 · function

```
FDatasmithExporterManager::RunGarbageCollection::__anond49b5c7d0202()
```

Лямбда AST · строки 392–395

```
391 Захват лямбды — [SharedPromise]
393 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
394 Вызывает SharedPromise->SetValue()
```

<a id="sym-939596"></a>

## FDatasmithExporterManager::PushCommandIntoGameThread

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 415 · function

```
void FDatasmithExporterManager::PushCommandIntoGameThread(FSimpleDelegate && Command,bool bWakeUpGameThread)
```

AST · строки 415–434

```
417 Если (GDatasmithGameThread)
419   Вызывает GDatasmithGameThread->CommandQueue.Enqueue(MoveTemp(Command))
420   Если ( bWakeUpGameThread && GDatasmithGameThread->SyncEvent )
422     Вызывает GDatasmithGameThread->SyncEvent->Trigger()
425 Иначе
425   Если (IsInGameThread())
427     Вызывает Command.ExecuteIfBound()
429   Иначе
432     Вызывает checkNoEntry()
```

<a id="sym-939597"></a>

## FDatasmithExporterManager::WasInitializedWithMessaging

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 436 · function

```
bool FDatasmithExporterManager::WasInitializedWithMessaging()
```

AST · строки 436–444

```
438 Если ( GDatasmithGameThread )
440   Возвращает GDatasmithGameThread->WasInitializedWithMessaging()
443 Возвращает bUseMessaging && bEngineInitialized
```

<a id="sym-939598"></a>

## FDatasmithExporterManager::WasInitializedWithGameThread

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithExporterManager.cpp, строка 446 · function

```
bool FDatasmithExporterManager::WasInitializedWithGameThread()
```

AST · строки 446–449

```
448 Возвращает GDatasmithGameThread && bEngineInitialized
```

<a id="sym-939599"></a>

## FDatasmithLogger::FDatasmithLogger

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 17 · function

```
FDatasmithLogger::FDatasmithLogger()
```

AST · строки 17–20

```
18 Инициализирует — : Impl( new FDatasmithLoggerImpl() )
19 Пустое тело функции.
```

<a id="sym-939600"></a>

## FDatasmithLogger::~FDatasmithLogger

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 22 · function

```
FDatasmithLogger::~FDatasmithLogger()
```

AST · строки 22–25

```
24 Операция — delete Impl
```

<a id="sym-939601"></a>

## FDatasmithLogger::AddGeneralError

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 27 · function

```
void FDatasmithLogger::AddGeneralError(const TCHAR * InError)
```

AST · строки 27–38

```
29 Цикл — for (int32 i = 0; i < Impl->GeneralErrors.Num(); i++)
31   Если (InError == Impl->GeneralErrors[i])
33     Завершает вызов без значения
37 Вызывает Impl->GeneralErrors.Add(InError)
```

<a id="sym-939602"></a>

## FDatasmithLogger::GetGeneralErrorsCount

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 40 · function

```
int32 FDatasmithLogger::GetGeneralErrorsCount()
```

Возвращает результат Impl->GeneralErrors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Impl->GeneralErrors.Num()
```

<a id="sym-939603"></a>

## FDatasmithLogger::GetGeneralError

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 45 · function

```
const TCHAR * FDatasmithLogger::GetGeneralError(int32 Index) const
```

AST · строки 45–48

```
47 Возвращает *Impl->GeneralErrors[ Index ]
```

<a id="sym-939604"></a>

## FDatasmithLogger::ResetGeneralErrors

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 50 · function

```
void FDatasmithLogger::ResetGeneralErrors()
```

Передаёт управление Impl->GeneralErrors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Impl->GeneralErrors.Empty()
```

<a id="sym-939605"></a>

## FDatasmithLogger::AddTextureError

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 55 · function

```
void FDatasmithLogger::AddTextureError(const TCHAR * InError)
```

AST · строки 55–66

```
57 Цикл — for (int32 i = 0; i < Impl->TextureErrors.Num(); i++)
59   Если (InError == Impl->TextureErrors[i])
61     Завершает вызов без значения
65 Вызывает Impl->TextureErrors.Add(InError)
```

<a id="sym-939606"></a>

## FDatasmithLogger::GetTextureErrorsCount

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 68 · function

```
int32 FDatasmithLogger::GetTextureErrorsCount()
```

Возвращает результат Impl->TextureErrors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Impl->TextureErrors.Num()
```

<a id="sym-939607"></a>

## FDatasmithLogger::GetTextureError

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 73 · function

```
const TCHAR * FDatasmithLogger::GetTextureError(int32 Index) const
```

AST · строки 73–76

```
75 Возвращает *Impl->TextureErrors[Index]
```

<a id="sym-939608"></a>

## FDatasmithLogger::ResetTextureErrors

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 78 · function

```
void FDatasmithLogger::ResetTextureErrors()
```

Передаёт управление Impl->TextureErrors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Impl->TextureErrors.Empty()
```

<a id="sym-939609"></a>

## FDatasmithLogger::AddMissingAssetError

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 83 · function

```
void FDatasmithLogger::AddMissingAssetError(const TCHAR * InError)
```

Передаёт управление Impl->MissingAssetErrors.AddUnique с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Impl->MissingAssetErrors.AddUnique(InError)
```

<a id="sym-939610"></a>

## FDatasmithLogger::GetMissingAssetErrorsCount

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 88 · function

```
int32 FDatasmithLogger::GetMissingAssetErrorsCount()
```

Возвращает результат Impl->MissingAssetErrors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Impl->MissingAssetErrors.Num()
```

<a id="sym-939611"></a>

## FDatasmithLogger::GetMissingAssetError

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 93 · function

```
const TCHAR * FDatasmithLogger::GetMissingAssetError(int32 Index) const
```

AST · строки 93–96

```
95 Возвращает *Impl->MissingAssetErrors[Index]
```

<a id="sym-939612"></a>

## FDatasmithLogger::ResetMissingAssetErrors

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithLogger.cpp, строка 98 · function

```
void FDatasmithLogger::ResetMissingAssetErrors()
```

Передаёт управление Impl->MissingAssetErrors.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает Impl->MissingAssetErrors.Empty()
```

<a id="sym-939613"></a>

## FDatasmithMeshExporterOptions::FDatasmithMeshExporterOptions

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 23 · function

```
FDatasmithMeshExporterOptions::FDatasmithMeshExporterOptions(const FString & InFullPath,FDatasmithMesh & InMesh,EDSExportLightmapUV InLightmapUV,FDatasmithMesh * InCollisionMesh=nullptr)
```

AST · строки 23–28

```
24 Инициализирует — : MeshFullPath(InFullPath) , Mesh(InMesh) , LightmapUV(InLightmapUV) , CollisionMesh(InCollisionMesh)
28 Пустое тело функции.
```

<a id="sym-939614"></a>

## FDatasmithMeshExporterImpl::DoExport

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 40 · prototype

```
bool FDatasmithMeshExporterImpl::DoExport(TSharedPtr<IDatasmithMeshElement> & MeshElement,const FDatasmithMeshExporterOptions & ExportOptions)
```

[Разбор связанной реализации](symbols-0940.md#sym-939616)

<a id="sym-939615"></a>

## FDatasmithMeshExporterImpl::WriteMeshFile

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 44 · prototype

```
bool FDatasmithMeshExporterImpl::WriteMeshFile(const FDatasmithMeshExporterOptions & ExporterOptions,FMD5Hash & OutHash)
```

[Разбор связанной реализации](symbols-0940.md#sym-939620)

<a id="sym-939616"></a>

## FDatasmithMeshExporterImpl::DoExport

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 48 · function

```
bool FDatasmithMeshExporterImpl::DoExport(TSharedPtr<IDatasmithMeshElement> & MeshElement,const FDatasmithMeshExporterOptions & ExportOptions)
```

AST · строки 48–84

```
50 Объявляет — FDatasmithMesh& Mesh = ExportOptions.Mesh;
53 Если (FCString::Strlen(Mesh.GetName()) == 0)
55   Вызывает Mesh.SetName(*FPaths::GetBaseFilename(ExportOptions.MeshFullPath))
57 Объявляет — FMD5Hash Hash;
58 Если (WriteMeshFile(ExportOptions, Hash))
61   Если (!MeshElement)
63     Записывает в MeshElement значение FDatasmithSceneFactory::CreateMesh(Mesh.GetName())
65   Вызывает MeshElement->SetFile(*ExportOptions.MeshFullPath)
66   Вызывает MeshElement->SetFileHash(Hash)
68   Объявляет — FBox3f Extents = Mesh.GetExtents();
69   Объявляет — float Width = Extents.Max[0] - Extents.Min[0];
70   Объявляет — float Height = Extents.Max[2] - Extents.Min[2];
71   Объявляет — float Depth = Extents.Max[1] - Extents.Min[1];
73   Вызывает MeshElement->SetDimensions(Mesh.ComputeArea(), Width, Height, Depth)
74   Вызывает MeshElement->SetLightmapSourceUV(Mesh.GetLightmapSourceUVChannel())
76   Возвращает true
78 Иначе
80   Вызывает UE_LOGF(LogDatasmith, Warning, "Cannot export mesh %ls: %ls", Mesh.GetName(), *LastError)
83 Возвращает false
```

<a id="sym-939617"></a>

## FDatasmithMeshExporter::FDatasmithMeshExporter

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 88 · function

```
FDatasmithMeshExporter::FDatasmithMeshExporter()
```

AST · строки 88–90

```
89 Инициализирует — : Impl(MakeUnique<FDatasmithMeshExporterImpl>())
90 Пустое тело функции.
```

<a id="sym-939618"></a>

## FDatasmithMeshExporter::~FDatasmithMeshExporter

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 93 · prototype

```
FDatasmithMeshExporter::~FDatasmithMeshExporter()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939619"></a>

## GetMeshFilePath

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 96 · function

```
FString GetMeshFilePath(const TCHAR * Filepath,const TCHAR * Filename)
```

AST · строки 96–105

```
98 Объявляет — FString NormalizedFilepath = Filepath;
99 Вызывает FPaths::NormalizeDirectoryName(NormalizedFilepath)
101 Объявляет — FString NormalizedFilename = Filename;
102 Вызывает FPaths::NormalizeFilename(NormalizedFilename)
104 Возвращает FPaths::Combine(*NormalizedFilepath, FPaths::SetExtension(NormalizedFilename, UDatasmithMesh::GetFileExtension()))
```

<a id="sym-939620"></a>

## FDatasmithMeshExporterImpl::WriteMeshFile

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 108 · function

```
bool FDatasmithMeshExporterImpl::WriteMeshFile(const FDatasmithMeshExporterOptions & ExporterOptions,FMD5Hash & OutHash)
```

AST · строки 108–152

```
110 Объявляет — FDatasmithPackedMeshes Pack;
112 Объявляет — auto PackMeshModels = [&](FDatasmithMesh& Mesh, bool bIsCollisionMesh) -> FDatasmithMeshModels { FDatasmithMeshModels Models; Models.bIsCollisionMesh = bIsCollisionMesh; Models.MeshName = Mesh.GetName(); Models.SourceModels.Reserve(Mesh.GetLODsCount() + 1); FMeshDescription& BaseMeshDescription = Models.SourceModels.AddDefaulted_GetRef(); FDatasmithMeshUtils::ToMeshDescription(Mesh, BaseMeshDescription, FDatasmithMeshUtils::GenerateBox); for (int32 LodIndex = 0; LodIndex < Mesh.GetLODsCount(); ++LodIndex) { if (FDatasmithMesh* LodMesh = Mesh.GetLOD(LodIndex)) { FMeshDescription& LodMeshDescription = Models.SourceModels.AddDefaulted_GetRef(); FDatasmithMeshUtils::ToMeshDescription(*LodMesh, LodMeshDescription, FDatasmithMeshUtils::GenerateBox); } } return Models; };
134 Вызывает Pack.Meshes.Add(PackMeshModels(ExporterOptions.Mesh, false))
135 Если (ExporterOptions.CollisionMesh)
137   Вызывает Pack.Meshes.Add(PackMeshModels(*ExporterOptions.CollisionMesh, true))
140 Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileWriter(*ExporterOptions.MeshFullPath));
141 Если (!Archive.IsValid())
143   Записывает в LastError значение FString::Printf(TEXT("Failed writing to file %s"), *ExporterOptions.MeshFullPath)
144   Возвращает false
147 Объявляет — int32 LegacyMeshCount = 0;
148 Операция — *Archive << LegacyMeshCount
149 Записывает в OutHash значение Pack.Serialize(*Archive)
151 Возвращает !Archive->IsError()
```

<a id="sym-939621"></a>

## FDatasmithMeshExporterImpl::WriteMeshFile::__anon021de2cf0102

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 113 · function

```
FDatasmithMeshModels FDatasmithMeshExporterImpl::WriteMeshFile::__anon021de2cf0102(FDatasmithMesh& Mesh, bool bIsCollisionMesh)
```

Лямбда AST · строки 113–132

```
112 Захват лямбды — [&]
114 Объявляет — FDatasmithMeshModels Models;
115 Записывает в Models.bIsCollisionMesh значение bIsCollisionMesh
116 Записывает в Models.MeshName значение Mesh.GetName()
118 Вызывает Models.SourceModels.Reserve(Mesh.GetLODsCount() + 1)
119 Объявляет — FMeshDescription& BaseMeshDescription = Models.SourceModels.AddDefaulted_GetRef();
120 Вызывает FDatasmithMeshUtils::ToMeshDescription(Mesh, BaseMeshDescription, FDatasmithMeshUtils::GenerateBox)
122 Цикл — for (int32 LodIndex = 0; LodIndex < Mesh.GetLODsCount(); ++LodIndex)
124   Если (FDatasmithMesh* LodMesh = Mesh.GetLOD(LodIndex))
126     Объявляет — FMeshDescription& LodMeshDescription = Models.SourceModels.AddDefaulted_GetRef();
127     Вызывает FDatasmithMeshUtils::ToMeshDescription(*LodMesh, LodMeshDescription, FDatasmithMeshUtils::GenerateBox)
131 Возвращает Models
```

<a id="sym-939622"></a>

## FDatasmithMeshExporter::ExportToUObject

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 155 · function

```
TSharedPtr<IDatasmithMeshElement> FDatasmithMeshExporter::ExportToUObject(const TCHAR * Filepath,const TCHAR * Filename,FDatasmithMesh & Mesh,FDatasmithMesh * CollisionMesh,EDSExportLightmapUV LightmapUV)
```

AST · строки 155–164

```
157 Объявляет — FString FullPath(GetMeshFilePath(Filepath, Filename));
159 Объявляет — TSharedPtr<IDatasmithMeshElement> ExportedMeshElement;
160 Объявляет — FDatasmithMeshExporterOptions ExportOptions(FullPath, Mesh, LightmapUV, CollisionMesh);
161 Вызывает Impl->DoExport(ExportedMeshElement, ExportOptions)
163 Возвращает ExportedMeshElement
```

<a id="sym-939623"></a>

## FDatasmithMeshExporter::ExportToUObject

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 167 · function

```
bool FDatasmithMeshExporter::ExportToUObject(TSharedPtr<IDatasmithMeshElement> & MeshElement,const TCHAR * Filepath,FDatasmithMesh & Mesh,FDatasmithMesh * CollisionMesh,EDSExportLightmapUV LightmapUV)
```

AST · строки 167–173

```
169 Объявляет — FString FullPath(GetMeshFilePath(Filepath, MeshElement->GetName()));
170 Объявляет — FDatasmithMeshExporterOptions ExportOptions(FullPath, Mesh, LightmapUV, CollisionMesh);
172 Возвращает Impl->DoExport(MeshElement, ExportOptions)
```

<a id="sym-939624"></a>

## FDatasmithMeshExporter::ExportCloth

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 177 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FDatasmithMeshExporter::ExportCloth(FDatasmithCloth & Cloth,TSharedPtr<IDatasmithClothElement> & ClothElement,const TCHAR * FilePath,const TCHAR * AssetsOutputPath) const
```

AST · строки 177–203

```
179 Объявляет — FString Path = FPaths::SetExtension(FilePath, TEXT(".udscloth"));
180 Вызывает FPaths::NormalizeFilename(Path)
181 Объявляет — FString RelativeFilePath = Path;
182 Если (AssetsOutputPath)
184   Объявляет — FString Tmp(AssetsOutputPath);
185   Обновляет Tmp операцией += с TEXT('/')
186   Вызывает FPaths::MakePathRelativeTo(RelativeFilePath, *Tmp)
188 Вызывает ClothElement->SetFile(*RelativeFilePath)
190 Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileWriter(*Path));
191 Если (!Archive.IsValid())
193   Записывает в Impl->LastError значение FString::Printf(TEXT("Failed writing to file %s"), *Path)
194   Возвращает false
197 Объявляет — FDatasmithPackedCloths Pack;
198 Объявляет — FDatasmithClothInfo& Info = Pack.ClothInfos.AddDefaulted_GetRef();
199 Записывает в Info.Cloth значение Cloth
200 Объявляет — FMD5Hash OutHash = Pack.Serialize(*Archive);
202 Возвращает true
```

<a id="sym-939625"></a>

## FDatasmithMeshExporter::GetLastError

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithMeshExporter.cpp, строка 206 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FString FDatasmithMeshExporter::GetLastError() const
```

AST · строки 206–209

```
208 Возвращает Impl->LastError
```

<a id="sym-939626"></a>

## GetTypeHash

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 27 · function

```
uint32 GetTypeHash(const FMD5Hash & Hash)
```

AST · строки 27–31

```
29 Объявляет — uint32* HashAsInt32 = (uint32*)Hash.GetBytes();
30 Возвращает HashAsInt32[0] ^ HashAsInt32[1] ^ HashAsInt32[2] ^ HashAsInt32[3]
```

<a id="sym-939627"></a>

## FDatasmithSceneExporterImpl::FDatasmithSceneExporterImpl

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 36 · prototype

```
FDatasmithSceneExporterImpl::FDatasmithSceneExporterImpl()
```

[Разбор связанной реализации](symbols-0940.md#sym-939633)

<a id="sym-939628"></a>

## FDatasmithSceneExporterImpl::CheckBumpMaps

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 39 · prototype

```
void FDatasmithSceneExporterImpl::CheckBumpMaps(TSharedRef<IDatasmithScene> DatasmithScene)
```

[Разбор связанной реализации](symbols-0940.md#sym-939635)

Комментарий исходника

```
call this before export the actual bitmaps
```

<a id="sym-939629"></a>

## FDatasmithSceneExporterImpl::UpdateTextureElements

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 40 · prototype

```
void FDatasmithSceneExporterImpl::UpdateTextureElements(TSharedRef<IDatasmithScene> DatasmithScene)
```

[Разбор связанной реализации](symbols-0940.md#sym-939634)

<a id="sym-939630"></a>

## FDatasmithSceneExporterImpl::UpdateAssetOutputPath

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 41 · prototype

```
void FDatasmithSceneExporterImpl::UpdateAssetOutputPath()
```

[Разбор связанной реализации](symbols-0940.md#sym-939636)

<a id="sym-939631"></a>

## FDatasmithSceneExporterImpl::GetTextureModeFromPropertyName

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 43 · prototype

```
EDatasmithTextureMode FDatasmithSceneExporterImpl::GetTextureModeFromPropertyName(const FString & PropertyName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939637)

<a id="sym-939632"></a>

## FDatasmithSceneExporterImpl::GetFileNameWithHash

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 44 · prototype

```
FString FDatasmithSceneExporterImpl::GetFileNameWithHash(const FString & FullPath)
```

[Разбор связанной реализации](symbols-0940.md#sym-939638)

<a id="sym-939633"></a>

## FDatasmithSceneExporterImpl::FDatasmithSceneExporterImpl

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 56 · function

```
FDatasmithSceneExporterImpl::FDatasmithSceneExporterImpl()
```

AST · строки 56–59

```
57 Инициализирует — : ExportStartCycles(0)
58 Пустое тело функции.
```

<a id="sym-939634"></a>

## FDatasmithSceneExporterImpl::UpdateTextureElements

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 61 · function

```
void FDatasmithSceneExporterImpl::UpdateTextureElements(TSharedRef<IDatasmithScene> DatasmithScene)
```

AST · строки 61–110

```
63 Вызывает FDatasmithTextureUtils::CalculateTextureHashes(DatasmithScene)
66 Если (FDatasmithExportOptions::PathTexturesMode == EDSResizedTexturesPath::OriginalFolder || AssetsOutputPath.IsEmpty())
68   Завершает вызов без значения
71 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
72 Объявляет — TMap<FMD5Hash, FString> HashFilePathMap;
73 Объявляет — FDatasmithUniqueNameProvider TextureFileNameProvider;
75 Цикл — for (int32 i = 0; i < DatasmithScene->GetTexturesCount(); i++)
77   Объявляет — TSharedPtr< IDatasmithTextureElement > TextureElement = DatasmithScene->GetTexture(i);
79   Объявляет — FString TextureFileName = TextureElement->GetFile();
81   Объявляет — float RatioDone = float(i + 1) / float( DatasmithScene->GetTexturesCount() );
82   Если (ProgressManager.IsValid())
84     Вызывает ProgressManager->ProgressEvent(RatioDone, *FPaths::GetBaseFilename( TextureFileName ))
87   Объявляет — FString& NewFilename = HashFilePathMap.FindOrAdd(TextureElement->GetFileHash());
90   Если (NewFilename.IsEmpty())
92     Объявляет — const FString UniqueFileName = TextureFileNameProvider.GenerateUniqueName( FPaths::GetBaseFilename( TextureFileName ) );
93     Вызывает TextureFileNameProvider.AddExistingName( UniqueFileName )
94     Объявляет — const FString FileExtension = FPaths::GetExtension(TextureFileName, /*bIncludeDot=*/true);
95     Записывает в NewFilename значение FPaths::Combine(AssetsOutputPath, UniqueFileName + FileExtension)
98     Если (!FPaths::IsSamePath(*NewFilename, *TextureFileName))
100       Вызывает PlatformFile.CopyFile(*NewFilename, *TextureFileName)
105   Если (TextureFileName != NewFilename)
107     Вызывает TextureElement->SetFile(*NewFilename)
```

<a id="sym-939635"></a>

## FDatasmithSceneExporterImpl::CheckBumpMaps

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 112 · function

```
void FDatasmithSceneExporterImpl::CheckBumpMaps(TSharedRef<IDatasmithScene> DatasmithScene)
```

AST · строки 112–172

```
114 Цикл — for ( int32 MaterialIndex = 0; MaterialIndex < DatasmithScene->GetMaterialsCount(); ++MaterialIndex )
116   Объявляет — TSharedPtr< IDatasmithBaseMaterialElement > BaseMaterialElement = DatasmithScene->GetMaterial( MaterialIndex );
118   Если ( BaseMaterialElement->IsA( EDatasmithElementType::Material ) )
120     Объявляет — const TSharedPtr< IDatasmithMaterialElement >& MaterialElement = StaticCastSharedPtr< IDatasmithMaterialElement >( BaseMaterialElement );
122     Цикл — for (int32 j = 0; j < MaterialElement->GetShadersCount(); ++j )
124       Объявляет — TSharedPtr< IDatasmithShaderElement >& Shader = MaterialElement->GetShader(j);
126       Если (Shader->GetBumpComp()->GetMode() == EDatasmithCompMode::Regular && Shader->GetBumpComp()->GetParamSurfacesCount() == 1 && Shader->GetNormalComp()->GetParamSurfacesCount() == 0)
129         Объявляет — FString TextureName = Shader->GetBumpComp()->GetParamTexture(0);
130         Объявляет — FString NormalTextureName = TextureName + TEXT("_Norm");
132         Если ( !TextureName.IsEmpty() )
134           Объявляет — FDatasmithTextureSampler UVs = Shader->GetBumpComp()->GetParamTextureSampler(0);
136           Объявляет — TSharedPtr< IDatasmithTextureElement > TextureElement;
137           Объявляет — TSharedPtr< IDatasmithTextureElement > NormalTextureElement;
138           Цикл — for ( int32 TextureIndex = 0; TextureIndex < DatasmithScene->GetTexturesCount(); ++TextureIndex )
140             Если ( DatasmithScene->GetTexture( TextureIndex )->GetName() == TextureName )
142               Записывает в TextureElement значение DatasmithScene->GetTexture( TextureIndex )
144             Иначе
144               Если ( DatasmithScene->GetTexture( TextureIndex )->GetName() == NormalTextureName )
146                 Записывает в NormalTextureElement значение DatasmithScene->GetTexture( TextureIndex )
150           Если ( TextureElement )
152             Если ( !NormalTextureElement )
154               Записывает в NormalTextureElement значение FDatasmithSceneFactory::CreateTexture( *NormalTextureName )
156               Вызывает NormalTextureElement->SetRGBCurve( 1.f )
157               Вызывает NormalTextureElement->SetFile( TextureElement->GetFile() )
158               Вызывает NormalTextureElement->SetFileHash( TextureElement->GetFileHash() )
159               Вызывает NormalTextureElement->SetTextureMode( EDatasmithTextureMode::Bump )
161               Вызывает DatasmithScene->AddTexture( NormalTextureElement )
164             Вызывает Shader->GetNormalComp()->AddSurface( *NormalTextureName, UVs )
165             Вызывает Shader->GetBumpComp()->ClearSurface()
```

<a id="sym-939636"></a>

## FDatasmithSceneExporterImpl::UpdateAssetOutputPath

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 174 · function

```
void FDatasmithSceneExporterImpl::UpdateAssetOutputPath()
```

AST · строки 174–185

```
176 Если (Name.IsEmpty())
179   Записывает в AssetsOutputPath значение OutputPath
181 Иначе
181   Если (!OutputPath.IsEmpty())
183     Записывает в AssetsOutputPath значение FPaths::Combine(OutputPath, Name + TEXT("_Assets"))
```

<a id="sym-939637"></a>

## FDatasmithSceneExporterImpl::GetTextureModeFromPropertyName

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 187 · function

```
EDatasmithTextureMode FDatasmithSceneExporterImpl::GetTextureModeFromPropertyName(const FString & PropertyName)
```

AST · строки 187–203

```
189 Если (PropertyName.Find(TEXT("BUMP")) != INDEX_NONE)
191   Возвращает EDatasmithTextureMode::Bump
193 Иначе
193   Если (PropertyName.Find(TEXT("SPECULAR")) != INDEX_NONE)
195     Возвращает EDatasmithTextureMode::Specular
197   Иначе
197     Если (PropertyName.Find(TEXT("NORMAL")) != INDEX_NONE)
199       Возвращает EDatasmithTextureMode::Normal
202 Возвращает EDatasmithTextureMode::Diffuse
```

<a id="sym-939638"></a>

## FDatasmithSceneExporterImpl::GetFileNameWithHash

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 205 · function

```
FString FDatasmithSceneExporterImpl::GetFileNameWithHash(const FString & FullPath)
```

AST · строки 205–213

```
207 Объявляет — FString Hash = FMD5::HashAnsiString(*FullPath);
208 Объявляет — FString FileName = FPaths::GetBaseFilename(FullPath);
209 Объявляет — FString Extension = FPaths::GetExtension(FileName);
210 Записывает в FileName значение FileName + TEXT("_") + Hash + Extension
212 Возвращает FileName
```

<a id="sym-939639"></a>

## FDatasmithSceneExporter::FDatasmithSceneExporter

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 215 · function

```
FDatasmithSceneExporter::FDatasmithSceneExporter()
```

AST · строки 215–218

```
216 Инициализирует — : Impl( MakeUnique< FDatasmithSceneExporterImpl >() )
217 Пустое тело функции.
```

<a id="sym-939640"></a>

## FDatasmithSceneExporter::~FDatasmithSceneExporter

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 220 · prototype

```
FDatasmithSceneExporter::~FDatasmithSceneExporter()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939641"></a>

## FDatasmithSceneExporter::PreExport

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 223 · function

```
void FDatasmithSceneExporter::PreExport()
```

AST · строки 223–227

```
226 Записывает в Impl->ExportStartCycles значение FPlatformTime::Cycles64()
```

<a id="sym-939642"></a>

## FDatasmithSceneExporter::Export

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 229 · function

```
void FDatasmithSceneExporter::Export(TSharedRef<IDatasmithScene> DatasmithScene,bool bCleanupUnusedElements)
```

AST · строки 229–316

```
231 Если ( Impl->ExportStartCycles == 0 )
233   Записывает в Impl->ExportStartCycles значение FPlatformTime::Cycles64()
236 Объявляет — FString FilePath = FPaths::Combine(Impl->OutputPath, Impl->Name ) + TEXT(".") + FDatasmithUtils::GetFileExtension();
238 Объявляет — TUniquePtr<FArchive> Archive( IFileManager::Get().CreateFileWriter( *FilePath ) );
240 Если ( !Archive.IsValid() )
242   Если ( Impl->Logger.IsValid() )
244     Вызывает Impl->Logger->AddGeneralError( *( TEXT("Unable to create file ") + FilePath + TEXT(", Aborting the export process") ) )
246   Завершает вызов без значения
249 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
250 Вызывает PlatformFile.CreateDirectoryTree( *Impl->AssetsOutputPath )
253 Вызывает Impl->CheckBumpMaps( DatasmithScene )
255 Вызывает FDatasmithSceneUtils::CleanUpScene(DatasmithScene, bCleanupUnusedElements)
258 Вызывает Impl->UpdateTextureElements( DatasmithScene )
261 Объявляет — FString AbsoluteDir = Impl->OutputPath + TEXT("/");
263 Цикл — for ( int32 MeshIndex = 0; MeshIndex < DatasmithScene->GetMeshesCount(); ++MeshIndex )
265   Объявляет — TSharedPtr< IDatasmithMeshElement > Mesh = DatasmithScene->GetMesh( MeshIndex );
267   Объявляет — FString RelativePath = Mesh->GetFile();
268   Вызывает FPaths::MakePathRelativeTo( RelativePath, *AbsoluteDir )
270   Вызывает Mesh->SetFile( *RelativePath )
273 Цикл — for ( int32 TextureIndex = 0; TextureIndex < DatasmithScene->GetTexturesCount(); ++TextureIndex )
275   Объявляет — TSharedPtr< IDatasmithTextureElement > Texture = DatasmithScene->GetTexture( TextureIndex );
277   Объявляет — FString TextureFile = Texture->GetFile();
278   Вызывает FPaths::MakePathRelativeTo( TextureFile, *AbsoluteDir )
279   Вызывает Texture->SetFile( *TextureFile )
282 Объявляет — FDatasmithAnimationSerializer AnimSerializer;
283 Объявляет — int32 NumSequences = DatasmithScene->GetLevelSequencesCount();
284 Цикл — for (int32 SequenceIndex = 0; SequenceIndex < NumSequences; ++SequenceIndex)
286   Объявляет — const TSharedPtr<IDatasmithLevelSequenceElement>& LevelSequence = DatasmithScene->GetLevelSequence(SequenceIndex);
287   Если (LevelSequence.IsValid())
289     Объявляет — FString AnimFilePath = FPaths::Combine(Impl->AssetsOutputPath, LevelSequence->GetName()) + DATASMITH_ANIMATION_EXTENSION;
291     Если (AnimSerializer.Serialize(LevelSequence.ToSharedRef(), *AnimFilePath))
293       Объявляет — TUniquePtr<FArchive> AnimArchive(IFileManager::Get().CreateFileReader(*AnimFilePath));
294       Если (AnimArchive)
296         Вызывает LevelSequence->SetFileHash(FMD5Hash::HashFileFromArchive(AnimArchive.Get()))
299       Вызывает FPaths::MakePathRelativeTo(AnimFilePath, *AbsoluteDir)
300       Вызывает LevelSequence->SetFile(*AnimFilePath)
306 Объявляет — int ElapsedTime = (int)FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - Impl->ExportStartCycles);
307 Вызывает DatasmithScene->SetExportDuration( ElapsedTime )
309 Объявляет — FDatasmithSceneXmlWriter DatasmithSceneXmlWriter;
310 Вызывает DatasmithSceneXmlWriter.Serialize( DatasmithScene, *Archive )
312 Вызывает Archive->Close()
315 Вызывает FDatasmithExporterManager::RunGarbageCollection()
```

<a id="sym-939643"></a>

## FDatasmithSceneExporter::Reset

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 318 · function

```
void FDatasmithSceneExporter::Reset()
```

AST · строки 318–324

```
320 Записывает в Impl->ProgressManager значение nullptr
321 Записывает в Impl->Logger значение nullptr
323 Записывает в Impl->ExportStartCycles значение 0
```

<a id="sym-939644"></a>

## FDatasmithSceneExporter::SetProgressManager

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 326 · function

```
void FDatasmithSceneExporter::SetProgressManager(const TSharedPtr<IDatasmithProgressManager> & InProgressManager)
```

Выполняет присваивание Impl->ProgressManager из InProgressManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 326–329

```
328 Записывает в Impl->ProgressManager значение InProgressManager
```

<a id="sym-939645"></a>

## FDatasmithSceneExporter::SetLogger

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 331 · function

```
void FDatasmithSceneExporter::SetLogger(const TSharedPtr<FDatasmithLogger> & InLogger)
```

Выполняет присваивание Impl->Logger из InLogger. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в Impl->Logger значение InLogger
```

<a id="sym-939646"></a>

## FDatasmithSceneExporter::SetName

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 336 · function

```
void FDatasmithSceneExporter::SetName(const TCHAR * InName)
```

AST · строки 336–340

```
338 Записывает в Impl->Name значение InName
339 Вызывает Impl->UpdateAssetOutputPath()
```

<a id="sym-939647"></a>

## FDatasmithSceneExporter::GetName

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 342 · function

```
const TCHAR * FDatasmithSceneExporter::GetName() const
```

AST · строки 342–345

```
344 Возвращает *Impl->Name
```

<a id="sym-939648"></a>

## FDatasmithSceneExporter::SetOutputPath

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 347 · function

```
void FDatasmithSceneExporter::SetOutputPath(const TCHAR * InOutputPath)
```

AST · строки 347–352

```
349 Записывает в Impl->OutputPath значение InOutputPath
350 Вызывает FPaths::NormalizeDirectoryName( Impl->OutputPath )
351 Вызывает Impl->UpdateAssetOutputPath()
```

<a id="sym-939649"></a>

## FDatasmithSceneExporter::GetOutputPath

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 354 · function

```
const TCHAR * FDatasmithSceneExporter::GetOutputPath() const
```

AST · строки 354–357

```
356 Возвращает *Impl->OutputPath
```

<a id="sym-939650"></a>

## FDatasmithSceneExporter::GetAssetsOutputPath

Source/Developer/Datasmith/DatasmithExporter/Private/DatasmithSceneExporter.cpp, строка 359 · function

```
const TCHAR * FDatasmithSceneExporter::GetAssetsOutputPath() const
```

AST · строки 359–362

```
361 Возвращает *Impl->AssetsOutputPath
```

<a id="sym-939651"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithDirectLink.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDatasmithDirectLinkExporterAPI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-939652"></a>

## FDatasmithDirectLink::ValidateCommunicationSetup

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithDirectLink.h, строка 24 · prototype

```
int32 FDatasmithDirectLink::ValidateCommunicationSetup()
```

[Разбор связанной реализации](symbols-0940.md#sym-939565)

<a id="sym-939653"></a>

## FDatasmithDirectLink::Shutdown

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithDirectLink.h, строка 25 · prototype

```
bool FDatasmithDirectLink::Shutdown()
```

[Разбор связанной реализации](symbols-0940.md#sym-939566)

<a id="sym-939654"></a>

## FDatasmithDirectLink::FDatasmithDirectLink

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithDirectLink.h, строка 28 · prototype

```
FDatasmithDirectLink::FDatasmithDirectLink()
```

[Разбор связанной реализации](symbols-0940.md#sym-939567)

<a id="sym-939655"></a>

## FDatasmithDirectLink::InitializeForScene

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithDirectLink.h, строка 30 · prototype

```
bool FDatasmithDirectLink::InitializeForScene(const TSharedRef<IDatasmithScene> & Scene)
```

[Разбор связанной реализации](symbols-0940.md#sym-939568)

<a id="sym-939656"></a>

## FDatasmithDirectLink::UpdateScene

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithDirectLink.h, строка 31 · prototype

```
bool FDatasmithDirectLink::UpdateScene(const TSharedRef<IDatasmithScene> & Scene)
```

[Разбор связанной реализации](symbols-0940.md#sym-939569)

<a id="sym-939657"></a>

## FDatasmithDirectLink::CloseCurrentSource

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithDirectLink.h, строка 36 · prototype

```
void FDatasmithDirectLink::CloseCurrentSource()
```

[Разбор связанной реализации](symbols-0940.md#sym-939570)

Комментарий исходника

```
Close the initialized DirectLink source if any.
```

<a id="sym-939658"></a>

## FDatasmithDirectLink::GetEnpoint

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithDirectLink.h, строка 38 · prototype

```
TSharedRef<DirectLink::FEndpoint,ESPMode::ThreadSafe> FDatasmithDirectLink::GetEnpoint()
```

[Разбор связанной реализации](symbols-0940.md#sym-939571)

<a id="sym-939659"></a>

## FDatasmithExporterManager::Initialize

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithExporterManager.h, строка 45 · prototype

```
bool FDatasmithExporterManager::Initialize()
```

[Разбор связанной реализации](symbols-0940.md#sym-939591)

Комментарий исходника

```
Initializes the Datasmith Exporter module with the default settings

Needs to be called before starting any export or using any other features of the datasmith export.
Must be called once

@return True if the initialization was successful
```

<a id="sym-939660"></a>

## FDatasmithExporterManager::Initialize

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithExporterManager.h, строка 57 · prototype

```
bool FDatasmithExporterManager::Initialize(const FInitOptions & InitOptions)
```

[Разбор связанной реализации](symbols-0940.md#sym-939592)

<a id="sym-939661"></a>

## FDatasmithExporterManager::Shutdown

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithExporterManager.h, строка 63 · prototype

```
void FDatasmithExporterManager::Shutdown()
```

[Разбор связанной реализации](symbols-0940.md#sym-939593)

Комментарий исходника

```
Shuts down the Datasmith Exporter module.
Must be called when the process performing exports exits
```

<a id="sym-939662"></a>

## FDatasmithExporterManager::RunGarbageCollection

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithExporterManager.h, строка 70 · prototype

```
bool FDatasmithExporterManager::RunGarbageCollection()
```

[Разбор связанной реализации](symbols-0940.md#sym-939594)

Комментарий исходника

```
Run the unreal engine garbage collection on the proper thread
Exporter code that want to run garbage collection should use this function instead of the standard engine function
@return whether the Garbage Collection ran.
```

<a id="sym-939663"></a>

## FDatasmithExporterManager::PushCommandIntoGameThread

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithExporterManager.h, строка 76 · prototype

```
void FDatasmithExporterManager::PushCommandIntoGameThread(FSimpleDelegate && Command,bool bWakeUpGameThread=false)
```

[Разбор связанной реализации](symbols-0940.md#sym-939596)

Комментарий исходника

```
Enqueue a command into the game thread for execution
```

<a id="sym-939664"></a>

## FDatasmithExporterManager::WasInitializedWithMessaging

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithExporterManager.h, строка 81 · prototype

```
bool FDatasmithExporterManager::WasInitializedWithMessaging()
```

[Разбор связанной реализации](symbols-0940.md#sym-939597)

Комментарий исходника

```
Returns if the Exporter Manager was initialized with enabled network capabilities.
```

<a id="sym-939665"></a>

## FDatasmithExporterManager::WasInitializedWithGameThread

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithExporterManager.h, строка 86 · prototype

```
bool FDatasmithExporterManager::WasInitializedWithGameThread()
```

[Разбор связанной реализации](symbols-0940.md#sym-939598)

Комментарий исходника

```
Returns if the Exporter Manager is running its own game thread.
```

<a id="sym-939666"></a>

## FDatasmithLogger::FDatasmithLogger

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 16 · prototype

```
FDatasmithLogger::FDatasmithLogger()
```

[Разбор связанной реализации](symbols-0940.md#sym-939599)

<a id="sym-939667"></a>

## FDatasmithLogger::~FDatasmithLogger

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 17 · prototype

```
FDatasmithLogger::~FDatasmithLogger()
```

[Разбор связанной реализации](symbols-0940.md#sym-939600)

<a id="sym-939668"></a>

## FDatasmithLogger::AddGeneralError

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 19 · prototype

```
void FDatasmithLogger::AddGeneralError(const TCHAR * InError)
```

[Разбор связанной реализации](symbols-0940.md#sym-939601)

<a id="sym-939669"></a>

## FDatasmithLogger::GetGeneralErrorsCount

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 20 · prototype

```
int32 FDatasmithLogger::GetGeneralErrorsCount()
```

[Разбор связанной реализации](symbols-0940.md#sym-939602)

<a id="sym-939670"></a>

## FDatasmithLogger::GetGeneralError

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 21 · prototype

```
const TCHAR * FDatasmithLogger::GetGeneralError(int32 Index) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939603)

<a id="sym-939671"></a>

## FDatasmithLogger::ResetGeneralErrors

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 22 · prototype

```
void FDatasmithLogger::ResetGeneralErrors()
```

[Разбор связанной реализации](symbols-0940.md#sym-939604)

<a id="sym-939672"></a>

## FDatasmithLogger::AddTextureError

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 24 · prototype

```
void FDatasmithLogger::AddTextureError(const TCHAR * InError)
```

[Разбор связанной реализации](symbols-0940.md#sym-939605)

<a id="sym-939673"></a>

## FDatasmithLogger::GetTextureErrorsCount

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 25 · prototype

```
int32 FDatasmithLogger::GetTextureErrorsCount()
```

[Разбор связанной реализации](symbols-0940.md#sym-939606)

<a id="sym-939674"></a>

## FDatasmithLogger::GetTextureError

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 26 · prototype

```
const TCHAR * FDatasmithLogger::GetTextureError(int32 Index) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939607)

<a id="sym-939675"></a>

## FDatasmithLogger::ResetTextureErrors

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 27 · prototype

```
void FDatasmithLogger::ResetTextureErrors()
```

[Разбор связанной реализации](symbols-0940.md#sym-939608)

<a id="sym-939676"></a>

## FDatasmithLogger::AddMissingAssetError

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 29 · prototype

```
void FDatasmithLogger::AddMissingAssetError(const TCHAR * InError)
```

[Разбор связанной реализации](symbols-0940.md#sym-939609)

<a id="sym-939677"></a>

## FDatasmithLogger::GetMissingAssetErrorsCount

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 30 · prototype

```
int32 FDatasmithLogger::GetMissingAssetErrorsCount()
```

[Разбор связанной реализации](symbols-0940.md#sym-939610)

<a id="sym-939678"></a>

## FDatasmithLogger::GetMissingAssetError

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 31 · prototype

```
const TCHAR * FDatasmithLogger::GetMissingAssetError(int32 Index) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939611)

<a id="sym-939679"></a>

## FDatasmithLogger::ResetMissingAssetErrors

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithLogger.h, строка 32 · prototype

```
void FDatasmithLogger::ResetMissingAssetErrors()
```

[Разбор связанной реализации](symbols-0940.md#sym-939612)

<a id="sym-939680"></a>

## FDatasmithMeshExporter::FDatasmithMeshExporter

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithMeshExporter.h, строка 16 · prototype

```
FDatasmithMeshExporter::FDatasmithMeshExporter()
```

[Разбор связанной реализации](symbols-0940.md#sym-939617)

<a id="sym-939681"></a>

## FDatasmithMeshExporter::~FDatasmithMeshExporter

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithMeshExporter.h, строка 17 · prototype

```
FDatasmithMeshExporter::~FDatasmithMeshExporter()
```

[Разбор связанной реализации](symbols-0940.md#sym-939618)

<a id="sym-939682"></a>

## FDatasmithMeshExporter::ExportToUObject

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithMeshExporter.h, строка 30 · prototype

```
TSharedPtr<IDatasmithMeshElement> FDatasmithMeshExporter::ExportToUObject(const TCHAR * Filepath,const TCHAR * Filename,FDatasmithMesh & Mesh,FDatasmithMesh * CollisionMesh,EDSExportLightmapUV LightmapUV)
```

[Разбор связанной реализации](symbols-0940.md#sym-939622)

Комментарий исходника

```
Exports the DatasmithMesh as a UObject.

@param Filepath		The path where the resulting file will be written
@param Filename		The name of the file to export to, without any path or extension
@param Mesh	        The mesh to export
@param CollisionMesh An optional collision mesh
@param LightmapUV	The UV generation export option

@return				A IDatasmithMeshElement that refers to the exported file
```

<a id="sym-939683"></a>

## FDatasmithMeshExporter::ExportToUObject

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithMeshExporter.h, строка 43 · prototype

```
bool FDatasmithMeshExporter::ExportToUObject(TSharedPtr<IDatasmithMeshElement> & MeshElement,const TCHAR * Filepath,FDatasmithMesh & Mesh,FDatasmithMesh * CollisionMesh,EDSExportLightmapUV LightmapUV)
```

[Разбор связанной реализации](symbols-0940.md#sym-939623)

Комментарий исходника

```
Exports a FDatasmithMesh as a UObject and link it to the given IDatasmithMeshElementElement.

@param MeshElement	The existing MeshElement for which we want to export a FDatasmithMesh, the name of the MeshElement will determine the name of the exported file.
@param Filepath		The path where the resulting file will be written
@param Mesh	        The mesh to export
@param CollisionMesh An optional collision mesh
@param LightmapUV	The UV generation export option

@return				True if export was successful.
```

<a id="sym-939684"></a>

## FDatasmithMeshExporter::ExportCloth

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithMeshExporter.h, строка 47 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FDatasmithMeshExporter::ExportCloth(class FDatasmithCloth & Cloth,TSharedPtr<class IDatasmithClothElement> & ClothElement,const TCHAR * FilePath,const TCHAR * AssetsOutputPath) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939624)

<a id="sym-939685"></a>

## FDatasmithMeshExporter::GetLastError

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithMeshExporter.h, строка 53 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FString FDatasmithMeshExporter::GetLastError() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939625)

Комментарий исходника

```
@return The error that happened during the last export, if any
```

<a id="sym-939686"></a>

## IDatasmithProgressManager::~IDatasmithProgressManager

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithProgressManager.h, строка 14 · function

```
IDatasmithProgressManager::~IDatasmithProgressManager()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-939687"></a>

## IDatasmithProgressManager::ProgressEvent

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithProgressManager.h, строка 22 · prototype

```
void IDatasmithProgressManager::ProgressEvent(float InProgressRatio,const TCHAR * InProgressString)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939688"></a>

## FDatasmithSceneExporter::FDatasmithSceneExporter

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 24 · prototype

```
FDatasmithSceneExporter::FDatasmithSceneExporter()
```

[Разбор связанной реализации](symbols-0940.md#sym-939639)

<a id="sym-939689"></a>

## FDatasmithSceneExporter::~FDatasmithSceneExporter

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 25 · prototype

```
FDatasmithSceneExporter::~FDatasmithSceneExporter()
```

[Разбор связанной реализации](symbols-0940.md#sym-939640)

<a id="sym-939690"></a>

## FDatasmithSceneExporter::PreExport

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 30 · prototype

```
void FDatasmithSceneExporter::PreExport()
```

[Разбор связанной реализации](symbols-0940.md#sym-939641)

Комментарий исходника

```
Indicates that we're starting the export process. Starts the export metrics.
```

<a id="sym-939691"></a>

## FDatasmithSceneExporter::Export

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 38 · prototype

```
void FDatasmithSceneExporter::Export(TSharedRef<IDatasmithScene> DatasmithScene,bool bCleanupUnusedElements=true)
```

[Разбор связанной реализации](symbols-0940.md#sym-939642)

Комментарий исходника

```
Exports the entire scene.
It will create the scene file as well as the resized textures (in case of resize is enabled).

@param bCleanupUnusedElements Remove unused meshes, textures and materials before exporting
```

<a id="sym-939692"></a>

## FDatasmithSceneExporter::Reset

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 42 · prototype

```
void FDatasmithSceneExporter::Reset()
```

[Разбор связанной реализации](symbols-0940.md#sym-939643)

Комментарий исходника

```
Resets all the settings on the scene
```

<a id="sym-939693"></a>

## FDatasmithSceneExporter::SetProgressManager

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 45 · prototype

```
void FDatasmithSceneExporter::SetProgressManager(const TSharedPtr<IDatasmithProgressManager> & InProgressManager)
```

[Разбор связанной реализации](symbols-0940.md#sym-939644)

Комментарий исходника

```
Sets the progress manager for visual feedback on exporting
```

<a id="sym-939694"></a>

## FDatasmithSceneExporter::SetLogger

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 48 · prototype

```
void FDatasmithSceneExporter::SetLogger(const TSharedPtr<FDatasmithLogger> & InLogger)
```

[Разбор связанной реализации](symbols-0940.md#sym-939645)

Комментарий исходника

```
Sets the logger to store the summary of the export process
```

<a id="sym-939695"></a>

## FDatasmithSceneExporter::SetName

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 51 · prototype

```
void FDatasmithSceneExporter::SetName(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939646)

Комментарий исходника

```
Sets the name of the scene to export. The resulting file and folder will use this name.
```

<a id="sym-939696"></a>

## FDatasmithSceneExporter::GetName

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 54 · prototype

```
const TCHAR * FDatasmithSceneExporter::GetName() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939647)

Комментарий исходника

```
Gets the name of the scene to export.
```

<a id="sym-939697"></a>

## FDatasmithSceneExporter::SetOutputPath

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 59 · prototype

```
void FDatasmithSceneExporter::SetOutputPath(const TCHAR * InOutputPath)
```

[Разбор связанной реализации](symbols-0940.md#sym-939648)

Комментарий исходника

```
Sets the output path to where this scene will be exported.
```

<a id="sym-939698"></a>

## FDatasmithSceneExporter::GetOutputPath

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 60 · prototype

```
const TCHAR * FDatasmithSceneExporter::GetOutputPath() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939649)

<a id="sym-939699"></a>

## FDatasmithSceneExporter::GetAssetsOutputPath

Source/Developer/Datasmith/DatasmithExporter/Public/DatasmithSceneExporter.h, строка 65 · prototype

```
const TCHAR * FDatasmithSceneExporter::GetAssetsOutputPath() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939650)

Комментарий исходника

```
Gets the path to the assets output folder. This is where we output the mesh files, textures, etc.
```

<a id="sym-939700"></a>

## IMPLEMENT_MODULE

Source/Developer/Datasmith/DatasmithExporterUI/Private/DatasmithExporterUIModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FDatasmithExporterUIModule,DatasmithExporterUI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-939701"></a>

## GExporterUIModule

Source/Developer/Datasmith/DatasmithExporterUI/Private/DatasmithExporterUIModule.cpp, строка 12 · prototype

```
std::atomic<class FDatasmithExporterUIModule * > GExporterUIModule(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-939702"></a>

## IDatasmithExporterUIModule::Get

Source/Developer/Datasmith/DatasmithExporterUI/Private/DatasmithExporterUIModule.cpp, строка 14 · function

```
IDatasmithExporterUIModule * IDatasmithExporterUIModule::Get()
```

AST · строки 14–17

```
16 Возвращает GExporterUIModule
```

<a id="sym-939703"></a>

## FDatasmithExporterUIModule::StartupModule

Source/Developer/Datasmith/DatasmithExporterUI/Private/DatasmithExporterUIModule.cpp, строка 19 · function

```
void FDatasmithExporterUIModule::StartupModule()
```

AST · строки 19–29

```
21 Записывает в GExporterUIModule значение this
23 Ветка препроцессора — #if IS_PROGRAM
24   Если ( FDatasmithExporterManager::WasInitializedWithMessaging() )
26     Записывает в DirectLinkUI значение MakeUnique<FDirectLinkUI>()
```

<a id="sym-939704"></a>

## FDatasmithExporterUIModule::GetDirectLinkExporterUI

Source/Developer/Datasmith/DatasmithExporterUI/Private/DatasmithExporterUIModule.cpp, строка 31 · function

```
IDirectLinkUI * FDatasmithExporterUIModule::GetDirectLinkExporterUI() const
```

Возвращает результат DirectLinkUI.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает DirectLinkUI.Get()
```

<a id="sym-939705"></a>

## FDatasmithExporterUIModule::SupportsDynamicReloading

Source/Developer/Datasmith/DatasmithExporterUI/Private/DatasmithExporterUIModule.h, строка 14 · function

```
bool FDatasmithExporterUIModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 14–17

```
16 Возвращает false
```

<a id="sym-939706"></a>

## FDatasmithExporterUIModule::StartupModule

Source/Developer/Datasmith/DatasmithExporterUI/Private/DatasmithExporterUIModule.h, строка 19 · prototype

```
void FDatasmithExporterUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0940.md#sym-939703)

<a id="sym-939707"></a>

## FDatasmithExporterUIModule::GetDirectLinkExporterUI

Source/Developer/Datasmith/DatasmithExporterUI/Private/DatasmithExporterUIModule.h, строка 21 · prototype

```
IDirectLinkUI * FDatasmithExporterUIModule::GetDirectLinkExporterUI() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939704)

<a id="sym-939708"></a>

## DirectLinkUIUtils::GetConfigPath

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 31 · function

```
FString DirectLinkUIUtils::GetConfigPath()
```

AST · строки 31–34

```
33 Возвращает FPaths::Combine( FPaths::GeneratedConfigDir(), TEXT("DirectLinkExporter") ).Append( TEXT(".ini") )
33 Операция — ;
```

<a id="sym-939709"></a>

## DirectLinkUIUtils::GetConfigCacheDirectorySectionAndValue

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 36 · function

```
FString DirectLinkUIUtils::GetConfigCacheDirectorySectionAndValue(bool bInDefaultCacheDir)
```

AST · строки 36–39

```
38 Возвращает bInDefaultCacheDir ? TEXT("DLDefaultCacheFolder") : TEXT("DLCacheFolder")
```

<a id="sym-939710"></a>

## DirectLinkUIUtils::GetWindowTitleAlignement

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 41 · function

```
EHorizontalAlignment DirectLinkUIUtils::GetWindowTitleAlignement()
```

AST · строки 41–59

```
43 Объявляет — EWindowTitleAlignment::Type TitleAlignment = FSlateApplicationBase::Get().GetPlatformApplication()->GetWindowTitleAlignment();
44 Объявляет — EHorizontalAlignment TitleContentAlignment;
46 Если ( TitleAlignment == EWindowTitleAlignment::Left )
48   Записывает в TitleContentAlignment значение HAlign_Left
50 Иначе
50   Если ( TitleAlignment == EWindowTitleAlignment::Center )
52     Записывает в TitleContentAlignment значение HAlign_Center
54   Иначе
56     Записывает в TitleContentAlignment значение HAlign_Right
58 Возвращает TitleContentAlignment
```

<a id="sym-939711"></a>

## FDirectLinkUI::FDirectLinkUI

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 64 · function

```
FDirectLinkUI::FDirectLinkUI()
```

AST · строки 64–104

```
65 Инициализирует — : StreamWindowSize(StreamWindowDefaultSize)
67 Объявляет — const FString ConfigPath = DirectLinkUIUtils::GetConfigPath();
68 Объявляет — const FString DirectLinkCacheSectionAndValue = DirectLinkUIUtils::GetConfigCacheDirectorySectionAndValue( false );
69 Объявляет — const FString DirectLinkDefaultCacheSectionAndValue = DirectLinkUIUtils::GetConfigCacheDirectorySectionAndValue( true );
71 Объявляет — FScopeLock Lock( &CriticalSectionCacheDirectory );
74 Вызывает GConfig->GetString(*DirectLinkDefaultCacheSectionAndValue, *DirectLinkDefaultCacheSectionAndValue, DefaultDirectLinkCacheDirectory, ConfigPath)
76 Если (DefaultDirectLinkCacheDirectory.IsEmpty() || !FPaths::DirectoryExists(DefaultDirectLinkCacheDirectory))
78   Если (DefaultDirectLinkCacheDirectory.IsEmpty() || !IFileManager::Get().MakeDirectory(*DefaultDirectLinkCacheDirectory, true))
80     Записывает в DefaultDirectLinkCacheDirectory значение FPaths::Combine(FPlatformProcess::UserTempDir(), TEXT("DLExporter"))
81     Если (!FPaths::DirectoryExists(DefaultDirectLinkCacheDirectory))
83       Вызывает ensure(IFileManager::Get().MakeDirectory(*DefaultDirectLinkCacheDirectory, true))
89 Вызывает GConfig->SetString(*DirectLinkDefaultCacheSectionAndValue, *DirectLinkDefaultCacheSectionAndValue, *DefaultDirectLinkCacheDirectory, ConfigPath)
92 Вызывает GConfig->GetString(*DirectLinkCacheSectionAndValue, *DirectLinkCacheSectionAndValue, DirectLinkCacheDirectory, ConfigPath)
94 Если (DirectLinkCacheDirectory.IsEmpty() || !FPaths::DirectoryExists(DirectLinkCacheDirectory))
96   Если (DirectLinkCacheDirectory.IsEmpty() || !IFileManager::Get().MakeDirectory(*DirectLinkCacheDirectory, true))
98     Записывает в DirectLinkCacheDirectory значение DefaultDirectLinkCacheDirectory
103 Вызывает GConfig->SetString(*DirectLinkCacheSectionAndValue, *DirectLinkCacheSectionAndValue, *DirectLinkCacheDirectory, ConfigPath)
```

<a id="sym-939712"></a>

## FDirectLinkUI::SetStreamWindowCenter

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 106 · function

```
void FDirectLinkUI::SetStreamWindowCenter(int InCenterX,int InCenterY)
```

AST · строки 106–110

```
108 Записывает в StreamWindowCenterSet значение true
109 Записывает в StreamWindowPosition значение FVector2D(InCenterX, InCenterY) - (StreamWindowSize / 2)
```

<a id="sym-939713"></a>

## FDirectLinkUI::OpenDirectLinkStreamWindow

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 112 · function

```
void FDirectLinkUI::OpenDirectLinkStreamWindow()
```

AST · строки 112–186

```
114 Объявляет — FSimpleDelegate RunOnUIThread;
116 Объявляет — TSharedRef<DirectLink::FEndpoint, ESPMode::ThreadSafe> Enpoint = FDatasmithDirectLink::GetEnpoint();
118 Вызывает RunOnUIThread.BindLambda( [this, Enpoint]() { if ( TSharedPtr<SWindow> OpennWindow = DirectLinkWindow.Pin() ) { // Cancel the minimize OpennWindow->BringToFront(); OpennWindow->HACK_ForceToFront(); OpennWindow->FlashWindow(); } else { EAutoCenter AutoCenterValue = StreamWindowClosedBefore ? (EAutoCenter::None) : (StreamWindowCenterSet ? EAutoCenter::None : EAutoCenter::PrimaryWorkArea); // This window setup might be an issue on mac where users often expect os borders on their window TSharedRef<SWindow> Window = SNew( SWindow ) .CreateTitleBar( false ) .ClientSize( StreamWindowDefaultSize ) .AutoCenter( AutoCenterValue ) .SizingRule( ESizingRule::UserSized ) .FocusWhenFirstShown( true ) .Title( LOCTEXT("DirectlinkStreamManagerWindowTitle", "Datasmith Direct Link Connection Status") ); if ( AutoCenterValue == EAutoCenter::None ) { Window->ReshapeWindow( StreamWindowPosition, StreamWindowSize ); } TSharedRef<SWindowTitleBar> WindowTitleBar = SNew( SWindowTitleBar, Window, nullptr, DirectLinkUIUtils::GetWindowTitleAlignement() ) .Visibility( EVisibility::Visible ) .ShowAppIcon( false ); Window->SetTitleBar( WindowTitleBar ); Window->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ WindowTitleBar ] + SVerticalBox::Slot() .FillHeight( 1.f ) [ SNew( SBorder ) .BorderImage( FCoreStyle::Get().GetBrush( "ToolPanel.GroupBorder" ) ) [ SNew( SDirectLinkStreamManager, Enpoint ) // There can only be one window that change this value (no locks required here) .DefaultCacheDirectory( DirectLinkCacheDirectory ) // The slate application should always be close before this module. .OnCacheDirectoryChanged_Raw( this, &FDirectLinkUI::OnCacheDirectoryChanged ) .OnCacheDirectoryReset_Raw( this, &FDirectLinkUI::OnCacheDirectoryReset ) ] ] ); Window->SetOnWindowClosed( FOnWindowClosed::CreateRaw(this, &FDirectLinkUI::WindowClosed) ); DirectLinkWindow = Window; FSlateApplication::Get().AddWindow( Window, true ); Window->HACK_ForceToFront(); } })
181 Ветка препроцессора — #if IS_PROGRAM
182   Вызывает FDatasmithExporterManager::PushCommandIntoGameThread(MoveTemp(RunOnUIThread))
183   Ветка препроцессора — #else
184     Вызывает RunOnUIThread.Execute()
```

<a id="sym-939714"></a>

## FDirectLinkUI::OpenDirectLinkStreamWindow::__anon65bddb0f0102

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 119 · function

```
FDirectLinkUI::OpenDirectLinkStreamWindow::__anon65bddb0f0102()
```

Лямбда AST · строки 119–179

```
118 Захват лямбды — [this, Enpoint]
120 Если ( TSharedPtr<SWindow> OpennWindow = DirectLinkWindow.Pin() )
123   Вызывает OpennWindow->BringToFront()
125   Вызывает OpennWindow->HACK_ForceToFront()
126   Вызывает OpennWindow->FlashWindow()
128 Иначе
130   Объявляет — EAutoCenter AutoCenterValue = StreamWindowClosedBefore ? (EAutoCenter::None) : (StreamWindowCenterSet ? EAutoCenter::None : EAutoCenter::PrimaryWorkArea);
133   Объявляет — TSharedRef<SWindow> Window = SNew( SWindow ) .CreateTitleBar( false ) .ClientSize( StreamWindowDefaultSize ) .AutoCenter( AutoCenterValue ) .SizingRule( ESizingRule::UserSized ) .FocusWhenFirstShown( true ) .Title( LOCTEXT("DirectlinkStreamManagerWindowTitle", "Datasmith Direct Link Connection Status") );
141   Если ( AutoCenterValue == EAutoCenter::None )
143     Вызывает Window->ReshapeWindow( StreamWindowPosition, StreamWindowSize )
146   Объявляет — TSharedRef<SWindowTitleBar> WindowTitleBar = SNew( SWindowTitleBar, Window, nullptr, DirectLinkUIUtils::GetWindowTitleAlignement() ) .Visibility( EVisibility::Visible ) .ShowAppIcon( false );
150   Вызывает Window->SetTitleBar( WindowTitleBar )
152   Вызывает Window->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ WindowTitleBar ] + SVerticalBox::Slot() .FillHeight( 1.f ) [ SNew( SBorder ) .BorderImage( FCoreStyle::Get().GetBrush( "ToolPanel.GroupBorder" ) ) [ SNew( SDirectLinkStreamManager, Enpoint ) // There can only be one window that change this value (no locks required here) .DefaultCacheDirectory( DirectLinkCacheDirectory ) // The slate application should always be close before this module. .OnCacheDirectoryChanged_Raw( this, &FDirectLinkUI::OnCacheDirectoryChanged ) .OnCacheDirectoryReset_Raw( this, &FDirectLinkUI::OnCacheDirectoryReset ) ] ] )
174   Вызывает Window->SetOnWindowClosed( FOnWindowClosed::CreateRaw(this, &FDirectLinkUI::WindowClosed) )
175   Записывает в DirectLinkWindow значение Window
176   Вызывает FSlateApplication::Get().AddWindow( Window, true )
177   Вызывает Window->HACK_ForceToFront()
```

<a id="sym-939715"></a>

## FDirectLinkUI::WindowClosed

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 188 · function

```
void FDirectLinkUI::WindowClosed(const TSharedRef<SWindow> & WindowArg)
```

AST · строки 188–194

```
190 Записывает в StreamWindowClosedBefore значение true
192 Записывает в StreamWindowSize значение WindowArg->GetSizeInScreen()
193 Записывает в StreamWindowPosition значение WindowArg->GetPositionInScreen()
```

<a id="sym-939716"></a>

## FDirectLinkUI::GetDirectLinkCacheDirectory

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 196 · function

```
const TCHAR * FDirectLinkUI::GetDirectLinkCacheDirectory()
```

AST · строки 196–208

```
199 Объявляет — static const uint32 FirstCallThreadId = FPlatformTLS::GetCurrentThreadId();
200 Вызывает check(FirstCallThreadId == FPlatformTLS::GetCurrentThreadId())
203 Объявляет — FScopeLock ReadLock( &CriticalSectionCacheDirectory );
204 Записывает в LastReturnedCacheDirectory значение DirectLinkCacheDirectory
207 Возвращает *LastReturnedCacheDirectory
```

<a id="sym-939717"></a>

## FDirectLinkUI::OnCacheDirectoryChanged

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 210 · function

```
void FDirectLinkUI::OnCacheDirectoryChanged(const FString & InNewCacheDirectory)
```

AST · строки 210–219

```
213 Объявляет — FScopeLock ReadLock( &CriticalSectionCacheDirectory );
214 Записывает в DirectLinkCacheDirectory значение InNewCacheDirectory
217 Вызывает SaveCacheDirectory( InNewCacheDirectory, false )
```

<a id="sym-939718"></a>

## FDirectLinkUI::OnCacheDirectoryReset

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 221 · function

```
FString FDirectLinkUI::OnCacheDirectoryReset()
```

AST · строки 221–231

```
224 Объявляет — FScopeLock ReadLock( &CriticalSectionCacheDirectory );
225 Записывает в DirectLinkCacheDirectory значение DefaultDirectLinkCacheDirectory
228 Вызывает SaveCacheDirectory( DefaultDirectLinkCacheDirectory, false )
230 Возвращает DefaultDirectLinkCacheDirectory
```

<a id="sym-939719"></a>

## FDirectLinkUI::SaveCacheDirectory

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.cpp, строка 233 · function

```
void FDirectLinkUI::SaveCacheDirectory(const FString & InCacheDir,bool bInDefaultCacheDir)
```

AST · строки 233–240

```
235 Объявляет — FString ConfigPath = DirectLinkUIUtils::GetConfigPath();
236 Объявляет — FString DirectLinkCacheSectionAndValue = DirectLinkUIUtils::GetConfigCacheDirectorySectionAndValue( bInDefaultCacheDir );
239 Вызывает GConfig->SetString( *DirectLinkCacheSectionAndValue, *DirectLinkCacheSectionAndValue, *InCacheDir, ConfigPath )
```

<a id="sym-939720"></a>

## FDirectLinkUI::FDirectLinkUI

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.h, строка 18 · prototype

```
FDirectLinkUI::FDirectLinkUI()
```

[Разбор связанной реализации](symbols-0940.md#sym-939711)

<a id="sym-939721"></a>

## FDirectLinkUI::SetStreamWindowCenter

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.h, строка 20 · prototype

```
void FDirectLinkUI::SetStreamWindowCenter(int InCenterX,int InCenterY)
```

[Разбор связанной реализации](symbols-0940.md#sym-939712)

<a id="sym-939722"></a>

## FDirectLinkUI::OpenDirectLinkStreamWindow

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.h, строка 22 · prototype

```
void FDirectLinkUI::OpenDirectLinkStreamWindow()
```

[Разбор связанной реализации](symbols-0940.md#sym-939713)

<a id="sym-939723"></a>

## FDirectLinkUI::GetDirectLinkCacheDirectory

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.h, строка 23 · prototype

```
const TCHAR * FDirectLinkUI::GetDirectLinkCacheDirectory()
```

[Разбор связанной реализации](symbols-0940.md#sym-939716)

<a id="sym-939724"></a>

## FDirectLinkUI::OnCacheDirectoryChanged

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.h, строка 26 · prototype

```
void FDirectLinkUI::OnCacheDirectoryChanged(const FString & InNewCacheDirectory)
```

[Разбор связанной реализации](symbols-0940.md#sym-939717)

<a id="sym-939725"></a>

## FDirectLinkUI::OnCacheDirectoryReset

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.h, строка 27 · prototype

```
FString FDirectLinkUI::OnCacheDirectoryReset()
```

[Разбор связанной реализации](symbols-0940.md#sym-939718)

<a id="sym-939726"></a>

## FDirectLinkUI::SaveCacheDirectory

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.h, строка 29 · prototype

```
void FDirectLinkUI::SaveCacheDirectory(const FString & InCacheDir,bool bInDefaultCacheDir)
```

[Разбор связанной реализации](symbols-0940.md#sym-939719)

<a id="sym-939727"></a>

## FDirectLinkUI::WindowClosed

Source/Developer/Datasmith/DatasmithExporterUI/Private/DirectLinkUI.h, строка 31 · prototype

```
void FDirectLinkUI::WindowClosed(const TSharedRef<SWindow> & WindowArg)
```

[Разбор связанной реализации](symbols-0940.md#sym-939715)

<a id="sym-939728"></a>

## FEndpointData::FEndpointData

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 36 · function

```
FEndpointData::FEndpointData(const FString & InEndpointName,const FString & InUserName,const FString & InExecutableName,const FString & InComputerName)
```

AST · строки 36–42

```
37 Инициализирует — : EndpointName( InEndpointName ) , UserName( InUserName ) , ExecutableName( InExecutableName ) , ComputerName( InComputerName )
41 Пустое тело функции.
```

<a id="sym-939729"></a>

## FEndpointData::GenerateTooltipText

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 49 · prototype

```
FText FEndpointData::GenerateTooltipText() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939730)

<a id="sym-939730"></a>

## FEndpointData::GenerateTooltipText

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 52 · function

```
FText FEndpointData::GenerateTooltipText() const
```

AST · строки 52–61

```
54 Объявляет — FText ToolTipNonFormated = LOCTEXT("EndpointTooltip", "User : {0}\nComputer Name : {1}\nProgram Name: {2}\nEndpoint Name : {3}");
55 Возвращает FText::FormatOrdered( ToolTipNonFormated, FText::FromString( UserName ), FText::FromString( ComputerName ), FText::FromString( ExecutableName ), FText::FromString( EndpointName ) )
```

<a id="sym-939731"></a>

## FSourceData::FSourceData

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 66 · function

```
FSourceData::FSourceData(const FString & InName,const FGuid & InGuid,const TSharedRef<FEndpointData> & InEndpointData)
```

AST · строки 66–71

```
67 Инициализирует — : Name( InName ) , Guid( InGuid ) , EndpointData( InEndpointData )
70 Пустое тело функции.
```

<a id="sym-939732"></a>

## FDestinationData::FDestinationData

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 81 · function

```
FDestinationData::FDestinationData(const FString & InName,const FGuid & InGuid,const TSharedRef<FEndpointData> & InEndpointData)
```

AST · строки 81–86

```
82 Инициализирует — : Name( InName ) , Guid( InGuid ) , EndpointData( InEndpointData )
85 Пустое тело функции.
```

<a id="sym-939733"></a>

## FStreamData::FStreamData

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 96 · function

```
FStreamData::FStreamData(bool bInIsActive,const TSharedRef<FSourceData> & InSource,const TSharedRef<FDestinationData> & InDestination)
```

AST · строки 96–112

```
97 Инициализирует — : bIsActive( bInIsActive ) , SourceColumnLabel( InSource->Name ) , DestinationColumnLabel() , Source( InSource ) , Destination( InDestination )
103 Объявляет — uint32 StringLenght = Destination->EndpointData->EndpointName.Len();
105 Обновляет StringLenght операцией += с 3
106 Обновляет StringLenght операцией += с Destination->Name.Len()
107 Вызывает DestinationColumnLabel.Reserve( StringLenght )
109 Вызывает DestinationColumnLabel.Append( Destination->EndpointData->EndpointName )
110 Вызывает DestinationColumnLabel.Append( " : " )
111 Вызывает DestinationColumnLabel.Append( Destination->Name )
```

<a id="sym-939734"></a>

## SDirectLinkStreamManagerRow::SLATE_BEGIN_ARGS

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 126 · function

```
SDirectLinkStreamManagerRow::SLATE_BEGIN_ARGS(SDirectLinkStreamManagerRow)
```

AST · строки 126–127

```
127 Пустое тело функции.
```

<a id="sym-939735"></a>

## SDirectLinkStreamManagerRow::SLATE_END_ARGS

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 128 · prototype

```
SDirectLinkStreamManagerRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-939736"></a>

## SDirectLinkStreamManagerRow::GenerateWidgetForColumn

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 132 · prototype

```
TSharedRef<SWidget> SDirectLinkStreamManagerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0940.md#sym-939738)

<a id="sym-939737"></a>

## SDirectLinkStreamManagerRow::Construct

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 138 · function

```
void SDirectLinkStreamManagerRow::Construct(const FArguments & InArgs,TSharedRef<FStreamData> InItem,const TSharedRef<STableViewBase> & InOwner)
```

AST · строки 138–144

```
140 Записывает в ItemWeakPtr значение InItem
142 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments();
143 Вызывает FSuperRowType::Construct( Args, InOwner )
```

<a id="sym-939738"></a>

## SDirectLinkStreamManagerRow::GenerateWidgetForColumn

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 147 · function

```
TSharedRef<SWidget> SDirectLinkStreamManagerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 147–169

```
149 Если ( TSharedPtr<FStreamData> Item = ItemWeakPtr.Pin() )
151   Если ( ColumnName == SDirectLinkStreamManagerUtils::SourceColumnId )
153     Возвращает SNew(STextBlock) .Text( FText::FromString( Item->Source->Name ) ) .ToolTipText( Item->Source->EndpointData->GenerateTooltipText() )
157   Иначе
157     Если ( ColumnName == SDirectLinkStreamManagerUtils::DestinationColumnId )
160       Возвращает SNew(STextBlock) .Text( FText::FromString( Item->DestinationColumnLabel ) ) .ToolTipText( Item->Destination->EndpointData->GenerateTooltipText() )
165   Вызывает checkNoEntry()
168 Возвращает SNullWidget::NullWidget
```

<a id="sym-939739"></a>

## FEndpointObserver::OnStateChanged

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 177 · function

```
void FEndpointObserver::OnStateChanged(const DirectLink::FRawInfo & RawInfo)
```

AST · строки 177–194

```
179 Объявляет — FSimpleDelegate RunOnMainThread;
180 Вызывает RunOnMainThread.BindLambda( [this, RawInfo]() { if ( TSharedPtr<SDirectLinkStreamManager> StreamManager = WidgetToUpdate.Pin() ) { StreamManager->UpdateData( RawInfo ); } } )
188 Ветка препроцессора — #if IS_PROGRAM
189   Вызывает FDatasmithExporterManager::PushCommandIntoGameThread( MoveTemp(RunOnMainThread) )
190   Ветка препроцессора — #else
192     Вызывает checkNoEntry()
```

<a id="sym-939740"></a>

## FEndpointObserver::OnStateChanged::__anonb4166e910102

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 181 · function

```
FEndpointObserver::OnStateChanged::__anonb4166e910102()
```

Лямбда AST · строки 181–186

```
180 Захват лямбды — [this, RawInfo]
182 Если ( TSharedPtr<SDirectLinkStreamManager> StreamManager = WidgetToUpdate.Pin() )
184   Вызывает StreamManager->UpdateData( RawInfo )
```

<a id="sym-939741"></a>

## SDirectLinkStreamManager::Construct

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 197 · function

```
void SDirectLinkStreamManager::Construct(const FArguments & InArgs,const TSharedRef<DirectLink::FEndpoint,ESPMode::ThreadSafe> & InEndpoint)
```

AST · строки 197–360

```
199 Записывает в bShowingAdavancedSetting значение false
200 Записывает в SortedColumn значение SDirectLinkStreamManagerUtils::SourceColumnId
201 Записывает в SortMode значение EColumnSortMode::Ascending
203 Записывает в DirectLinkCacheDirectory значение InArgs._DefaultCacheDirectory
204 Записывает в OnCacheDirectoryChanged значение InArgs._OnCacheDirectoryChanged
205 Записывает в OnCacheDirectoryReset значение InArgs._OnCacheDirectoryReset
207 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew( SHeaderRow ) // Source + SHeaderRow::Column( SDirectLinkStreamManagerUtils::SourceColumnId ) .DefaultLabel( LOCTEXT("SourceolumnLabel", "Source") ) .SortMode( this, &SDirectLinkStreamManager::GetColumnSortMode, SDirectLinkStreamManagerUtils::SourceColumnId ) .OnSort( this, &SDirectLinkStreamManager::OnColumnSortModeChanged ) // Destination + SHeaderRow::Column( SDirectLinkStreamManagerUtils::DestinationColumnId ) .DefaultLabel( LOCTEXT("DestinationColumnLabel", "Destination") ) .SortMode( this, &SDirectLinkStreamManager::GetColumnSortMode, SDirectLinkStreamManagerUtils::DestinationColumnId ) .OnSort( this, &SDirectLinkStreamManager::OnColumnSortModeChanged );
219 Операция — ChildSlot [ SNew( SVerticalBox ) // No connection hint + SVerticalBox::Slot() .Padding( 2.f ) .FillHeight( TAttribute<float>( this, &SDirectLinkStreamManager::GetNoConnectionHintFillHeight ) ) .VAlign( VAlign_Center ) [ SNew( STextBlock ) .Visibility( this, &SDirectLinkStreamManager::GetNoConnectionHintVisibility ) .Text( LOCTEXT("ConnectionHintText", "No connection found.\n\nWaiting for a Datasmith Direct Link connection to be established.\n\nPlease start an application supporting Datasmith Direct Link such as Twinmotion or Unreal Engine.") ) .AutoWrapText( true ) .Justification( ETextJustify::Center ) .Font( FCoreStyle::GetDefaultFontStyle( "Regular", 13 ) ) ] // Connection view + SVerticalBox::Slot() .Padding( 2.f ) .VAlign( VAlign_Fill ) [ SAssignNew( ConnectionsView, SListView<TSharedRef<FStreamData>> ) .Visibility( this, &SDirectLinkStreamManager::GetConnectionViewVisibility ) .ListItemsSource( &Streams ) .OnGenerateRow( this, &SDirectLinkStreamManager::OnGenerateRow ) .SelectionMode( ESelectionMode::None ) .HeaderRow( HeaderRow ) ] // Drop shadow + SVerticalBox::Slot() .AutoHeight() .VAlign( VAlign_Bottom ) [ SNew( SImage ) .Visibility( this, &SDirectLinkStreamManager::GetAdavancedSettingVisibility ) // Use the drop shadow of a scroll box to add a bit of depth to the setting .Image( &(FCoreStyle::Get().GetWidgetStyle<FScrollBoxStyle>("ScrollBox").TopShadowBrush) ) ] // Cache directory + SVerticalBox::Slot() .Padding( 2.f ) .AutoHeight() .VAlign( VAlign_Bottom ) [ SNew( SHorizontalBox ) .Visibility( this, &SDirectLinkStreamManager::GetAdavancedSettingVisibility ) + SHorizontalBox::Slot() // More padding to the right to separate the label from the content .Padding( 2.f, 2.f, 4.f, 2.f ) .AutoWidth() .HAlign( HAlign_Left ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .VAlign( VAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("CacheDirectoryLabel", "Cache Directory:") ) .ToolTipText( LOCTEXT("CacheDirectoryLabelToolTip","Direct Link will use this directory to store temporary files") ) ] ] + SHorizontalBox::Slot() .Padding( 2.f ) .HAlign( HAlign_Right ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .VAlign( VAlign_Center ) [ SNew( SEditableText ) .IsReadOnly( true ) .Text( this, &SDirectLinkStreamManager::GetCacheDirectory ) .ToolTipText( this, &SDirectLinkStreamManager::GetCacheDirectory ) ] ] + SHorizontalBox::Slot() .Padding( 2.f ) .AutoWidth() .HAlign( HAlign_Right ) [ SNew( SButton ) .OnClicked( this, &SDirectLinkStreamManager::OnResetCacheDirectoryClicked ) .ToolTipText( LOCTEXT("ResetCacheDirectory_Tooltip", "Reset cache directory") ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .VAlign( VAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("ResetCacheDirectory_Label", "Reset") ) ] ] ] + SHorizontalBox::Slot() .Padding( 2.f ) .AutoWidth() .HAlign( HAlign_Right ) [ SNew( SButton ) .OnClicked( this, &SDirectLinkStreamManager::OnChangeCacheDirectoryClicked ) .ToolTipText( LOCTEXT("ChangeCacheDirectory_Tooltip", "Browse for another folder") ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .VAlign( VAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("...", "...") ) ] ] ] ] + SVerticalBox::Slot() .Padding( 2.f ) .AutoHeight() .VAlign( VAlign_Bottom ) [ SAssignNew( ShowAdavancedSettingButton, SButton ) .ButtonStyle( &FCoreStyle::Get().GetWidgetStyle<FButtonStyle>( "NoBorder" ) ) .HAlign( HAlign_Center ) .ContentPadding( 2.f ) .OnClicked( this, &SDirectLinkStreamManager::OnShowAdavancedSettingClicked ) .ToolTipText( this, &SDirectLinkStreamManager::GetShowAdavancedSettingToolTipText ) [ SAssignNew( ShowAdavancedSettingImage, SImage ) .Image( &(FCoreStyle::Get().GetWidgetStyle<FHeaderRowStyle>("TableView.Header").ColumnStyle.MenuDropdownImage) ) ] ] ]
352 Вызывает ShowAdavancedSettingImage->SetRenderTransformPivot( FVector2D(0.5f, 0.5f) )
355 Записывает в Endpoint значение InEndpoint
356 Записывает в Observer значение MakeShared<FEndpointObserver>()
357 Записывает в Observer->WidgetToUpdate значение StaticCastSharedRef<SDirectLinkStreamManager>(AsShared())
358 Вызывает UpdateData( InEndpoint->GetRawInfoCopy() )
359 Вызывает InEndpoint->AddEndpointObserver( Observer.Get() )
```

<a id="sym-939742"></a>

## SDirectLinkStreamManager::~SDirectLinkStreamManager

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 362 · function

```
SDirectLinkStreamManager::~SDirectLinkStreamManager()
```

AST · строки 362–365

```
364 Вызывает Endpoint->RemoveEndpointObserver( Observer.Get() )
```

<a id="sym-939743"></a>

## SDirectLinkStreamManager::UpdateData

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 367 · function

```
void SDirectLinkStreamManager::UpdateData(const DirectLink::FRawInfo & RawInfo)
```

AST · строки 367–475

```
369 Объявляет — using namespace DirectLink;
371 Объявляет — TMap<FGuid,TSharedRef<FDestinationData>> DestinationsMap;
372 Объявляет — TMap<FGuid, TSharedRef<FSourceData>> SourcesMap;
376 Объявляет — const FRawInfo::FEndpointInfo& EndpointInfo= RawInfo.EndpointsInfo.FindChecked( RawInfo.ThisEndpointAddress );
378 Объявляет — TSharedRef<FEndpointData> EndpointData = MakeShared<FEndpointData>( EndpointInfo.Name, EndpointInfo.UserName, EndpointInfo.ExecutableName, EndpointInfo.ComputerName );
385 Вызывает SourcesMap.Reserve( EndpointInfo.Sources.Num() )
386 Перебор — for ( const FRawInfo::FDataPointId& NamedId : EndpointInfo.Sources )
388   Объявляет — TSharedRef<FSourceData> Source = MakeShared<FSourceData>( NamedId.Name, NamedId.Id, EndpointData );
392   Вызывает SourcesMap.Add( NamedId.Id, MoveTemp( Source ) )
398 Перебор — for ( const TPair<FMessageAddress, FRawInfo::FEndpointInfo>& EnpointsInfoPair : RawInfo.EndpointsInfo )
400   Объявляет — const FRawInfo::FEndpointInfo& EndpointInfo = EnpointsInfoPair.Value;
401   Объявляет — TSharedRef<FEndpointData> EndpointData = MakeShared<FEndpointData>( EndpointInfo.Name, EndpointInfo.UserName, EndpointInfo.ExecutableName, EndpointInfo.ComputerName );
407   Вызывает DestinationsMap.Reserve( EndpointInfo.Destinations.Num() )
408   Перебор — for (const FRawInfo::FDataPointId& NamedId : EndpointInfo.Destinations)
410     Объявляет — TSharedRef<FDestinationData> Destination = MakeShared<FDestinationData>( NamedId.Name, NamedId.Id, EndpointData );
414     Вызывает DestinationsMap.Add( NamedId.Id , MoveTemp( Destination ) )
419 Объявляет — bool bDirtyStreamList = false;
421 Перебор — for ( const FRawInfo::FStreamInfo& StreamInfo : RawInfo.StreamsInfo )
423   Объявляет — TSharedPtr<FDestinationData> DestinationData;
424   Объявляет — const bool bIsActive = StreamInfo.ConnectionState == EStreamConnectionState::Active;
426   Если ( bIsActive )
428     Если ( DestinationsMap.Contains( StreamInfo.Destination ) )
430       Записывает в DestinationData значение DestinationsMap.FindAndRemoveChecked( StreamInfo.Destination )
434   Объявляет — FStreamID StreamId( StreamInfo.Source, StreamInfo.Destination );
435   Объявляет — uint32 StreamIdHash = GetTypeHash( StreamId );
436   Если ( TSharedRef<FStreamData>* StreamDataPtr = StreamMap.FindByHash( StreamIdHash, StreamId ) )
438     Объявляет — TSharedRef<FStreamData>& StreamData = *StreamDataPtr;
441     Если ( StreamData->bIsActive != bIsActive )
443       Записывает в StreamData->bIsActive значение bIsActive
444       Записывает в bDirtyStreamList значение true
447   Иначе
447     Если ( bIsActive )
449       Объявляет — TSharedRef<FSourceData>* SourceData = SourcesMap.Find( StreamInfo.Source );
450       Если ( DestinationData.IsValid() && SourceData != nullptr )
452         Объявляет — TSharedRef<FStreamData> StreamData = MakeShared<FStreamData>( bIsActive, *SourceData, DestinationData.ToSharedRef() );
453         Вызывает StreamMap.AddByHash( StreamIdHash, StreamId, StreamData )
454         Записывает в bDirtyStreamList значение true
459 Если ( bDirtyStreamList )
461   Вызывает StreamMap.GenerateValueArray( Streams )
462   Цикл — for ( int32 Index = 0; Index < Streams.Num(); ++Index )
464     Объявляет — TSharedRef<FStreamData>& Stream = Streams[Index];
465     Если ( !Stream->bIsActive )
467       Вызывает Streams.RemoveAtSwap( Index, EAllowShrinking::No )
468       Операция — --Index
472   Вызывает Streams.Shrink()
473   Вызывает SortStreamList()
```

<a id="sym-939744"></a>

## SDirectLinkStreamManager::OnGenerateRow

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 477 · function

```
TSharedRef<ITableRow> SDirectLinkStreamManager::OnGenerateRow(TSharedRef<FStreamData> Item,const TSharedRef<STableViewBase> & Owner) const
```

Возвращает результат SNew с аргументами SDirectLinkStreamManagerRow, Item, Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает SNew(SDirectLinkStreamManagerRow, Item, Owner)
```

<a id="sym-939745"></a>

## SDirectLinkStreamManager::GetColumnSortMode

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 482 · function

```
EColumnSortMode::Type SDirectLinkStreamManager::GetColumnSortMode(const FName InColumnId) const
```

AST · строки 482–490

```
484 Если ( SortedColumn == InColumnId )
486   Возвращает SortMode
489 Возвращает EColumnSortMode::None
```

<a id="sym-939746"></a>

## SDirectLinkStreamManager::OnColumnSortModeChanged

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 492 · function

```
void SDirectLinkStreamManager::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 492–497

```
494 Записывает в SortedColumn значение ColumnId
495 Записывает в SortMode значение InSortMode
496 Вызывает SortStreamList()
```

<a id="sym-939747"></a>

## SDirectLinkStreamManager::SortStreamList

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 499 · function

```
void SDirectLinkStreamManager::SortStreamList()
```

AST · строки 499–525

```
501 Если ( SortMode != EColumnSortMode::None )
503   Объявляет — const bool bAscending = EColumnSortMode::Ascending == SortMode;
504   Если ( SortedColumn == SDirectLinkStreamManagerUtils::SourceColumnId )
506     Вызывает Streams.StableSort( [bAscending](const TSharedRef<FStreamData>& First, const TSharedRef<FStreamData>& Second) { return First->Source->Name < Second->Source->Name == bAscending; } )
511   Иначе
511     Если ( SortedColumn == SDirectLinkStreamManagerUtils::DestinationColumnId )
513       Вызывает Streams.StableSort( [bAscending](const TSharedRef<FStreamData>& First, const TSharedRef<FStreamData>& Second) { return First->DestinationColumnLabel < Second->DestinationColumnLabel == bAscending; } )
518     Иначе
520       Вызывает checkNoEntry()
524 Вызывает ConnectionsView->RequestListRefresh()
```

<a id="sym-939748"></a>

## SDirectLinkStreamManager::SortStreamList::__anonb4166e910202

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 507 · function

```
SDirectLinkStreamManager::SortStreamList::__anonb4166e910202(const TSharedRef<FStreamData>& First, const TSharedRef<FStreamData>& Second)
```

Лямбда AST · строки 507–509

```
506 Захват лямбды — [bAscending]
508 Возвращает First->Source->Name < Second->Source->Name == bAscending
```

<a id="sym-939749"></a>

## SDirectLinkStreamManager::SortStreamList::__anonb4166e910302

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 514 · function

```
SDirectLinkStreamManager::SortStreamList::__anonb4166e910302(const TSharedRef<FStreamData>& First, const TSharedRef<FStreamData>& Second)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [bAscending]
515 Возвращает First->DestinationColumnLabel < Second->DestinationColumnLabel == bAscending
```

<a id="sym-939750"></a>

## SDirectLinkStreamManager::GetCacheDirectory

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 527 · function

```
FText SDirectLinkStreamManager::GetCacheDirectory() const
```

Возвращает результат FText::FromString с аргументами  DirectLinkCacheDirectory . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает FText::FromString( DirectLinkCacheDirectory )
```

<a id="sym-939751"></a>

## SDirectLinkStreamManager::OnResetCacheDirectoryClicked

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 532 · function

```
FReply SDirectLinkStreamManager::OnResetCacheDirectoryClicked()
```

AST · строки 532–540

```
534 Если ( OnCacheDirectoryReset.IsBound() )
536   Записывает в DirectLinkCacheDirectory значение OnCacheDirectoryReset.Execute()
539 Возвращает FReply::Handled()
```

<a id="sym-939752"></a>

## SDirectLinkStreamManager::OnChangeCacheDirectoryClicked

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 542 · function

```
FReply SDirectLinkStreamManager::OnChangeCacheDirectoryClicked()
```

AST · строки 542–561

```
544 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
546 Объявляет — FString NewFolderSelected;
547 Объявляет — bool bOpened = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs( AsShared() ) , LOCTEXT( "ChoseCacheDirectoreDialog", "Cache Directory" ).ToString(), DirectLinkCacheDirectory, NewFolderSelected );
554 Если ( bOpened )
556   Записывает в DirectLinkCacheDirectory значение NewFolderSelected
557   Вызывает OnCacheDirectoryChanged.ExecuteIfBound( DirectLinkCacheDirectory )
560 Возвращает FReply::Handled()
```

<a id="sym-939753"></a>

## SDirectLinkStreamManager::GetNoConnectionHintVisibility

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 563 · function

```
EVisibility SDirectLinkStreamManager::GetNoConnectionHintVisibility() const
```

AST · строки 563–566

```
565 Возвращает Streams.Num() == 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-939754"></a>

## SDirectLinkStreamManager::GetNoConnectionHintFillHeight

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 568 · function

```
float SDirectLinkStreamManager::GetNoConnectionHintFillHeight() const
```

AST · строки 568–571

```
570 Возвращает Streams.Num() == 0 ? 1.f : 0.f
```

<a id="sym-939755"></a>

## SDirectLinkStreamManager::GetConnectionViewVisibility

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 573 · function

```
EVisibility SDirectLinkStreamManager::GetConnectionViewVisibility() const
```

AST · строки 573–576

```
575 Возвращает Streams.Num() != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-939756"></a>

## SDirectLinkStreamManager::GetAdavancedSettingVisibility

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 578 · function

```
EVisibility SDirectLinkStreamManager::GetAdavancedSettingVisibility() const
```

AST · строки 578–586

```
580 Если ( bShowingAdavancedSetting )
582   Возвращает EVisibility::Visible
585 Возвращает EVisibility::Collapsed
```

<a id="sym-939757"></a>

## SDirectLinkStreamManager::OnShowAdavancedSettingClicked

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 588 · function

```
FReply SDirectLinkStreamManager::OnShowAdavancedSettingClicked()
```

AST · строки 588–603

```
590 Записывает в bShowingAdavancedSetting значение !bShowingAdavancedSetting
592 Если ( bShowingAdavancedSetting )
594   Вызывает ShowAdavancedSettingImage->SetRenderTransform( FSlateRenderTransform( FScale2D(1.f,-1.f) ) )
597 Иначе
599   Вызывает ShowAdavancedSettingImage->SetRenderTransform( FSlateRenderTransform( FScale2D(1.f, 1.f) ) )
602 Возвращает FReply::Handled()
```

<a id="sym-939758"></a>

## SDirectLinkStreamManager::GetShowAdavancedSettingToolTipText

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.cpp, строка 605 · function

```
FText SDirectLinkStreamManager::GetShowAdavancedSettingToolTipText() const
```

AST · строки 605–613

```
607 Если ( bShowingAdavancedSetting )
609   Возвращает LOCTEXT("HideAdavancedSetting", "Hide setting")
612 Возвращает LOCTEXT("ShowAdavancedSetting","Show setting")
```

<a id="sym-939759"></a>

## SDirectLinkStreamManager::DECLARE_DELEGATE_OneParam

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 33 · prototype

```
SDirectLinkStreamManager::DECLARE_DELEGATE_OneParam(FOnCacheDirectoryChanged,const FString &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCacheDirectoryChanged,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-939760"></a>

## SDirectLinkStreamManager::DECLARE_DELEGATE_RetVal

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 34 · prototype

```
SDirectLinkStreamManager::DECLARE_DELEGATE_RetVal(FString,FOnCacheDirectoryReset)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FOnCacheDirectoryReset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-939761"></a>

## SDirectLinkStreamManager::SLATE_BEGIN_ARGS

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 36 · function

```
SDirectLinkStreamManager::SLATE_BEGIN_ARGS(SDirectLinkStreamManager)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-939762"></a>

## SDirectLinkStreamManager::SLATE_EVENT

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 37 · prototype

```
SDirectLinkStreamManager::SLATE_EVENT(FOnCacheDirectoryChanged,OnCacheDirectoryChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-939763"></a>

## SDirectLinkStreamManager::~SDirectLinkStreamManager

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 44 · prototype

```
SDirectLinkStreamManager::~SDirectLinkStreamManager()
```

[Разбор связанной реализации](symbols-0940.md#sym-939742)

<a id="sym-939764"></a>

## SDirectLinkStreamManager::UpdateData

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 46 · prototype

```
void SDirectLinkStreamManager::UpdateData(const DirectLink::FRawInfo & RawInfo)
```

[Разбор связанной реализации](symbols-0940.md#sym-939743)

<a id="sym-939765"></a>

## SDirectLinkStreamManager::OnGenerateRow

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 53 · prototype

```
TSharedRef<ITableRow> SDirectLinkStreamManager::OnGenerateRow(TSharedRef<FStreamData> Item,const TSharedRef<STableViewBase> & Owner) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939744)

<a id="sym-939766"></a>

## SDirectLinkStreamManager::GetColumnSortMode

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 55 · prototype

```
EColumnSortMode::Type SDirectLinkStreamManager::GetColumnSortMode(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0940.md#sym-939745)

<a id="sym-939767"></a>

## SDirectLinkStreamManager::OnColumnSortModeChanged

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 57 · prototype

```
void SDirectLinkStreamManager::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0940.md#sym-939746)

<a id="sym-939768"></a>

## SDirectLinkStreamManager::SortStreamList

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 59 · prototype

```
void SDirectLinkStreamManager::SortStreamList()
```

[Разбор связанной реализации](symbols-0940.md#sym-939747)

<a id="sym-939769"></a>

## SDirectLinkStreamManager::GetCacheDirectory

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 61 · prototype

```
FText SDirectLinkStreamManager::GetCacheDirectory() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939750)

<a id="sym-939770"></a>

## SDirectLinkStreamManager::OnChangeCacheDirectoryClicked

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 63 · prototype

```
FReply SDirectLinkStreamManager::OnChangeCacheDirectoryClicked()
```

[Разбор связанной реализации](symbols-0940.md#sym-939752)

<a id="sym-939771"></a>

## SDirectLinkStreamManager::OnResetCacheDirectoryClicked

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 64 · prototype

```
FReply SDirectLinkStreamManager::OnResetCacheDirectoryClicked()
```

[Разбор связанной реализации](symbols-0940.md#sym-939751)

<a id="sym-939772"></a>

## SDirectLinkStreamManager::GetNoConnectionHintVisibility

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 66 · prototype

```
EVisibility SDirectLinkStreamManager::GetNoConnectionHintVisibility() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939753)

<a id="sym-939773"></a>

## SDirectLinkStreamManager::GetNoConnectionHintFillHeight

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 68 · prototype

```
float SDirectLinkStreamManager::GetNoConnectionHintFillHeight() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939754)

<a id="sym-939774"></a>

## SDirectLinkStreamManager::GetConnectionViewVisibility

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 70 · prototype

```
EVisibility SDirectLinkStreamManager::GetConnectionViewVisibility() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939755)

<a id="sym-939775"></a>

## SDirectLinkStreamManager::GetAdavancedSettingVisibility

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 72 · prototype

```
EVisibility SDirectLinkStreamManager::GetAdavancedSettingVisibility() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939756)

<a id="sym-939776"></a>

## SDirectLinkStreamManager::OnShowAdavancedSettingClicked

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 74 · prototype

```
FReply SDirectLinkStreamManager::OnShowAdavancedSettingClicked()
```

[Разбор связанной реализации](symbols-0940.md#sym-939757)

<a id="sym-939777"></a>

## SDirectLinkStreamManager::GetShowAdavancedSettingToolTipText

Source/Developer/Datasmith/DatasmithExporterUI/Private/Widgets/SDirectLinkStreamManager.h, строка 76 · prototype

```
FText SDirectLinkStreamManager::GetShowAdavancedSettingToolTipText() const
```

[Разбор связанной реализации](symbols-0940.md#sym-939758)

<a id="sym-939778"></a>

## IDatasmithExporterUIModule::Get

Source/Developer/Datasmith/DatasmithExporterUI/Public/IDatasmithExporterUIModule.h, строка 18 · prototype

```
IDatasmithExporterUIModule * IDatasmithExporterUIModule::Get()
```

[Разбор связанной реализации](symbols-0940.md#sym-939702)

Комментарий исходника

```
This will return nullptr if the datasmith exporter manager initialization wasn't done with the datasmith ui argument at true
```

<a id="sym-939779"></a>

## IDatasmithExporterUIModule::GetDirectLinkExporterUI

Source/Developer/Datasmith/DatasmithExporterUI/Public/IDatasmithExporterUIModule.h, строка 24 · prototype

```
IDirectLinkUI * IDatasmithExporterUIModule::GetDirectLinkExporterUI() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939780"></a>

## IDatasmithExporterUIModule::~IDatasmithExporterUIModule

Source/Developer/Datasmith/DatasmithExporterUI/Public/IDatasmithExporterUIModule.h, строка 26 · prototype

```
IDatasmithExporterUIModule::~IDatasmithExporterUIModule()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939781"></a>

## IDirectLinkUI::SetStreamWindowCenter

Source/Developer/Datasmith/DatasmithExporterUI/Public/IDirectLinkUI.h, строка 13 · prototype

```
void IDirectLinkUI::SetStreamWindowCenter(int InCenterX,int InCenterY)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939782"></a>

## IDirectLinkUI::OpenDirectLinkStreamWindow

Source/Developer/Datasmith/DatasmithExporterUI/Public/IDirectLinkUI.h, строка 14 · prototype

```
void IDirectLinkUI::OpenDirectLinkStreamWindow()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939783"></a>

## IDirectLinkUI::GetDirectLinkCacheDirectory

Source/Developer/Datasmith/DatasmithExporterUI/Public/IDirectLinkUI.h, строка 19 · prototype

```
const TCHAR * IDirectLinkUI::GetDirectLinkCacheDirectory()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939784"></a>

## IDirectLinkUI::~IDirectLinkUI

Source/Developer/Datasmith/DatasmithExporterUI/Public/IDirectLinkUI.h, строка 21 · prototype

```
IDirectLinkUI::~IDirectLinkUI()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-939785"></a>

## FDatasmithFacadeActor::FDatasmithFacadeActor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 14 · function

```
FDatasmithFacadeActor::FDatasmithFacadeActor(const TCHAR * InElementName)
```

AST · строки 14–21

```
17 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateActor(InElementName))
19 Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement = GetDatasmithActorElement();
20 Вызывает ActorElement->SetIsAComponent(false)
```

<a id="sym-939786"></a>

## FDatasmithFacadeActor::FDatasmithFacadeActor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 23 · function

```
FDatasmithFacadeActor::FDatasmithFacadeActor(const TSharedRef<IDatasmithActorElement> & InInternalActor)
```

AST · строки 23–27

```
26 Инициализирует — : FDatasmithFacadeElement(InInternalActor)
27 Пустое тело функции.
```

<a id="sym-939787"></a>

## FDatasmithFacadeActor::SetWorldTransform

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 29 · function

```
void FDatasmithFacadeActor::SetWorldTransform(const double InWorldMatrix[16],bool bRowMajor)
```

AST · строки 29–41

```
34 Объявляет — FTransform WorldTransform = ConvertTransform(InWorldMatrix, bRowMajor);
37 Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement = GetDatasmithActorElement();
38 Вызывает ActorElement->SetScale(WorldTransform.GetScale3D())
39 Вызывает ActorElement->SetRotation(WorldTransform.GetRotation())
40 Вызывает ActorElement->SetTranslation(WorldTransform.GetTranslation())
```

<a id="sym-939788"></a>

## FDatasmithFacadeActor::SetScale

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 43 · function

```
void FDatasmithFacadeActor::SetScale(double X,double Y,double Z)
```

AST · строки 43–50

```
49 Вызывает GetDatasmithActorElement()->SetScale(FVector(X, Y, Z))
```

<a id="sym-939789"></a>

## FDatasmithFacadeActor::GetScale

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 52 · function

```
void FDatasmithFacadeActor::GetScale(double & OutX,double & OutY,double & OutZ) const
```

AST · строки 52–63

```
58 Объявляет — FVector ScaleVector(GetDatasmithActorElement()->GetScale());
60 Записывает в OutX значение ScaleVector.X
61 Записывает в OutY значение ScaleVector.Y
62 Записывает в OutZ значение ScaleVector.Z
```

<a id="sym-939790"></a>

## FDatasmithFacadeActor::SetRotation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 65 · function

```
void FDatasmithFacadeActor::SetRotation(double Pitch,double Yaw,double Roll)
```

AST · строки 65–72

```
71 Вызывает GetDatasmithActorElement()->SetRotation(FQuat(FRotator(Pitch, Yaw, Roll)))
```

<a id="sym-939791"></a>

## FDatasmithFacadeActor::GetRotation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 74 · function

```
void FDatasmithFacadeActor::GetRotation(double & OutPitch,double & OutYaw,double & OutRoll) const
```

AST · строки 74–85

```
80 Объявляет — FRotator Rotator(GetDatasmithActorElement()->GetRotation().Rotator());
82 Записывает в OutPitch значение Rotator.Pitch
83 Записывает в OutYaw значение Rotator.Yaw
84 Записывает в OutRoll значение Rotator.Roll
```

<a id="sym-939792"></a>

## FDatasmithFacadeActor::SetRotation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 87 · function

```
void FDatasmithFacadeActor::SetRotation(double X,double Y,double Z,double W)
```

AST · строки 87–95

```
94 Вызывает GetDatasmithActorElement()->SetRotation(FQuat(X, Y, Z, W))
```

<a id="sym-939793"></a>

## FDatasmithFacadeActor::GetRotation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 97 · function

```
void FDatasmithFacadeActor::GetRotation(double & OutX,double & OutY,double & OutZ,double & OutW) const
```

AST · строки 97–110

```
104 Объявляет — FQuat RotationQuat(GetDatasmithActorElement()->GetRotation());
106 Записывает в OutX значение RotationQuat.X
107 Записывает в OutY значение RotationQuat.Y
108 Записывает в OutZ значение RotationQuat.Z
109 Записывает в OutW значение RotationQuat.W
```

<a id="sym-939794"></a>

## FDatasmithFacadeActor::SetTranslation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 112 · function

```
void FDatasmithFacadeActor::SetTranslation(double X,double Y,double Z)
```

AST · строки 112–119

```
118 Вызывает GetDatasmithActorElement()->SetTranslation(FVector(X, Y, Z))
```

<a id="sym-939795"></a>

## FDatasmithFacadeActor::GetTranslation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 121 · function

```
void FDatasmithFacadeActor::GetTranslation(double & OutX,double & OutY,double & OutZ) const
```

AST · строки 121–132

```
127 Объявляет — FVector TranslationVector(GetDatasmithActorElement()->GetTranslation());
129 Записывает в OutX значение TranslationVector.X
130 Записывает в OutY значение TranslationVector.Y
131 Записывает в OutZ значение TranslationVector.Z
```

<a id="sym-939796"></a>

## FDatasmithFacadeActor::SetLayer

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 134 · function

```
void FDatasmithFacadeActor::SetLayer(const TCHAR * InLayerName)
```

AST · строки 134–139

```
138 Вызывает GetDatasmithActorElement()->SetLayer(InLayerName)
```

<a id="sym-939797"></a>

## FDatasmithFacadeActor::GetLayer

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 141 · function

```
const TCHAR * FDatasmithFacadeActor::GetLayer() const
```

AST · строки 141–144

```
143 Возвращает GetDatasmithActorElement()->GetLayer()
```

<a id="sym-939798"></a>

## FDatasmithFacadeActor::AddTag

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 146 · function

```
void FDatasmithFacadeActor::AddTag(const TCHAR * InTag)
```

AST · строки 146–151

```
150 Вызывает GetDatasmithActorElement()->AddTag(InTag)
```

<a id="sym-939799"></a>

## FDatasmithFacadeActor::ResetTags

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 153 · function

```
void FDatasmithFacadeActor::ResetTags()
```

AST · строки 153–156

```
155 Вызывает GetDatasmithActorElement()->ResetTags()
```

<a id="sym-939800"></a>

## FDatasmithFacadeActor::GetTagsCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 158 · function

```
int32 FDatasmithFacadeActor::GetTagsCount() const
```

AST · строки 158–161

```
160 Возвращает GetDatasmithActorElement()->GetTagsCount()
```

<a id="sym-939801"></a>

## FDatasmithFacadeActor::GetTag

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 163 · function

```
const TCHAR * FDatasmithFacadeActor::GetTag(int32 TagIndex) const
```

AST · строки 163–168

```
167 Возвращает GetDatasmithActorElement()->GetTag(TagIndex)
```

<a id="sym-939802"></a>

## FDatasmithFacadeActor::IsComponent

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 170 · function

```
bool FDatasmithFacadeActor::IsComponent() const
```

AST · строки 170–173

```
172 Возвращает GetDatasmithActorElement()->IsAComponent()
```

<a id="sym-939803"></a>

## FDatasmithFacadeActor::SetIsComponent

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 175 · function

```
void FDatasmithFacadeActor::SetIsComponent(bool bInIsComponent)
```

AST · строки 175–180

```
179 Вызывает GetDatasmithActorElement()->SetIsAComponent(bInIsComponent)
```

<a id="sym-939804"></a>

## FDatasmithFacadeActor::SetVisibility

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 182 · function

```
void FDatasmithFacadeActor::SetVisibility(bool bInVisibility)
```

AST · строки 182–187

```
186 Вызывает GetDatasmithActorElement()->SetVisibility(bInVisibility)
```

<a id="sym-939805"></a>

## FDatasmithFacadeActor::GetVisibility

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 189 · function

```
bool FDatasmithFacadeActor::GetVisibility() const
```

AST · строки 189–192

```
191 Возвращает GetDatasmithActorElement()->GetVisibility()
```

<a id="sym-939806"></a>

## FDatasmithFacadeActor::SetCastShadow

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 194 · function

```
void FDatasmithFacadeActor::SetCastShadow(bool bInCastShadow)
```

AST · строки 194–197

```
196 Вызывает GetDatasmithActorElement()->SetCastShadow(bInCastShadow)
```

<a id="sym-939807"></a>

## FDatasmithFacadeActor::GetCastShadow

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 199 · function

```
bool FDatasmithFacadeActor::GetCastShadow() const
```

AST · строки 199–202

```
201 Возвращает GetDatasmithActorElement()->GetCastShadow()
```

<a id="sym-939808"></a>

## FDatasmithFacadeActor::GetActorType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 204 · function

```
FDatasmithFacadeActor::EActorType FDatasmithFacadeActor::GetActorType() const
```

AST · строки 204–207

```
206 Возвращает FDatasmithFacadeActor::GetActorType(GetDatasmithActorElement())
```

<a id="sym-939809"></a>

## FDatasmithFacadeActor::GetActorType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 209 · function

```
FDatasmithFacadeActor::EActorType FDatasmithFacadeActor::GetActorType(const TSharedPtr<const IDatasmithActorElement> & InActor)
```

AST · строки 209–261

```
213 Если (InActor->IsA(EDatasmithElementType::DirectionalLight))
215   Возвращает EActorType::DirectionalLight
217 Иначе
217   Если (InActor->IsA(EDatasmithElementType::AreaLight))
219     Возвращает EActorType::AreaLight
221   Иначе
221     Если (InActor->IsA(EDatasmithElementType::EnvironmentLight))
223       Возвращает EActorType::Unsupported
225     Иначе
225       Если (InActor->IsA(EDatasmithElementType::LightmassPortal))
227         Возвращает EActorType::LightmassPortal
229       Иначе
229         Если (InActor->IsA(EDatasmithElementType::PointLight))
231           Возвращает EActorType::PointLight
233         Иначе
233           Если (InActor->IsA(EDatasmithElementType::SpotLight))
235             Возвращает EActorType::SpotLight
237           Иначе
237             Если (InActor->IsA(EDatasmithElementType::Light))
239               Возвращает EActorType::Unsupported
241             Иначе
241               Если (InActor->IsA(EDatasmithElementType::StaticMeshActor))
243                 Возвращает EActorType::StaticMeshActor
245               Иначе
245                 Если (InActor->IsA(EDatasmithElementType::Camera))
247                   Возвращает EActorType::Camera
249                 Иначе
249                   Если (InActor->IsA(EDatasmithElementType::Light | EDatasmithElementType::HierarchicalInstanceStaticMesh | EDatasmithElementType::CustomActor))
253                     Возвращает EActorType::Unsupported
255                   Иначе
255                     Если (InActor->IsA(EDatasmithElementType::Actor))
257                       Возвращает EActorType::Actor
260 Возвращает EActorType::Unsupported
```

<a id="sym-939810"></a>

## FDatasmithFacadeActor::GetNewFacadeActorFromSharedPtr

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 263 · function

```
FDatasmithFacadeActor * FDatasmithFacadeActor::GetNewFacadeActorFromSharedPtr(const TSharedPtr<IDatasmithActorElement> & InActor)
```

AST · строки 263–297

```
267 Если (InActor)
269   Объявляет — EActorType ActorType = GetActorType(InActor);
270   Объявляет — TSharedRef<IDatasmithActorElement> ActorRef = InActor.ToSharedRef();
272   Выбор ветви — switch (ActorType)
274     Ветка EActorType::DirectionalLight
275       Возвращает new FDatasmithFacadeDirectionalLight(StaticCastSharedRef<IDatasmithDirectionalLightElement>(ActorRef))
276     Ветка EActorType::AreaLight
277       Возвращает new FDatasmithFacadeAreaLight(StaticCastSharedRef<IDatasmithAreaLightElement>(ActorRef))
278     Ветка EActorType::LightmassPortal
279       Возвращает new FDatasmithFacadeLightmassPortal(StaticCastSharedRef<IDatasmithLightmassPortalElement>(ActorRef))
280     Ветка EActorType::PointLight
281       Возвращает new FDatasmithFacadePointLight(StaticCastSharedRef<IDatasmithPointLightElement>(ActorRef))
282     Ветка EActorType::SpotLight
283       Возвращает new FDatasmithFacadeSpotLight(StaticCastSharedRef<IDatasmithSpotLightElement>(ActorRef))
284     Ветка EActorType::StaticMeshActor
285       Возвращает new FDatasmithFacadeActorMesh(StaticCastSharedRef<IDatasmithMeshActorElement>(ActorRef))
286     Ветка EActorType::Camera
287       Возвращает new FDatasmithFacadeActorCamera(StaticCastSharedRef<IDatasmithCameraActorElement>(ActorRef))
288     Ветка EActorType::Actor
289       Возвращает new FDatasmithFacadeActor(ActorRef)
290     Ветка EActorType::Unsupported
291     Ветка default
292       Возвращает nullptr
296 Возвращает nullptr
```

<a id="sym-939811"></a>

## FDatasmithFacadeActor::AddChild

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 299 · function

```
void FDatasmithFacadeActor::AddChild(FDatasmithFacadeActor * InChildActorPtr)
```

AST · строки 299–307

```
303 Если (InChildActorPtr != nullptr)
305   Вызывает GetDatasmithActorElement()->AddChild(InChildActorPtr->GetDatasmithActorElement())
```

<a id="sym-939812"></a>

## FDatasmithFacadeActor::GetChildrenCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 309 · function

```
int32 FDatasmithFacadeActor::GetChildrenCount() const
```

AST · строки 309–312

```
311 Возвращает GetDatasmithActorElement()->GetChildrenCount()
```

<a id="sym-939813"></a>

## FDatasmithFacadeActor::GetNewChild

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 314 · function

```
FDatasmithFacadeActor * FDatasmithFacadeActor::GetNewChild(int32 InIndex)
```

AST · строки 314–321

```
318 Объявляет — TSharedPtr<IDatasmithActorElement> ChildActor = GetDatasmithActorElement()->GetChild(InIndex);
320 Возвращает GetNewFacadeActorFromSharedPtr(ChildActor)
```

<a id="sym-939814"></a>

## FDatasmithFacadeActor::RemoveChild

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 323 · function

```
void FDatasmithFacadeActor::RemoveChild(FDatasmithFacadeActor * InChild)
```

AST · строки 323–331

```
327 Если (InChild)
329   Вызывает GetDatasmithActorElement()->RemoveChild(InChild->GetDatasmithActorElement())
```

<a id="sym-939815"></a>

## FDatasmithFacadeActor::ConvertTransform

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 333 · function

```
FTransform FDatasmithFacadeActor::ConvertTransform(const double InSourceMatrix[16],bool bRowMajor) const
```

AST · строки 333–428

```
341 Объявляет — Imath::Matrix44<double> Matrix;
343 Если (bRowMajor)
345   Записывает в Matrix значение Imath::Matrix44<double>(InSourceMatrix[0], InSourceMatrix[4], InSourceMatrix[8], 0.0, InSourceMatrix[1], InSourceMatrix[5], InSourceMatrix[9], 0.0, InSourceMatrix[2], InSourceMatrix[6], InSourceMatrix[10], 0.0, 0.0 , 0.0 , 0.0 , 1.0)
350 Иначе
352   Записывает в Matrix значение Imath::Matrix44<double>(InSourceMatrix[0], InSourceMatrix[1], InSourceMatrix[2], 0.0, InSourceMatrix[4], InSourceMatrix[5], InSourceMatrix[6], 0.0, InSourceMatrix[8], InSourceMatrix[9], InSourceMatrix[10], 0.0, 0.0 , 0.0 , 0.0 , 1.0)
359 Объявляет — Imath::Vec3<double> Scale;
360 Объявляет — Imath::Vec3<double> Shear;
361 Объявляет — bool bExtracted = Imath::extractAndRemoveScalingAndShear<double>(Matrix, Scale, Shear, false);
363 Если (!bExtracted)
366   Объявляет — FString Msg = FString::Printf(TEXT("WARNING: Actor %ls (%ls) has some zero scaling"), GetName(), GetLabel());
368   Возвращает FTransform::Identity
371 Объявляет — FVector TransformScale3D;
374 Объявляет — Imath::Quat<double> Quaternion = Imath::extractQuat<double>(Matrix);
376 Выбор ветви — switch (WorldCoordinateSystemType)
378   Ветка ECoordinateSystemType::LeftHandedYup
381     Записывает в TransformScale3D значение FVector(Scale.x, Scale.z, Scale.y)
385     Объявляет — float Y = Quaternion.v.y;
386     Объявляет — float Z = Quaternion.v.z;
387     Записывает в Quaternion.v.y значение -Z
388     Записывает в Quaternion.v.z значение Y
389     Вызывает Quaternion.normalize()
391     Выходит из ближайшего цикла или switch — break;
394   Ветка ECoordinateSystemType::LeftHandedZup
397     Записывает в TransformScale3D значение FVector(Scale.x, Scale.y, Scale.z)
399     Выходит из ближайшего цикла или switch — break;
402   Ветка ECoordinateSystemType::RightHandedZup
405     Записывает в TransformScale3D значение FVector(Scale.x, Scale.y, Scale.z)
409     Записывает в Quaternion.v.x значение -Quaternion.v.x
410     Записывает в Quaternion.v.z значение -Quaternion.v.z
411     Вызывает Quaternion.normalize()
413     Выходит из ближайшего цикла или switch — break;
418 Объявляет — double Angle = Quaternion.angle();
419 Объявляет — Imath::Vec3<double> Axis = Quaternion.axis();
420 Объявляет — FQuat TransformRotation = FQuat(FVector(Axis.x, Axis.y, Axis.z), Angle);
423 Объявляет — FVector TransformTranslation = bRowMajor ? ConvertPosition(InSourceMatrix[4], InSourceMatrix[7], InSourceMatrix[11]) : ConvertPosition(InSourceMatrix[12], InSourceMatrix[13], InSourceMatrix[14]);
427 Возвращает FTransform(TransformRotation, TransformTranslation, TransformScale3D)
```

<a id="sym-939816"></a>

## FDatasmithFacadeActor::GetDatasmithActorElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActor.cpp, строка 430 · function

```
TSharedRef<IDatasmithActorElement> FDatasmithFacadeActor::GetDatasmithActorElement() const
```

AST · строки 430–433

```
432 Возвращает StaticCastSharedRef<IDatasmithActorElement>(InternalDatasmithElement)
```

<a id="sym-939817"></a>

## FDatasmithFacadeActorCamera::FDatasmithFacadeActorCamera

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 7 · function

```
FDatasmithFacadeActorCamera::FDatasmithFacadeActorCamera(const TCHAR * InElementName)
```

AST · строки 7–20

```
10 Инициализирует — : FDatasmithFacadeActor(FDatasmithSceneFactory::CreateCameraActor(InElementName))
12 Вызывает SetCameraPosition(0.0, 0.0, 0.0)
13 Вызывает SetSensorWidth(36.0)
14 Вызывает SetAspectRatio(16.0f / 9.0f)
15 Вызывает SetFocusDistance(1000.0)
16 Вызывает SetFocalLength(35.0)
17 Вызывает SetLookAtAllowRoll(false)
18 Вызывает GetDatasmithActorCameraElement()->SetEnableDepthOfField(false)
19 Вызывает GetDatasmithActorCameraElement()->SetFStop(5.6f)
```

<a id="sym-939818"></a>

## FDatasmithFacadeActorCamera::FDatasmithFacadeActorCamera

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 22 · function

```
FDatasmithFacadeActorCamera::FDatasmithFacadeActorCamera(const TSharedRef<IDatasmithCameraActorElement> & InInternalElement)
```

AST · строки 22–26

```
25 Инициализирует — : FDatasmithFacadeActor(InInternalElement)
26 Пустое тело функции.
```

<a id="sym-939819"></a>

## FDatasmithFacadeActorCamera::SetCameraPosition

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 28 · function

```
void FDatasmithFacadeActorCamera::SetCameraPosition(double InX,double InY,double InZ)
```

AST · строки 28–36

```
35 Вызывает GetDatasmithActorCameraElement()->SetTranslation(ConvertPosition(InX, InY, InZ))
```

<a id="sym-939820"></a>

## FDatasmithFacadeActorCamera::SetCameraRotation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 38 · function

```
void FDatasmithFacadeActorCamera::SetCameraRotation(double InForwardX,double InForwardY,double InForwardZ,double InUpX,double InUpY,double InUpZ)
```

AST · строки 38–51

```
48 Объявляет — FVector XAxis = ConvertDirection(InForwardX, InForwardY, InForwardZ);
49 Объявляет — FVector ZAxis = ConvertDirection(InUpX, InUpY, InUpZ);
50 Вызывает GetDatasmithActorCameraElement()->SetRotation(FQuat(FRotationMatrix::MakeFromXZ(XAxis, ZAxis)))
```

<a id="sym-939821"></a>

## FDatasmithFacadeActorCamera::SetSensorWidth

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 53 · function

```
void FDatasmithFacadeActorCamera::SetSensorWidth(float InSensorWidth)
```

AST · строки 53–58

```
57 Вызывает GetDatasmithActorCameraElement()->SetSensorWidth(InSensorWidth)
```

<a id="sym-939822"></a>

## FDatasmithFacadeActorCamera::GetSensorWidth

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 60 · function

```
float FDatasmithFacadeActorCamera::GetSensorWidth() const
```

AST · строки 60–63

```
62 Возвращает GetDatasmithActorCameraElement()->GetSensorWidth()
```

<a id="sym-939823"></a>

## FDatasmithFacadeActorCamera::SetAspectRatio

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 65 · function

```
void FDatasmithFacadeActorCamera::SetAspectRatio(float InAspectRatio)
```

AST · строки 65–70

```
69 Вызывает GetDatasmithActorCameraElement()->SetSensorAspectRatio(InAspectRatio)
```

<a id="sym-939824"></a>

## FDatasmithFacadeActorCamera::GetAspectRatio

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 72 · function

```
float FDatasmithFacadeActorCamera::GetAspectRatio() const
```

AST · строки 72–75

```
74 Возвращает GetDatasmithActorCameraElement()->GetSensorAspectRatio()
```

<a id="sym-939825"></a>

## FDatasmithFacadeActorCamera::SetFocusDistance

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 77 · function

```
void FDatasmithFacadeActorCamera::SetFocusDistance(float InTargetX,float InTargetY,float InTargetZ)
```

AST · строки 77–89

```
83 Объявляет — TSharedRef<IDatasmithCameraActorElement> CameraActor(GetDatasmithActorCameraElement());
84 Объявляет — FVector CameraPosition(CameraActor->GetTranslation());
85 Объявляет — FVector Target(InTargetX, InTargetY, InTargetZ);
87 Объявляет — FVector DistanceVector = Target - CameraPosition;
88 Вызывает CameraActor->SetFocusDistance((float)DistanceVector.Size() * WorldUnitScale)
```

<a id="sym-939826"></a>

## FDatasmithFacadeActorCamera::SetFocusDistance

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 91 · function

```
void FDatasmithFacadeActorCamera::SetFocusDistance(float InFocusDistance)
```

AST · строки 91–96

```
95 Вызывает GetDatasmithActorCameraElement()->SetFocusDistance(InFocusDistance * WorldUnitScale)
```

<a id="sym-939827"></a>

## FDatasmithFacadeActorCamera::GetFocusDistance

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 98 · function

```
float FDatasmithFacadeActorCamera::GetFocusDistance() const
```

AST · строки 98–101

```
100 Возвращает GetDatasmithActorCameraElement()->GetFocusDistance() / WorldUnitScale
```

<a id="sym-939828"></a>

## FDatasmithFacadeActorCamera::SetFocalLength

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 103 · function

```
void FDatasmithFacadeActorCamera::SetFocalLength(float InFocalLength)
```

AST · строки 103–108

```
107 Вызывает GetDatasmithActorCameraElement()->SetFocalLength(InFocalLength)
```

<a id="sym-939829"></a>

## FDatasmithFacadeActorCamera::SetFocalLength

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 110 · function

```
void FDatasmithFacadeActorCamera::SetFocalLength(float InFOV,bool bInVerticalFOV)
```

AST · строки 110–120

```
115 Объявляет — const float SensorWidth = GetDatasmithActorCameraElement()->GetSensorWidth();
116 Объявляет — const float AspectRatio = GetDatasmithActorCameraElement()->GetSensorAspectRatio();
117 Объявляет — const float FocalLength = float(( bInVerticalFOV ? ( SensorWidth / AspectRatio ) : SensorWidth ) / ( 2.0 * tan(FMath::DegreesToRadians<double>(InFOV) / 2.0) ));
119 Вызывает SetFocalLength(FocalLength)
```

<a id="sym-939830"></a>

## FDatasmithFacadeActorCamera::GetFocalLength

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 122 · function

```
float FDatasmithFacadeActorCamera::GetFocalLength() const
```

AST · строки 122–125

```
124 Возвращает GetDatasmithActorCameraElement()->GetFocalLength()
```

<a id="sym-939831"></a>

## FDatasmithFacadeActorCamera::SetLookAtActor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 127 · function

```
void FDatasmithFacadeActorCamera::SetLookAtActor(const TCHAR * InActorName)
```

AST · строки 127–132

```
131 Вызывает GetDatasmithActorCameraElement()->SetLookAtActor(InActorName)
```

<a id="sym-939832"></a>

## FDatasmithFacadeActorCamera::GetLookAtActor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 134 · function

```
const TCHAR * FDatasmithFacadeActorCamera::GetLookAtActor() const
```

AST · строки 134–137

```
136 Возвращает GetDatasmithActorCameraElement()->GetLookAtActor()
```

<a id="sym-939833"></a>

## FDatasmithFacadeActorCamera::SetLookAtAllowRoll

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 139 · function

```
void FDatasmithFacadeActorCamera::SetLookAtAllowRoll(bool bInAllow)
```

AST · строки 139–144

```
143 Вызывает GetDatasmithActorCameraElement()->SetLookAtAllowRoll(bInAllow)
```

<a id="sym-939834"></a>

## FDatasmithFacadeActorCamera::GetLookAtAllowRoll

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 146 · function

```
bool FDatasmithFacadeActorCamera::GetLookAtAllowRoll() const
```

AST · строки 146–149

```
148 Возвращает GetDatasmithActorCameraElement()->GetLookAtAllowRoll()
```

<a id="sym-939835"></a>

## FDatasmithFacadeActorCamera::SetEnableDepthOfField

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 151 · function

```
void FDatasmithFacadeActorCamera::SetEnableDepthOfField(bool bInEnableDepthOfField)
```

AST · строки 151–156

```
155 Вызывает GetDatasmithActorCameraElement()->SetEnableDepthOfField(bInEnableDepthOfField)
```

<a id="sym-939836"></a>

## FDatasmithFacadeActorCamera::GetEnableDepthOfField

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 158 · function

```
bool FDatasmithFacadeActorCamera::GetEnableDepthOfField() const
```

AST · строки 158–161

```
160 Возвращает GetDatasmithActorCameraElement()->GetEnableDepthOfField()
```

<a id="sym-939837"></a>

## FDatasmithFacadeActorCamera::GetFStop

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 163 · function

```
float FDatasmithFacadeActorCamera::GetFStop() const
```

AST · строки 163–166

```
165 Возвращает GetDatasmithActorCameraElement()->GetFStop()
```

<a id="sym-939838"></a>

## FDatasmithFacadeActorCamera::SetFStop

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 168 · function

```
void FDatasmithFacadeActorCamera::SetFStop(float InFStop)
```

AST · строки 168–173

```
172 Вызывает GetDatasmithActorCameraElement()->SetFStop(InFStop)
```

<a id="sym-939839"></a>

## FDatasmithFacadeActorCamera::GetDatasmithActorCameraElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorCamera.cpp, строка 175 · function

```
TSharedRef<IDatasmithCameraActorElement> FDatasmithFacadeActorCamera::GetDatasmithActorCameraElement() const
```

AST · строки 175–178

```
177 Возвращает StaticCastSharedRef<IDatasmithCameraActorElement>(InternalDatasmithElement)
```

<a id="sym-939840"></a>

## FDatasmithFacadeActorLight::FDatasmithFacadeActorLight

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 9 · function

```
FDatasmithFacadeActorLight::FDatasmithFacadeActorLight(const TSharedRef<IDatasmithLightActorElement> & InInternalActor)
```

AST · строки 9–13

```
12 Инициализирует — : FDatasmithFacadeActor(InInternalActor)
13 Пустое тело функции.
```

<a id="sym-939841"></a>

## FDatasmithFacadeActorLight::IsEnabled

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 15 · function

```
bool FDatasmithFacadeActorLight::IsEnabled() const
```

AST · строки 15–18

```
17 Возвращает GetDatasmithLightActorElement()->IsEnabled()
```

<a id="sym-939842"></a>

## FDatasmithFacadeActorLight::SetEnabled

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 20 · function

```
void FDatasmithFacadeActorLight::SetEnabled(bool bIsEnabled)
```

AST · строки 20–25

```
24 Вызывает GetDatasmithLightActorElement()->SetEnabled(bIsEnabled)
```

<a id="sym-939843"></a>

## FDatasmithFacadeActorLight::GetIntensity

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 27 · function

```
double FDatasmithFacadeActorLight::GetIntensity() const
```

AST · строки 27–30

```
29 Возвращает GetDatasmithLightActorElement()->GetIntensity()
```

<a id="sym-939844"></a>

## FDatasmithFacadeActorLight::SetIntensity

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 32 · function

```
void FDatasmithFacadeActorLight::SetIntensity(double Intensity)
```

AST · строки 32–37

```
36 Возвращает GetDatasmithLightActorElement()->SetIntensity(Intensity)
```

<a id="sym-939845"></a>

## FDatasmithFacadeActorLight::GetColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 39 · function

```
void FDatasmithFacadeActorLight::GetColor(uint8 & OutR,uint8 & OutG,uint8 & OutB,uint8 & OutA) const
```

AST · строки 39–51

```
46 Объявляет — FColor Color(GetDatasmithLightActorElement()->GetColor().ToFColor( /*bSRGB=*/true));
47 Записывает в OutR значение Color.R
48 Записывает в OutG значение Color.G
49 Записывает в OutB значение Color.B
50 Записывает в OutA значение Color.A
```

<a id="sym-939846"></a>

## FDatasmithFacadeActorLight::GetColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 53 · function

```
void FDatasmithFacadeActorLight::GetColor(float & OutR,float & OutG,float & OutB,float & OutA) const
```

AST · строки 53–65

```
60 Объявляет — FLinearColor Color(GetDatasmithLightActorElement()->GetColor());
61 Записывает в OutR значение Color.R
62 Записывает в OutG значение Color.G
63 Записывает в OutB значение Color.B
64 Записывает в OutA значение Color.A
```

<a id="sym-939847"></a>

## FDatasmithFacadeActorLight::SetColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 67 · function

```
void FDatasmithFacadeActorLight::SetColor(uint8 InR,uint8 InG,uint8 InB,uint8 InA)
```

AST · строки 67–75

```
74 Вызывает GetDatasmithLightActorElement()->SetColor(FLinearColor(FColor(InR, InG, InB, InA)))
```

<a id="sym-939848"></a>

## FDatasmithFacadeActorLight::SetColor

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 77 · function

```
void FDatasmithFacadeActorLight::SetColor(float InR,float InG,float InB,float InA)
```

AST · строки 77–85

```
84 Вызывает GetDatasmithLightActorElement()->SetColor(FLinearColor(InR, InG, InB, InA))
```

<a id="sym-939849"></a>

## FDatasmithFacadeActorLight::GetTemperature

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 87 · function

```
double FDatasmithFacadeActorLight::GetTemperature() const
```

AST · строки 87–90

```
89 Возвращает GetDatasmithLightActorElement()->GetTemperature()
```

<a id="sym-939850"></a>

## FDatasmithFacadeActorLight::SetTemperature

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 92 · function

```
void FDatasmithFacadeActorLight::SetTemperature(double Temperature)
```

AST · строки 92–97

```
96 Вызывает GetDatasmithLightActorElement()->SetTemperature(Temperature)
```

<a id="sym-939851"></a>

## FDatasmithFacadeActorLight::GetUseTemperature

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 99 · function

```
bool FDatasmithFacadeActorLight::GetUseTemperature() const
```

AST · строки 99–102

```
101 Возвращает GetDatasmithLightActorElement()->GetUseTemperature()
```

<a id="sym-939852"></a>

## FDatasmithFacadeActorLight::SetUseTemperature

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 104 · function

```
void FDatasmithFacadeActorLight::SetUseTemperature(bool bUseTemperature)
```

AST · строки 104–109

```
108 Вызывает GetDatasmithLightActorElement()->SetUseTemperature(bUseTemperature)
```

<a id="sym-939853"></a>

## FDatasmithFacadeActorLight::GetIesFile

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 111 · function

```
const TCHAR * FDatasmithFacadeActorLight::GetIesFile() const
```

AST · строки 111–114

```
113 Возвращает GetDatasmithLightActorElement()->GetIesFile()
```

<a id="sym-939854"></a>

## FDatasmithFacadeActorLight::WriteIESFile

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 116 · function

```
void FDatasmithFacadeActorLight::WriteIESFile(const TCHAR * InIESFileFolder,const TCHAR * InIESFileName,const TCHAR * InIESData)
```

AST · строки 116–129

```
122 Объявляет — FString IESFilePath = FPaths::Combine(FString(InIESFileFolder), FString(InIESFileName));
125 Вызывает SetIesFile(*IESFilePath)
128 Вызывает FFileHelper::SaveStringToFile(FString(InIESData), *IESFilePath)
```

<a id="sym-939855"></a>

## FDatasmithFacadeActorLight::SetIesFile

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 131 · function

```
void FDatasmithFacadeActorLight::SetIesFile(const TCHAR * IesFile)
```

AST · строки 131–136

```
135 Вызывает GetDatasmithLightActorElement()->SetIesFile(IesFile)
```

<a id="sym-939856"></a>

## FDatasmithFacadeActorLight::GetUseIes

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 138 · function

```
bool FDatasmithFacadeActorLight::GetUseIes() const
```

AST · строки 138–141

```
140 Возвращает GetDatasmithLightActorElement()->GetUseIes()
```

<a id="sym-939857"></a>

## FDatasmithFacadeActorLight::SetUseIes

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 143 · function

```
void FDatasmithFacadeActorLight::SetUseIes(bool bUseIes)
```

AST · строки 143–148

```
147 Вызывает GetDatasmithLightActorElement()->SetUseIes(bUseIes)
```

<a id="sym-939858"></a>

## FDatasmithFacadeActorLight::GetIesBrightnessScale

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 150 · function

```
double FDatasmithFacadeActorLight::GetIesBrightnessScale() const
```

AST · строки 150–153

```
152 Возвращает GetDatasmithLightActorElement()->GetIesBrightnessScale()
```

<a id="sym-939859"></a>

## FDatasmithFacadeActorLight::SetIesBrightnessScale

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 155 · function

```
void FDatasmithFacadeActorLight::SetIesBrightnessScale(double IesBrightnessScale)
```

AST · строки 155–160

```
159 Вызывает GetDatasmithLightActorElement()->SetIesBrightnessScale(IesBrightnessScale)
```

<a id="sym-939860"></a>

## FDatasmithFacadeActorLight::GetUseIesBrightness

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 162 · function

```
bool FDatasmithFacadeActorLight::GetUseIesBrightness() const
```

AST · строки 162–165

```
164 Возвращает GetDatasmithLightActorElement()->GetUseIesBrightness()
```

<a id="sym-939861"></a>

## FDatasmithFacadeActorLight::SetUseIesBrightness

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 167 · function

```
void FDatasmithFacadeActorLight::SetUseIesBrightness(bool bUseIesBrightness)
```

AST · строки 167–172

```
171 Вызывает GetDatasmithLightActorElement()->SetUseIesBrightness(bUseIesBrightness)
```

<a id="sym-939862"></a>

## FDatasmithFacadeActorLight::GetIesRotation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 174 · function

```
void FDatasmithFacadeActorLight::GetIesRotation(float & OutX,float & OutY,float & OutZ,float & OutW) const
```

AST · строки 174–186

```
181 Объявляет — FQuat IesQuat(GetDatasmithLightActorElement()->GetIesRotation());
182 Записывает в OutX значение (float)IesQuat.X
183 Записывает в OutY значение (float)IesQuat.Y
184 Записывает в OutZ значение (float)IesQuat.Z
185 Записывает в OutW значение (float)IesQuat.W
```

<a id="sym-939863"></a>

## FDatasmithFacadeActorLight::GetIesRotation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 188 · function

```
void FDatasmithFacadeActorLight::GetIesRotation(float & OutPitch,float & OutYaw,float & OutRoll) const
```

AST · строки 188–198

```
194 Объявляет — FRotator IesRotator(GetDatasmithLightActorElement()->GetIesRotation().Rotator());
195 Записывает в OutPitch значение (float)IesRotator.Pitch
196 Записывает в OutYaw значение (float)IesRotator.Yaw
197 Записывает в OutRoll значение (float)IesRotator.Roll
```

<a id="sym-939864"></a>

## FDatasmithFacadeActorLight::SetIesRotation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 200 · function

```
void FDatasmithFacadeActorLight::SetIesRotation(float X,float Y,float Z,float W)
```

AST · строки 200–208

```
207 Вызывает GetDatasmithLightActorElement()->SetIesRotation(FQuat(X, Y, Z, W))
```

<a id="sym-939865"></a>

## FDatasmithFacadeActorLight::SetIesRotation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 210 · function

```
void FDatasmithFacadeActorLight::SetIesRotation(float Pitch,float Yaw,float Roll)
```

AST · строки 210–217

```
216 Вызывает GetDatasmithLightActorElement()->SetIesRotation(FQuat(FRotator(Pitch, Yaw, Roll)))
```

<a id="sym-939866"></a>

## FDatasmithFacadeActorLight::GetNewLightFunctionMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 219 · function

```
FDatasmithFacadeMaterialID * FDatasmithFacadeActorLight::GetNewLightFunctionMaterial()
```

AST · строки 219–227

```
221 Если (TSharedPtr<IDatasmithMaterialIDElement> MaterialID = GetDatasmithLightActorElement()->GetLightFunctionMaterial())
223   Возвращает new FDatasmithFacadeMaterialID(MaterialID.ToSharedRef())
226 Возвращает nullptr
```

<a id="sym-939867"></a>

## FDatasmithFacadeActorLight::SetLightFunctionMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 229 · function

```
void FDatasmithFacadeActorLight::SetLightFunctionMaterial(FDatasmithFacadeMaterialID & InMaterial)
```

AST · строки 229–234

```
233 Вызывает GetDatasmithLightActorElement()->SetLightFunctionMaterial(InMaterial.GetMaterialIDElement())
```

<a id="sym-939868"></a>

## FDatasmithFacadeActorLight::SetLightFunctionMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 236 · function

```
void FDatasmithFacadeActorLight::SetLightFunctionMaterial(const TCHAR * InMaterialName)
```

AST · строки 236–241

```
240 Вызывает GetDatasmithLightActorElement()->SetLightFunctionMaterial(InMaterialName)
```

<a id="sym-939869"></a>

## FDatasmithFacadeActorLight::GetDatasmithLightActorElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 243 · function

```
TSharedRef<IDatasmithLightActorElement> FDatasmithFacadeActorLight::GetDatasmithLightActorElement() const
```

AST · строки 243–246

```
245 Возвращает StaticCastSharedRef<IDatasmithLightActorElement>(InternalDatasmithElement)
```

<a id="sym-939870"></a>

## FDatasmithFacadePointLight::FDatasmithFacadePointLight

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 248 · function

```
FDatasmithFacadePointLight::FDatasmithFacadePointLight(const TCHAR * InElementName)
```

AST · строки 248–252

```
251 Инициализирует — : FDatasmithFacadeActorLight(FDatasmithSceneFactory::CreatePointLight(InElementName))
252 Пустое тело функции.
```

<a id="sym-939871"></a>

## FDatasmithFacadePointLight::FDatasmithFacadePointLight

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 254 · function

```
FDatasmithFacadePointLight::FDatasmithFacadePointLight(const TSharedRef<IDatasmithPointLightElement> & InInternalActor)
```

AST · строки 254–258

```
257 Инициализирует — : FDatasmithFacadeActorLight(InInternalActor)
258 Пустое тело функции.
```

<a id="sym-939872"></a>

## FDatasmithFacadePointLight::SetIntensityUnits

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 260 · function

```
void FDatasmithFacadePointLight::SetIntensityUnits(EPointLightIntensityUnit InUnits)
```

AST · строки 260–265

```
264 Вызывает GetDatasmithPointLightElement()->SetIntensityUnits(static_cast<EDatasmithLightUnits>( InUnits ))
```

<a id="sym-939873"></a>

## FDatasmithFacadePointLight::GetIntensityUnits

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 267 · function

```
FDatasmithFacadePointLight::EPointLightIntensityUnit FDatasmithFacadePointLight::GetIntensityUnits() const
```

AST · строки 267–270

```
269 Возвращает static_cast<FDatasmithFacadePointLight::EPointLightIntensityUnit>( GetDatasmithPointLightElement()->GetIntensityUnits() )
269 Операция — ;
```

<a id="sym-939874"></a>

## FDatasmithFacadePointLight::GetSourceRadius

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 272 · function

```
float FDatasmithFacadePointLight::GetSourceRadius() const
```

AST · строки 272–275

```
274 Возвращает GetDatasmithPointLightElement()->GetSourceRadius() / WorldUnitScale
```

<a id="sym-939875"></a>

## FDatasmithFacadePointLight::SetSourceRadius

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 277 · function

```
void FDatasmithFacadePointLight::SetSourceRadius(float SourceRadius)
```

AST · строки 277–282

```
281 Вызывает GetDatasmithPointLightElement()->SetSourceRadius(SourceRadius * WorldUnitScale)
```

<a id="sym-939876"></a>

## FDatasmithFacadePointLight::GetSourceLength

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 284 · function

```
float FDatasmithFacadePointLight::GetSourceLength() const
```

AST · строки 284–287

```
286 Возвращает GetDatasmithPointLightElement()->GetSourceLength() / WorldUnitScale
```

<a id="sym-939877"></a>

## FDatasmithFacadePointLight::SetSourceLength

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 289 · function

```
void FDatasmithFacadePointLight::SetSourceLength(float SourceLength)
```

AST · строки 289–294

```
293 Вызывает GetDatasmithPointLightElement()->SetSourceLength(SourceLength * WorldUnitScale)
```

<a id="sym-939878"></a>

## FDatasmithFacadePointLight::GetAttenuationRadius

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 296 · function

```
float FDatasmithFacadePointLight::GetAttenuationRadius() const
```

AST · строки 296–299

```
298 Возвращает GetDatasmithPointLightElement()->GetAttenuationRadius() / WorldUnitScale
```

<a id="sym-939879"></a>

## FDatasmithFacadePointLight::SetAttenuationRadius

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 300 · function

```
void FDatasmithFacadePointLight::SetAttenuationRadius(float AttenuationRadius)
```

AST · строки 300–305

```
304 Вызывает GetDatasmithPointLightElement()->SetAttenuationRadius(AttenuationRadius * WorldUnitScale)
```

<a id="sym-939880"></a>

## FDatasmithFacadePointLight::GetDatasmithPointLightElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 307 · function

```
TSharedRef<IDatasmithPointLightElement> FDatasmithFacadePointLight::GetDatasmithPointLightElement() const
```

AST · строки 307–310

```
309 Возвращает StaticCastSharedRef<IDatasmithPointLightElement>(InternalDatasmithElement)
```

<a id="sym-939881"></a>

## FDatasmithFacadeSpotLight::FDatasmithFacadeSpotLight

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 312 · function

```
FDatasmithFacadeSpotLight::FDatasmithFacadeSpotLight(const TCHAR * InElementName)
```

AST · строки 312–316

```
315 Инициализирует — : FDatasmithFacadePointLight(FDatasmithSceneFactory::CreateSpotLight(InElementName))
316 Пустое тело функции.
```

<a id="sym-939882"></a>

## FDatasmithFacadeSpotLight::FDatasmithFacadeSpotLight

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 318 · function

```
FDatasmithFacadeSpotLight::FDatasmithFacadeSpotLight(const TSharedRef<IDatasmithSpotLightElement> & InInternalActor)
```

AST · строки 318–322

```
321 Инициализирует — : FDatasmithFacadePointLight(InInternalActor)
322 Пустое тело функции.
```

<a id="sym-939883"></a>

## FDatasmithFacadeSpotLight::GetInnerConeAngle

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 324 · function

```
float FDatasmithFacadeSpotLight::GetInnerConeAngle() const
```

AST · строки 324–327

```
326 Возвращает GetDatasmithSpotLightElement()->GetInnerConeAngle()
```

<a id="sym-939884"></a>

## FDatasmithFacadeSpotLight::SetInnerConeAngle

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 329 · function

```
void FDatasmithFacadeSpotLight::SetInnerConeAngle(float InnerConeAngle)
```

AST · строки 329–334

```
333 Вызывает GetDatasmithSpotLightElement()->SetInnerConeAngle(InnerConeAngle)
```

<a id="sym-939885"></a>

## FDatasmithFacadeSpotLight::GetOuterConeAngle

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 336 · function

```
float FDatasmithFacadeSpotLight::GetOuterConeAngle() const
```

AST · строки 336–339

```
338 Возвращает GetDatasmithSpotLightElement()->GetOuterConeAngle()
```

<a id="sym-939886"></a>

## FDatasmithFacadeSpotLight::SetOuterConeAngle

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 341 · function

```
void FDatasmithFacadeSpotLight::SetOuterConeAngle(float OuterConeAngle)
```

AST · строки 341–346

```
345 Вызывает GetDatasmithSpotLightElement()->SetOuterConeAngle(OuterConeAngle)
```

<a id="sym-939887"></a>

## FDatasmithFacadeSpotLight::GetDatasmithSpotLightElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 348 · function

```
TSharedRef<IDatasmithSpotLightElement> FDatasmithFacadeSpotLight::GetDatasmithSpotLightElement() const
```

AST · строки 348–351

```
350 Возвращает StaticCastSharedRef<IDatasmithSpotLightElement>(InternalDatasmithElement)
```

<a id="sym-939888"></a>

## FDatasmithFacadeDirectionalLight::FDatasmithFacadeDirectionalLight

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 353 · function

```
FDatasmithFacadeDirectionalLight::FDatasmithFacadeDirectionalLight(const TCHAR * InElementName)
```

AST · строки 353–357

```
356 Инициализирует — : FDatasmithFacadeActorLight(FDatasmithSceneFactory::CreateDirectionalLight(InElementName))
357 Пустое тело функции.
```

<a id="sym-939889"></a>

## FDatasmithFacadeDirectionalLight::FDatasmithFacadeDirectionalLight

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 359 · function

```
FDatasmithFacadeDirectionalLight::FDatasmithFacadeDirectionalLight(const TSharedRef<IDatasmithDirectionalLightElement> & InActorElement)
```

AST · строки 359–363

```
362 Инициализирует — : FDatasmithFacadeActorLight(InActorElement)
363 Пустое тело функции.
```

<a id="sym-939890"></a>

## FDatasmithFacadeAreaLight::FDatasmithFacadeAreaLight

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 365 · function

```
FDatasmithFacadeAreaLight::FDatasmithFacadeAreaLight(const TCHAR * InElementName)
```

AST · строки 365–369

```
368 Инициализирует — : FDatasmithFacadeSpotLight(FDatasmithSceneFactory::CreateAreaLight(InElementName))
369 Пустое тело функции.
```

<a id="sym-939891"></a>

## FDatasmithFacadeAreaLight::FDatasmithFacadeAreaLight

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 371 · function

```
FDatasmithFacadeAreaLight::FDatasmithFacadeAreaLight(const TSharedRef<IDatasmithAreaLightElement> & InActorElement)
```

AST · строки 371–375

```
374 Инициализирует — : FDatasmithFacadeSpotLight(InActorElement)
375 Пустое тело функции.
```

<a id="sym-939892"></a>

## FDatasmithFacadeAreaLight::GetLightShape

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 377 · function

```
FDatasmithFacadeAreaLight::EAreaLightShape FDatasmithFacadeAreaLight::GetLightShape() const
```

AST · строки 377–380

```
379 Возвращает static_cast<EAreaLightShape>( GetDatasmithAreaLightElement()->GetLightShape() )
```

<a id="sym-939893"></a>

## FDatasmithFacadeAreaLight::SetLightShape

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 382 · function

```
void FDatasmithFacadeAreaLight::SetLightShape(EAreaLightShape Shape)
```

AST · строки 382–387

```
386 Вызывает GetDatasmithAreaLightElement()->SetLightShape(static_cast<EDatasmithLightShape> ( Shape ))
```

<a id="sym-939894"></a>

## FDatasmithFacadeAreaLight::SetLightType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 389 · function

```
void FDatasmithFacadeAreaLight::SetLightType(EAreaLightType LightType)
```

AST · строки 389–394

```
393 Вызывает GetDatasmithAreaLightElement()->SetLightType(static_cast<EDatasmithAreaLightType>( LightType ))
```

<a id="sym-939895"></a>

## FDatasmithFacadeAreaLight::GetLightType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 396 · function

```
FDatasmithFacadeAreaLight::EAreaLightType FDatasmithFacadeAreaLight::GetLightType() const
```

AST · строки 396–399

```
398 Возвращает static_cast<EAreaLightType>( GetDatasmithAreaLightElement()->GetLightType() )
```

<a id="sym-939896"></a>

## FDatasmithFacadeAreaLight::SetWidth

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 401 · function

```
void FDatasmithFacadeAreaLight::SetWidth(float InWidth)
```

AST · строки 401–406

```
405 Вызывает GetDatasmithAreaLightElement()->SetWidth(InWidth * WorldUnitScale)
```

<a id="sym-939897"></a>

## FDatasmithFacadeAreaLight::GetWidth

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 408 · function

```
float FDatasmithFacadeAreaLight::GetWidth() const
```

AST · строки 408–411

```
410 Возвращает GetDatasmithAreaLightElement()->GetWidth() / WorldUnitScale
```

<a id="sym-939898"></a>

## FDatasmithFacadeAreaLight::SetLength

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 413 · function

```
void FDatasmithFacadeAreaLight::SetLength(float InLength)
```

AST · строки 413–418

```
417 Вызывает GetDatasmithAreaLightElement()->SetLength(InLength * WorldUnitScale)
```

<a id="sym-939899"></a>

## FDatasmithFacadeAreaLight::GetLength

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 420 · function

```
float FDatasmithFacadeAreaLight::GetLength() const
```

AST · строки 420–423

```
422 Возвращает GetDatasmithAreaLightElement()->GetLength() / WorldUnitScale
```

<a id="sym-939900"></a>

## FDatasmithFacadeAreaLight::GetDatasmithAreaLightElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 425 · function

```
TSharedRef<IDatasmithAreaLightElement> FDatasmithFacadeAreaLight::GetDatasmithAreaLightElement() const
```

AST · строки 425–428

```
427 Возвращает StaticCastSharedRef<IDatasmithAreaLightElement>(InternalDatasmithElement)
```

<a id="sym-939901"></a>

## FDatasmithFacadeLightmassPortal::FDatasmithFacadeLightmassPortal

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 430 · function

```
FDatasmithFacadeLightmassPortal::FDatasmithFacadeLightmassPortal(const TCHAR * InElementName)
```

AST · строки 430–434

```
433 Инициализирует — : FDatasmithFacadePointLight(FDatasmithSceneFactory::CreateLightmassPortal(InElementName))
434 Пустое тело функции.
```

<a id="sym-939902"></a>

## FDatasmithFacadeLightmassPortal::FDatasmithFacadeLightmassPortal

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorLight.cpp, строка 436 · function

```
FDatasmithFacadeLightmassPortal::FDatasmithFacadeLightmassPortal(const TSharedRef<IDatasmithLightmassPortalElement> & InActorElement)
```

AST · строки 436–440

```
439 Инициализирует — : FDatasmithFacadePointLight(InActorElement)
440 Пустое тело функции.
```

<a id="sym-939903"></a>

## FDatasmithFacadeActorMesh::FDatasmithFacadeActorMesh

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 9 · function

```
FDatasmithFacadeActorMesh::FDatasmithFacadeActorMesh(const TCHAR * InElementName)
```

AST · строки 9–13

```
12 Инициализирует — : FDatasmithFacadeActor(FDatasmithSceneFactory::CreateMeshActor(InElementName))
13 Пустое тело функции.
```

<a id="sym-939904"></a>

## FDatasmithFacadeActorMesh::FDatasmithFacadeActorMesh

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 15 · function

```
FDatasmithFacadeActorMesh::FDatasmithFacadeActorMesh(const TSharedRef<IDatasmithMeshActorElement> & InInternalElement)
```

AST · строки 15–19

```
18 Инициализирует — : FDatasmithFacadeActor(InInternalElement)
19 Пустое тело функции.
```

<a id="sym-939905"></a>

## FDatasmithFacadeActorMesh::SetMesh

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 21 · function

```
void FDatasmithFacadeActorMesh::SetMesh(const TCHAR * InMeshName)
```

AST · строки 21–26

```
25 Вызывает GetDatasmithMeshActorElement()->SetStaticMeshPathName(InMeshName)
```

<a id="sym-939906"></a>

## FDatasmithFacadeActorMesh::GetMeshName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 28 · function

```
const TCHAR * FDatasmithFacadeActorMesh::GetMeshName() const
```

AST · строки 28–31

```
30 Возвращает GetDatasmithMeshActorElement()->GetStaticMeshPathName()
```

<a id="sym-939907"></a>

## FDatasmithFacadeActorMesh::AddMaterialOverride

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 33 · function

```
void FDatasmithFacadeActorMesh::AddMaterialOverride(const TCHAR * MaterialName,int32 Id)
```

AST · строки 33–39

```
38 Вызывает GetDatasmithMeshActorElement()->AddMaterialOverride(MaterialName, Id)
```

<a id="sym-939908"></a>

## FDatasmithFacadeActorMesh::AddMaterialOverride

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 41 · function

```
void FDatasmithFacadeActorMesh::AddMaterialOverride(FDatasmithFacadeMaterialID & Material)
```

AST · строки 41–46

```
45 Вызывает GetDatasmithMeshActorElement()->AddMaterialOverride(Material.GetMaterialIDElement())
```

<a id="sym-939909"></a>

## FDatasmithFacadeActorMesh::GetMaterialOverridesCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 48 · function

```
int32 FDatasmithFacadeActorMesh::GetMaterialOverridesCount() const
```

AST · строки 48–51

```
50 Возвращает GetDatasmithMeshActorElement()->GetMaterialOverridesCount()
```

<a id="sym-939910"></a>

## FDatasmithFacadeActorMesh::GetNewMaterialOverride

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 53 · function

```
FDatasmithFacadeMaterialID * FDatasmithFacadeActorMesh::GetNewMaterialOverride(int32 MaterialOverrideIndex)
```

AST · строки 53–63

```
57 Если (TSharedPtr<IDatasmithMaterialIDElement> MaterialID = GetDatasmithMeshActorElement()->GetMaterialOverride(MaterialOverrideIndex))
59   Возвращает new FDatasmithFacadeMaterialID(MaterialID.ToSharedRef())
62 Возвращает nullptr
```

<a id="sym-939911"></a>

## FDatasmithFacadeActorMesh::RemoveMaterialOverride

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 65 · function

```
void FDatasmithFacadeActorMesh::RemoveMaterialOverride(FDatasmithFacadeMaterialID & Material)
```

AST · строки 65–70

```
69 Вызывает GetDatasmithMeshActorElement()->RemoveMaterialOverride(Material.GetMaterialIDElement())
```

<a id="sym-939912"></a>

## FDatasmithFacadeActorMesh::ResetMaterialOverrides

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 72 · function

```
void FDatasmithFacadeActorMesh::ResetMaterialOverrides()
```

AST · строки 72–75

```
74 Вызывает GetDatasmithMeshActorElement()->ResetMaterialOverrides()
```

<a id="sym-939913"></a>

## FDatasmithFacadeActorMesh::GetDatasmithMeshActorElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeActorMesh.cpp, строка 77 · function

```
TSharedRef<IDatasmithMeshActorElement> FDatasmithFacadeActorMesh::GetDatasmithMeshActorElement() const
```

AST · строки 77–80

```
79 Возвращает StaticCastSharedRef<IDatasmithMeshActorElement>(InternalDatasmithElement)
```

<a id="sym-939914"></a>

## FDatasmithFacadeBaseAnimation::FDatasmithFacadeBaseAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 9 · function

```
FDatasmithFacadeBaseAnimation::FDatasmithFacadeBaseAnimation(const TSharedRef<IDatasmithBaseAnimationElement> & InInternalAnimation)
```

AST · строки 9–12

```
10 Инициализирует — : FDatasmithFacadeElement( InInternalAnimation )
11 Пустое тело функции.
```

<a id="sym-939915"></a>

## FDatasmithFacadeBaseAnimation::IsSubType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 14 · function

```
bool FDatasmithFacadeBaseAnimation::IsSubType(const EDatasmithFacadeElementAnimationSubType AnimSubType) const
```

AST · строки 14–17

```
16 Возвращает GetDatasmithBaseAnimation()->IsSubType(static_cast<EDatasmithElementAnimationSubType>(AnimSubType))
```

<a id="sym-939916"></a>

## FDatasmithFacadeBaseAnimation::SetCompletionMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 19 · function

```
void FDatasmithFacadeBaseAnimation::SetCompletionMode(EDatasmithFacadeCompletionMode CompletionMode)
```

AST · строки 19–22

```
21 Вызывает GetDatasmithBaseAnimation()->SetCompletionMode(static_cast<EDatasmithCompletionMode>(CompletionMode))
```

<a id="sym-939917"></a>

## FDatasmithFacadeBaseAnimation::GetCompletionMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 24 · function

```
EDatasmithFacadeCompletionMode FDatasmithFacadeBaseAnimation::GetCompletionMode() const
```

AST · строки 24–27

```
26 Возвращает static_cast<EDatasmithFacadeCompletionMode>(GetDatasmithBaseAnimation()->GetCompletionMode())
```

<a id="sym-939918"></a>

## FDatasmithFacadeBaseAnimation::GetDatasmithBaseAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 29 · function

```
TSharedRef<IDatasmithBaseAnimationElement> FDatasmithFacadeBaseAnimation::GetDatasmithBaseAnimation() const
```

AST · строки 29–32

```
31 Возвращает StaticCastSharedRef<IDatasmithBaseAnimationElement>( InternalDatasmithElement )
```

<a id="sym-939919"></a>

## FDatasmithFacadeTransformAnimation::FDatasmithFacadeTransformAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 36 · function

```
FDatasmithFacadeTransformAnimation::FDatasmithFacadeTransformAnimation(const TCHAR * InName)
```

AST · строки 36–39

```
37 Инициализирует — : FDatasmithFacadeBaseAnimation( FDatasmithSceneFactory::CreateTransformAnimation(InName) )
38 Пустое тело функции.
```

<a id="sym-939920"></a>

## FDatasmithFacadeTransformAnimation::FDatasmithFacadeTransformAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 41 · function

```
FDatasmithFacadeTransformAnimation::FDatasmithFacadeTransformAnimation(const TSharedRef<IDatasmithTransformAnimationElement> & InInternalAnimation)
```

AST · строки 41–45

```
43 Инициализирует — : FDatasmithFacadeBaseAnimation( InInternalAnimation )
44 Пустое тело функции.
```

<a id="sym-939921"></a>

## FDatasmithFacadeTransformAnimation::GetDatasmithTransformAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 47 · function

```
TSharedRef<IDatasmithTransformAnimationElement> FDatasmithFacadeTransformAnimation::GetDatasmithTransformAnimation() const
```

AST · строки 47–50

```
49 Возвращает StaticCastSharedRef<IDatasmithTransformAnimationElement>( InternalDatasmithElement )
```

<a id="sym-939922"></a>

## FDatasmithFacadeTransformAnimation::AddFrame

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 52 · function

```
void FDatasmithFacadeTransformAnimation::AddFrame(EDatasmithFacadeAnimationTransformType TransformType,int32 FrameNumber,float X,float Y,float Z)
```

AST · строки 52–58

```
54 Вызывает GetDatasmithTransformAnimation()->AddFrame( static_cast<EDatasmithTransformType>(TransformType), FDatasmithTransformFrameInfo(FrameNumber, X, Y, Z) )
```

<a id="sym-939923"></a>

## FDatasmithFacadeTransformAnimation::GetFramesCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 60 · function

```
int32 FDatasmithFacadeTransformAnimation::GetFramesCount(EDatasmithFacadeAnimationTransformType TransformType) const
```

AST · строки 60–63

```
62 Возвращает GetDatasmithTransformAnimation()->GetFramesCount(static_cast<EDatasmithTransformType>(TransformType))
```

<a id="sym-939924"></a>

## FDatasmithFacadeTransformAnimation::SetCurveInterpMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 65 · function

```
void FDatasmithFacadeTransformAnimation::SetCurveInterpMode(EDatasmithFacadeAnimationTransformType TransformType,EDatasmithFacadeCurveInterpMode CurveInterpMode)
```

AST · строки 65–71

```
67 Вызывает GetDatasmithTransformAnimation()->SetCurveInterpMode( static_cast<EDatasmithTransformType>(TransformType), static_cast<EDatasmithCurveInterpMode>(CurveInterpMode) )
```

<a id="sym-939925"></a>

## FDatasmithFacadeTransformAnimation::GetCurveInterpMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 73 · function

```
EDatasmithFacadeCurveInterpMode FDatasmithFacadeTransformAnimation::GetCurveInterpMode(EDatasmithFacadeAnimationTransformType TransformType) const
```

AST · строки 73–76

```
75 Возвращает static_cast<EDatasmithFacadeCurveInterpMode>(GetDatasmithTransformAnimation()->GetCurveInterpMode(static_cast<EDatasmithTransformType>(TransformType)))
```

<a id="sym-939926"></a>

## FDatasmithFacadeTransformAnimation::GetFrame

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 78 · function

```
void FDatasmithFacadeTransformAnimation::GetFrame(EDatasmithFacadeAnimationTransformType TransformType,int32 Index,int32 & OutFrameNumber,double & OutX,double & OutY,double & OutZ) const
```

AST · строки 78–85

```
80 Объявляет — const FDatasmithTransformFrameInfo& FrameInfo = GetDatasmithTransformAnimation()->GetFrame(static_cast<EDatasmithTransformType>(TransformType), Index);
81 Записывает в OutFrameNumber значение FrameInfo.FrameNumber
82 Записывает в OutX значение FrameInfo.X
83 Записывает в OutY значение FrameInfo.Y
84 Записывает в OutZ значение FrameInfo.Z
```

<a id="sym-939927"></a>

## FDatasmithFacadeTransformAnimation::RemoveFrame

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 87 · function

```
void FDatasmithFacadeTransformAnimation::RemoveFrame(EDatasmithFacadeAnimationTransformType TransformType,int32 Index)
```

AST · строки 87–90

```
89 Вызывает GetDatasmithTransformAnimation()->RemoveFrame(static_cast<EDatasmithTransformType>(TransformType), Index)
```

<a id="sym-939928"></a>

## FDatasmithFacadeTransformAnimation::GetEnabledTransformChannels

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 92 · function

```
EDatasmithFacadeTransformChannels FDatasmithFacadeTransformAnimation::GetEnabledTransformChannels() const
```

AST · строки 92–95

```
94 Возвращает static_cast<EDatasmithFacadeTransformChannels>(GetDatasmithTransformAnimation()->GetEnabledTransformChannels())
```

<a id="sym-939929"></a>

## FDatasmithFacadeTransformAnimation::SetEnabledTransformChannels

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 97 · function

```
void FDatasmithFacadeTransformAnimation::SetEnabledTransformChannels(EDatasmithFacadeTransformChannels Channels)
```

AST · строки 97–100

```
99 Вызывает GetDatasmithTransformAnimation()->SetEnabledTransformChannels(static_cast<EDatasmithTransformChannels>(Channels))
```

<a id="sym-939930"></a>

## FDatasmithFacadeVisibilityAnimation::FDatasmithFacadeVisibilityAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 104 · function

```
FDatasmithFacadeVisibilityAnimation::FDatasmithFacadeVisibilityAnimation(const TCHAR * InName)
```

AST · строки 104–107

```
105 Инициализирует — : FDatasmithFacadeBaseAnimation( FDatasmithSceneFactory::CreateVisibilityAnimation(InName) )
106 Пустое тело функции.
```

<a id="sym-939931"></a>

## FDatasmithFacadeVisibilityAnimation::FDatasmithFacadeVisibilityAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 109 · function

```
FDatasmithFacadeVisibilityAnimation::FDatasmithFacadeVisibilityAnimation(const TSharedRef<IDatasmithVisibilityAnimationElement> & InInternalAnimation)
```

AST · строки 109–113

```
111 Инициализирует — : FDatasmithFacadeBaseAnimation( InInternalAnimation )
112 Пустое тело функции.
```

<a id="sym-939932"></a>

## FDatasmithFacadeVisibilityAnimation::GetDatasmithVisibilityAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 115 · function

```
TSharedRef<IDatasmithVisibilityAnimationElement> FDatasmithFacadeVisibilityAnimation::GetDatasmithVisibilityAnimation() const
```

AST · строки 115–118

```
117 Возвращает StaticCastSharedRef<IDatasmithVisibilityAnimationElement>( InternalDatasmithElement )
```

<a id="sym-939933"></a>

## FDatasmithFacadeVisibilityAnimation::AddFrame

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 120 · function

```
void FDatasmithFacadeVisibilityAnimation::AddFrame(int32 FrameNumber,bool bVisible)
```

AST · строки 120–123

```
122 Вызывает GetDatasmithVisibilityAnimation()->AddFrame(FDatasmithVisibilityFrameInfo(FrameNumber, bVisible))
```

<a id="sym-939934"></a>

## FDatasmithFacadeVisibilityAnimation::GetFramesCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 125 · function

```
int32 FDatasmithFacadeVisibilityAnimation::GetFramesCount() const
```

AST · строки 125–128

```
127 Возвращает GetDatasmithVisibilityAnimation()->GetFramesCount()
```

<a id="sym-939935"></a>

## FDatasmithFacadeVisibilityAnimation::SetCurveInterpMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 130 · function

```
void FDatasmithFacadeVisibilityAnimation::SetCurveInterpMode(EDatasmithFacadeCurveInterpMode CurveInterpMode)
```

AST · строки 130–133

```
132 Вызывает GetDatasmithVisibilityAnimation()->SetCurveInterpMode(static_cast<EDatasmithCurveInterpMode>(CurveInterpMode))
```

<a id="sym-939936"></a>

## FDatasmithFacadeVisibilityAnimation::GetCurveInterpMode

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 135 · function

```
EDatasmithFacadeCurveInterpMode FDatasmithFacadeVisibilityAnimation::GetCurveInterpMode() const
```

AST · строки 135–138

```
137 Возвращает static_cast<EDatasmithFacadeCurveInterpMode>( GetDatasmithVisibilityAnimation()->GetCurveInterpMode() )
```

<a id="sym-939937"></a>

## FDatasmithFacadeVisibilityAnimation::GetFrame

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 140 · function

```
void FDatasmithFacadeVisibilityAnimation::GetFrame(int32 Index,int32 & OutFrameNumber,bool & bOutVisible) const
```

AST · строки 140–145

```
142 Объявляет — const FDatasmithVisibilityFrameInfo& VisbilityInfo = GetDatasmithVisibilityAnimation()->GetFrame(Index);
143 Записывает в OutFrameNumber значение VisbilityInfo.FrameNumber
144 Записывает в bOutVisible значение VisbilityInfo.bVisible
```

<a id="sym-939938"></a>

## FDatasmithFacadeVisibilityAnimation::RemoveFrame

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 147 · function

```
void FDatasmithFacadeVisibilityAnimation::RemoveFrame(int32 Index)
```

AST · строки 147–150

```
149 Вызывает GetDatasmithVisibilityAnimation()->RemoveFrame(Index)
```

<a id="sym-939939"></a>

## FDatasmithFacadeVisibilityAnimation::SetPropagateToChildren

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 152 · function

```
void FDatasmithFacadeVisibilityAnimation::SetPropagateToChildren(bool bPropagate)
```

AST · строки 152–155

```
154 Вызывает GetDatasmithVisibilityAnimation()->SetPropagateToChildren(bPropagate)
```

<a id="sym-939940"></a>

## FDatasmithFacadeVisibilityAnimation::GetPropagateToChildren

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 157 · function

```
bool FDatasmithFacadeVisibilityAnimation::GetPropagateToChildren() const
```

AST · строки 157–160

```
159 Возвращает GetDatasmithVisibilityAnimation()->GetPropagateToChildren()
```

<a id="sym-939941"></a>

## FDatasmithFacadeSubsequenceAnimation::FDatasmithFacadeSubsequenceAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 164 · function

```
FDatasmithFacadeSubsequenceAnimation::FDatasmithFacadeSubsequenceAnimation(const TCHAR * InName)
```

AST · строки 164–167

```
165 Инициализирует — : FDatasmithFacadeSubsequenceAnimation( FDatasmithSceneFactory::CreateSubsequenceAnimation(InName) )
166 Пустое тело функции.
```

<a id="sym-939942"></a>

## FDatasmithFacadeSubsequenceAnimation::FDatasmithFacadeSubsequenceAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 169 · function

```
FDatasmithFacadeSubsequenceAnimation::FDatasmithFacadeSubsequenceAnimation(const TSharedRef<IDatasmithSubsequenceAnimationElement> & InInternalAnimation)
```

AST · строки 169–173

```
171 Инициализирует — : FDatasmithFacadeBaseAnimation( InInternalAnimation )
172 Пустое тело функции.
```

<a id="sym-939943"></a>

## FDatasmithFacadeSubsequenceAnimation::GetDatasmithSubsequenceAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 175 · function

```
TSharedRef<IDatasmithSubsequenceAnimationElement> FDatasmithFacadeSubsequenceAnimation::GetDatasmithSubsequenceAnimation() const
```

AST · строки 175–178

```
177 Возвращает StaticCastSharedRef<IDatasmithSubsequenceAnimationElement>(InternalDatasmithElement)
```

<a id="sym-939944"></a>

## FDatasmithFacadeSubsequenceAnimation::GetStartTime

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 180 · function

```
int32 FDatasmithFacadeSubsequenceAnimation::GetStartTime() const
```

AST · строки 180–184

```
182 Объявляет — const FFrameNumber FrameNum = GetDatasmithSubsequenceAnimation()->GetStartTime();
183 Возвращает FrameNum.Value
```

<a id="sym-939945"></a>

## FDatasmithFacadeSubsequenceAnimation::SetStartTime

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 186 · function

```
void FDatasmithFacadeSubsequenceAnimation::SetStartTime(int32 InFrameNumber)
```

AST · строки 186–189

```
188 Вызывает GetDatasmithSubsequenceAnimation()->SetStartTime(FFrameNumber(InFrameNumber))
```

<a id="sym-939946"></a>

## FDatasmithFacadeSubsequenceAnimation::GetDuration

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 191 · function

```
int32 FDatasmithFacadeSubsequenceAnimation::GetDuration() const
```

AST · строки 191–194

```
193 Возвращает GetDatasmithSubsequenceAnimation()->GetDuration()
```

<a id="sym-939947"></a>

## FDatasmithFacadeSubsequenceAnimation::SetDuration

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 196 · function

```
void FDatasmithFacadeSubsequenceAnimation::SetDuration(int32 InDuration)
```

AST · строки 196–199

```
198 Вызывает GetDatasmithSubsequenceAnimation()->SetDuration(InDuration)
```

<a id="sym-939948"></a>

## FDatasmithFacadeSubsequenceAnimation::GetTimeScale

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 201 · function

```
float FDatasmithFacadeSubsequenceAnimation::GetTimeScale() const
```

AST · строки 201–204

```
203 Возвращает GetDatasmithSubsequenceAnimation()->GetTimeScale()
```

<a id="sym-939949"></a>

## FDatasmithFacadeSubsequenceAnimation::SetTimeScale

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 206 · function

```
void FDatasmithFacadeSubsequenceAnimation::SetTimeScale(float InTimeScale)
```

AST · строки 206–209

```
208 Вызывает GetDatasmithSubsequenceAnimation()->SetTimeScale(InTimeScale)
```

<a id="sym-939950"></a>

## FDatasmithFacadeSubsequenceAnimation::GetNewSubsequence

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 211 · function

```
FDatasmithFacadeLevelSequence * FDatasmithFacadeSubsequenceAnimation::GetNewSubsequence() const
```

AST · строки 211–220

```
213 Объявляет — TWeakPtr<IDatasmithLevelSequenceElement> LevelSeq = GetDatasmithSubsequenceAnimation()->GetSubsequence();
215 Если (LevelSeq.IsValid())
217   Возвращает new FDatasmithFacadeLevelSequence(LevelSeq.Pin().ToSharedRef())
219 Возвращает nullptr
```

<a id="sym-939951"></a>

## FDatasmithFacadeSubsequenceAnimation::SetSubsequence

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 222 · function

```
void FDatasmithFacadeSubsequenceAnimation::SetSubsequence(FDatasmithFacadeLevelSequence * InSubsequence)
```

AST · строки 222–225

```
224 Вызывает GetDatasmithSubsequenceAnimation()->SetSubsequence(InSubsequence->GetDatasmithLevelSequence())
```

<a id="sym-939952"></a>

## FDatasmithFacadeLevelSequence::FDatasmithFacadeLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 229 · function

```
FDatasmithFacadeLevelSequence::FDatasmithFacadeLevelSequence(const TCHAR * InName)
```

AST · строки 229–232

```
230 Инициализирует — : FDatasmithFacadeElement(FDatasmithSceneFactory::CreateLevelSequence(InName))
231 Пустое тело функции.
```

<a id="sym-939953"></a>

## FDatasmithFacadeLevelSequence::FDatasmithFacadeLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 234 · function

```
FDatasmithFacadeLevelSequence::FDatasmithFacadeLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> & InInternalLevelSequence)
```

AST · строки 234–238

```
236 Инициализирует — : FDatasmithFacadeElement( InInternalLevelSequence )
237 Пустое тело функции.
```

<a id="sym-939954"></a>

## FDatasmithFacadeLevelSequence::GetDatasmithLevelSequence

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 240 · function

```
TSharedRef<IDatasmithLevelSequenceElement> FDatasmithFacadeLevelSequence::GetDatasmithLevelSequence() const
```

AST · строки 240–243

```
242 Возвращает StaticCastSharedRef<IDatasmithLevelSequenceElement>( InternalDatasmithElement )
```

<a id="sym-939955"></a>

## FDatasmithFacadeLevelSequence::GetFile

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 245 · function

```
const TCHAR * FDatasmithFacadeLevelSequence::GetFile() const
```

AST · строки 245–248

```
247 Возвращает GetDatasmithLevelSequence()->GetFile()
```

<a id="sym-939956"></a>

## FDatasmithFacadeLevelSequence::SetFile

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 250 · function

```
void FDatasmithFacadeLevelSequence::SetFile(const TCHAR * InFile)
```

AST · строки 250–253

```
252 Вызывает GetDatasmithLevelSequence()->SetFile(InFile)
```

<a id="sym-939957"></a>

## FDatasmithFacadeLevelSequence::GetFileHash

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 255 · function

```
void FDatasmithFacadeLevelSequence::GetFileHash(TCHAR OutBuffer[33],size_t BufferSize) const
```

AST · строки 255–259

```
257 Объявляет — FString HashString = LexToString(GetDatasmithLevelSequence()->GetFileHash());
258 Вызывает FCString::Strncpy(OutBuffer, *HashString, BufferSize)
```

<a id="sym-939958"></a>

## FDatasmithFacadeLevelSequence::SetFileHash

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 261 · function

```
void FDatasmithFacadeLevelSequence::SetFileHash(const TCHAR * Hash)
```

AST · строки 261–267

```
263 Объявляет — FMD5Hash Md5Hash;
264 Вызывает LexFromString(Md5Hash, Hash)
266 Вызывает GetDatasmithLevelSequence()->SetFileHash(Md5Hash)
```

<a id="sym-939959"></a>

## FDatasmithFacadeLevelSequence::GetFrameRate

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 269 · function

```
float FDatasmithFacadeLevelSequence::GetFrameRate() const
```

AST · строки 269–272

```
271 Возвращает GetDatasmithLevelSequence()->GetFrameRate()
```

<a id="sym-939960"></a>

## FDatasmithFacadeLevelSequence::SetFrameRate

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 274 · function

```
void FDatasmithFacadeLevelSequence::SetFrameRate(float FramePerSecs)
```

AST · строки 274–277

```
276 Вызывает GetDatasmithLevelSequence()->SetFrameRate(FramePerSecs)
```

<a id="sym-939961"></a>

## FDatasmithFacadeLevelSequence::AddAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 279 · function

```
void FDatasmithFacadeLevelSequence::AddAnimation(FDatasmithFacadeTransformAnimation * InAnimation)
```

AST · строки 279–285

```
281 Если (InAnimation)
283   Вызывает GetDatasmithLevelSequence()->AddAnimation(InAnimation->GetDatasmithTransformAnimation())
```

<a id="sym-939962"></a>

## FDatasmithFacadeLevelSequence::GetAnimationsCount

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 287 · function

```
int32 FDatasmithFacadeLevelSequence::GetAnimationsCount() const
```

AST · строки 287–290

```
289 Возвращает GetDatasmithLevelSequence()->GetAnimationsCount()
```

<a id="sym-939963"></a>

## FDatasmithFacadeLevelSequence::GetNewTransformAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 292 · function

```
FDatasmithFacadeTransformAnimation * FDatasmithFacadeLevelSequence::GetNewTransformAnimation(int32 InIndex)
```

AST · строки 292–300

```
294 Если (TSharedPtr<IDatasmithTransformAnimationElement> AnimElement = StaticCastSharedPtr<IDatasmithTransformAnimationElement>( GetDatasmithLevelSequence()->GetAnimation(InIndex) ))
296   Возвращает new FDatasmithFacadeTransformAnimation(AnimElement.ToSharedRef())
299 Возвращает nullptr
```

<a id="sym-939964"></a>

## FDatasmithFacadeLevelSequence::GetNewVisibilityAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 302 · function

```
FDatasmithFacadeVisibilityAnimation * FDatasmithFacadeLevelSequence::GetNewVisibilityAnimation(int32 InIndex)
```

AST · строки 302–310

```
304 Если (TSharedPtr<IDatasmithVisibilityAnimationElement> AnimElement = StaticCastSharedPtr<IDatasmithVisibilityAnimationElement>(GetDatasmithLevelSequence()->GetAnimation(InIndex)))
306   Возвращает new FDatasmithFacadeVisibilityAnimation(AnimElement.ToSharedRef())
309 Возвращает nullptr
```

<a id="sym-939965"></a>

## FDatasmithFacadeLevelSequence::GetNewSubsequenceAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 312 · function

```
FDatasmithFacadeSubsequenceAnimation * FDatasmithFacadeLevelSequence::GetNewSubsequenceAnimation(int32 InIndex)
```

AST · строки 312–320

```
314 Если (TSharedPtr<IDatasmithSubsequenceAnimationElement> AnimElement = StaticCastSharedPtr<IDatasmithSubsequenceAnimationElement>(GetDatasmithLevelSequence()->GetAnimation(InIndex)))
316   Возвращает new FDatasmithFacadeSubsequenceAnimation(AnimElement.ToSharedRef())
319 Возвращает nullptr
```

<a id="sym-939966"></a>

## FDatasmithFacadeLevelSequence::RemoveAnimation

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeAnimation.cpp, строка 322 · function

```
void FDatasmithFacadeLevelSequence::RemoveAnimation(FDatasmithFacadeBaseAnimation * InAnimation)
```

AST · строки 322–328

```
324 Если (InAnimation)
326   Вызывает GetDatasmithLevelSequence()->RemoveAnimation(InAnimation->GetDatasmithBaseAnimation())
```

<a id="sym-939967"></a>

## FDatasmithFacadeActorDecal::FDatasmithFacadeActorDecal

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 5 · function

```
FDatasmithFacadeActorDecal::FDatasmithFacadeActorDecal(const TCHAR * InElementName)
```

AST · строки 5–9

```
8 Инициализирует — : FDatasmithFacadeActor(FDatasmithSceneFactory::CreateDecalActor(InElementName))
9 Пустое тело функции.
```

<a id="sym-939968"></a>

## FDatasmithFacadeActorDecal::FDatasmithFacadeActorDecal

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 11 · function

```
FDatasmithFacadeActorDecal::FDatasmithFacadeActorDecal(const TSharedRef<IDatasmithDecalActorElement> & InInternalActor)
```

AST · строки 11–15

```
14 Инициализирует — : FDatasmithFacadeActor(InInternalActor)
15 Пустое тело функции.
```

<a id="sym-939969"></a>

## FDatasmithFacadeActorDecal::GetDatasmithDecalActorElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 17 · function

```
TSharedRef<IDatasmithDecalActorElement> FDatasmithFacadeActorDecal::GetDatasmithDecalActorElement() const
```

AST · строки 17–20

```
19 Возвращает StaticCastSharedRef<IDatasmithDecalActorElement>(InternalDatasmithElement)
```

<a id="sym-939970"></a>

## FDatasmithFacadeActorDecal::GetDimensions

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 22 · function

```
void FDatasmithFacadeActorDecal::GetDimensions(double & OutX,double & OutY,double & OutZ) const
```

AST · строки 22–28

```
24 Объявляет — FVector DecalDim = GetDatasmithDecalActorElement()->GetDimensions();
25 Записывает в OutX значение DecalDim.X
26 Записывает в OutY значение DecalDim.Y
27 Записывает в OutZ значение DecalDim.Z
```

<a id="sym-939971"></a>

## FDatasmithFacadeActorDecal::SetDimensions

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 30 · function

```
void FDatasmithFacadeActorDecal::SetDimensions(double InX,double InY,double InZ)
```

AST · строки 30–33

```
32 Вызывает GetDatasmithDecalActorElement()->SetDimensions(FVector(InX, InY, InZ))
```

<a id="sym-939972"></a>

## FDatasmithFacadeActorDecal::GetDecalMaterialPathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 35 · function

```
const TCHAR * FDatasmithFacadeActorDecal::GetDecalMaterialPathName() const
```

AST · строки 35–38

```
37 Возвращает GetDatasmithDecalActorElement()->GetDecalMaterialPathName()
```

<a id="sym-939973"></a>

## FDatasmithFacadeActorDecal::SetDecalMaterialPathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 40 · function

```
void FDatasmithFacadeActorDecal::SetDecalMaterialPathName(const TCHAR * InName)
```

AST · строки 40–43

```
42 Вызывает GetDatasmithDecalActorElement()->SetDecalMaterialPathName(InName)
```

<a id="sym-939974"></a>

## FDatasmithFacadeActorDecal::GetSortOrder

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 45 · function

```
int32 FDatasmithFacadeActorDecal::GetSortOrder() const
```

AST · строки 45–48

```
47 Возвращает GetDatasmithDecalActorElement()->GetSortOrder()
```

<a id="sym-939975"></a>

## FDatasmithFacadeActorDecal::SetSortOrder

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 50 · function

```
void FDatasmithFacadeActorDecal::SetSortOrder(int32 InSortOrder)
```

AST · строки 50–53

```
52 Вызывает GetDatasmithDecalActorElement()->SetSortOrder(InSortOrder)
```

<a id="sym-939976"></a>

## FDatasmithFacadeDecalMaterial::FDatasmithFacadeDecalMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 57 · function

```
FDatasmithFacadeDecalMaterial::FDatasmithFacadeDecalMaterial(const TSharedRef<IDatasmithDecalMaterialElement> & InMaterialRef)
```

AST · строки 57–61

```
60 Инициализирует — : FDatasmithFacadeBaseMaterial(InMaterialRef)
61 Пустое тело функции.
```

<a id="sym-939977"></a>

## FDatasmithFacadeDecalMaterial::FDatasmithFacadeDecalMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 63 · function

```
FDatasmithFacadeDecalMaterial::FDatasmithFacadeDecalMaterial(const TCHAR * InElementName)
```

AST · строки 63–67

```
66 Инициализирует — : FDatasmithFacadeBaseMaterial(FDatasmithSceneFactory::CreateDecalMaterial(InElementName))
67 Пустое тело функции.
```

<a id="sym-939978"></a>

## FDatasmithFacadeDecalMaterial::GetDatasmithDecalMaterial

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 69 · function

```
TSharedRef<IDatasmithDecalMaterialElement> FDatasmithFacadeDecalMaterial::GetDatasmithDecalMaterial() const
```

AST · строки 69–72

```
71 Возвращает StaticCastSharedRef<IDatasmithDecalMaterialElement>(InternalDatasmithElement)
```

<a id="sym-939979"></a>

## FDatasmithFacadeDecalMaterial::GetDiffuseTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 74 · function

```
const TCHAR * FDatasmithFacadeDecalMaterial::GetDiffuseTexturePathName() const
```

AST · строки 74–77

```
76 Возвращает GetDatasmithDecalMaterial()->GetDiffuseTexturePathName()
```

<a id="sym-939980"></a>

## FDatasmithFacadeDecalMaterial::SetDiffuseTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 79 · function

```
void FDatasmithFacadeDecalMaterial::SetDiffuseTexturePathName(const TCHAR * DiffuseTexturePathName)
```

AST · строки 79–82

```
81 Вызывает GetDatasmithDecalMaterial()->SetDiffuseTexturePathName(DiffuseTexturePathName)
```

<a id="sym-939981"></a>

## FDatasmithFacadeDecalMaterial::GetNormalTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 84 · function

```
const TCHAR * FDatasmithFacadeDecalMaterial::GetNormalTexturePathName() const
```

AST · строки 84–87

```
86 Возвращает GetDatasmithDecalMaterial()->GetNormalTexturePathName()
```

<a id="sym-939982"></a>

## FDatasmithFacadeDecalMaterial::SetNormalTexturePathName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeDecal.cpp, строка 89 · function

```
void FDatasmithFacadeDecalMaterial::SetNormalTexturePathName(const TCHAR * NormalTexturePathName)
```

AST · строки 89–92

```
91 Вызывает GetDatasmithDecalMaterial()->SetNormalTexturePathName(NormalTexturePathName)
```

<a id="sym-939983"></a>

## FDatasmithFacadeElement::SetCoordinateSystemType

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 10 · function

```
void FDatasmithFacadeElement::SetCoordinateSystemType(ECoordinateSystemType InWorldCoordinateSystemType)
```

Выполняет присваивание WorldCoordinateSystemType из InWorldCoordinateSystemType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–15

```
14 Записывает в WorldCoordinateSystemType значение InWorldCoordinateSystemType
```

<a id="sym-939984"></a>

## FDatasmithFacadeElement::SetWorldUnitScale

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 17 · function

```
void FDatasmithFacadeElement::SetWorldUnitScale(float InWorldUnitScale)
```

AST · строки 17–22

```
21 Записывает в WorldUnitScale значение FMath::IsNearlyZero(InWorldUnitScale) ? SMALL_NUMBER : InWorldUnitScale
```

<a id="sym-939985"></a>

## FDatasmithFacadeElement::FDatasmithFacadeElement

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 24 · function

```
FDatasmithFacadeElement::FDatasmithFacadeElement(const TSharedRef<IDatasmithElement> & InElement)
```

AST · строки 24–28

```
27 Инициализирует — : InternalDatasmithElement(InElement)
28 Пустое тело функции.
```

<a id="sym-939986"></a>

## FDatasmithFacadeElement::GetStringHash

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 30 · function

```
void FDatasmithFacadeElement::GetStringHash(const TCHAR * InString,TCHAR OutBuffer[33],size_t BufferSize)
```

AST · строки 30–34

```
32 Объявляет — FString HashedName = FMD5::HashAnsiString(InString);
33 Вызывает FCString::Strncpy(OutBuffer, *HashedName, BufferSize)
```

<a id="sym-939987"></a>

## FDatasmithFacadeElement::SetName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 36 · function

```
void FDatasmithFacadeElement::SetName(const TCHAR * InElementName)
```

Передаёт управление InternalDatasmithElement->SetName с аргументами InElementName. Сам вызов записан как отдельная инструкция.

AST · строки 36–41

```
40 Вызывает InternalDatasmithElement->SetName(InElementName)
```

<a id="sym-939988"></a>

## FDatasmithFacadeElement::GetName

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 43 · function

```
const TCHAR * FDatasmithFacadeElement::GetName() const
```

Возвращает результат InternalDatasmithElement->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает InternalDatasmithElement->GetName()
```

<a id="sym-939989"></a>

## FDatasmithFacadeElement::SetLabel

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 48 · function

```
void FDatasmithFacadeElement::SetLabel(const TCHAR * InElementLabel)
```

Передаёт управление InternalDatasmithElement->SetLabel с аргументами InElementLabel. Сам вызов записан как отдельная инструкция.

AST · строки 48–53

```
52 Вызывает InternalDatasmithElement->SetLabel(InElementLabel)
```

<a id="sym-939990"></a>

## FDatasmithFacadeElement::GetLabel

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 55 · function

```
const TCHAR * FDatasmithFacadeElement::GetLabel() const
```

Возвращает результат InternalDatasmithElement->GetLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает InternalDatasmithElement->GetLabel()
```

<a id="sym-939991"></a>

## FDatasmithFacadeElement::Convert

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 61 · function

```
Vec_t FDatasmithFacadeElement::Convert(const Vec_t & V)
```

AST · строки 61–88

```
63 Объявляет — Vec_t Tmp;
64 Выбор ветви — switch (WorldCoordinateSystemType)
66   Ветка ECoordinateSystemType::LeftHandedYup
67     Записывает в Tmp значение kIsForward ? Vec_t{V.X, -V.Z, V.Y} : Vec_t{V.X, V.Z, -V.Y}
68     Выходит из ближайшего цикла или switch — break;
70   Ветка ECoordinateSystemType::RightHandedZup
72     Записывает в Tmp значение Vec_t{V.X, -V.Y, V.Z}
73     Выходит из ближайшего цикла или switch — break;
75   Ветка ECoordinateSystemType::LeftHandedZup
76   Ветка default
77     Записывает в Tmp значение V
78     Выходит из ближайшего цикла или switch — break;
82 Если (!kIsDirection)
84   Обновляет Tmp операцией *= с kIsForward ? WorldUnitScale : 1 / WorldUnitScale
87 Возвращает Tmp
```

<a id="sym-939992"></a>

## FDatasmithFacadeElement::ConvertDirection

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 95 · function

```
FVector FDatasmithFacadeElement::ConvertDirection(const FVector & In)
```

AST · строки 95–95

```
95 Возвращает Convert<kForward, kDir>(In)
```

<a id="sym-939993"></a>

## FDatasmithFacadeElement::ConvertBackDirection

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 96 · function

```
FVector FDatasmithFacadeElement::ConvertBackDirection(const FVector & In)
```

AST · строки 96–96

```
96 Возвращает Convert<kBackward, kDir>(In)
```

<a id="sym-939994"></a>

## FDatasmithFacadeElement::ConvertPosition

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 97 · function

```
FVector FDatasmithFacadeElement::ConvertPosition(const FVector & In)
```

AST · строки 97–97

```
97 Возвращает Convert<kForward, kPos>(In)
```

<a id="sym-939995"></a>

## FDatasmithFacadeElement::ConvertBackPosition

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 98 · function

```
FVector FDatasmithFacadeElement::ConvertBackPosition(const FVector & In)
```

AST · строки 98–98

```
98 Возвращает Convert<kBackward, kPos>(In)
```

<a id="sym-939996"></a>

## FDatasmithFacadeElement::ConvertDirection

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 100 · function

```
FVector FDatasmithFacadeElement::ConvertDirection(double InX,double InY,double InZ)
```

AST · строки 100–100

```
100 Возвращает Convert<kForward, kDir>(FVector{InX, InY, InZ})
```

<a id="sym-939997"></a>

## FDatasmithFacadeElement::ConvertBackDirection

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 101 · function

```
FVector FDatasmithFacadeElement::ConvertBackDirection(double InX,double InY,double InZ)
```

AST · строки 101–101

```
101 Возвращает Convert<kBackward, kDir>(FVector{InX, InY, InZ})
```

<a id="sym-939998"></a>

## FDatasmithFacadeElement::ConvertPosition

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 102 · function

```
FVector FDatasmithFacadeElement::ConvertPosition(double InX,double InY,double InZ)
```

AST · строки 102–102

```
102 Возвращает Convert<kForward, kPos>(FVector{InX, InY, InZ})
```

<a id="sym-939999"></a>

## FDatasmithFacadeElement::ConvertBackPosition

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 103 · function

```
FVector FDatasmithFacadeElement::ConvertBackPosition(double InX,double InY,double InZ)
```

AST · строки 103–103

```
103 Возвращает Convert<kBackward, kPos>(FVector{InX, InY, InZ})
```

<a id="sym-940000"></a>

## FDatasmithFacadeElement::ConvertDirection

Source/Developer/Datasmith/DatasmithFacade/Private/DatasmithFacadeElement.cpp, строка 105 · function

```
FVector3f FDatasmithFacadeElement::ConvertDirection(const FVector3f & In)
```

AST · строки 105–105

```
105 Возвращает Convert<kForward, kDir>(In)
```

