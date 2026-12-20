# Записи 1157001–1158000

[По модулям](README.md) · [Предыдущий том](symbols-1157.md) · [Следующий том](symbols-1159.md)

<a id="sym-1157001"></a>

## AEQSTestingPawn::TickActor

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 88 · prototype

```
void AEQSTestingPawn::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159675)

Комментарий исходника

```
This pawn class spawns its controller in PostInitProperties to have it available in editor mode
```

<a id="sym-1157002"></a>

## AEQSTestingPawn::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 89 · prototype

```
void AEQSTestingPawn::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159676)

<a id="sym-1157003"></a>

## AEQSTestingPawn::PostEditChangeProperty

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 92 · prototype

```
void AEQSTestingPawn::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159685)

<a id="sym-1157004"></a>

## AEQSTestingPawn::PostEditMove

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 93 · prototype

```
void AEQSTestingPawn::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159686)

<a id="sym-1157005"></a>

## AEQSTestingPawn::PostTransacted

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 94 · prototype

```
void AEQSTestingPawn::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159687)

<a id="sym-1157006"></a>

## AEQSTestingPawn::OnPropertyChanged

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 95 · prototype

```
void AEQSTestingPawn::OnPropertyChanged(const FName PropName)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159684)

<a id="sym-1157007"></a>

## AEQSTestingPawn::AddReferencedObjects

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 99 · prototype

```
void AEQSTestingPawn::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159677)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1157008"></a>

## AEQSTestingPawn::GetQueryResult

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 103 · prototype

```
const FEnvQueryResult * AEQSTestingPawn::GetQueryResult() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159682)

Комментарий исходника

```
IEQSQueryResultSourceInterface start
```

<a id="sym-1157009"></a>

## AEQSTestingPawn::GetQueryInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 104 · prototype

```
const FEnvQueryInstance * AEQSTestingPawn::GetQueryInstance() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159683)

<a id="sym-1157010"></a>

## AEQSTestingPawn::GetShouldDebugDrawLabels

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 106 · function

```
bool AEQSTestingPawn::GetShouldDebugDrawLabels() const
```

AST · строки 106–106

```
106 Возвращает bDrawLabels
```

<a id="sym-1157011"></a>

## AEQSTestingPawn::GetShouldDrawFailedItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 107 · function

```
bool AEQSTestingPawn::GetShouldDrawFailedItems() const
```

AST · строки 107–107

```
107 Возвращает bDrawFailedItems
```

<a id="sym-1157012"></a>

## AEQSTestingPawn::GetHighlightRangePct

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 108 · prototype

```
float AEQSTestingPawn::GetHighlightRangePct() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159672)

<a id="sym-1157013"></a>

## AEQSTestingPawn::GetNavAgentPropertiesRef

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 112 · prototype

```
const FNavAgentProperties & AEQSTestingPawn::GetNavAgentPropertiesRef() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159673)

Комментарий исходника

```
INavAgentInterface begin
```

<a id="sym-1157014"></a>

## AEQSTestingPawn::RunEQSQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 115 · prototype

```
void AEQSTestingPawn::RunEQSQuery()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159678)

<a id="sym-1157015"></a>

## AEQSTestingPawn::Reset

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 118 · prototype

```
void AEQSTestingPawn::Reset()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159679)

<a id="sym-1157016"></a>

## AEQSTestingPawn::MakeOneStep

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 119 · prototype

```
void AEQSTestingPawn::MakeOneStep()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159680)

<a id="sym-1157017"></a>

## AEQSTestingPawn::UpdateDrawing

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 121 · prototype

```
void AEQSTestingPawn::UpdateDrawing()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159681)

<a id="sym-1157018"></a>

## AEQSTestingPawn::OnEditorSelectionChanged

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 124 · prototype

```
void AEQSTestingPawn::OnEditorSelectionChanged(UObject * NewSelection)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159674)

<a id="sym-1157019"></a>

## AEQSTestingPawn::GetEdRenderComp

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSTestingPawn.h, строка 130 · function

```
UEQSRenderingComponent * AEQSTestingPawn::GetEdRenderComp()
```

AST · строки 130–130

```
130 Возвращает EdRenderComp
```

<a id="sym-1157020"></a>

## UEnvQuery::CollectQueryParams

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 44 · prototype

```
void UEnvQuery::CollectQueryParams(UObject & QueryOwner,TArray<FAIDynamicParam> & NamedValues) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159692)

Комментарий исходника

```
Gather all required named params
```

<a id="sym-1157021"></a>

## UEnvQuery::PostInitProperties

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 46 · prototype

```
void UEnvQuery::PostInitProperties()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159693)

<a id="sym-1157022"></a>

## UEnvQuery::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 49 · prototype

```
void UEnvQuery::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159694)

Комментарий исходника

```
QueryName patching up
```

<a id="sym-1157023"></a>

## UEnvQuery::PostRename

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 51 · prototype

```
void UEnvQuery::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159695)

<a id="sym-1157024"></a>

## UEnvQuery::PostDuplicate

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 52 · prototype

```
void UEnvQuery::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159696)

<a id="sym-1157025"></a>

## UEnvQuery::NeedsLoadForClient

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 55 · function

```
bool UEnvQuery::NeedsLoadForClient() const
```

AST · строки 55–58

```
57 Возвращает !bStripFromClientBuilds && Super::NeedsLoadForClient()
```

<a id="sym-1157026"></a>

## UEnvQuery::NeedsLoadForEditorGame

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 59 · function

```
bool UEnvQuery::NeedsLoadForEditorGame() const
```

AST · строки 59–62

```
61 Возвращает !bStripFromClientBuilds && Super::NeedsLoadForEditorGame()
```

<a id="sym-1157027"></a>

## UEnvQuery::GetQueryName

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 64 · function

```
FName UEnvQuery::GetQueryName() const
```

AST · строки 64–64

```
64 Возвращает QueryName
```

<a id="sym-1157028"></a>

## UEnvQuery::GetOptionsMutable

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 66 · function

```
TArray<TObjectPtr<UEnvQueryOption>> & UEnvQuery::GetOptionsMutable()
```

Границы Ctags · строки 66–66

```
66 Возвращает Options
```

<a id="sym-1157029"></a>

## UEnvQuery::GetOptions

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQuery.h, строка 67 · function

```
const TArray<UEnvQueryOption * > & UEnvQuery::GetOptions() const
```

Границы Ctags · строки 67–67

```
67 Возвращает Options
```

<a id="sym-1157030"></a>

## UEnvQueryContext::ProvideContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryContext.h, строка 18 · prototype

```
void UEnvQueryContext::ProvideContext(FEnvQueryInstance & QueryInstance,FEnvQueryContextData & ContextData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159698)

<a id="sym-1157031"></a>

## EQSDebug::FDebugHelper::FDebugHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 43 · function

```
EQSDebug::FDebugHelper::FDebugHelper()
```

AST · строки 43–43

```
43 Инициализирует — : Location(FVector::ZeroVector), Radius(0), FailedTestIndex(INDEX_NONE)
43 Пустое тело функции.
```

<a id="sym-1157032"></a>

## EQSDebug::FDebugHelper::FDebugHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 44 · function

```
EQSDebug::FDebugHelper::FDebugHelper(FVector Loc,float R)
```

AST · строки 44–44

```
44 Инициализирует — : Location(Loc), Radius(R), FailedTestIndex(INDEX_NONE)
44 Пустое тело функции.
```

<a id="sym-1157033"></a>

## EQSDebug::FDebugHelper::FDebugHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 45 · function

```
EQSDebug::FDebugHelper::FDebugHelper(FVector Loc,float R,const FString & Desc)
```

AST · строки 45–45

```
45 Инициализирует — : Location(Loc), Radius(R), FailedTestIndex(INDEX_NONE), AdditionalInformation(Desc)
45 Пустое тело функции.
```

<a id="sym-1157034"></a>

## EQSDebug::FQueryData::Reset

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 68 · function

```
void EQSDebug::FQueryData::Reset()
```

AST · строки 68–81

```
70 Записывает в UsedOption значение 0
71 Вызывает Options.Reset()
72 Записывает в NumValidItems значение 0
73 Записывает в Id значение INDEX_NONE
74 Вызывает Name.Empty()
75 Вызывает Items.Reset()
76 Вызывает Tests.Reset()
77 Вызывает SolidSpheres.Reset()
78 Вызывает Texts.Reset()
79 Записывает в Timestamp значение 0
80 Вызывает RenderDebugHelpers.Reset()
```

<a id="sym-1157035"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 86 · function

```
FArchive & operator <<(FArchive & Ar,FDebugRenderSceneProxy::FSphere & Data)
```

Границы Ctags · строки 86–92

```
88 Операция — Ar << Data.Radius
89 Операция — Ar << Data.Location
90 Операция — Ar << Data.Color
91 Возвращает Ar
```

<a id="sym-1157036"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 95 · function

```
FArchive & operator <<(FArchive & Ar,FDebugRenderSceneProxy::FText3d & Data)
```

Границы Ctags · строки 95–101

```
97 Операция — Ar << Data.Text
98 Операция — Ar << Data.Location
99 Операция — Ar << Data.Color
100 Возвращает Ar
```

<a id="sym-1157037"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 104 · function

```
FArchive & operator <<(FArchive & Ar,EQSDebug::FItemData & Data)
```

Границы Ctags · строки 104–112

```
106 Операция — Ar << Data.Desc
107 Операция — Ar << Data.ItemIdx
108 Операция — Ar << Data.TotalScore
109 Операция — Ar << Data.TestValues
110 Операция — Ar << Data.TestScores
111 Возвращает Ar
```

<a id="sym-1157038"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 115 · function

```
FArchive & operator <<(FArchive & Ar,EQSDebug::FTestData & Data)
```

Границы Ctags · строки 115–120

```
117 Операция — Ar << Data.ShortName
118 Операция — Ar << Data.Detailed
119 Возвращает Ar
```

<a id="sym-1157039"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 123 · function

```
FArchive & operator <<(FArchive & Ar,EQSDebug::FDebugHelper & Data)
```

Границы Ctags · строки 123–130

```
125 Операция — Ar << Data.Location
126 Операция — Ar << Data.Radius
127 Операция — Ar << Data.AdditionalInformation
128 Операция — Ar << Data.FailedTestIndex
129 Возвращает Ar
```

<a id="sym-1157040"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 133 · function

```
FArchive & operator <<(FArchive & Ar,EQSDebug::FQueryData & Data)
```

Границы Ctags · строки 133–147

```
135 Операция — Ar << Data.Items
136 Операция — Ar << Data.Tests
137 Операция — Ar << Data.SolidSpheres
138 Операция — Ar << Data.Texts
139 Операция — Ar << Data.NumValidItems
140 Операция — Ar << Data.Id
141 Операция — Ar << Data.Name
142 Операция — Ar << Data.Timestamp
143 Операция — Ar << Data.RenderDebugHelpers
144 Операция — Ar << Data.Options
145 Операция — Ar << Data.UsedOption
146 Возвращает Ar
```

<a id="sym-1157041"></a>

## UEnvQueryDebugHelpers::QueryToDebugData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 163 · prototype

```
void UEnvQueryDebugHelpers::QueryToDebugData(FEnvQueryInstance & Query,EQSDebug::FQueryData & EQSLocalData,int32 MaxItemsToStore=10)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159701)

<a id="sym-1157042"></a>

## UEnvQueryDebugHelpers::QueryToBlobArray

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 164 · prototype

```
void UEnvQueryDebugHelpers::QueryToBlobArray(FEnvQueryInstance & Query,TArray<uint8> & BlobArray,bool bUseCompression=false)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159699)

<a id="sym-1157043"></a>

## UEnvQueryDebugHelpers::DebugDataToBlobArray

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 165 · prototype

```
void UEnvQueryDebugHelpers::DebugDataToBlobArray(EQSDebug::FQueryData & QueryData,TArray<uint8> & BlobArray,bool bUseCompression=false)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159700)

<a id="sym-1157044"></a>

## UEnvQueryDebugHelpers::BlobArrayToDebugData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 166 · prototype

```
void UEnvQueryDebugHelpers::BlobArrayToDebugData(const TArray<uint8> & BlobArray,EQSDebug::FQueryData & EQSLocalData,bool bUseCompression=false)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159702)

<a id="sym-1157045"></a>

## UEnvQueryDebugHelpers::LogQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 170 · prototype

```
void UEnvQueryDebugHelpers::LogQuery(FEnvQueryInstance & Query,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1158.md#sym-1157048)

<a id="sym-1157046"></a>

## UEnvQueryDebugHelpers::LogQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 171 · prototype

```
void UEnvQueryDebugHelpers::LogQuery(FEnvQueryInstance & Query,const FName & CategoryName,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1158.md#sym-1157049)

<a id="sym-1157047"></a>

## UEnvQueryDebugHelpers::LogQueryInternal

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 174 · prototype

```
void UEnvQueryDebugHelpers::LogQueryInternal(FEnvQueryInstance & Query,const FName & CategoryName,ELogVerbosity::Type Verbosity,double TimeSeconds,FVisualLogEntry * CurrentEntry)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159704)

<a id="sym-1157048"></a>

## UEnvQueryDebugHelpers::LogQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 179 · function

```
void UEnvQueryDebugHelpers::LogQuery(FEnvQueryInstance & Query,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity)
```

AST · строки 179–183

```
181 Объявляет — const FName CategoryName = Category.GetCategoryName();
182 Вызывает LogQuery(Query, CategoryName, Verbosity)
```

<a id="sym-1157049"></a>

## UEnvQueryDebugHelpers::LogQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryDebugHelpers.h, строка 185 · function

```
void UEnvQueryDebugHelpers::LogQuery(FEnvQueryInstance & Query,const FName & CategoryName,ELogVerbosity::Type Verbosity)
```

AST · строки 185–195

```
187 Объявляет — UWorld *World = nullptr;
188 Объявляет — FVisualLogEntry *CurrentEntry = nullptr;
189 Если (FVisualLogger::CheckVisualLogInputInternal(Query.Owner.Get(), CategoryName, Verbosity, &World, &CurrentEntry) == false)
191   Завершает вызов без значения
194 Вызывает LogQueryInternal(Query, CategoryName, Verbosity, World->TimeSeconds, CurrentEntry)
```

<a id="sym-1157050"></a>

## UEnvQueryGenerator::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryGenerator.h, строка 37 · function

```
void UEnvQueryGenerator::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает checkNoEntry()
```

<a id="sym-1157051"></a>

## UEnvQueryGenerator::IsValidGenerator

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryGenerator.h, строка 38 · function

```
bool UEnvQueryGenerator::IsValidGenerator() const
```

Результат определяет оператор != для левого операнда ItemType и правого операнда nullptr.

AST · строки 38–38

```
38 Возвращает ItemType != nullptr
```

<a id="sym-1157052"></a>

## UEnvQueryGenerator::CanRunAsync

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryGenerator.h, строка 39 · function

```
bool UEnvQueryGenerator::CanRunAsync() const
```

AST · строки 39–39

```
39 Возвращает bCanRunAsync
```

<a id="sym-1157053"></a>

## UEnvQueryGenerator::GetNormalizationOption

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryGenerator.h, строка 40 · prototype

```
EEnvQueryResultNormalizationOption UEnvQueryGenerator::GetNormalizationOption() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159707)

<a id="sym-1157054"></a>

## UEnvQueryGenerator::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryGenerator.h, строка 42 · prototype

```
void UEnvQueryGenerator::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159708)

<a id="sym-1157055"></a>

## UEnvQueryGenerator::UpdateNodeVersion

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryGenerator.h, строка 43 · prototype

```
void UEnvQueryGenerator::UpdateNodeVersion()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159706)

<a id="sym-1157056"></a>

## UEnvQueryInstanceBlueprintWrapper::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 24 · prototype

```
UEnvQueryInstanceBlueprintWrapper::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FEQSQueryDoneSignature,UEnvQueryInstanceBlueprintWrapper *,QueryInstance,EEnvQueryStatus::Type,QueryStatus)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FEQSQueryDoneSignature,UEnvQueryInstanceBlueprintWrapper *,QueryInstance,EEnvQueryStatus::Type,QueryStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1157057"></a>

## UEnvQueryInstanceBlueprintWrapper::GetQueryResult

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 27 · function

```
const FEnvQueryResult * UEnvQueryInstanceBlueprintWrapper::GetQueryResult() const
```

Возвращает результат QueryResult.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает QueryResult.Get()
```

<a id="sym-1157058"></a>

## UEnvQueryInstanceBlueprintWrapper::GetQueryInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 30 · function

```
const FEnvQueryInstance * UEnvQueryInstanceBlueprintWrapper::GetQueryInstance() const
```

Возвращает результат QueryInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает QueryInstance.Get()
```

<a id="sym-1157059"></a>

## UEnvQueryInstanceBlueprintWrapper::UEnvQueryInstanceBlueprintWrapper

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 56 · prototype

```
UEnvQueryInstanceBlueprintWrapper::UEnvQueryInstanceBlueprintWrapper(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159738)

<a id="sym-1157060"></a>

## UEnvQueryInstanceBlueprintWrapper::RunQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 58 · prototype

```
void UEnvQueryInstanceBlueprintWrapper::RunQuery(const EEnvQueryRunMode::Type InRunMode,FEnvQueryRequest & QueryRequest)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159745)

<a id="sym-1157061"></a>

## UEnvQueryInstanceBlueprintWrapper::GetItemScore

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 61 · prototype

```
float UEnvQueryInstanceBlueprintWrapper::GetItemScore(int32 ItemIndex) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159740)

<a id="sym-1157062"></a>

## UEnvQueryInstanceBlueprintWrapper::GetQueryResultsAsActors

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 65 · prototype

```
bool UEnvQueryInstanceBlueprintWrapper::GetQueryResultsAsActors(TArray<AActor * > & ResultActors) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159741)

Комментарий исходника

```
Outputs an array filled with resulting actors.  Note that it makes sense only if ItemType is a EnvQueryItemType_ActorBase-derived type.  Returns false if there is no valid result.
```

<a id="sym-1157063"></a>

## UEnvQueryInstanceBlueprintWrapper::GetQueryResultsAsLocations

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 69 · prototype

```
bool UEnvQueryInstanceBlueprintWrapper::GetQueryResultsAsLocations(TArray<FVector> & ResultLocations) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159743)

Комментарий исходника

```
Outputs an array of locations generated by the query. If the query generated Actors the the array is filled with their locations.  Returns false if there is no valid result.
```

<a id="sym-1157064"></a>

## UEnvQueryInstanceBlueprintWrapper::GetResultsAsActors

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 74 · prototype

```
TArray<AActor * > UEnvQueryInstanceBlueprintWrapper::GetResultsAsActors() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159742)

<a id="sym-1157065"></a>

## UEnvQueryInstanceBlueprintWrapper::GetResultsAsLocations

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 79 · prototype

```
TArray<FVector> UEnvQueryInstanceBlueprintWrapper::GetResultsAsLocations() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159744)

<a id="sym-1157066"></a>

## UEnvQueryInstanceBlueprintWrapper::SetNamedParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 82 · prototype

```
void UEnvQueryInstanceBlueprintWrapper::SetNamedParam(FName ParamName,float Value)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159746)

<a id="sym-1157067"></a>

## UEnvQueryInstanceBlueprintWrapper::SetInstigator

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 84 · prototype

```
void UEnvQueryInstanceBlueprintWrapper::SetInstigator(const UObject * Object)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159747)

<a id="sym-1157068"></a>

## UEnvQueryInstanceBlueprintWrapper::GetRunMode

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 87 · function

```
EEnvQueryRunMode::Type UEnvQueryInstanceBlueprintWrapper::GetRunMode() const
```

AST · строки 87–87

```
87 Возвращает RunMode
```

<a id="sym-1157069"></a>

## UEnvQueryInstanceBlueprintWrapper::GetOnQueryFinishedEvent

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 89 · function

```
FEQSQueryDoneSignature & UEnvQueryInstanceBlueprintWrapper::GetOnQueryFinishedEvent()
```

Границы Ctags · строки 89–89

```
89 Возвращает OnQueryFinishedEvent
```

<a id="sym-1157070"></a>

## UEnvQueryInstanceBlueprintWrapper::OnQueryFinished

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 92 · prototype

```
void UEnvQueryInstanceBlueprintWrapper::OnQueryFinished(TSharedPtr<FEnvQueryResult> Result)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159739)

<a id="sym-1157071"></a>

## UEnvQueryInstanceBlueprintWrapper::IsSupportedForNetworking

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryInstanceBlueprintWrapper.h, строка 94 · prototype

```
bool UEnvQueryInstanceBlueprintWrapper::IsSupportedForNetworking() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159748)

<a id="sym-1157072"></a>

## FEnvQueryManagerConfig::ToString

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 65 · prototype

```
FString FEnvQueryManagerConfig::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159811)

<a id="sym-1157073"></a>

## FEnvQueryRequest::FEnvQueryRequest

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 74 · function

```
GENERATED_USTRUCT_BODY () FEnvQueryRequest::FEnvQueryRequest()
```

AST · строки 74–74

```
74 Инициализирует — : QueryTemplate(NULL), Owner(NULL), World(NULL)
74 Пустое тело функции.
```

<a id="sym-1157074"></a>

## FEnvQueryRequest::FEnvQueryRequest

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 77 · function

```
FEnvQueryRequest::FEnvQueryRequest(const UEnvQuery * Query)
```

AST · строки 77–77

```
77 Инициализирует — : QueryTemplate(Query), Owner(NULL), World(NULL)
77 Пустое тело функции.
```

<a id="sym-1157075"></a>

## FEnvQueryRequest::FEnvQueryRequest

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 80 · function

```
FEnvQueryRequest::FEnvQueryRequest(const UEnvQuery * Query,UObject * RequestOwner)
```

AST · строки 80–80

```
80 Инициализирует — : QueryTemplate(Query), Owner(RequestOwner), World(NULL)
80 Пустое тело функции.
```

<a id="sym-1157076"></a>

## FEnvQueryRequest::SetDynamicParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 84 · prototype

```
FEnvQueryRequest & FEnvQueryRequest::SetDynamicParam(const FAIDynamicParam & Param,const UBlackboardComponent * BlackboardComponent=nullptr)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159766)

Комментарий исходника

```
set names param indicated by Param. If Param is configured to read values from a blackboard then BlackboardComponent
is expected to be non-null (the function will fail a check otherwise).
```

<a id="sym-1157077"></a>

## FEnvQueryRequest::SetFloatParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 87 · function

```
FEnvQueryRequest & FEnvQueryRequest::SetFloatParam(FName ParamName,float Value)
```

Границы Ctags · строки 87–87

```
87 Вызывает NamedParams.Add(ParamName, Value)
87 Возвращает *this
```

<a id="sym-1157078"></a>

## FEnvQueryRequest::SetIntParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 88 · function

```
FEnvQueryRequest & FEnvQueryRequest::SetIntParam(FName ParamName,int32 Value)
```

Границы Ctags · строки 88–88

```
88 Вызывает NamedParams.Add(ParamName, *((float*)&Value))
88 Возвращает *this
```

<a id="sym-1157079"></a>

## FEnvQueryRequest::SetBoolParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 89 · function

```
FEnvQueryRequest & FEnvQueryRequest::SetBoolParam(FName ParamName,bool Value)
```

Границы Ctags · строки 89–89

```
89 Вызывает NamedParams.Add(ParamName, Value ? 1.0f : -1.0f)
89 Возвращает *this
```

<a id="sym-1157080"></a>

## FEnvQueryRequest::SetNamedParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 90 · function

```
FEnvQueryRequest & FEnvQueryRequest::SetNamedParam(const FEnvNamedValue & ParamData)
```

Границы Ctags · строки 90–90

```
90 Вызывает NamedParams.Add(ParamData.ParamName, ParamData.Value)
90 Возвращает *this
```

<a id="sym-1157081"></a>

## FEnvQueryRequest::SetNamedParams

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 91 · prototype

```
FEnvQueryRequest & FEnvQueryRequest::SetNamedParams(const TArray<FEnvNamedValue> & Params)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159765)

<a id="sym-1157082"></a>

## FEnvQueryRequest::SetWorldOverride

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 94 · function

```
FEnvQueryRequest & FEnvQueryRequest::SetWorldOverride(UWorld * InWorld)
```

Границы Ctags · строки 94–94

```
94 Записывает в World значение InWorld
94 Возвращает *this
```

<a id="sym-1157083"></a>

## FEnvQueryRequest::Execute

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 97 · function

```
int32 FEnvQueryRequest::Execute(EEnvQueryRunMode::Type Mode,UserClass * InObj,typename FQueryFinishedSignature::TMethodPtr<UserClass> InMethod)
```

AST · строки 97–100

```
99 Возвращает Execute(Mode, FQueryFinishedSignature::CreateUObject(InObj, InMethod))
```

<a id="sym-1157084"></a>

## FEnvQueryRequest::Execute

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 102 · function

```
int32 FEnvQueryRequest::Execute(EEnvQueryRunMode::Type Mode,UserClass * InObj,typename FQueryFinishedSignature::TConstMethodPtr<UserClass> InMethod)
```

AST · строки 102–105

```
104 Возвращает Execute(Mode, FQueryFinishedSignature::CreateUObject(InObj, InMethod))
```

<a id="sym-1157085"></a>

## FEnvQueryRequest::Execute

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 106 · prototype

```
int32 FEnvQueryRequest::Execute(EEnvQueryRunMode::Type RunMode,FQueryFinishedSignature const & FinishDelegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159767)

<a id="sym-1157086"></a>

## FEnvQueryInstanceCache::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 132 · prototype

```
FEnvQueryInstanceCache::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1157087"></a>

## FEQSDebugger::FStatsInfo::FStatsInfo

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 173 · function

```
FEQSDebugger::FStatsInfo::FStatsInfo()
```

AST · строки 173–178

```
173 Инициализирует — : MostExpensiveDuration(0.0f), TotalAvgDuration(0.0f), TotalAvgCount(0), LastTickTime(0.0f), LastTickFrame(0), FirstTickEntry(MAX_uint16), LastTickEntry(0)
178 Пустое тело функции.
```

<a id="sym-1157088"></a>

## FEQSDebugger::StoreStats

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 181 · prototype

```
void FEQSDebugger::StoreStats(const FEnvQueryInstance & QueryInstance)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159804)

<a id="sym-1157089"></a>

## FEQSDebugger::StoreTickTime

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 182 · prototype

```
void FEQSDebugger::StoreTickTime(const FEnvQueryInstance & QueryInstance,double TickTime,double MaxTickTime)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159806)

<a id="sym-1157090"></a>

## FEQSDebugger::StoreQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 183 · prototype

```
void FEQSDebugger::StoreQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159805)

<a id="sym-1157091"></a>

## FEQSDebugger::SaveStats

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 185 · prototype

```
void FEQSDebugger::SaveStats(const FString & FileName)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159809)

<a id="sym-1157092"></a>

## FEQSDebugger::LoadStats

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 186 · prototype

```
void FEQSDebugger::LoadStats(const FString & FileName)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159810)

<a id="sym-1157093"></a>

## FEQSDebugger::GetAllQueriesForOwner

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 188 · prototype

```
const TArray<FEnvQueryInfo> & FEQSDebugger::GetAllQueriesForOwner(const UObject * Owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1157094"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 198 · prototype

```
FArchive & operator <<(FArchive & Ar,FEQSDebugger::FStatsInfo & Data)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159808)

<a id="sym-1157095"></a>

## operator ==

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 200 · function

```
bool operator ==(const FEQSDebugger::FEnvQueryInfo & Left,const FEQSDebugger::FEnvQueryInfo & Right)
```

Результат определяет оператор == для левого операнда Left.Instance и правого операнда Right.Instance.

AST · строки 200–203

```
202 Возвращает Left.Instance == Right.Instance
```

<a id="sym-1157096"></a>

## UEnvQueryManager::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 213 · prototype

```
void UEnvQueryManager::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159769)

Комментарий исходника

```
makes sure we don't have any UEnvQueryManager instances serialized in.
Any loaded instance will get marked as PendingKill
```

<a id="sym-1157097"></a>

## UEnvQueryManager::PostInitProperties

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 214 · prototype

```
void UEnvQueryManager::PostInitProperties()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159770)

<a id="sym-1157098"></a>

## UEnvQueryManager::Tick

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 217 · prototype

```
void UEnvQueryManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159783)

Комментарий исходника

```
FTickableGameObject begin
```

<a id="sym-1157099"></a>

## UEnvQueryManager::GetStatId

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 218 · prototype

```
TStatId UEnvQueryManager::GetStatId() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159775)

<a id="sym-1157100"></a>

## UEnvQueryManager::IsTickableInEditor

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 219 · function

```
bool UEnvQueryManager::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 219–219

```
219 Возвращает true
```

<a id="sym-1157101"></a>

## UEnvQueryManager::RunQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 223 · prototype

```
int32 UEnvQueryManager::RunQuery(const FEnvQueryRequest & Request,EEnvQueryRunMode::Type RunMode,FQueryFinishedSignature const & FinishDelegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159776)

Комментарий исходника

```
execute query
```

<a id="sym-1157102"></a>

## UEnvQueryManager::RunQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 224 · prototype

```
int32 UEnvQueryManager::RunQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance,FQueryFinishedSignature const & FinishDelegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159777)

<a id="sym-1157103"></a>

## UEnvQueryManager::SilentlyRemoveAllQueriesByQuerier

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 228 · function

```
void UEnvQueryManager::SilentlyRemoveAllQueriesByQuerier(const UObject & Querier)
```

Передаёт управление RemoveAllQueriesByQuerier с аргументами Querier, /*bExecuteFinishDelegate=*/false. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает RemoveAllQueriesByQuerier(Querier, /*bExecuteFinishDelegate=*/false)
```

<a id="sym-1157104"></a>

## UEnvQueryManager::RemoveAllQueriesByQuerier

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 233 · prototype

```
void UEnvQueryManager::RemoveAllQueriesByQuerier(const UObject & Querier,bool bExecuteFinishDelegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159780)

<a id="sym-1157105"></a>

## UEnvQueryManager::RunInstantQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 238 · prototype

```
TSharedPtr<FEnvQueryResult> UEnvQueryManager::RunInstantQuery(const FEnvQueryRequest & Request,EEnvQueryRunMode::Type RunMode)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159778)

Комментарий исходника

```
alternative way to run queries. Do not use for anything other than testing
 or when you know exactly what you're doing! Bypasses all EQS perf controlling
 and time slicing mechanics.
```

<a id="sym-1157106"></a>

## UEnvQueryManager::RunInstantQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 239 · prototype

```
void UEnvQueryManager::RunInstantQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159779)

<a id="sym-1157107"></a>

## UEnvQueryManager::PrepareQueryInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 242 · prototype

```
TSharedPtr<FEnvQueryInstance> UEnvQueryManager::PrepareQueryInstance(const FEnvQueryRequest & Request,EEnvQueryRunMode::Type RunMode)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159781)

Комментарий исходника

```
Creates a query instance configured for execution
```

<a id="sym-1157108"></a>

## UEnvQueryManager::FindQueryTemplate

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 246 · prototype

```
UEnvQuery * UEnvQueryManager::FindQueryTemplate(const FString & QueryName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159791)

Комментарий исходника

```
finds UEnvQuery matching QueryName by first looking at instantiated queries (from InstanceCache)
falling back to looking up all UEnvQuery and testing their name
```

<a id="sym-1157109"></a>

## UEnvQueryManager::PrepareLocalContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 249 · prototype

```
UEnvQueryContext * UEnvQueryManager::PrepareLocalContext(TSubclassOf<UEnvQueryContext> ContextClass)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159794)

Комментарий исходника

```
creates local context object
```

<a id="sym-1157110"></a>

## UEnvQueryManager::FindNamedParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 252 · prototype

```
float UEnvQueryManager::FindNamedParam(int32 QueryId,FName ParamName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159795)

Комментарий исходника

```
find value of named param stored with active query
```

<a id="sym-1157111"></a>

## UEnvQueryManager::AbortQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 255 · prototype

```
bool UEnvQueryManager::AbortQuery(int32 RequestID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159782)

Комментарий исходника

```
aborts specific query
```

<a id="sym-1157112"></a>

## UEnvQueryManager::PrintActiveQueryInfo

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 258 · prototype

```
void UEnvQueryManager::PrintActiveQueryInfo() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159786)

Комментарий исходника

```
outputs active queries to log
```

<a id="sym-1157113"></a>

## UEnvQueryManager::OnWorldCleanup

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 261 · prototype

```
void UEnvQueryManager::OnWorldCleanup()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159787)

Комментарий исходника

```
fail all running queries on cleaning the world
```

<a id="sym-1157114"></a>

## UEnvQueryManager::FinishDestroy

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 264 · prototype

```
void UEnvQueryManager::FinishDestroy()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159771)

Комментарий исходника

```
cleanup hooks for map loading
```

<a id="sym-1157115"></a>

## UEnvQueryManager::RegisterExternalQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 267 · prototype

```
void UEnvQueryManager::RegisterExternalQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159788)

Комментарий исходника

```
add information for data providers about query instance run independently
```

<a id="sym-1157116"></a>

## UEnvQueryManager::UnregisterExternalQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 270 · prototype

```
void UEnvQueryManager::UnregisterExternalQuery(const TSharedPtr<FEnvQueryInstance> & QueryInstance)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159789)

Комментарий исходника

```
clear information about query instance run independently
```

<a id="sym-1157117"></a>

## UEnvQueryManager::GetCurrent

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 275 · prototype

```
UEnvQueryManager * UEnvQueryManager::GetCurrent(UWorld * World)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159772)

<a id="sym-1157118"></a>

## UEnvQueryManager::GetCurrent

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 276 · prototype

```
UEnvQueryManager * UEnvQueryManager::GetCurrent(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159773)

<a id="sym-1157119"></a>

## UEnvQueryManager::RunEQSQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 279 · prototype

```
UEnvQueryInstanceBlueprintWrapper * UEnvQueryManager::RunEQSQuery(UObject * WorldContextObject,UEnvQuery * QueryTemplate,UObject * Querier,TEnumAsByte<EEnvQueryRunMode::Type> RunMode,TSubclassOf<UEnvQueryInstanceBlueprintWrapper> WrapperClass)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159796)

<a id="sym-1157120"></a>

## UEnvQueryManager::RegisterActiveWrapper

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 281 · prototype

```
void UEnvQueryManager::RegisterActiveWrapper(UEnvQueryInstanceBlueprintWrapper & Wrapper)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159797)

<a id="sym-1157121"></a>

## UEnvQueryManager::UnregisterActiveWrapper

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 282 · prototype

```
void UEnvQueryManager::UnregisterActiveWrapper(UEnvQueryInstanceBlueprintWrapper & Wrapper)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159798)

<a id="sym-1157122"></a>

## UEnvQueryManager::SetAllowTimeSlicing

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 284 · prototype

```
void UEnvQueryManager::SetAllowTimeSlicing(bool bAllowTimeSlicing)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159801)

<a id="sym-1157123"></a>

## UEnvQueryManager::Configure

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 287 · prototype

```
void UEnvQueryManager::Configure(const FEnvQueryManagerConfig & NewConfig)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159803)

Комментарий исходника

```
Configure config variables during runtime
```

<a id="sym-1157124"></a>

## UEnvQueryManager::Exec_Dev

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 291 · prototype

```
bool UEnvQueryManager::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159802)

Комментарий исходника

```
~ Begin FExec Interface
```

<a id="sym-1157125"></a>

## UEnvQueryManager::FindQueryInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 295 · prototype

```
TSharedPtr<FEnvQueryInstance> UEnvQueryManager::FindQueryInstance(const int32 QueryID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159799)

<a id="sym-1157126"></a>

## UEnvQueryManager::NotifyAssetUpdate

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 299 · prototype

```
void UEnvQueryManager::NotifyAssetUpdate(UEnvQuery * Query)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159774)

<a id="sym-1157127"></a>

## UEnvQueryManager::GetDebugger

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 302 · function

```
FEQSDebugger & UEnvQueryManager::GetDebugger()
```

Границы Ctags · строки 302–302

```
302 Возвращает EQSDebugger
```

<a id="sym-1157128"></a>

## UEnvQueryManager::CreateQueryInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 337 · prototype

```
TSharedPtr<FEnvQueryInstance> UEnvQueryManager::CreateQueryInstance(const UEnvQuery * Template,EEnvQueryRunMode::Type RunMode)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159792)

Комментарий исходника

```
create new instance, using cached data is possible
```

<a id="sym-1157129"></a>

## UEnvQueryManager::CreateOptionInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 371 · prototype

```
void UEnvQueryManager::CreateOptionInstance(UEnvQueryOption * OptionTemplate,int32 SourceOptionIndex,const TArray<UEnvQueryTest * > & SortedTests,FEnvQueryInstance & Instance)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159793)

Комментарий исходника

```
create and bind delegates in instance
```

<a id="sym-1157130"></a>

## UEnvQueryManager::CheckQueryCount

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 379 · prototype

```
void UEnvQueryManager::CheckQueryCount() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159784)

<a id="sym-1157131"></a>

## UEnvQueryManager::LogQueryInfo

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 380 · prototype

```
void UEnvQueryManager::LogQueryInfo(bool bDisplayThresholdWarning) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159785)

<a id="sym-1157132"></a>

## UEnvQueryManager::OnBlueprintCompiled

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryManager.h, строка 387 · prototype

```
void UEnvQueryManager::OnBlueprintCompiled()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159800)

Комментарий исходника

```
used to reset LocalContextMap in case we had BP contexts stored
```

<a id="sym-1157133"></a>

## UEnvQueryNode::UpdateNodeVersion

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryNode.h, строка 22 · prototype

```
void UEnvQueryNode::UpdateNodeVersion()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159813)

<a id="sym-1157134"></a>

## UEnvQueryNode::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryNode.h, строка 24 · prototype

```
FText UEnvQueryNode::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159814)

<a id="sym-1157135"></a>

## UEnvQueryNode::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryNode.h, строка 25 · prototype

```
FText UEnvQueryNode::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159815)

<a id="sym-1157136"></a>

## UEnvQueryNode::IsCurrentlyRunningAsync

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryNode.h, строка 32 · function

```
bool UEnvQueryNode::IsCurrentlyRunningAsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1157137"></a>

## UEnvQueryNode::PostEditChangeProperty

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryNode.h, строка 35 · prototype

```
void UEnvQueryNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159816)

<a id="sym-1157138"></a>

## UEnvQueryOption::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryOption.h, строка 24 · prototype

```
FText UEnvQueryOption::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159818)

<a id="sym-1157139"></a>

## UEnvQueryOption::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryOption.h, строка 25 · prototype

```
FText UEnvQueryOption::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159819)

<a id="sym-1157140"></a>

## UEnvQueryTest::SetWorkOnFloatValues

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 153 · prototype

```
void UEnvQueryTest::SetWorkOnFloatValues(bool bWorkOnFloats)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159830)

<a id="sym-1157141"></a>

## UEnvQueryTest::GetWorkOnFloatValues

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 154 · function

```
bool UEnvQueryTest::GetWorkOnFloatValues() const
```

AST · строки 154–154

```
154 Возвращает bWorkOnFloatValues
```

<a id="sym-1157142"></a>

## UEnvQueryTest::CanRunAsFinalCondition

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 156 · function

```
bool UEnvQueryTest::CanRunAsFinalCondition() const
```

AST · строки 156–161

```
158 Возвращает (TestPurpose != EEnvTestPurpose::Score) // We are filtering and... && ((TestPurpose == EEnvTestPurpose::Filter) // Either we are NOT scoring at ALL or... || (ScoringEquation == EEnvTestScoreEquation::Constant))
```

<a id="sym-1157143"></a>

## UEnvQueryTest::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 172 · function

```
void UEnvQueryTest::RunTest(FEnvQueryInstance & QueryInstance) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает checkNoEntry()
```

<a id="sym-1157144"></a>

## UEnvQueryTest::IsSupportedItem

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 175 · prototype

```
bool UEnvQueryTest::IsSupportedItem(TSubclassOf<UEnvQueryItemType> ItemType) const
```

[Разбор связанной реализации](symbols-1158.md#sym-1157161)

Комментарий исходника

```
check if test supports item type
```

<a id="sym-1157145"></a>

## UEnvQueryTest::IsContextPerItem

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 178 · prototype

```
bool UEnvQueryTest::IsContextPerItem(TSubclassOf<UEnvQueryContext> CheckContext) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159822)

Комментарий исходника

```
check if context needs to be updated for every item
```

<a id="sym-1157146"></a>

## UEnvQueryTest::GetItemLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 181 · prototype

```
FVector UEnvQueryTest::GetItemLocation(FEnvQueryInstance & QueryInstance,int32 ItemIndex) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159823)

Комментарий исходника

```
helper: get location of item
```

<a id="sym-1157147"></a>

## UEnvQueryTest::GetItemLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 184 · function

```
FVector UEnvQueryTest::GetItemLocation(FEnvQueryInstance & QueryInstance,const FEnvQueryInstance::ItemIterator & Iterator) const
```

AST · строки 184–187

```
186 Возвращает GetItemLocation(QueryInstance, Iterator.GetIndex())
```

<a id="sym-1157148"></a>

## UEnvQueryTest::GetItemRotation

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 190 · prototype

```
FRotator UEnvQueryTest::GetItemRotation(FEnvQueryInstance & QueryInstance,int32 ItemIndex) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159824)

Комментарий исходника

```
helper: get location of item
```

<a id="sym-1157149"></a>

## UEnvQueryTest::GetItemRotation

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 193 · function

```
FRotator UEnvQueryTest::GetItemRotation(FEnvQueryInstance & QueryInstance,const FEnvQueryInstance::ItemIterator & Iterator) const
```

AST · строки 193–196

```
195 Возвращает GetItemRotation(QueryInstance, Iterator.GetIndex())
```

<a id="sym-1157150"></a>

## UEnvQueryTest::GetItemActor

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 199 · prototype

```
AActor * UEnvQueryTest::GetItemActor(FEnvQueryInstance & QueryInstance,int32 ItemIndex) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159825)

Комментарий исходника

```
helper: get actor from item
```

<a id="sym-1157151"></a>

## UEnvQueryTest::GetItemActor

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 202 · function

```
AActor * UEnvQueryTest::GetItemActor(FEnvQueryInstance & QueryInstance,const FEnvQueryInstance::ItemIterator & Iterator) const
```

AST · строки 202–205

```
204 Возвращает GetItemActor(QueryInstance, Iterator.GetIndex())
```

<a id="sym-1157152"></a>

## UEnvQueryTest::NormalizeItemScores

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 208 · prototype

```
void UEnvQueryTest::NormalizeItemScores(FEnvQueryInstance & QueryInstance)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159821)

Комментарий исходника

```
normalize scores in range
```

<a id="sym-1157153"></a>

## UEnvQueryTest::IsScoring

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 210 · function

```
bool UEnvQueryTest::IsScoring() const
```

AST · строки 210–210

```
210 Возвращает (TestPurpose != EEnvTestPurpose::Filter)
```

<a id="sym-1157154"></a>

## UEnvQueryTest::IsFiltering

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 211 · function

```
bool UEnvQueryTest::IsFiltering() const
```

AST · строки 211–211

```
211 Возвращает (TestPurpose != EEnvTestPurpose::Score)
```

<a id="sym-1157155"></a>

## UEnvQueryTest::DescribeFloatTestParams

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 213 · prototype

```
FText UEnvQueryTest::DescribeFloatTestParams() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159828)

<a id="sym-1157156"></a>

## UEnvQueryTest::DescribeBoolTestParams

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 214 · prototype

```
FText UEnvQueryTest::DescribeBoolTestParams(const FString & ConditionDesc) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159829)

<a id="sym-1157157"></a>

## UEnvQueryTest::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 216 · prototype

```
void UEnvQueryTest::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159826)

<a id="sym-1157158"></a>

## UEnvQueryTest::UpdateNodeVersion

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 219 · prototype

```
void UEnvQueryTest::UpdateNodeVersion()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159827)

Комментарий исходника

```
update to latest version after spawning
```

<a id="sym-1157159"></a>

## UEnvQueryTest::PostEditChangeProperty

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 222 · prototype

```
void UEnvQueryTest::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159831)

<a id="sym-1157160"></a>

## UEnvQueryTest::UpdatePreviewData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 226 · prototype

```
void UEnvQueryTest::UpdatePreviewData()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159832)

Комментарий исходника

```
update preview list
```

<a id="sym-1157161"></a>

## UEnvQueryTest::IsSupportedItem

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTest.h, строка 232 · function

```
bool UEnvQueryTest::IsSupportedItem(TSubclassOf<UEnvQueryItemType> ItemType) const
```

AST · строки 232–235

```
234 Возвращает ItemType && (ItemType == ValidItemType || ItemType->IsChildOf(ValidItemType))
```

<a id="sym-1157162"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEQS,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1157163"></a>

## FEnvNamedValue::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 284 · prototype

```
FEnvNamedValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1157164"></a>

## FEnvNamedValue::FEnvNamedValue

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 295 · function

```
FEnvNamedValue::FEnvNamedValue()
```

AST · строки 295–297

```
296 Инициализирует — : ParamType(EAIParamType::Float), Value(0.f)
297 Пустое тело функции.
```

<a id="sym-1157165"></a>

## FEnvDirection::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 303 · prototype

```
FEnvDirection::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1157166"></a>

## FEnvDirection::ToText

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 321 · prototype

```
FText FEnvDirection::ToText() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159881)

<a id="sym-1157167"></a>

## FEnvTraceData::FEnvTraceData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 335 · prototype

```
FEnvTraceData::FEnvTraceData()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159882)

<a id="sym-1157168"></a>

## FEnvTraceData::ToText

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 416 · prototype

```
FText FEnvTraceData::ToText(EDescriptionMode DescMode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1157169"></a>

## FEnvTraceData::SetGeometryOnly

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 418 · prototype

```
void FEnvTraceData::SetGeometryOnly()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159884)

<a id="sym-1157170"></a>

## FEnvTraceData::SetNavmeshOnly

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 419 · prototype

```
void FEnvTraceData::SetNavmeshOnly()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159885)

<a id="sym-1157171"></a>

## FEnvTraceData::OnPostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 421 · prototype

```
void FEnvTraceData::OnPostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159886)

<a id="sym-1157172"></a>

## FEnvOverlapData::FEnvOverlapData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 429 · function

```
GENERATED_USTRUCT_BODY () FEnvOverlapData::FEnvOverlapData()
```

AST · строки 429–440

```
429 Инициализирует — : ExtentX(10.0f), ExtentY(10.0f), ExtentZ(10.0f), ShapeOffset(FVector::ZeroVector), OverlapChannel(ECC_WorldStatic), OverlapShape(EEnvOverlapShape::Box), bOnlyBlockingHits(true), bOverlapComplex(false), bSkipOverlapQuerier(false)
439 Пустое тело функции.
```

<a id="sym-1157173"></a>

## FEnvQueryItem::IsValid

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 493 · function

```
bool FEnvQueryItem::IsValid() const
```

AST · строки 493–493

```
493 Возвращает DataOffset >= 0 && !bIsDiscarded
```

<a id="sym-1157174"></a>

## FEnvQueryItem::Discard

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 494 · function

```
void FEnvQueryItem::Discard()
```

Выполняет присваивание bIsDiscarded из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 494–494

```
494 Записывает в bIsDiscarded значение true
```

<a id="sym-1157175"></a>

## FEnvQueryItem::operator <

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 496 · function

```
bool FEnvQueryItem::operator <(const FEnvQueryItem & Other) const
```

AST · строки 496–507

```
499 Если (IsValid() != Other.IsValid())
502   Возвращает !IsValid()
506 Возвращает Score != Other.Score ? Score < Other.Score : DataOffset < Other.DataOffset
```

<a id="sym-1157176"></a>

## FEnvQueryItem::FEnvQueryItem

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 509 · function

```
FEnvQueryItem::FEnvQueryItem()
```

AST · строки 509–509

```
509 Инициализирует — : Score(0.0f), DataOffset(-1), bIsDiscarded(false)
509 Пустое тело функции.
```

<a id="sym-1157177"></a>

## FEnvQueryItem::FEnvQueryItem

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 510 · function

```
FEnvQueryItem::FEnvQueryItem(int32 InOffset)
```

AST · строки 510–510

```
510 Инициализирует — : Score(0.0f), DataOffset(InOffset), bIsDiscarded(false)
510 Пустое тело функции.
```

<a id="sym-1157178"></a>

## FEnvQueryResult::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 518 · prototype

```
FEnvQueryResult::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1157179"></a>

## FEnvQueryResult::GetItemScore

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 545 · function

```
float FEnvQueryResult::GetItemScore(int32 Index) const
```

AST · строки 545–545

```
545 Возвращает Items.IsValidIndex(Index) ? Items[Index].Score : 0.0f
```

<a id="sym-1157180"></a>

## FEnvQueryResult::GetItemAsActor

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 548 · prototype

```
AActor * FEnvQueryResult::GetItemAsActor(int32 Index) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159875)

Комментарий исходника

```
item accessors for basic types
```

<a id="sym-1157181"></a>

## FEnvQueryResult::GetItemAsLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 549 · prototype

```
FVector FEnvQueryResult::GetItemAsLocation(int32 Index) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159876)

<a id="sym-1157182"></a>

## FEnvQueryResult::GetItemAsTypeChecked

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 552 · function

```
const typename TItemType::FValueType & FEnvQueryResult::GetItemAsTypeChecked(const int32 Index) const
```

Границы Ctags · строки 552–559

```
554 Вызывает check(Items.IsValidIndex(Index) && ItemType.Get() && ItemType->IsChildOf(TItemType::StaticClass()))
558 Возвращает TItemType::template GetValueFromMemory<typename TItemType::FValueType>(GetItemRawMemory(Index))
```

<a id="sym-1157183"></a>

## FEnvQueryResult::GetAllAsActors

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 562 · prototype

```
void FEnvQueryResult::GetAllAsActors(TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159877)

Комментарий исходника

```
note that this function does not strip out the null-actors to not mess up results of GetItemScore(Index) calls
```

<a id="sym-1157184"></a>

## FEnvQueryResult::GetAllAsLocations

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 563 · prototype

```
void FEnvQueryResult::GetAllAsLocations(TArray<FVector> & OutLocations) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159878)

<a id="sym-1157185"></a>

## FEnvQueryResult::GetItemRawMemory

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 565 · function

```
const uint8 * FEnvQueryResult::GetItemRawMemory(const int32 Index) const
```

AST · строки 565–569

```
567 Вызывает check(Items.IsValidIndex(Index))
568 Возвращает RawData.GetData() + Items[Index].DataOffset
```

<a id="sym-1157186"></a>

## FEnvQueryResult::FEnvQueryResult

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 571 · function

```
FEnvQueryResult::FEnvQueryResult()
```

AST · строки 571–571

```
571 Инициализирует — : ItemType(NULL), Status(EEnvQueryStatus::Processing), OptionIndex(0), QueryID(0)
571 Пустое тело функции.
```

<a id="sym-1157187"></a>

## FEnvQueryResult::FEnvQueryResult

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 572 · function

```
FEnvQueryResult::FEnvQueryResult(const EEnvQueryStatus::Type & InStatus)
```

AST · строки 572–572

```
572 Инициализирует — : ItemType(NULL), Status(InStatus), OptionIndex(0), QueryID(0)
572 Пустое тело функции.
```

<a id="sym-1157188"></a>

## FEnvQueryResult::IsFinished

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 574 · function

```
bool FEnvQueryResult::IsFinished() const
```

Результат определяет оператор != для левого операнда Status и правого операнда EEnvQueryStatus::Processing.

AST · строки 574–574

```
574 Возвращает Status != EEnvQueryStatus::Processing
```

<a id="sym-1157189"></a>

## FEnvQueryResult::IsAborted

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 575 · function

```
bool FEnvQueryResult::IsAborted() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EEnvQueryStatus::Aborted.

AST · строки 575–575

```
575 Возвращает Status == EEnvQueryStatus::Aborted
```

<a id="sym-1157190"></a>

## FEnvQueryResult::IsSuccessful

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 576 · function

```
bool FEnvQueryResult::IsSuccessful() const
```

Результат определяет оператор == для левого операнда Status и правого операнда EEnvQueryStatus::Success.

AST · строки 576–576

```
576 Возвращает Status == EEnvQueryStatus::Success
```

<a id="sym-1157191"></a>

## FEnvQueryResult::MarkAsMissingParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 577 · function

```
void FEnvQueryResult::MarkAsMissingParam()
```

Выполняет присваивание Status из EEnvQueryStatus::MissingParam. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 577–577

```
577 Записывает в Status значение EEnvQueryStatus::MissingParam
```

<a id="sym-1157192"></a>

## FEnvQueryResult::MarkAsAborted

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 578 · function

```
void FEnvQueryResult::MarkAsAborted()
```

Выполняет присваивание Status из EEnvQueryStatus::Aborted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–578

```
578 Записывает в Status значение EEnvQueryStatus::Aborted
```

<a id="sym-1157193"></a>

## FEnvQueryResult::MarkAsFailed

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 579 · function

```
void FEnvQueryResult::MarkAsFailed()
```

Выполняет присваивание Status из EEnvQueryStatus::Failed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 579–579

```
579 Записывает в Status значение EEnvQueryStatus::Failed
```

<a id="sym-1157194"></a>

## FEnvQueryResult::MarkAsFinishedWithoutIssues

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 580 · function

```
void FEnvQueryResult::MarkAsFinishedWithoutIssues()
```

Выполняет присваивание Status из EEnvQueryStatus::Success. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 580–580

```
580 Записывает в Status значение EEnvQueryStatus::Success
```

<a id="sym-1157195"></a>

## FEnvQueryResult::MarkAsOwnerLost

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 581 · function

```
void FEnvQueryResult::MarkAsOwnerLost()
```

Выполняет присваивание Status из EEnvQueryStatus::OwnerLost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 581–581

```
581 Записывает в Status значение EEnvQueryStatus::OwnerLost
```

<a id="sym-1157196"></a>

## FEnvQueryResult::GetRawStatus

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 583 · function

```
EEnvQueryStatus::Type FEnvQueryResult::GetRawStatus() const
```

AST · строки 583–583

```
583 Возвращает Status
```

<a id="sym-1157197"></a>

## FEnvQueryResult::IsSuccsessful

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 586 · function

```
bool FEnvQueryResult::IsSuccsessful() const
```

Возвращает результат IsSuccessful без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–586

```
586 Возвращает IsSuccessful()
```

<a id="sym-1157198"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 593 · prototype

```
DECLARE_DELEGATE_OneParam(FQueryFinishedSignature,TSharedPtr<FEnvQueryResult>)
```

Явное объявление · строки 593–593

```
Объявляет одноадресный делегат. Аргументы объявления — (FQueryFinishedSignature,TSharedPtr<FEnvQueryResult>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1157199"></a>

## FEnvQueryItemDetails::FEnvQueryItemDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 616 · function

```
FEnvQueryItemDetails::FEnvQueryItemDetails()
```

AST · строки 616–616

```
616 Пустое тело функции.
```

<a id="sym-1157200"></a>

## FEnvQueryItemDetails::FEnvQueryItemDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 617 · function

```
FEnvQueryItemDetails::FEnvQueryItemDetails(int32 NumTests,int32 InItemIndex)
```

AST · строки 617–625

```
619 Вызывает TestResults.AddZeroed(NumTests)
620 Ветка препроцессора — #if USE_EQS_DEBUGGER
621   Вызывает TestWeightedScores.AddZeroed(NumTests)
622   Записывает в ItemIndex значение InItemIndex
623   Записывает в FailedTestIndex значение INDEX_NONE
```

<a id="sym-1157201"></a>

## FEnvQueryItemDetails::GetAllocatedSize

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 627 · function

```
uint32 FEnvQueryItemDetails::GetAllocatedSize() const
```

AST с фрагментами · строки 627–634

```
629 Фрагмент с неоднозначным синтаксисом — return sizeof(*this) +
630 Ветка препроцессора — #if USE_EQS_DEBUGGER
631   Фрагмент с неоднозначным синтаксисом — TestWeightedScores.GetAllocatedSize() +
633 Вызывает TestResults.GetAllocatedSize()
```

<a id="sym-1157202"></a>

## FEnvQueryContextData::FEnvQueryContextData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 652 · function

```
FEnvQueryContextData::FEnvQueryContextData()
```

AST · строки 652–654

```
653 Инициализирует — : NumValues(0)
654 Пустое тело функции.
```

<a id="sym-1157203"></a>

## FEnvQueryContextData::GetAllocatedSize

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 656 · function

```
uint32 FEnvQueryContextData::GetAllocatedSize() const
```

AST · строки 656–656

```
656 Возвращает sizeof(*this) + RawData.GetAllocatedSize()
```

<a id="sym-1157204"></a>

## FEnvQueryOptionInstance::GetAllocatedSize

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 682 · function

```
uint32 FEnvQueryOptionInstance::GetAllocatedSize() const
```

AST · строки 682–685

```
684 Возвращает sizeof(*this) + Tests.GetAllocatedSize()
```

<a id="sym-1157205"></a>

## FEnvQueryDebugProfileData::FStep::FStep

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 701 · function

```
FEnvQueryDebugProfileData::FStep::FStep()
```

AST · строки 701–701

```
701 Инициализирует — : ExecutionTime(0.0f), NumProcessedItems(0)
701 Пустое тело функции.
```

<a id="sym-1157206"></a>

## FEnvQueryDebugProfileData::FOptionStat::FOptionStat

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 710 · function

```
FEnvQueryDebugProfileData::FOptionStat::FOptionStat()
```

AST · строки 710–710

```
710 Инициализирует — : NumRuns(0)
710 Пустое тело функции.
```

<a id="sym-1157207"></a>

## FEnvQueryDebugProfileData::FOptionData::FOptionData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 722 · function

```
FEnvQueryDebugProfileData::FOptionData::FOptionData()
```

AST · строки 722–722

```
722 Инициализирует — : NumGenerators(1), OptionIdx(INDEX_NONE)
722 Пустое тело функции.
```

<a id="sym-1157208"></a>

## FEnvQueryDebugProfileData::Add

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 728 · prototype

```
void FEnvQueryDebugProfileData::Add(const FEnvQueryDebugProfileData & Other)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159711)

<a id="sym-1157209"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 731 · prototype

```
FArchive & operator <<(FArchive & Ar,FEnvQueryDebugProfileData::FStep & Data)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159897)

<a id="sym-1157210"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 732 · prototype

```
FArchive & operator <<(FArchive & Ar,FEnvQueryDebugProfileData::FOptionStat & Data)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159898)

<a id="sym-1157211"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 733 · prototype

```
FArchive & operator <<(FArchive & Ar,FEnvQueryDebugProfileData::FOptionData & Data)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159899)

<a id="sym-1157212"></a>

## operator <<

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 734 · prototype

```
FArchive & operator <<(FArchive & Ar,FEnvQueryDebugProfileData & Data)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159900)

<a id="sym-1157213"></a>

## FEnvQueryDebugData::FEnvQueryDebugData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 749 · function

```
FEnvQueryDebugData::FEnvQueryDebugData()
```

AST · строки 749–749

```
749 Инициализирует — : bSingleItemResult(false)
749 Пустое тело функции.
```

<a id="sym-1157214"></a>

## FEnvQueryDebugData::Store

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 751 · prototype

```
void FEnvQueryDebugData::Store(const FEnvQueryInstance & QueryInstance,const float ExecutionTime,const bool bStepDone)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159709)

<a id="sym-1157215"></a>

## FEnvQueryDebugData::PrepareOption

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 752 · prototype

```
void FEnvQueryDebugData::PrepareOption(const FEnvQueryInstance & QueryInstance,const TArray<UEnvQueryGenerator * > & Generators,const int32 NumTests)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159710)

<a id="sym-1157216"></a>

## UEnvQueryTypes::GetShortTypeName

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 772 · prototype

```
FText UEnvQueryTypes::GetShortTypeName(const UObject * Ob)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159879)

<a id="sym-1157217"></a>

## UEnvQueryTypes::DescribeContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 773 · prototype

```
FText UEnvQueryTypes::DescribeContext(TSubclassOf<UEnvQueryContext> ContextClass)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159880)

<a id="sym-1157218"></a>

## FEnvQueryInstance::FEnvQueryInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 880 · prototype

```
FEnvQueryInstance::FEnvQueryInstance()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159888)

<a id="sym-1157219"></a>

## FEnvQueryInstance::FEnvQueryInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 881 · prototype

```
FEnvQueryInstance::FEnvQueryInstance(const FEnvQueryInstance & Other)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159889)

<a id="sym-1157220"></a>

## FEnvQueryInstance::~FEnvQueryInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 882 · prototype

```
FEnvQueryInstance::~FEnvQueryInstance()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159890)

<a id="sym-1157221"></a>

## FEnvQueryInstance::ExecuteOneStep

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 885 · prototype

```
void FEnvQueryInstance::ExecuteOneStep(double TimeLimit)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159718)

Комментарий исходника

```
execute single step of query
```

<a id="sym-1157222"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 888 · prototype

```
bool FEnvQueryInstance::PrepareContext(UClass * Context,FEnvQueryContextData & ContextData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159712)

Комментарий исходника

```
update context cache
```

<a id="sym-1157223"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 891 · prototype

```
bool FEnvQueryInstance::PrepareContext(UClass * Context,TArray<FEnvQuerySpatialData> & Data)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159714)

Комментарий исходника

```
helpers for reading spatial data from context
```

<a id="sym-1157224"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 892 · prototype

```
bool FEnvQueryInstance::PrepareContext(UClass * Context,TArray<FVector> & Data)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159715)

<a id="sym-1157225"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 893 · prototype

```
bool FEnvQueryInstance::PrepareContext(UClass * Context,TArray<FRotator> & Data)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159716)

<a id="sym-1157226"></a>

## FEnvQueryInstance::PrepareContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 895 · prototype

```
bool FEnvQueryInstance::PrepareContext(UClass * Context,TArray<AActor * > & Data)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159717)

Комментарий исходника

```
helpers for reading actor data from context
```

<a id="sym-1157227"></a>

## FEnvQueryInstance::IsInSingleItemFinalSearch

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 897 · function

```
bool FEnvQueryInstance::IsInSingleItemFinalSearch() const
```

AST · строки 897–897

```
897 Возвращает !!bPassOnSingleResult
```

<a id="sym-1157228"></a>

## FEnvQueryInstance::CanBatchTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 899 · function

```
bool FEnvQueryInstance::CanBatchTest() const
```

AST · строки 899–899

```
899 Возвращает !IsInSingleItemFinalSearch()
```

<a id="sym-1157229"></a>

## FEnvQueryInstance::IsCurrentlyRunningAsync

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 901 · function

```
bool FEnvQueryInstance::IsCurrentlyRunningAsync() const
```

AST · строки 901–901

```
901 Возвращает bIsCurrentlyRunningAsync
```

<a id="sym-1157230"></a>

## FEnvQueryInstance::ReserveItemData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 904 · prototype

```
void FEnvQueryInstance::ReserveItemData(int32 NumAdditionalItems)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159721)

Комментарий исходника

```
raw data operations
```

<a id="sym-1157231"></a>

## FEnvQueryInstance::AddItemData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 907 · function

```
void FEnvQueryInstance::AddItemData(typename TypeItem::FValueType ItemValue)
```

AST · строки 907–921

```
909 Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, RawData.GetAllocatedSize() + Items.GetAllocatedSize())
912 Вызывает check(GetDefault<TypeItem>()->GetValueSize() == sizeof(typename TypeItem::FValueType))
914 Вызывает check(GetDefault<TypeItem>()->GetValueSize() <= ValueSize)
916 Объявляет — const int32 DataOffset = RawData.AddZeroed(ValueSize);
917 Вызывает TypeItem::SetValue(RawData.GetData() + DataOffset, ItemValue)
918 Вызывает Items.Add(FEnvQueryItem(DataOffset))
920 Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, RawData.GetAllocatedSize() + Items.GetAllocatedSize())
```

<a id="sym-1157232"></a>

## FEnvQueryInstance::AddItemData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 925 · function

```
void FEnvQueryInstance::AddItemData(TArray<typename TypeItem::FValueType> & ItemCollection)
```

AST · строки 925–948

```
927 Если (ItemCollection.Num() > 0)
929   Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, RawData.GetAllocatedSize() + Items.GetAllocatedSize())
932   Вызывает check(GetDefault<TypeItem>()->GetValueSize() == sizeof(typename TypeItem::FValueType))
934   Вызывает check(GetDefault<TypeItem>()->GetValueSize() <= ValueSize)
936   Объявляет — int32 DataOffset = RawData.AddZeroed(ValueSize * ItemCollection.Num());
937   Вызывает Items.Reserve(Items.Num() + ItemCollection.Num())
939   Перебор — for (typename TypeItem::FValueType& Item : ItemCollection)
941     Вызывает TypeItem::SetValue(RawData.GetData() + DataOffset, Item)
942     Вызывает Items.Add(FEnvQueryItem(DataOffset))
943     Обновляет DataOffset операцией += с ValueSize
946   Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, RawData.GetAllocatedSize() + Items.GetAllocatedSize())
```

<a id="sym-1157233"></a>

## FEnvQueryInstance::AddItemData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 951 · function

```
void FEnvQueryInstance::AddItemData(TypeValue ItemValue)
```

AST · строки 951–954

```
953 Вызывает AddItemData<TypeItem>((typename TypeItem::FValueType)(ItemValue))
```

<a id="sym-1157234"></a>

## FEnvQueryInstance::AddItemData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 957 · function

```
void FEnvQueryInstance::AddItemData(TArray<TypeValue> & ItemCollection)
```

AST · строки 957–963

```
959 Перебор — for (auto& Item : ItemCollection)
961   Вызывает AddItemData<TypeItem>((typename TypeItem::FValueType)(Item))
```

<a id="sym-1157235"></a>

## FEnvQueryInstance::FinalizeGeneration

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 968 · prototype

```
void FEnvQueryInstance::FinalizeGeneration()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159733)

Комментарий исходника

```
prepare item data after generator has finished
```

<a id="sym-1157236"></a>

## FEnvQueryInstance::FinalizeTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 971 · prototype

```
void FEnvQueryInstance::FinalizeTest()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159734)

Комментарий исходника

```
update costs and flags after test has finished
```

<a id="sym-1157237"></a>

## FEnvQueryInstance::FinalizeQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 974 · prototype

```
void FEnvQueryInstance::FinalizeQuery()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159732)

Комментарий исходника

```
final pass on items of finished query
```

<a id="sym-1157238"></a>

## FEnvQueryInstance::NormalizeScores

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 977 · prototype

```
void FEnvQueryInstance::NormalizeScores()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159725)

Комментарий исходника

```
normalize total score in range 0..1
```

<a id="sym-1157239"></a>

## FEnvQueryInstance::SortScores

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 980 · prototype

```
void FEnvQueryInstance::SortScores()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159726)

Комментарий исходника

```
sort all scores, from highest to lowest
```

<a id="sym-1157240"></a>

## FEnvQueryInstance::PickRandomItemOfScoreAtLeast

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 983 · prototype

```
void FEnvQueryInstance::PickRandomItemOfScoreAtLeast(float MinScore)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159730)

Комментарий исходника

```
pick one of items with score equal or higher than specified
```

<a id="sym-1157241"></a>

## FEnvQueryInstance::PickSingleItem

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 986 · prototype

```
void FEnvQueryInstance::PickSingleItem(int32 ItemIndex)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159731)

Комментарий исходника

```
discard all items but one
```

<a id="sym-1157242"></a>

## FEnvQueryInstance::StripRedundantData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 991 · prototype

```
void FEnvQueryInstance::StripRedundantData()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159729)

Комментарий исходника

```
removes all runtime data that can be used for debugging (not a part of actual query result)
```

<a id="sym-1157243"></a>

## FEnvQueryInstance::IncStats

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 994 · function

```
void FEnvQueryInstance::IncStats()
```

AST · строки 994–998

```
996 Вызывает INC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, GetAllocatedSize())
997 Вызывает INC_DWORD_STAT_BY(STAT_AI_EQS_NumItems, Items.Num())
```

<a id="sym-1157244"></a>

## FEnvQueryInstance::DecStats

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1000 · function

```
void FEnvQueryInstance::DecStats()
```

AST · строки 1000–1004

```
1002 Вызывает DEC_MEMORY_STAT_BY(STAT_AI_EQS_InstanceMemory, GetAllocatedSize())
1003 Вызывает DEC_DWORD_STAT_BY(STAT_AI_EQS_NumItems, Items.Num())
```

<a id="sym-1157245"></a>

## FEnvQueryInstance::GetAllocatedSize

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1006 · prototype

```
uint32 FEnvQueryInstance::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159735)

<a id="sym-1157246"></a>

## FEnvQueryInstance::GetContextAllocatedSize

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1007 · prototype

```
uint32 FEnvQueryInstance::GetContextAllocatedSize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159736)

<a id="sym-1157247"></a>

## FEnvQueryInstance::GetAllocatedSize

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1009 · function

```
uint32 FEnvQueryInstance::GetAllocatedSize() const
```

AST · строки 1009–1009

```
1009 Возвращает 0
```

<a id="sym-1157248"></a>

## FEnvQueryInstance::GetContextAllocatedSize

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1010 · function

```
uint32 FEnvQueryInstance::GetContextAllocatedSize() const
```

AST · строки 1010–1010

```
1010 Возвращает 0
```

<a id="sym-1157249"></a>

## FEnvQueryInstance::IncStats

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1011 · function

```
void FEnvQueryInstance::IncStats()
```

AST · строки 1011–1011

```
1011 Пустое тело функции.
```

<a id="sym-1157250"></a>

## FEnvQueryInstance::DecStats

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1012 · function

```
void FEnvQueryInstance::DecStats()
```

AST · строки 1012–1012

```
1012 Пустое тело функции.
```

<a id="sym-1157251"></a>

## FEnvQueryInstance::Log

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1016 · prototype

```
void FEnvQueryInstance::Log(const FString Msg) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159720)

<a id="sym-1157252"></a>

## FEnvQueryInstance::GetExecutionTimeDescription

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1035 · prototype

```
FString FEnvQueryInstance::GetExecutionTimeDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159719)

Комментарий исходника

```
describe for logging purposes what the query spent time on
```

<a id="sym-1157253"></a>

## FEnvQueryInstance::FConstItemIterator::FConstItemIterator

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1042 · function

```
FEnvQueryInstance::FConstItemIterator::FConstItemIterator(FEnvQueryInstance & QueryInstance,int32 StartingItemIndex=INDEX_NONE)
```

AST · строки 1042–1058

```
1043 Инициализирует — : Instance(QueryInstance) , CurrentItem(StartingItemIndex != INDEX_NONE ? StartingItemIndex : QueryInstance.CurrentTestStartingItem)
1046 Если (StartingItemIndex != INDEX_NONE)
1048   Записывает в CurrentItem значение StartingItemIndex
1050 Иначе
1052   Записывает в CurrentItem значение QueryInstance.CurrentTestStartingItem
1053   Если (Instance.Items.IsValidIndex(CurrentItem) == false || Instance.Items[CurrentItem].IsValid() == false)
1055     Операция — ++(*this)
```

<a id="sym-1157254"></a>

## FEnvQueryInstance::FConstItemIterator::GetItemData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1060 · function

```
uint8 * FEnvQueryInstance::FConstItemIterator::GetItemData()
```

AST · строки 1060–1063

```
1062 Возвращает Instance.RawData.GetData() + Instance.Items[CurrentItem].DataOffset
```

<a id="sym-1157255"></a>

## FEnvQueryInstance::FConstItemIterator::GetIndex

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1065 · function

```
int32 FEnvQueryInstance::FConstItemIterator::GetIndex() const
```

AST · строки 1065–1068

```
1067 Возвращает CurrentItem
```

<a id="sym-1157256"></a>

## FEnvQueryInstance::FConstItemIterator::operator bool

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1070 · function

```
FEnvQueryInstance::FConstItemIterator::operator bool() const
```

Границы Ctags · строки 1070–1073

```
1072 Возвращает CurrentItem < Instance.Items.Num()
```

<a id="sym-1157257"></a>

## FEnvQueryInstance::FConstItemIterator::operator ++

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1075 · function

```
void FEnvQueryInstance::FConstItemIterator::operator ++()
```

AST · строки 1075–1080

```
1077 Операция — ++CurrentItem
1078 Цикл — for (; CurrentItem < Instance.Items.Num() && !Instance.Items[CurrentItem].IsValid(); ++CurrentItem)
1079   Операция — ;
```

<a id="sym-1157258"></a>

## FEnvQueryInstance::FItemIterator::FItemIterator

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1090 · prototype

```
FEnvQueryInstance::FItemIterator::FItemIterator(const UEnvQueryTest * QueryTest,FEnvQueryInstance & QueryInstance,int32 StartingItemIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159722)

<a id="sym-1157259"></a>

## FEnvQueryInstance::FItemIterator::~FItemIterator

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1092 · function

```
FEnvQueryInstance::FItemIterator::~FItemIterator()
```

Выполняет присваивание Instance.CurrentTestStartingItem из CurrentItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1092–1095

```
1094 Записывает в Instance.CurrentTestStartingItem значение CurrentItem
```

<a id="sym-1157260"></a>

## FEnvQueryInstance::FItemIterator::SetScore

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1102 · function

```
void FEnvQueryInstance::FItemIterator::SetScore(EEnvTestPurpose::Type TestPurpose,EEnvTestFilterType::Type FilterType,float Score,float FilterMin,float FilterMax)
```

AST · строки 1102–1149

```
1104 Если (bForced)
1106   Завершает вызов без значения
1109 Объявляет — bool bPassedTest = true;
1111 Если (TestPurpose != EEnvTestPurpose::Score)
1113   Выбор ветви — switch (FilterType)
1115     Ветка EEnvTestFilterType::Maximum
1116       Записывает в bPassedTest значение (Score <= FilterMax)
1117       Вызывает UE_EQS_DBGMSG(!bPassedTest, TEXT("Value %f is above maximum value set to %f"), Score, FilterMax)
1118       Выходит из ближайшего цикла или switch — break;
1120     Ветка EEnvTestFilterType::Minimum
1121       Записывает в bPassedTest значение (Score >= FilterMin)
1122       Вызывает UE_EQS_DBGMSG(!bPassedTest, TEXT("Value %f is below minimum value set to %f"), Score, FilterMin)
1123       Выходит из ближайшего цикла или switch — break;
1125     Ветка EEnvTestFilterType::Range
1126       Записывает в bPassedTest значение (Score >= FilterMin) && (Score <= FilterMax)
1127       Вызывает UE_EQS_DBGMSG(!bPassedTest, TEXT("Value %f is out of range set to (%f, %f)"), Score, FilterMin, FilterMax)
1128       Выходит из ближайшего цикла или switch — break;
1130     Ветка EEnvTestFilterType::Match
1131       Вызывает UE_EQS_LOG(LogEQS, Error, TEXT("Filtering Type set to 'Match' for floating point test.  Will consider test as failed in all cases."))
1132       Записывает в bPassedTest значение false
1133       Выходит из ближайшего цикла или switch — break;
1135     Ветка default
1136       Вызывает UE_EQS_LOG(LogEQS, Error, TEXT("Filtering Type set to invalid value for floating point test.  Will consider test as failed in all cases."))
1137       Записывает в bPassedTest значение false
1138       Выходит из ближайшего цикла или switch — break;
1142 Если (bPassedTest)
1144   Вызывает SetScoreInternal(Score)
1145   Операция — NumPassedForItem++
1148 Операция — NumTestsForItem++
```

<a id="sym-1157261"></a>

## FEnvQueryInstance::FItemIterator::SetScore

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1154 · function

```
void FEnvQueryInstance::FItemIterator::SetScore(EEnvTestPurpose::Type TestPurpose,EEnvTestFilterType::Type FilterType,bool bScore,bool bExpected)
```

AST · строки 1154–1200

```
1156 Если (bForced)
1158   Завершает вызов без значения
1161 Объявляет — bool bPassedTest = true;
1162 Выбор ветви — switch (FilterType)
1164   Ветка EEnvTestFilterType::Match
1165     Записывает в bPassedTest значение (bScore == bExpected)
1166     Вызывает UE_EQS_DBGMSG(!bPassedTest, TEXT("Boolean score doesn't match (expected %s and got %s)"), bExpected ? TEXT("TRUE") : TEXT("FALSE"), bScore ? TEXT("TRUE") : TEXT("FALSE"))
1167     Выходит из ближайшего цикла или switch — break;
1169   Ветка EEnvTestFilterType::Maximum
1170     Вызывает UE_EQS_LOG(LogEQS, Error, TEXT("Filtering Type set to 'Maximum' for boolean test.  Will consider test as failed in all cases."))
1171     Записывает в bPassedTest значение false
1172     Выходит из ближайшего цикла или switch — break;
1174   Ветка EEnvTestFilterType::Minimum
1175     Вызывает UE_EQS_LOG(LogEQS, Error, TEXT("Filtering Type set to 'Minimum' for boolean test.  Will consider test as failed in all cases."))
1176     Записывает в bPassedTest значение false
1177     Выходит из ближайшего цикла или switch — break;
1179   Ветка EEnvTestFilterType::Range
1180     Вызывает UE_EQS_LOG(LogEQS, Error, TEXT("Filtering Type set to 'Range' for boolean test.  Will consider test as failed in all cases."))
1181     Записывает в bPassedTest значение false
1182     Выходит из ближайшего цикла или switch — break;
1184   Ветка default
1185     Вызывает UE_EQS_LOG(LogEQS, Error, TEXT("Filtering Type set to invalid value for boolean test.  Will consider test as failed in all cases."))
1186     Записывает в bPassedTest значение false
1187     Выходит из ближайшего цикла или switch — break;
1190 Если (bPassedTest || !bIsFiltering)
1195   Вызывает SetScoreInternal(bPassedTest ? 1.0f : 0.f)
1196   Операция — NumPassedForItem++
1199 Операция — NumTestsForItem++
```

<a id="sym-1157262"></a>

## FEnvQueryInstance::FItemIterator::ForceItemState

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1205 · function

```
void FEnvQueryInstance::FItemIterator::ForceItemState(const EEnvItemStatus::Type InStatus,const float Score=UEnvQueryTypes::SkippedItemValue)
```

AST · строки 1205–1210

```
1207 Записывает в bForced значение true
1208 Записывает в bPassed значение (InStatus == EEnvItemStatus::Passed)
1209 Записывает в ItemScore значение Score
```

<a id="sym-1157263"></a>

## FEnvQueryInstance::FItemIterator::IgnoreTimeLimit

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1213 · function

```
FItemIterator & FEnvQueryInstance::FItemIterator::IgnoreTimeLimit()
```

Границы Ctags · строки 1213–1217

```
1215 Записывает в Deadline значение -1.0f
1216 Возвращает *this
```

<a id="sym-1157264"></a>

## FEnvQueryInstance::FItemIterator::operator bool

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1219 · function

```
FEnvQueryInstance::FItemIterator::operator bool() const
```

Границы Ctags · строки 1219–1222

```
1221 Возвращает CurrentItem < Instance.Items.Num() && !Instance.bFoundSingleResult && (Deadline < 0 || FPlatformTime::Seconds() < Deadline)
```

<a id="sym-1157265"></a>

## FEnvQueryInstance::FItemIterator::operator ++

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1224 · function

```
void FEnvQueryInstance::FItemIterator::operator ++()
```

AST · строки 1224–1232

```
1226 Вызывает StoreTestResult()
1227 Если (!Instance.bFoundSingleResult)
1229   Вызывает InitItemScore()
1230   Вызывает FConstItemIterator::operator++()
```

<a id="sym-1157266"></a>

## FEnvQueryInstance::FItemIterator::InitItemScore

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1246 · function

```
void FEnvQueryInstance::FItemIterator::InitItemScore()
```

AST · строки 1246–1253

```
1248 Записывает в NumPassedForItem значение 0
1249 Записывает в NumTestsForItem значение 0
1250 Записывает в ItemScore значение 0.0f
1251 Записывает в bPassed значение true
1252 Записывает в bForced значение false
```

<a id="sym-1157267"></a>

## FEnvQueryInstance::FItemIterator::HandleFailedTestResult

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1255 · prototype

```
void FEnvQueryInstance::FItemIterator::HandleFailedTestResult()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159723)

<a id="sym-1157268"></a>

## FEnvQueryInstance::FItemIterator::StoreTestResult

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1256 · prototype

```
void FEnvQueryInstance::FItemIterator::StoreTestResult()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159724)

<a id="sym-1157269"></a>

## FEnvQueryInstance::FItemIterator::SetScoreInternal

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1258 · function

```
void FEnvQueryInstance::FItemIterator::SetScoreInternal(float Score)
```

AST · строки 1258–1284

```
1260 Выбор ветви — switch (CachedScoreOp)
1262   Ветка EEnvTestScoreOperator::AverageScore
1263     Обновляет ItemScore операцией += с Score
1264     Выходит из ближайшего цикла или switch — break;
1266   Ветка EEnvTestScoreOperator::MinScore
1267     Если (!NumPassedForItem || ItemScore > Score)
1269       Записывает в ItemScore значение Score
1271     Выходит из ближайшего цикла или switch — break;
1273   Ветка EEnvTestScoreOperator::MaxScore
1274     Если (!NumPassedForItem || ItemScore < Score)
1276       Записывает в ItemScore значение Score
1278     Выходит из ближайшего цикла или switch — break;
1279   Ветка EEnvTestScoreOperator::Multiply
1281     Записывает в ItemScore значение (NumTestsForItem == 0) ? Score : (ItemScore * Score)
1282     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1157270"></a>

## FEnvQueryInstance::FItemIterator::CheckItemPassed

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1286 · function

```
void FEnvQueryInstance::FItemIterator::CheckItemPassed()
```

AST · строки 1286–1307

```
1288 Если (!bForced)
1290   Если (NumTestsForItem == 0)
1292     Записывает в bPassed значение false
1294   Иначе
1294     Если (!bIsFiltering)
1296       Записывает в bPassed значение true
1298     Иначе
1298       Если (CachedFilterOp == EEnvTestFilterOperator::AllPass)
1300         Записывает в bPassed значение bPassed && (NumPassedForItem == NumTestsForItem)
1302       Иначе
1304         Записывает в bPassed значение bPassed && (NumPassedForItem > 0)
```

<a id="sym-1157271"></a>

## FEnvQueryInstance::GetBoundingBox

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1324 · prototype

```
FBox FEnvQueryInstance::GetBoundingBox() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159737)

<a id="sym-1157272"></a>

## FEQSHelpers::FindNavigationDataForQuery

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1329 · prototype

```
const ANavigationData * FEQSHelpers::FindNavigationDataForQuery(FEnvQueryInstance & QueryInstance,TSubclassOf<UEnvQueryContext> NavDataOverrideContext=nullptr)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159887)

<a id="sym-1157273"></a>

## FAIDynamicParam::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1335 · prototype

```
FAIDynamicParam::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1157274"></a>

## FAIDynamicParam::FAIDynamicParam

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1353 · function

```
FAIDynamicParam::FAIDynamicParam()
```

AST · строки 1353–1359

```
1355 Записывает в ParamType значение EAIParamType::Float
1356 Записывает в Value значение 0.f
1357 Вызывает BBKey.AllowNoneAsValue(true)
1358 Записывает в bAllowBBKey значение true
```

<a id="sym-1157275"></a>

## FAIDynamicParam::ConfigureBBKey

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1361 · prototype

```
void FAIDynamicParam::ConfigureBBKey(UObject & QueryOwner)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159891)

<a id="sym-1157276"></a>

## FAIDynamicParam::GenerateConfigurableParamsFromNamedValues

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1363 · prototype

```
void FAIDynamicParam::GenerateConfigurableParamsFromNamedValues(UObject & QueryOwner,TArray<FAIDynamicParam> & OutQueryConfig,TArray<FEnvNamedValue> & InQueryParams)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159892)

<a id="sym-1157277"></a>

## FEQSParametrizedQueryExecutionRequest::FEQSParametrizedQueryExecutionRequest

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1371 · prototype

```
GENERATED_USTRUCT_BODY () FEQSParametrizedQueryExecutionRequest::FEQSParametrizedQueryExecutionRequest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1157278"></a>

## FEQSParametrizedQueryExecutionRequest::InitForOwnerAndBlackboard

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1392 · prototype

```
void FEQSParametrizedQueryExecutionRequest::InitForOwnerAndBlackboard(UObject & Owner,UBlackboardData * BBAsset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159894)

<a id="sym-1157279"></a>

## FEQSParametrizedQueryExecutionRequest::IsValid

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1394 · function

```
bool FEQSParametrizedQueryExecutionRequest::IsValid() const
```

AST · строки 1394–1394

```
1394 Возвращает bInitialized
```

<a id="sym-1157280"></a>

## FEQSParametrizedQueryExecutionRequest::Execute

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1396 · prototype

```
int32 FEQSParametrizedQueryExecutionRequest::Execute(UObject & QueryOwner,const UBlackboardComponent * BlackboardComponent,FQueryFinishedSignature & QueryFinishedDelegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159895)

<a id="sym-1157281"></a>

## FEQSParametrizedQueryExecutionRequest::PostEditChangeProperty

Source/Runtime/AIModule/Classes/EnvironmentQuery/EnvQueryTypes.h, строка 1399 · prototype

```
void FEQSParametrizedQueryExecutionRequest::PostEditChangeProperty(UObject & Owner,struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159896)

<a id="sym-1157282"></a>

## UEnvQueryGenerator_ActorsOfClass::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_ActorsOfClass.h, строка 36 · prototype

```
void UEnvQueryGenerator_ActorsOfClass::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159903)

<a id="sym-1157283"></a>

## UEnvQueryGenerator_ActorsOfClass::ProcessItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_ActorsOfClass.h, строка 37 · function

```
void UEnvQueryGenerator_ActorsOfClass::ProcessItems(FEnvQueryInstance & QueryInstance,TArray<AActor * > & MatchingActors) const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1157284"></a>

## UEnvQueryGenerator_ActorsOfClass::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_ActorsOfClass.h, строка 39 · prototype

```
FText UEnvQueryGenerator_ActorsOfClass::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159904)

<a id="sym-1157285"></a>

## UEnvQueryGenerator_ActorsOfClass::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_ActorsOfClass.h, строка 40 · prototype

```
FText UEnvQueryGenerator_ActorsOfClass::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159905)

<a id="sym-1157286"></a>

## UEnvQueryGenerator_BlueprintBase::PostInitProperties

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 35 · prototype

```
void UEnvQueryGenerator_BlueprintBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159908)

<a id="sym-1157287"></a>

## UEnvQueryGenerator_BlueprintBase::GetWorld

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 36 · prototype

```
UWorld * UEnvQueryGenerator_BlueprintBase::GetWorld() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159909)

<a id="sym-1157288"></a>

## UEnvQueryGenerator_BlueprintBase::DoItemGeneration

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 39 · prototype

```
void UEnvQueryGenerator_BlueprintBase::DoItemGeneration(const TArray<FVector> & ContextLocations) const
```

Явное объявление · строки 39–39

```
39 Объявляет событие UEnvQueryGenerator_BlueprintBase::DoItemGeneration для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1157289"></a>

## UEnvQueryGenerator_BlueprintBase::DoItemGenerationFromActors

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 42 · prototype

```
void UEnvQueryGenerator_BlueprintBase::DoItemGenerationFromActors(const TArray<AActor * > & ContextActors) const
```

Явное объявление · строки 42–42

```
42 Объявляет событие UEnvQueryGenerator_BlueprintBase::DoItemGenerationFromActors для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1157290"></a>

## UEnvQueryGenerator_BlueprintBase::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 44 · prototype

```
void UEnvQueryGenerator_BlueprintBase::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159910)

<a id="sym-1157291"></a>

## UEnvQueryGenerator_BlueprintBase::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 46 · prototype

```
FText UEnvQueryGenerator_BlueprintBase::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159914)

<a id="sym-1157292"></a>

## UEnvQueryGenerator_BlueprintBase::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 47 · prototype

```
FText UEnvQueryGenerator_BlueprintBase::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159915)

<a id="sym-1157293"></a>

## UEnvQueryGenerator_BlueprintBase::AddGeneratedVector

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 50 · prototype

```
void UEnvQueryGenerator_BlueprintBase::AddGeneratedVector(FVector GeneratedVector) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159911)

<a id="sym-1157294"></a>

## UEnvQueryGenerator_BlueprintBase::AddGeneratedActor

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 53 · prototype

```
void UEnvQueryGenerator_BlueprintBase::AddGeneratedActor(AActor * GeneratedActor) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159912)

<a id="sym-1157295"></a>

## UEnvQueryGenerator_BlueprintBase::GetQuerier

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_BlueprintBase.h, строка 56 · prototype

```
UObject * UEnvQueryGenerator_BlueprintBase::GetQuerier() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159913)

<a id="sym-1157296"></a>

## UEnvQueryGenerator_Composite::VerifyItemTypes

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Composite.h, строка 40 · prototype

```
void UEnvQueryGenerator_Composite::VerifyItemTypes()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159920)

<a id="sym-1157297"></a>

## UEnvQueryGenerator_Composite::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Composite.h, строка 43 · prototype

```
void UEnvQueryGenerator_Composite::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159917)

<a id="sym-1157298"></a>

## UEnvQueryGenerator_Composite::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Composite.h, строка 44 · prototype

```
FText UEnvQueryGenerator_Composite::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159918)

<a id="sym-1157299"></a>

## UEnvQueryGenerator_Composite::IsValidGenerator

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Composite.h, строка 45 · prototype

```
bool UEnvQueryGenerator_Composite::IsValidGenerator() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159919)

<a id="sym-1157300"></a>

## UEnvQueryGenerator_Cone::UEnvQueryGenerator_Cone

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.h, строка 19 · prototype

```
UEnvQueryGenerator_Cone::UEnvQueryGenerator_Cone(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159921)

<a id="sym-1157301"></a>

## UEnvQueryGenerator_Cone::BindDataToDataProviders

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.h, строка 24 · prototype

```
void UEnvQueryGenerator_Cone::BindDataToDataProviders(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159922)

Комментарий исходника

```
Binds data to data providers 
 @param QueryInstance - the instance of the query
```

<a id="sym-1157302"></a>

## UEnvQueryGenerator_Cone::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.h, строка 26 · prototype

```
void UEnvQueryGenerator_Cone::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159923)

<a id="sym-1157303"></a>

## UEnvQueryGenerator_Cone::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.h, строка 29 · prototype

```
FText UEnvQueryGenerator_Cone::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159924)

Комментарий исходника

```
Returns the title of the generator on the corresponding node in the EQS Editor window
```

<a id="sym-1157304"></a>

## UEnvQueryGenerator_Cone::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Cone.h, строка 32 · prototype

```
FText UEnvQueryGenerator_Cone::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159925)

Комментарий исходника

```
Returns the details of the generator on the corresponding node in the EQS Editor window
```

<a id="sym-1157305"></a>

## UEnvQueryGenerator_CurrentLocation::UEnvQueryGenerator_CurrentLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_CurrentLocation.h, строка 26 · prototype

```
UEnvQueryGenerator_CurrentLocation::UEnvQueryGenerator_CurrentLocation(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159926)

<a id="sym-1157306"></a>

## UEnvQueryGenerator_CurrentLocation::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_CurrentLocation.h, строка 28 · prototype

```
void UEnvQueryGenerator_CurrentLocation::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159927)

<a id="sym-1157307"></a>

## UEnvQueryGenerator_CurrentLocation::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_CurrentLocation.h, строка 30 · prototype

```
FText UEnvQueryGenerator_CurrentLocation::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159928)

<a id="sym-1157308"></a>

## UEnvQueryGenerator_CurrentLocation::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_CurrentLocation.h, строка 31 · prototype

```
FText UEnvQueryGenerator_CurrentLocation::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159929)

<a id="sym-1157309"></a>

## UEnvQueryGenerator_Donut::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.h, строка 62 · prototype

```
void UEnvQueryGenerator_Donut::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159933)

<a id="sym-1157310"></a>

## UEnvQueryGenerator_Donut::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.h, строка 64 · prototype

```
FText UEnvQueryGenerator_Donut::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159935)

<a id="sym-1157311"></a>

## UEnvQueryGenerator_Donut::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.h, строка 65 · prototype

```
FText UEnvQueryGenerator_Donut::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159936)

<a id="sym-1157312"></a>

## UEnvQueryGenerator_Donut::PostEditChangeProperty

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.h, строка 68 · prototype

```
void UEnvQueryGenerator_Donut::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159937)

<a id="sym-1157313"></a>

## UEnvQueryGenerator_Donut::GetArcBisectorAngle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.h, строка 72 · prototype

```
FVector::FReal UEnvQueryGenerator_Donut::GetArcBisectorAngle(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159931)

<a id="sym-1157314"></a>

## UEnvQueryGenerator_Donut::IsAngleAllowed

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.h, строка 73 · prototype

```
bool UEnvQueryGenerator_Donut::IsAngleAllowed(FVector::FReal TestAngleRad,FVector::FReal BisectAngleDeg,FVector::FReal AngleRangeDeg,bool bConstrainAngle) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159932)

<a id="sym-1157315"></a>

## UEnvQueryGenerator_Donut::GenerateDonutNavPoints

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_Donut.h, строка 74 · prototype

```
bool UEnvQueryGenerator_Donut::GenerateDonutNavPoints(const TArray<FVector> & CenterPoints,TArray<FNavLocation> & Points,FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159934)

<a id="sym-1157316"></a>

## UEnvQueryGenerator_OnCircle::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.h, строка 75 · prototype

```
void UEnvQueryGenerator_OnCircle::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159939)

<a id="sym-1157317"></a>

## UEnvQueryGenerator_OnCircle::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.h, строка 77 · prototype

```
void UEnvQueryGenerator_OnCircle::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159941)

<a id="sym-1157318"></a>

## UEnvQueryGenerator_OnCircle::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.h, строка 79 · prototype

```
FText UEnvQueryGenerator_OnCircle::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159944)

<a id="sym-1157319"></a>

## UEnvQueryGenerator_OnCircle::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.h, строка 80 · prototype

```
FText UEnvQueryGenerator_OnCircle::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159945)

<a id="sym-1157320"></a>

## UEnvQueryGenerator_OnCircle::PostEditChangeProperty

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.h, строка 83 · prototype

```
void UEnvQueryGenerator_OnCircle::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159946)

<a id="sym-1157321"></a>

## UEnvQueryGenerator_OnCircle::CalcDirection

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.h, строка 87 · prototype

```
FVector UEnvQueryGenerator_OnCircle::CalcDirection(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159940)

<a id="sym-1157322"></a>

## UEnvQueryGenerator_OnCircle::GenerateItemsForCircle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.h, строка 89 · prototype

```
void UEnvQueryGenerator_OnCircle::GenerateItemsForCircle(uint8 * ContextRawData,UEnvQueryItemType * ContextItemType,const FVector & CenterLocation,const FVector & StartDirection,const TArray<AActor * > & IgnoredActors,int32 StepsCount,float AngleStep,FEnvQueryInstance & OutQueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159942)

<a id="sym-1157323"></a>

## UEnvQueryGenerator_OnCircle::AddItemDataForCircle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_OnCircle.h, строка 94 · prototype

```
void UEnvQueryGenerator_OnCircle::AddItemDataForCircle(uint8 * ContextRawData,UEnvQueryItemType * ContextItemType,const TArray<FNavLocation> & Locations,FEnvQueryInstance & OutQueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159943)

<a id="sym-1157324"></a>

## UEnvQueryGenerator_PathingGrid::ProjectAndFilterNavPoints

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_PathingGrid.h, строка 35 · prototype

```
void UEnvQueryGenerator_PathingGrid::ProjectAndFilterNavPoints(TArray<FNavLocation> & Points,FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159949)

<a id="sym-1157325"></a>

## UEnvQueryGenerator_PerceivedActors::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_PerceivedActors.h, строка 42 · prototype

```
void UEnvQueryGenerator_PerceivedActors::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159952)

<a id="sym-1157326"></a>

## UEnvQueryGenerator_PerceivedActors::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_PerceivedActors.h, строка 44 · prototype

```
FText UEnvQueryGenerator_PerceivedActors::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159953)

<a id="sym-1157327"></a>

## UEnvQueryGenerator_PerceivedActors::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_PerceivedActors.h, строка 45 · prototype

```
FText UEnvQueryGenerator_PerceivedActors::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159954)

<a id="sym-1157328"></a>

## UEnvQueryGenerator_ProjectedPoints::FSortByHeight::FSortByHeight

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_ProjectedPoints.h, строка 38 · function

```
UEnvQueryGenerator_ProjectedPoints::FSortByHeight::FSortByHeight(const FVector & OriginalPt)
```

AST · строки 38–38

```
38 Инициализирует — : OriginalZ(OriginalPt.Z)
38 Пустое тело функции.
```

<a id="sym-1157329"></a>

## UEnvQueryGenerator_ProjectedPoints::FSortByHeight::operator ()

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_ProjectedPoints.h, строка 40 · function

```
bool UEnvQueryGenerator_ProjectedPoints::FSortByHeight::operator ()(const FNavLocation & A,const FNavLocation & B) const
```

AST · строки 40–43

```
42 Возвращает FMath::Abs(A.Location.Z - OriginalZ) < FMath::Abs(B.Location.Z - OriginalZ)
```

<a id="sym-1157330"></a>

## UEnvQueryGenerator_ProjectedPoints::ProjectAndFilterNavPoints

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_ProjectedPoints.h, строка 47 · prototype

```
void UEnvQueryGenerator_ProjectedPoints::ProjectAndFilterNavPoints(TArray<FNavLocation> & Points,FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159956)

Комментарий исходника

```
project all points in array and remove those outside navmesh
```

<a id="sym-1157331"></a>

## UEnvQueryGenerator_ProjectedPoints::StoreNavPoints

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_ProjectedPoints.h, строка 50 · prototype

```
void UEnvQueryGenerator_ProjectedPoints::StoreNavPoints(const TArray<FNavLocation> & Points,FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159957)

Комментарий исходника

```
store points as generator's result
```

<a id="sym-1157332"></a>

## UEnvQueryGenerator_ProjectedPoints::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_ProjectedPoints.h, строка 52 · prototype

```
void UEnvQueryGenerator_ProjectedPoints::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159958)

<a id="sym-1157333"></a>

## UEnvQueryGenerator_SimpleGrid::GenerateItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_SimpleGrid.h, строка 34 · prototype

```
void UEnvQueryGenerator_SimpleGrid::GenerateItems(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159960)

<a id="sym-1157334"></a>

## UEnvQueryGenerator_SimpleGrid::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_SimpleGrid.h, строка 36 · prototype

```
FText UEnvQueryGenerator_SimpleGrid::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159961)

<a id="sym-1157335"></a>

## UEnvQueryGenerator_SimpleGrid::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Generators/EnvQueryGenerator_SimpleGrid.h, строка 37 · prototype

```
FText UEnvQueryGenerator_SimpleGrid::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159962)

<a id="sym-1157336"></a>

## UEnvQueryItemType::UEnvQueryItemType

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType.h, строка 25 · prototype

```
UEnvQueryItemType::UEnvQueryItemType(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159963)

<a id="sym-1157337"></a>

## UEnvQueryItemType::GetValueSize

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType.h, строка 28 · function

```
uint16 UEnvQueryItemType::GetValueSize() const
```

AST · строки 28–28

```
28 Возвращает ValueSize
```

<a id="sym-1157338"></a>

## UEnvQueryItemType::AddBlackboardFilters

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType.h, строка 31 · prototype

```
void UEnvQueryItemType::AddBlackboardFilters(FBlackboardKeySelector & KeySelector,UObject * FilterOwner) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159965)

Комментарий исходника

```
add filters for blackboard key selector
```

<a id="sym-1157339"></a>

## UEnvQueryItemType::StoreInBlackboard

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType.h, строка 34 · prototype

```
bool UEnvQueryItemType::StoreInBlackboard(FBlackboardKeySelector & KeySelector,UBlackboardComponent * Blackboard,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159966)

Комментарий исходника

```
store value in blackboard entry
```

<a id="sym-1157340"></a>

## UEnvQueryItemType::FinishDestroy

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType.h, строка 37 · prototype

```
void UEnvQueryItemType::FinishDestroy()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159964)

Комментарий исходника

```
unregister from known types in EnvQueryManager
```

<a id="sym-1157341"></a>

## UEnvQueryItemType::GetDescription

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType.h, строка 40 · prototype

```
FString UEnvQueryItemType::GetDescription(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159967)

Комментарий исходника

```
describe item
```

<a id="sym-1157342"></a>

## UEnvQueryItemType::GetValueFromMemory

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType.h, строка 44 · function

```
const T & UEnvQueryItemType::GetValueFromMemory(const uint8 * MemoryBlock)
```

Границы Ctags · строки 44–47

```
46 Возвращает *((T*)MemoryBlock)
```

<a id="sym-1157343"></a>

## UEnvQueryItemType::SetValueInMemory

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType.h, строка 56 · function

```
void UEnvQueryItemType::SetValueInMemory(uint8 * MemoryBlock,const T & Value)
```

AST · строки 56–59

```
58 Записывает в *((T*)MemoryBlock) значение Value
```

<a id="sym-1157344"></a>

## UEnvQueryItemType_Actor::UEnvQueryItemType_Actor

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 22 · prototype

```
UEnvQueryItemType_Actor::UEnvQueryItemType_Actor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159968)

<a id="sym-1157345"></a>

## UEnvQueryItemType_Actor::GetValue

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 24 · prototype

```
AActor * UEnvQueryItemType_Actor::GetValue(const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159969)

<a id="sym-1157346"></a>

## UEnvQueryItemType_Actor::SetValue

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 25 · prototype

```
void UEnvQueryItemType_Actor::SetValue(uint8 * RawData,const FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159970)

<a id="sym-1157347"></a>

## UEnvQueryItemType_Actor::SetContextHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 27 · prototype

```
void UEnvQueryItemType_Actor::SetContextHelper(FEnvQueryContextData & ContextData,const AActor * SingleActor)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159974)

<a id="sym-1157348"></a>

## UEnvQueryItemType_Actor::SetContextHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 28 · prototype

```
void UEnvQueryItemType_Actor::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<const AActor * > & MultipleActors)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159975)

<a id="sym-1157349"></a>

## UEnvQueryItemType_Actor::SetContextHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 29 · prototype

```
void UEnvQueryItemType_Actor::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<AActor * > & MultipleActors)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159976)

<a id="sym-1157350"></a>

## UEnvQueryItemType_Actor::AddEditorSelectedActors

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 32 · prototype

```
void UEnvQueryItemType_Actor::AddEditorSelectedActors(FEnvQueryContextData & ContextData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159977)

Комментарий исходника

```
In editor, outside a PIE session, will add all currently selected actors to the context data.
```

<a id="sym-1157351"></a>

## UEnvQueryItemType_Actor::GetItemLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 34 · prototype

```
FVector UEnvQueryItemType_Actor::GetItemLocation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159971)

<a id="sym-1157352"></a>

## UEnvQueryItemType_Actor::GetItemRotation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 35 · prototype

```
FRotator UEnvQueryItemType_Actor::GetItemRotation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159972)

<a id="sym-1157353"></a>

## UEnvQueryItemType_Actor::GetActor

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Actor.h, строка 36 · prototype

```
AActor * UEnvQueryItemType_Actor::GetActor(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159973)

<a id="sym-1157354"></a>

## UEnvQueryItemType_ActorBase::GetActor

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_ActorBase.h, строка 20 · prototype

```
AActor * UEnvQueryItemType_ActorBase::GetActor(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159981)

<a id="sym-1157355"></a>

## UEnvQueryItemType_ActorBase::AddBlackboardFilters

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_ActorBase.h, строка 22 · prototype

```
void UEnvQueryItemType_ActorBase::AddBlackboardFilters(FBlackboardKeySelector & KeySelector,UObject * FilterOwner) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159978)

<a id="sym-1157356"></a>

## UEnvQueryItemType_ActorBase::StoreInBlackboard

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_ActorBase.h, строка 23 · prototype

```
bool UEnvQueryItemType_ActorBase::StoreInBlackboard(FBlackboardKeySelector & KeySelector,UBlackboardComponent * Blackboard,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159979)

<a id="sym-1157357"></a>

## UEnvQueryItemType_ActorBase::GetDescription

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_ActorBase.h, строка 24 · prototype

```
FString UEnvQueryItemType_ActorBase::GetDescription(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159980)

<a id="sym-1157358"></a>

## UEnvQueryItemType_Direction::UEnvQueryItemType_Direction

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 20 · prototype

```
UEnvQueryItemType_Direction::UEnvQueryItemType_Direction(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159982)

<a id="sym-1157359"></a>

## UEnvQueryItemType_Direction::GetValue

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 22 · prototype

```
FVector UEnvQueryItemType_Direction::GetValue(const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159983)

<a id="sym-1157360"></a>

## UEnvQueryItemType_Direction::SetValue

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 23 · prototype

```
void UEnvQueryItemType_Direction::SetValue(uint8 * RawData,const FVector & Value)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159984)

<a id="sym-1157361"></a>

## UEnvQueryItemType_Direction::GetValueRot

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 25 · prototype

```
FRotator UEnvQueryItemType_Direction::GetValueRot(const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159985)

<a id="sym-1157362"></a>

## UEnvQueryItemType_Direction::SetValueRot

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 26 · prototype

```
void UEnvQueryItemType_Direction::SetValueRot(uint8 * RawData,const FRotator & Value)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159986)

<a id="sym-1157363"></a>

## UEnvQueryItemType_Direction::SetContextHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 28 · prototype

```
void UEnvQueryItemType_Direction::SetContextHelper(FEnvQueryContextData & ContextData,const FVector & SingleDirection)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159989)

<a id="sym-1157364"></a>

## UEnvQueryItemType_Direction::SetContextHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 29 · prototype

```
void UEnvQueryItemType_Direction::SetContextHelper(FEnvQueryContextData & ContextData,const FRotator & SingleRotation)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159990)

<a id="sym-1157365"></a>

## UEnvQueryItemType_Direction::SetContextHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 30 · prototype

```
void UEnvQueryItemType_Direction::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<FVector> & MultipleDirections)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159991)

<a id="sym-1157366"></a>

## UEnvQueryItemType_Direction::SetContextHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 31 · prototype

```
void UEnvQueryItemType_Direction::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<FRotator> & MultipleRotations)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159992)

<a id="sym-1157367"></a>

## UEnvQueryItemType_Direction::GetItemRotation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 33 · prototype

```
FRotator UEnvQueryItemType_Direction::GetItemRotation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159987)

<a id="sym-1157368"></a>

## UEnvQueryItemType_Direction::GetDescription

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Direction.h, строка 34 · prototype

```
FString UEnvQueryItemType_Direction::GetDescription(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159988)

<a id="sym-1157369"></a>

## UEnvQueryItemType_Point::UEnvQueryItemType_Point

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Point.h, строка 20 · prototype

```
UEnvQueryItemType_Point::UEnvQueryItemType_Point(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159994)

<a id="sym-1157370"></a>

## UEnvQueryItemType_Point::GetValue

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Point.h, строка 22 · prototype

```
FNavLocation UEnvQueryItemType_Point::GetValue(const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159995)

<a id="sym-1157371"></a>

## UEnvQueryItemType_Point::SetValue

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Point.h, строка 23 · prototype

```
void UEnvQueryItemType_Point::SetValue(uint8 * RawData,const FNavLocation & Value)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159996)

<a id="sym-1157372"></a>

## UEnvQueryItemType_Point::SetContextHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Point.h, строка 25 · prototype

```
void UEnvQueryItemType_Point::SetContextHelper(FEnvQueryContextData & ContextData,const FVector & SinglePoint)
```

[Разбор связанной реализации](symbols-1160.md#sym-1160000)

<a id="sym-1157373"></a>

## UEnvQueryItemType_Point::SetContextHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Point.h, строка 26 · prototype

```
void UEnvQueryItemType_Point::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<FVector> & MultiplePoints)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160001)

<a id="sym-1157374"></a>

## UEnvQueryItemType_Point::GetItemLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Point.h, строка 28 · prototype

```
FVector UEnvQueryItemType_Point::GetItemLocation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159997)

<a id="sym-1157375"></a>

## UEnvQueryItemType_Point::GetItemNavLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Point.h, строка 29 · prototype

```
FNavLocation UEnvQueryItemType_Point::GetItemNavLocation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159998)

<a id="sym-1157376"></a>

## UEnvQueryItemType_Point::SetItemNavLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Point.h, строка 32 · prototype

```
void UEnvQueryItemType_Point::SetItemNavLocation(uint8 * RawData,const FNavLocation & Value) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159999)

Комментарий исходника

```
Update location data in existing item
```

<a id="sym-1157377"></a>

## FEnvQueryInstance::AddItemData

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_Point.h, строка 37 · prototype

```
void FEnvQueryInstance::AddItemData(FVector ItemValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159993)

Комментарий исходника

```
a specialization to support saving locations with navigation data already gathered
```

<a id="sym-1157378"></a>

## UEnvQueryItemType_VectorBase::GetItemLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.h, строка 19 · prototype

```
FVector UEnvQueryItemType_VectorBase::GetItemLocation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160005)

<a id="sym-1157379"></a>

## UEnvQueryItemType_VectorBase::GetItemRotation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.h, строка 20 · prototype

```
FRotator UEnvQueryItemType_VectorBase::GetItemRotation(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160006)

<a id="sym-1157380"></a>

## UEnvQueryItemType_VectorBase::AddBlackboardFilters

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.h, строка 22 · prototype

```
void UEnvQueryItemType_VectorBase::AddBlackboardFilters(FBlackboardKeySelector & KeySelector,UObject * FilterOwner) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160002)

<a id="sym-1157381"></a>

## UEnvQueryItemType_VectorBase::StoreInBlackboard

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.h, строка 23 · prototype

```
bool UEnvQueryItemType_VectorBase::StoreInBlackboard(FBlackboardKeySelector & KeySelector,UBlackboardComponent * Blackboard,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160003)

<a id="sym-1157382"></a>

## UEnvQueryItemType_VectorBase::GetDescription

Source/Runtime/AIModule/Classes/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.h, строка 24 · prototype

```
FString UEnvQueryItemType_VectorBase::GetDescription(const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160004)

<a id="sym-1157383"></a>

## UEnvQueryTest_Distance::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Distance.h, строка 37 · prototype

```
void UEnvQueryTest_Distance::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160014)

<a id="sym-1157384"></a>

## UEnvQueryTest_Distance::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Distance.h, строка 39 · prototype

```
FText UEnvQueryTest_Distance::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160015)

<a id="sym-1157385"></a>

## UEnvQueryTest_Distance::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Distance.h, строка 40 · prototype

```
FText UEnvQueryTest_Distance::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160016)

<a id="sym-1157386"></a>

## UEnvQueryTest_Dot::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Dot.h, строка 45 · prototype

```
void UEnvQueryTest_Dot::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160018)

<a id="sym-1157387"></a>

## UEnvQueryTest_Dot::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Dot.h, строка 47 · prototype

```
FText UEnvQueryTest_Dot::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160023)

<a id="sym-1157388"></a>

## UEnvQueryTest_Dot::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Dot.h, строка 48 · prototype

```
FText UEnvQueryTest_Dot::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160024)

<a id="sym-1157389"></a>

## UEnvQueryTest_Dot::GatherLineDirections

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Dot.h, строка 51 · prototype

```
void UEnvQueryTest_Dot::GatherLineDirections(TArray<FVector> & Directions,FEnvQueryInstance & QueryInstance,const FVector & ItemLocation,TSubclassOf<UEnvQueryContext> LineFrom,TSubclassOf<UEnvQueryContext> LineTo) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160019)

Комментарий исходника

```
helper function: gather directions from context pairs
```

<a id="sym-1157390"></a>

## UEnvQueryTest_Dot::GatherLineDirections

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Dot.h, строка 55 · prototype

```
void UEnvQueryTest_Dot::GatherLineDirections(TArray<FVector> & Directions,FEnvQueryInstance & QueryInstance,const FRotator & ItemRotation,TSubclassOf<UEnvQueryContext> LineDirection) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160020)

Комментарий исходника

```
helper function: gather directions from context
```

<a id="sym-1157391"></a>

## UEnvQueryTest_Dot::GatherLineDirections

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Dot.h, строка 59 · prototype

```
void UEnvQueryTest_Dot::GatherLineDirections(TArray<FVector> & Directions,FEnvQueryInstance & QueryInstance,TSubclassOf<UEnvQueryContext> LineFrom,TSubclassOf<UEnvQueryContext> LineTo,TSubclassOf<UEnvQueryContext> LineDirection,bool bUseDirectionContext,const FVector & ItemLocation=FVector::ZeroVector,const FRotator & ItemRotation=FRotator::ZeroRotator) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160021)

Комментарий исходника

```
helper function: gather directions from proper contexts
```

<a id="sym-1157392"></a>

## UEnvQueryTest_Dot::RequiresPerItemUpdates

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Dot.h, строка 64 · prototype

```
bool UEnvQueryTest_Dot::RequiresPerItemUpdates(TSubclassOf<UEnvQueryContext> LineFrom,TSubclassOf<UEnvQueryContext> LineTo,TSubclassOf<UEnvQueryContext> LineDirection,bool bUseDirectionContext) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160022)

Комментарий исходника

```
helper function: check if contexts are updated per item
```

<a id="sym-1157393"></a>

## UEnvQueryTest_GameplayTags::SetTagQueryToMatch

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.h, строка 29 · prototype

```
void UEnvQueryTest_GameplayTags::SetTagQueryToMatch(FGameplayTagQuery & GameplayTagQuery)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160031)

Комментарий исходника

```
@note Calling function only makes sense before first run of given query
by the EQS manager. The query gets preprocessed and cached then so the query 
value will get stored and calling this function will not change it (unless 
you call it on the cached test's instance, see UEnvQueryManager::CreateQueryInstance).
```

<a id="sym-1157394"></a>

## UEnvQueryTest_GameplayTags::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.h, строка 32 · prototype

```
void UEnvQueryTest_GameplayTags::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160029)

<a id="sym-1157395"></a>

## UEnvQueryTest_GameplayTags::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.h, строка 34 · prototype

```
FText UEnvQueryTest_GameplayTags::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160030)

<a id="sym-1157396"></a>

## UEnvQueryTest_GameplayTags::SatisfiesTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.h, строка 36 · prototype

```
bool UEnvQueryTest_GameplayTags::SatisfiesTest(const IGameplayTagAssetInterface * ItemGameplayTagAssetInterface) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160028)

<a id="sym-1157397"></a>

## UEnvQueryTest_GameplayTags::PreSave

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.h, строка 44 · prototype

```
void UEnvQueryTest_GameplayTags::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160026)

Комментарий исходника

```
Presave function. Gets called once before an object gets serialized for saving. This function is necessary
for save time computation as Serialize gets called three times per object from within SavePackage.

@warning: Objects created from within PreSave will NOT have PreSave called on them!!!
```

<a id="sym-1157398"></a>

## UEnvQueryTest_GameplayTags::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.h, строка 46 · prototype

```
void UEnvQueryTest_GameplayTags::PostLoad()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160027)

<a id="sym-1157399"></a>

## UEnvQueryTest_Overlap::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Overlap.h, строка 24 · prototype

```
void UEnvQueryTest_Overlap::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160033)

<a id="sym-1157400"></a>

## UEnvQueryTest_Overlap::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Overlap.h, строка 26 · prototype

```
FText UEnvQueryTest_Overlap::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160034)

<a id="sym-1157401"></a>

## UEnvQueryTest_Overlap::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Overlap.h, строка 27 · prototype

```
FText UEnvQueryTest_Overlap::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160035)

<a id="sym-1157402"></a>

## UEnvQueryTest_Overlap::RunOverlap

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Overlap.h, строка 31 · prototype

```
bool UEnvQueryTest_Overlap::RunOverlap(const FVector & ItemPos,const FCollisionShape & CollisionShape,const TArray<AActor * > & IgnoredActors,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160036)

<a id="sym-1157403"></a>

## UEnvQueryTest_Overlap::RunOverlapBlocking

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Overlap.h, строка 32 · prototype

```
bool UEnvQueryTest_Overlap::RunOverlapBlocking(const FVector & ItemPos,const FCollisionShape & CollisionShape,const TArray<AActor * > & IgnoredActors,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160037)

<a id="sym-1157404"></a>

## UEnvQueryTest_Pathfinding::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 58 · prototype

```
void UEnvQueryTest_Pathfinding::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160039)

<a id="sym-1157405"></a>

## UEnvQueryTest_Pathfinding::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 60 · prototype

```
FText UEnvQueryTest_Pathfinding::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160040)

<a id="sym-1157406"></a>

## UEnvQueryTest_Pathfinding::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 61 · prototype

```
FText UEnvQueryTest_Pathfinding::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160041)

<a id="sym-1157407"></a>

## UEnvQueryTest_Pathfinding::PostEditChangeProperty

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 65 · prototype

```
void UEnvQueryTest_Pathfinding::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160042)

Комментарий исходника

```
update test properties after changing mode
```

<a id="sym-1157408"></a>

## UEnvQueryTest_Pathfinding::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 67 · prototype

```
void UEnvQueryTest_Pathfinding::PostLoad()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160043)

<a id="sym-1157409"></a>

## UEnvQueryTest_Pathfinding::DECLARE_DELEGATE_RetVal_SevenParams

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 71 · prototype

```
UEnvQueryTest_Pathfinding::DECLARE_DELEGATE_RetVal_SevenParams(bool,FTestPathSignature,const FVector &,const FVector &,EPathFindingMode::Type,const ANavigationData &,UNavigationSystemV1 &,FSharedConstNavQueryFilter,const UObject *)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTestPathSignature,const FVector &,const FVector &,EPathFindingMode::Type,const ANavigationData &,UNavigationSystemV1 &,FSharedConstNavQueryFilter,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:108  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type, Param7Type))
```

<a id="sym-1157410"></a>

## UEnvQueryTest_Pathfinding::DECLARE_DELEGATE_RetVal_SevenParams

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 72 · prototype

```
UEnvQueryTest_Pathfinding::DECLARE_DELEGATE_RetVal_SevenParams(float,FFindPathSignature,const FVector &,const FVector &,EPathFindingMode::Type,const ANavigationData &,UNavigationSystemV1 &,FSharedConstNavQueryFilter,const UObject *)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FFindPathSignature,const FVector &,const FVector &,EPathFindingMode::Type,const ANavigationData &,UNavigationSystemV1 &,FSharedConstNavQueryFilter,const UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:108  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type, Param7Type))
```

<a id="sym-1157411"></a>

## UEnvQueryTest_Pathfinding::TestPathFrom

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 74 · prototype

```
bool UEnvQueryTest_Pathfinding::TestPathFrom(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160044)

<a id="sym-1157412"></a>

## UEnvQueryTest_Pathfinding::TestPathTo

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 75 · prototype

```
bool UEnvQueryTest_Pathfinding::TestPathTo(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160045)

<a id="sym-1157413"></a>

## UEnvQueryTest_Pathfinding::FindPathCostFrom

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 76 · prototype

```
float UEnvQueryTest_Pathfinding::FindPathCostFrom(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160046)

<a id="sym-1157414"></a>

## UEnvQueryTest_Pathfinding::FindPathCostTo

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 77 · prototype

```
float UEnvQueryTest_Pathfinding::FindPathCostTo(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160047)

<a id="sym-1157415"></a>

## UEnvQueryTest_Pathfinding::FindPathLengthFrom

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 78 · prototype

```
float UEnvQueryTest_Pathfinding::FindPathLengthFrom(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160048)

<a id="sym-1157416"></a>

## UEnvQueryTest_Pathfinding::FindPathLengthTo

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 79 · prototype

```
float UEnvQueryTest_Pathfinding::FindPathLengthTo(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160049)

<a id="sym-1157417"></a>

## UEnvQueryTest_Pathfinding::FindNavigationData

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 82 · prototype

```
ANavigationData * UEnvQueryTest_Pathfinding::FindNavigationData(UNavigationSystemV1 & NavSys,UObject * Owner) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160050)

<a id="sym-1157418"></a>

## UEnvQueryTest_Pathfinding::GetNavFilterClass

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.h, строка 84 · prototype

```
TSubclassOf<UNavigationQueryFilter> UEnvQueryTest_Pathfinding::GetNavFilterClass(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160051)

<a id="sym-1157419"></a>

## UEnvQueryTest_PathfindingBatch::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_PathfindingBatch.h, строка 20 · prototype

```
void UEnvQueryTest_PathfindingBatch::RunTest(FEnvQueryInstance & QueryInstance) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1161.md#sym-1160056) · [вариант 2](symbols-1161.md#sym-1160057)

<a id="sym-1157420"></a>

## UEnvQueryTest_PathfindingBatch::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_PathfindingBatch.h, строка 21 · prototype

```
FText UEnvQueryTest_PathfindingBatch::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160058)

<a id="sym-1157421"></a>

## UEnvQueryTest_Project::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Project.h, строка 26 · prototype

```
void UEnvQueryTest_Project::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160060)

<a id="sym-1157422"></a>

## UEnvQueryTest_Project::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Project.h, строка 27 · prototype

```
FText UEnvQueryTest_Project::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160061)

<a id="sym-1157423"></a>

## UEnvQueryTest_Random::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Random.h, строка 16 · prototype

```
void UEnvQueryTest_Random::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160063)

<a id="sym-1157424"></a>

## UEnvQueryTest_Random::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Random.h, строка 18 · prototype

```
FText UEnvQueryTest_Random::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160064)

<a id="sym-1157425"></a>

## UEnvQueryTest_Trace::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 42 · prototype

```
void UEnvQueryTest_Trace::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160069)

<a id="sym-1157426"></a>

## UEnvQueryTest_Trace::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 44 · prototype

```
FText UEnvQueryTest_Trace::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160071)

<a id="sym-1157427"></a>

## UEnvQueryTest_Trace::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 45 · prototype

```
FText UEnvQueryTest_Trace::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160072)

<a id="sym-1157428"></a>

## UEnvQueryTest_Trace::PostLoad

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 47 · prototype

```
void UEnvQueryTest_Trace::PostLoad()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160070)

<a id="sym-1157429"></a>

## UEnvQueryTest_Trace::DECLARE_DELEGATE_RetVal_SevenParams

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 52 · prototype

```
UEnvQueryTest_Trace::DECLARE_DELEGATE_RetVal_SevenParams(bool,FRunTraceSignature,const FVector &,const FVector &,AActor *,UWorld *,enum ECollisionChannel,const FCollisionQueryParams &,const FVector &)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRunTraceSignature,const FVector &,const FVector &,AActor *,UWorld *,enum ECollisionChannel,const FCollisionQueryParams &,const FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:108  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type, Param7Type))
```

<a id="sym-1157430"></a>

## UEnvQueryTest_Trace::RunLineTraceTo

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 55 · prototype

```
bool UEnvQueryTest_Trace::RunLineTraceTo(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160073)

<a id="sym-1157431"></a>

## UEnvQueryTest_Trace::RunLineTraceFrom

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 57 · prototype

```
bool UEnvQueryTest_Trace::RunLineTraceFrom(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160074)

<a id="sym-1157432"></a>

## UEnvQueryTest_Trace::RunBoxTraceTo

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 59 · prototype

```
bool UEnvQueryTest_Trace::RunBoxTraceTo(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160075)

<a id="sym-1157433"></a>

## UEnvQueryTest_Trace::RunBoxTraceFrom

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 61 · prototype

```
bool UEnvQueryTest_Trace::RunBoxTraceFrom(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160076)

<a id="sym-1157434"></a>

## UEnvQueryTest_Trace::RunSphereTraceTo

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 63 · prototype

```
bool UEnvQueryTest_Trace::RunSphereTraceTo(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160077)

<a id="sym-1157435"></a>

## UEnvQueryTest_Trace::RunSphereTraceFrom

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 65 · prototype

```
bool UEnvQueryTest_Trace::RunSphereTraceFrom(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160078)

<a id="sym-1157436"></a>

## UEnvQueryTest_Trace::RunCapsuleTraceTo

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 67 · prototype

```
bool UEnvQueryTest_Trace::RunCapsuleTraceTo(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160079)

<a id="sym-1157437"></a>

## UEnvQueryTest_Trace::RunCapsuleTraceFrom

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Trace.h, строка 69 · prototype

```
bool UEnvQueryTest_Trace::RunCapsuleTraceFrom(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160080)

<a id="sym-1157438"></a>

## UEnvQueryTest_Volume::UEnvQueryTest_Volume

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Volume.h, строка 20 · prototype

```
UEnvQueryTest_Volume::UEnvQueryTest_Volume(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160081)

<a id="sym-1157439"></a>

## UEnvQueryTest_Volume::PostEditChangeProperty

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Volume.h, строка 22 · prototype

```
void UEnvQueryTest_Volume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160082)

<a id="sym-1157440"></a>

## UEnvQueryTest_Volume::RunTest

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Volume.h, строка 24 · prototype

```
void UEnvQueryTest_Volume::RunTest(FEnvQueryInstance & QueryInstance) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160083)

<a id="sym-1157441"></a>

## UEnvQueryTest_Volume::GetDescriptionTitle

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Volume.h, строка 26 · prototype

```
FText UEnvQueryTest_Volume::GetDescriptionTitle() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160087)

<a id="sym-1157442"></a>

## UEnvQueryTest_Volume::GetDescriptionDetails

Source/Runtime/AIModule/Classes/EnvironmentQuery/Tests/EnvQueryTest_Volume.h, строка 27 · prototype

```
FText UEnvQueryTest_Volume::GetDescriptionDetails() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160088)

<a id="sym-1157443"></a>

## FGenericTeamId::FGenericTeamId

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 40 · function

```
FGenericTeamId::FGenericTeamId(uint8 InTeamID=NoTeamId)
```

AST · строки 40–41

```
40 Инициализирует — : TeamID(InTeamID)
41 Пустое тело функции.
```

<a id="sym-1157444"></a>

## FGenericTeamId::operator uint8

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 43 · function

```
FGenericTeamId::operator uint8() const
```

Границы Ctags · строки 43–43

```
43 Возвращает TeamID
```

<a id="sym-1157445"></a>

## FGenericTeamId::GetId

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 45 · function

```
uint8 FGenericTeamId::GetId() const
```

AST · строки 45–45

```
45 Возвращает TeamID
```

<a id="sym-1157446"></a>

## FGenericTeamId::GetTeamIdentifier

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 48 · prototype

```
FGenericTeamId FGenericTeamId::GetTeamIdentifier(const AActor * TeamMember)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158410)

<a id="sym-1157447"></a>

## FGenericTeamId::GetAttitude

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 49 · prototype

```
ETeamAttitude::Type FGenericTeamId::GetAttitude(const AActor * A,const AActor * B)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158412)

<a id="sym-1157448"></a>

## FGenericTeamId::GetAttitude

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 50 · function

```
ETeamAttitude::Type FGenericTeamId::GetAttitude(FGenericTeamId TeamA,FGenericTeamId TeamB)
```

AST · строки 50–53

```
52 Возвращает AttitudeSolverImpl ? (AttitudeSolverImpl)(TeamA, TeamB) : ETeamAttitude::Neutral
```

<a id="sym-1157449"></a>

## FGenericTeamId::SetAttitudeSolver

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 57 · prototype

```
void FGenericTeamId::SetAttitudeSolver(const FAttitudeSolverFunction & Solver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1157450"></a>

## FGenericTeamId::ResetAttitudeSolver

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 58 · prototype

```
void FGenericTeamId::ResetAttitudeSolver()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158414)

<a id="sym-1157451"></a>

## GetTypeHash

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 69 · function

```
uint32 GetTypeHash(const FGenericTeamId Value)
```

Возвращает результат Value.GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Value.GetId()
```

<a id="sym-1157452"></a>

## IGenericTeamAgentInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 83 · function

```
IGenericTeamAgentInterface::GENERATED_IINTERFACE_BODY()
```

Границы Ctags · строки 83–86

```
86 Пустое тело функции.
```

<a id="sym-1157453"></a>

## IGenericTeamAgentInterface::GetGenericTeamId

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 89 · function

```
FGenericTeamId IGenericTeamAgentInterface::GetGenericTeamId() const
```

AST · строки 89–89

```
89 Возвращает FGenericTeamId::NoTeam
```

<a id="sym-1157454"></a>

## IGenericTeamAgentInterface::GetTeamAttitudeTowards

Source/Runtime/AIModule/Classes/GenericTeamAgentInterface.h, строка 92 · function

```
ETeamAttitude::Type IGenericTeamAgentInterface::GetTeamAttitudeTowards(const AActor & Other) const
```

AST · строки 92–97

```
94 Объявляет — const IGenericTeamAgentInterface* OtherTeamAgent = Cast<const IGenericTeamAgentInterface>(&Other);
95 Возвращает OtherTeamAgent ? FGenericTeamId::GetAttitude(GetGenericTeamId(), OtherTeamAgent->GetGenericTeamId()) : ETeamAttitude::Neutral
```

<a id="sym-1157455"></a>

## AGridPathAIController::AGridPathAIController

Source/Runtime/AIModule/Classes/GridPathAIController.h, строка 13 · prototype

```
AGridPathAIController::AGridPathAIController(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160166)

<a id="sym-1157456"></a>

## ICrowdAgentInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/AIModule/Classes/Navigation/CrowdAgentInterface.h, строка 19 · function

```
ICrowdAgentInterface::GENERATED_IINTERFACE_BODY()
```

Границы Ctags · строки 19–22

```
22 Возвращает FAISystem::InvalidLocation
```

<a id="sym-1157457"></a>

## ICrowdAgentInterface::GetCrowdAgentVelocity

Source/Runtime/AIModule/Classes/Navigation/CrowdAgentInterface.h, строка 25 · function

```
FVector ICrowdAgentInterface::GetCrowdAgentVelocity() const
```

AST · строки 25–25

```
25 Возвращает FVector::ZeroVector
```

<a id="sym-1157458"></a>

## ICrowdAgentInterface::GetCrowdAgentCollisions

Source/Runtime/AIModule/Classes/Navigation/CrowdAgentInterface.h, строка 28 · function

```
void ICrowdAgentInterface::GetCrowdAgentCollisions(float & CylinderRadius,float & CylinderHalfHeight) const
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1157459"></a>

## ICrowdAgentInterface::GetCrowdAgentMaxSpeed

Source/Runtime/AIModule/Classes/Navigation/CrowdAgentInterface.h, строка 31 · function

```
float ICrowdAgentInterface::GetCrowdAgentMaxSpeed() const
```

AST · строки 31–31

```
31 Возвращает 0.0f
```

<a id="sym-1157460"></a>

## ICrowdAgentInterface::GetCrowdAgentAvoidanceGroup

Source/Runtime/AIModule/Classes/Navigation/CrowdAgentInterface.h, строка 34 · function

```
int32 ICrowdAgentInterface::GetCrowdAgentAvoidanceGroup() const
```

AST · строки 34–34

```
34 Возвращает 1
```

<a id="sym-1157461"></a>

## ICrowdAgentInterface::GetCrowdAgentGroupsToAvoid

Source/Runtime/AIModule/Classes/Navigation/CrowdAgentInterface.h, строка 37 · function

```
int32 ICrowdAgentInterface::GetCrowdAgentGroupsToAvoid() const
```

AST · строки 37–37

```
37 Возвращает MAX_int32
```

<a id="sym-1157462"></a>

## ICrowdAgentInterface::GetCrowdAgentGroupsToIgnore

Source/Runtime/AIModule/Classes/Navigation/CrowdAgentInterface.h, строка 40 · function

```
int32 ICrowdAgentInterface::GetCrowdAgentGroupsToIgnore() const
```

AST · строки 40–40

```
40 Возвращает 0
```

<a id="sym-1157463"></a>

## UCrowdFollowingComponent::BeginDestroy

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 42 · prototype

```
void UCrowdFollowingComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160207)

<a id="sym-1157464"></a>

## UCrowdFollowingComponent::GetCrowdAgentLocation

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 45 · prototype

```
FVector UCrowdFollowingComponent::GetCrowdAgentLocation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160170)

Комментарий исходника

```
ICrowdAgentInterface BEGIN
```

<a id="sym-1157465"></a>

## UCrowdFollowingComponent::GetCrowdAgentVelocity

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 46 · prototype

```
FVector UCrowdFollowingComponent::GetCrowdAgentVelocity() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160171)

<a id="sym-1157466"></a>

## UCrowdFollowingComponent::GetCrowdAgentCollisions

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 47 · prototype

```
void UCrowdFollowingComponent::GetCrowdAgentCollisions(float & CylinderRadius,float & CylinderHalfHeight) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160172)

<a id="sym-1157467"></a>

## UCrowdFollowingComponent::GetCrowdAgentMaxSpeed

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 48 · prototype

```
float UCrowdFollowingComponent::GetCrowdAgentMaxSpeed() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160173)

<a id="sym-1157468"></a>

## UCrowdFollowingComponent::GetCrowdAgentAvoidanceGroup

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 49 · prototype

```
int32 UCrowdFollowingComponent::GetCrowdAgentAvoidanceGroup() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160174)

<a id="sym-1157469"></a>

## UCrowdFollowingComponent::GetCrowdAgentGroupsToAvoid

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 50 · prototype

```
int32 UCrowdFollowingComponent::GetCrowdAgentGroupsToAvoid() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160175)

<a id="sym-1157470"></a>

## UCrowdFollowingComponent::GetCrowdAgentGroupsToIgnore

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 51 · prototype

```
int32 UCrowdFollowingComponent::GetCrowdAgentGroupsToIgnore() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160176)

<a id="sym-1157471"></a>

## UCrowdFollowingComponent::Initialize

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 55 · prototype

```
void UCrowdFollowingComponent::Initialize()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160205)

Комментарий исходника

```
PathFollowingComponent BEGIN
```

<a id="sym-1157472"></a>

## UCrowdFollowingComponent::Cleanup

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 56 · prototype

```
void UCrowdFollowingComponent::Cleanup()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160206)

<a id="sym-1157473"></a>

## UCrowdFollowingComponent::AbortMove

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 57 · prototype

```
void UCrowdFollowingComponent::AbortMove(const UObject & Instigator,FPathFollowingResultFlags::Type AbortFlags,FAIRequestID RequestID=FAIRequestID::CurrentRequest,EPathFollowingVelocityMode VelocityMode=EPathFollowingVelocityMode::Reset)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160208)

<a id="sym-1157474"></a>

## UCrowdFollowingComponent::PauseMove

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 58 · prototype

```
void UCrowdFollowingComponent::PauseMove(FAIRequestID RequestID=FAIRequestID::CurrentRequest,EPathFollowingVelocityMode VelocityMode=EPathFollowingVelocityMode::Reset)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160209)

<a id="sym-1157475"></a>

## UCrowdFollowingComponent::ResumeMove

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 59 · prototype

```
void UCrowdFollowingComponent::ResumeMove(FAIRequestID RequestID=FAIRequestID::CurrentRequest)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160210)

<a id="sym-1157476"></a>

## UCrowdFollowingComponent::GetMoveFocus

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 60 · prototype

```
FVector UCrowdFollowingComponent::GetMoveFocus(bool bAllowStrafe) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160227)

<a id="sym-1157477"></a>

## UCrowdFollowingComponent::OnLanded

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 61 · prototype

```
void UCrowdFollowingComponent::OnLanded()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160214)

<a id="sym-1157478"></a>

## UCrowdFollowingComponent::FinishUsingCustomLink

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 62 · prototype

```
void UCrowdFollowingComponent::FinishUsingCustomLink(INavLinkCustomInterface * CustomNavLink)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160215)

<a id="sym-1157479"></a>

## UCrowdFollowingComponent::OnPathFinished

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 63 · prototype

```
void UCrowdFollowingComponent::OnPathFinished(const FPathFollowingResult & Result)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160216)

<a id="sym-1157480"></a>

## UCrowdFollowingComponent::OnPathUpdated

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 64 · prototype

```
void UCrowdFollowingComponent::OnPathUpdated()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160217)

<a id="sym-1157481"></a>

## UCrowdFollowingComponent::OnPathfindingQuery

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 65 · prototype

```
void UCrowdFollowingComponent::OnPathfindingQuery(FPathFindingQuery & Query)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160218)

<a id="sym-1157482"></a>

## UCrowdFollowingComponent::GetCurrentPathElement

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 66 · function

```
int32 UCrowdFollowingComponent::GetCurrentPathElement() const
```

AST · строки 66–66

```
66 Возвращает LastPathPolyIndex
```

<a id="sym-1157483"></a>

## UCrowdFollowingComponent::OnNavigationInitDone

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 67 · prototype

```
void UCrowdFollowingComponent::OnNavigationInitDone()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160232)

<a id="sym-1157484"></a>

## UCrowdFollowingComponent::UpdateCrowdAgentParams

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 71 · prototype

```
void UCrowdFollowingComponent::UpdateCrowdAgentParams() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160198)

Комментарий исходника

```
update params in crowd manager
```

<a id="sym-1157485"></a>

## UCrowdFollowingComponent::ApplyCrowdAgentVelocity

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 74 · prototype

```
void UCrowdFollowingComponent::ApplyCrowdAgentVelocity(const FVector & NewVelocity,const FVector & DestPathCorner,bool bTraversingLink,bool bIsNearEndOfPath)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160202)

Комментарий исходника

```
pass agent velocity to movement component
```

<a id="sym-1157486"></a>

## UCrowdFollowingComponent::ApplyCrowdAgentPosition

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 77 · prototype

```
void UCrowdFollowingComponent::ApplyCrowdAgentPosition(const FVector & NewPosition)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160203)

Комментарий исходника

```
pass desired position to movement component (after resolving collisions between crowd agents)
```

<a id="sym-1157487"></a>

## UCrowdFollowingComponent::SuspendCrowdSteering

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 81 · prototype

```
void UCrowdFollowingComponent::SuspendCrowdSteering(bool bSuspend)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160197)

Комментарий исходника

```
main switch for crowd steering & avoidance
```

<a id="sym-1157488"></a>

## UCrowdFollowingComponent::SetCrowdSimulationState

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 84 · prototype

```
void UCrowdFollowingComponent::SetCrowdSimulationState(ECrowdSimulationState NewState)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160204)

Комментарий исходника

```
switch between crowd simulation and parent implementation (following path segments)
```

<a id="sym-1157489"></a>

## UCrowdFollowingComponent::OnNavNodeChanged

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 87 · prototype

```
void UCrowdFollowingComponent::OnNavNodeChanged(NavNodeRef NewPolyRef,NavNodeRef PrevPolyRef,int32 CorridorSize)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160228)

Комментарий исходника

```
called when agent moved to next nav node (poly)
```

<a id="sym-1157490"></a>

## UCrowdFollowingComponent::SetCrowdAnticipateTurns

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 89 · prototype

```
void UCrowdFollowingComponent::SetCrowdAnticipateTurns(bool bEnable,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160177)

<a id="sym-1157491"></a>

## UCrowdFollowingComponent::SetCrowdObstacleAvoidance

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 90 · prototype

```
void UCrowdFollowingComponent::SetCrowdObstacleAvoidance(bool bEnable,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160178)

<a id="sym-1157492"></a>

## UCrowdFollowingComponent::SetCrowdSeparation

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 91 · prototype

```
void UCrowdFollowingComponent::SetCrowdSeparation(bool bEnable,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160179)

<a id="sym-1157493"></a>

## UCrowdFollowingComponent::SetCrowdOptimizeVisibility

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 92 · prototype

```
void UCrowdFollowingComponent::SetCrowdOptimizeVisibility(bool bEnable,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160180)

<a id="sym-1157494"></a>

## UCrowdFollowingComponent::SetCrowdOptimizeTopology

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 93 · prototype

```
void UCrowdFollowingComponent::SetCrowdOptimizeTopology(bool bEnable,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160181)

<a id="sym-1157495"></a>

## UCrowdFollowingComponent::SetCrowdPathOffset

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 94 · prototype

```
void UCrowdFollowingComponent::SetCrowdPathOffset(bool bEnable,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160188)

<a id="sym-1157496"></a>

## UCrowdFollowingComponent::SetCrowdSlowdownAtGoal

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 95 · prototype

```
void UCrowdFollowingComponent::SetCrowdSlowdownAtGoal(bool bEnable,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160182)

<a id="sym-1157497"></a>

## UCrowdFollowingComponent::SetCrowdSeparationWeight

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 96 · prototype

```
void UCrowdFollowingComponent::SetCrowdSeparationWeight(float Weight,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160183)

<a id="sym-1157498"></a>

## UCrowdFollowingComponent::SetCrowdCollisionQueryRange

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 97 · prototype

```
void UCrowdFollowingComponent::SetCrowdCollisionQueryRange(float Range,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160184)

<a id="sym-1157499"></a>

## UCrowdFollowingComponent::SetCrowdPathOptimizationRange

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 98 · prototype

```
void UCrowdFollowingComponent::SetCrowdPathOptimizationRange(float Range,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160185)

<a id="sym-1157500"></a>

## UCrowdFollowingComponent::SetCrowdAvoidanceQuality

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 99 · prototype

```
void UCrowdFollowingComponent::SetCrowdAvoidanceQuality(ECrowdAvoidanceQuality::Type Quality,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160186)

<a id="sym-1157501"></a>

## UCrowdFollowingComponent::SetCrowdAvoidanceRangeMultiplier

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 100 · prototype

```
void UCrowdFollowingComponent::SetCrowdAvoidanceRangeMultiplier(float Multiplier,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160187)

<a id="sym-1157502"></a>

## UCrowdFollowingComponent::SetCrowdAffectFallingVelocity

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 101 · prototype

```
void UCrowdFollowingComponent::SetCrowdAffectFallingVelocity(bool bEnable)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160189)

<a id="sym-1157503"></a>

## UCrowdFollowingComponent::SetCrowdRotateToVelocity

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 102 · prototype

```
void UCrowdFollowingComponent::SetCrowdRotateToVelocity(bool bEnable)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160190)

<a id="sym-1157504"></a>

## UCrowdFollowingComponent::SetAvoidanceGroup

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 103 · prototype

```
void UCrowdFollowingComponent::SetAvoidanceGroup(int32 GroupFlags,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160191)

<a id="sym-1157505"></a>

## UCrowdFollowingComponent::SetGroupsToAvoid

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 104 · prototype

```
void UCrowdFollowingComponent::SetGroupsToAvoid(int32 GroupFlags,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160192)

<a id="sym-1157506"></a>

## UCrowdFollowingComponent::SetGroupsToIgnore

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 105 · prototype

```
void UCrowdFollowingComponent::SetGroupsToIgnore(int32 GroupFlags,bool bUpdateAgent=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160193)

<a id="sym-1157507"></a>

## UCrowdFollowingComponent::IsCrowdSimulationEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 107 · function

```
bool UCrowdFollowingComponent::IsCrowdSimulationEnabled() const
```

Результат определяет оператор == для левого операнда SimulationState и правого операнда ECrowdSimulationState::Enabled.

AST · строки 107–107

```
107 Возвращает SimulationState == ECrowdSimulationState::Enabled
```

<a id="sym-1157508"></a>

## UCrowdFollowingComponent::IsCrowdSimulatioSuspended

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 108 · function

```
bool UCrowdFollowingComponent::IsCrowdSimulatioSuspended() const
```

AST · строки 108–108

```
108 Возвращает bSuspendCrowdSimulation
```

<a id="sym-1157509"></a>

## UCrowdFollowingComponent::IsCrowdAnticipateTurnsEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 109 · function

```
bool UCrowdFollowingComponent::IsCrowdAnticipateTurnsEnabled() const
```

AST · строки 109–109

```
109 Возвращает bEnableAnticipateTurns
```

<a id="sym-1157510"></a>

## UCrowdFollowingComponent::IsCrowdObstacleAvoidanceEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 110 · function

```
bool UCrowdFollowingComponent::IsCrowdObstacleAvoidanceEnabled() const
```

AST · строки 110–110

```
110 Возвращает bEnableObstacleAvoidance
```

<a id="sym-1157511"></a>

## UCrowdFollowingComponent::IsCrowdSeparationEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 111 · function

```
bool UCrowdFollowingComponent::IsCrowdSeparationEnabled() const
```

AST · строки 111–111

```
111 Возвращает bEnableSeparation
```

<a id="sym-1157512"></a>

## UCrowdFollowingComponent::IsCrowdOptimizeVisibilityEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 112 · function

```
bool UCrowdFollowingComponent::IsCrowdOptimizeVisibilityEnabled() const
```

AST · строки 112–112

```
112 Возвращает bEnableOptimizeVisibility
```

<a id="sym-1157513"></a>

## UCrowdFollowingComponent::IsCrowdOptimizeTopologyEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 113 · function

```
bool UCrowdFollowingComponent::IsCrowdOptimizeTopologyEnabled() const
```

AST · строки 113–113

```
113 Возвращает bEnableOptimizeTopology
```

<a id="sym-1157514"></a>

## UCrowdFollowingComponent::IsCrowdPathOffsetEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 114 · function

```
bool UCrowdFollowingComponent::IsCrowdPathOffsetEnabled() const
```

AST · строки 114–114

```
114 Возвращает bEnablePathOffset
```

<a id="sym-1157515"></a>

## UCrowdFollowingComponent::IsCrowdSlowdownAtGoalEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 115 · function

```
bool UCrowdFollowingComponent::IsCrowdSlowdownAtGoalEnabled() const
```

AST · строки 115–115

```
115 Возвращает bEnableSlowdownAtGoal
```

<a id="sym-1157516"></a>

## UCrowdFollowingComponent::IsCrowdAffectFallingVelocityEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 116 · function

```
bool UCrowdFollowingComponent::IsCrowdAffectFallingVelocityEnabled() const
```

AST · строки 116–116

```
116 Возвращает bAffectFallingVelocity
```

<a id="sym-1157517"></a>

## UCrowdFollowingComponent::IsCrowdRotateToVelocityEnabled

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 117 · function

```
bool UCrowdFollowingComponent::IsCrowdRotateToVelocityEnabled() const
```

AST · строки 117–117

```
117 Возвращает bRotateToVelocity
```

<a id="sym-1157518"></a>

## UCrowdFollowingComponent::GetCrowdSimulationState

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 119 · function

```
ECrowdSimulationState UCrowdFollowingComponent::GetCrowdSimulationState() const
```

AST · строки 119–119

```
119 Возвращает SimulationState
```

<a id="sym-1157519"></a>

## UCrowdFollowingComponent::IsCrowdSimulationActive

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 120 · function

```
bool UCrowdFollowingComponent::IsCrowdSimulationActive() const
```

AST · строки 120–120

```
120 Возвращает IsCrowdSimulationEnabled() && !IsCrowdSimulatioSuspended()
```

<a id="sym-1157520"></a>

## UCrowdFollowingComponent::IsCrowdAnticipateTurnsActive

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 122 · function

```
bool UCrowdFollowingComponent::IsCrowdAnticipateTurnsActive() const
```

AST · строки 122–122

```
122 Возвращает IsCrowdAnticipateTurnsEnabled() && !IsCrowdSimulatioSuspended()
```

<a id="sym-1157521"></a>

## UCrowdFollowingComponent::IsCrowdObstacleAvoidanceActive

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 124 · function

```
bool UCrowdFollowingComponent::IsCrowdObstacleAvoidanceActive() const
```

AST · строки 124–124

```
124 Возвращает IsCrowdObstacleAvoidanceEnabled() && !IsCrowdSimulatioSuspended()
```

<a id="sym-1157522"></a>

## UCrowdFollowingComponent::IsCrowdSeparationActive

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 126 · function

```
bool UCrowdFollowingComponent::IsCrowdSeparationActive() const
```

AST · строки 126–126

```
126 Возвращает IsCrowdSeparationEnabled() && !IsCrowdSimulatioSuspended()
```

<a id="sym-1157523"></a>

## UCrowdFollowingComponent::IsCrowdOptimizeTopologyActive

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 128 · function

```
bool UCrowdFollowingComponent::IsCrowdOptimizeTopologyActive() const
```

AST · строки 128–128

```
128 Возвращает IsCrowdOptimizeTopologyEnabled() && !IsCrowdSimulatioSuspended()
```

<a id="sym-1157524"></a>

## UCrowdFollowingComponent::GetCrowdSeparationWeight

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 130 · function

```
float UCrowdFollowingComponent::GetCrowdSeparationWeight() const
```

AST · строки 130–130

```
130 Возвращает SeparationWeight
```

<a id="sym-1157525"></a>

## UCrowdFollowingComponent::GetCrowdCollisionQueryRange

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 131 · function

```
float UCrowdFollowingComponent::GetCrowdCollisionQueryRange() const
```

AST · строки 131–131

```
131 Возвращает CollisionQueryRange
```

<a id="sym-1157526"></a>

## UCrowdFollowingComponent::GetCrowdPathOptimizationRange

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 132 · function

```
float UCrowdFollowingComponent::GetCrowdPathOptimizationRange() const
```

AST · строки 132–132

```
132 Возвращает PathOptimizationRange
```

<a id="sym-1157527"></a>

## UCrowdFollowingComponent::GetCrowdAvoidanceQuality

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 133 · function

```
ECrowdAvoidanceQuality::Type UCrowdFollowingComponent::GetCrowdAvoidanceQuality() const
```

AST · строки 133–133

```
133 Возвращает AvoidanceQuality
```

<a id="sym-1157528"></a>

## UCrowdFollowingComponent::GetCrowdAvoidanceRangeMultiplier

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 134 · function

```
float UCrowdFollowingComponent::GetCrowdAvoidanceRangeMultiplier() const
```

AST · строки 134–134

```
134 Возвращает AvoidanceRangeMultiplier
```

<a id="sym-1157529"></a>

## UCrowdFollowingComponent::GetAvoidanceGroup

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 135 · prototype

```
int32 UCrowdFollowingComponent::GetAvoidanceGroup() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160194)

<a id="sym-1157530"></a>

## UCrowdFollowingComponent::GetGroupsToAvoid

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 136 · prototype

```
int32 UCrowdFollowingComponent::GetGroupsToAvoid() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160195)

<a id="sym-1157531"></a>

## UCrowdFollowingComponent::GetGroupsToIgnore

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 137 · prototype

```
int32 UCrowdFollowingComponent::GetGroupsToIgnore() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160196)

<a id="sym-1157532"></a>

## UCrowdFollowingComponent::GetDebugStringTokens

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 139 · prototype

```
void UCrowdFollowingComponent::GetDebugStringTokens(TArray<FString> & Tokens,TArray<EPathFollowingDebugTokens::Type> & Flags) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160233)

<a id="sym-1157533"></a>

## UCrowdFollowingComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 141 · prototype

```
void UCrowdFollowingComponent::DescribeSelfToVisLog(struct FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160234)

<a id="sym-1157534"></a>

## UCrowdFollowingComponent::ApplyCrowdAgentVelocity

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 145 · function

```
UE_DEPRECATED_FORGAME (4.16,"Use ApplyCrowdAgentVelocity function with bIsNearEndOfPath param instead.")void UCrowdFollowingComponent::ApplyCrowdAgentVelocity(const FVector & NewVelocity,const FVector & DestPathCorner,bool bTraversingLink)
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1157535"></a>

## UCrowdFollowingComponent::UpdateDestinationForMovingGoal

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 147 · prototype

```
void UCrowdFollowingComponent::UpdateDestinationForMovingGoal(const FVector & NewDestination)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160201)

<a id="sym-1157536"></a>

## UCrowdFollowingComponent::DetermineStartingPathPoint

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 228 · prototype

```
int32 UCrowdFollowingComponent::DetermineStartingPathPoint(const FNavigationPath * ConsideredPath) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160222)

Комментарий исходника

```
PathFollowingComponent BEGIN
```

<a id="sym-1157537"></a>

## UCrowdFollowingComponent::SetMoveSegment

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 229 · prototype

```
void UCrowdFollowingComponent::SetMoveSegment(int32 SegmentStartIndex)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160224)

<a id="sym-1157538"></a>

## UCrowdFollowingComponent::UpdatePathSegment

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 230 · prototype

```
void UCrowdFollowingComponent::UpdatePathSegment()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160225)

<a id="sym-1157539"></a>

## UCrowdFollowingComponent::FollowPathSegment

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 231 · prototype

```
void UCrowdFollowingComponent::FollowPathSegment(float DeltaTime)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160226)

<a id="sym-1157540"></a>

## UCrowdFollowingComponent::ShouldCheckPathOnResume

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 232 · prototype

```
bool UCrowdFollowingComponent::ShouldCheckPathOnResume() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160219)

<a id="sym-1157541"></a>

## UCrowdFollowingComponent::IsOnPath

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 233 · prototype

```
bool UCrowdFollowingComponent::IsOnPath() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160221)

<a id="sym-1157542"></a>

## UCrowdFollowingComponent::UpdateMovementComponent

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 234 · prototype

```
bool UCrowdFollowingComponent::UpdateMovementComponent(bool bForce)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160213)

<a id="sym-1157543"></a>

## UCrowdFollowingComponent::Reset

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 235 · prototype

```
void UCrowdFollowingComponent::Reset()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160211)

<a id="sym-1157544"></a>

## UCrowdFollowingComponent::IsFollowingNavLink

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 236 · prototype

```
bool UCrowdFollowingComponent::IsFollowingNavLink() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160212)

<a id="sym-1157545"></a>

## UCrowdFollowingComponent::SwitchToNextPathPart

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 239 · prototype

```
void UCrowdFollowingComponent::SwitchToNextPathPart()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160230)

<a id="sym-1157546"></a>

## UCrowdFollowingComponent::ShouldSwitchPathPart

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 240 · prototype

```
bool UCrowdFollowingComponent::ShouldSwitchPathPart(int32 CorridorSize) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160229)

<a id="sym-1157547"></a>

## UCrowdFollowingComponent::HasMovedDuringPause

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 241 · prototype

```
bool UCrowdFollowingComponent::HasMovedDuringPause() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160220)

<a id="sym-1157548"></a>

## UCrowdFollowingComponent::UpdateCachedDirections

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 242 · prototype

```
void UCrowdFollowingComponent::UpdateCachedDirections(const FVector & NewVelocity,const FVector & NextPathCorner,bool bTraversingLink)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160199)

<a id="sym-1157549"></a>

## UCrowdFollowingComponent::ShouldTrackMovingGoal

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 244 · prototype

```
bool UCrowdFollowingComponent::ShouldTrackMovingGoal(FVector & OutGoalLocation) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160200)

<a id="sym-1157550"></a>

## UCrowdFollowingComponent::RegisterCrowdAgent

Source/Runtime/AIModule/Classes/Navigation/CrowdFollowingComponent.h, строка 246 · prototype

```
void UCrowdFollowingComponent::RegisterCrowdAgent()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160231)

<a id="sym-1157551"></a>

## FCrowdAvoidanceConfig::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 71 · prototype

```
FCrowdAvoidanceConfig::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1157552"></a>

## FCrowdAvoidanceConfig::FCrowdAvoidanceConfig

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 115 · function

```
FCrowdAvoidanceConfig::FCrowdAvoidanceConfig()
```

AST · строки 115–120

```
115 Инициализирует — : VelocityBias(0.4f), DesiredVelocityWeight(2.0f), CurrentVelocityWeight(0.75f), SideBiasWeight(0.75f), ImpactTimeWeight(2.5f), ImpactTimeRange(2.5f), SideBiasThreshold(0.01f), RightSideBias(0.0f), CustomPatternIdx(0xff), AdaptiveDivisions(7), AdaptiveRings(2), AdaptiveDepth(5)
120 Пустое тело функции.
```

<a id="sym-1157553"></a>

## FCrowdAvoidanceSamplingPattern::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 126 · prototype

```
FCrowdAvoidanceSamplingPattern::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1157554"></a>

## FCrowdAvoidanceSamplingPattern::AddSample

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 134 · prototype

```
void FCrowdAvoidanceSamplingPattern::AddSample(float AngleInDegrees,float NormalizedRadius)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160238)

<a id="sym-1157555"></a>

## FCrowdAvoidanceSamplingPattern::AddSampleWithMirror

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 135 · prototype

```
void FCrowdAvoidanceSamplingPattern::AddSampleWithMirror(float AngleInDegrees,float NormalizedRadius)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160239)

<a id="sym-1157556"></a>

## FCrowdAgentData::FCrowdAgentData

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 160 · function

```
FCrowdAgentData::FCrowdAgentData()
```

AST · строки 160–160

```
160 Инициализирует — : PrevPoly(0), AgentIndex(-1), PathOptRemainingTime(0), bIsSimulated(false), bWantsPathOptimization(false)
160 Пустое тело функции.
```

<a id="sym-1157557"></a>

## FCrowdAgentData::IsValid

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 162 · function

```
bool FCrowdAgentData::IsValid() const
```

Результат определяет оператор >= для левого операнда AgentIndex и правого операнда 0.

AST · строки 162–162

```
162 Возвращает AgentIndex >= 0
```

<a id="sym-1157558"></a>

## FCrowdAgentData::ClearFilter

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 163 · prototype

```
void FCrowdAgentData::ClearFilter()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160237)

<a id="sym-1157559"></a>

## FCrowdTickHelper::FCrowdTickHelper

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 170 · function

```
FCrowdTickHelper::FCrowdTickHelper()
```

AST · строки 170–170

```
170 Инициализирует — : Owner(NULL)
170 Пустое тело функции.
```

<a id="sym-1157560"></a>

## FCrowdTickHelper::Tick

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 171 · prototype

```
void FCrowdTickHelper::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160235)

<a id="sym-1157561"></a>

## FCrowdTickHelper::IsTickable

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 172 · function

```
bool FCrowdTickHelper::IsTickable() const
```

Возвращает результат Owner.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает Owner.IsValid()
```

<a id="sym-1157562"></a>

## FCrowdTickHelper::IsTickableInEditor

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 173 · function

```
bool FCrowdTickHelper::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 173–173

```
173 Возвращает true
```

<a id="sym-1157563"></a>

## FCrowdTickHelper::IsTickableWhenPaused

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 174 · function

```
bool FCrowdTickHelper::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-1157564"></a>

## FCrowdTickHelper::GetStatId

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 175 · prototype

```
TStatId FCrowdTickHelper::GetStatId() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160236)

<a id="sym-1157565"></a>

## UCrowdManager::UCrowdManager

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 184 · prototype

```
UCrowdManager::UCrowdManager(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160240)

<a id="sym-1157566"></a>

## UCrowdManager::Tick

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 186 · prototype

```
void UCrowdManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160242)

<a id="sym-1157567"></a>

## UCrowdManager::BeginDestroy

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 187 · prototype

```
void UCrowdManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160241)

<a id="sym-1157568"></a>

## UCrowdManager::RegisterAgent

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 190 · prototype

```
void UCrowdManager::RegisterAgent(ICrowdAgentInterface * Agent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160244)

Комментарий исходника

```
adds new agent to crowd
```

<a id="sym-1157569"></a>

## UCrowdManager::UnregisterAgent

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 193 · prototype

```
void UCrowdManager::UnregisterAgent(const ICrowdAgentInterface * Agent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160245)

Комментарий исходника

```
removes agent from crowd
```

<a id="sym-1157570"></a>

## UCrowdManager::UpdateAgentParams

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 196 · prototype

```
void UCrowdManager::UpdateAgentParams(const ICrowdAgentInterface * Agent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160248)

Комментарий исходника

```
updates agent data
```

<a id="sym-1157571"></a>

## UCrowdManager::UpdateAgentState

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 199 · prototype

```
void UCrowdManager::UpdateAgentState(const ICrowdAgentInterface * Agent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160249)

Комментарий исходника

```
refresh agent state
```

<a id="sym-1157572"></a>

## UCrowdManager::OnAgentFinishedCustomLink

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 202 · prototype

```
void UCrowdManager::OnAgentFinishedCustomLink(const ICrowdAgentInterface * Agent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160250)

Комментарий исходника

```
update agent after using custom link
```

<a id="sym-1157573"></a>

## UCrowdManager::SetAgentMoveTarget

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 205 · prototype

```
bool UCrowdManager::SetAgentMoveTarget(const UCrowdFollowingComponent * AgentComponent,const FVector & MoveTarget,FSharedConstNavQueryFilter Filter) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160251)

Комментарий исходника

```
sets move target for crowd agent (only for fully simulated)
```

<a id="sym-1157574"></a>

## UCrowdManager::SetAgentMoveDirection

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 208 · prototype

```
bool UCrowdManager::SetAgentMoveDirection(const UCrowdFollowingComponent * AgentComponent,const FVector & MoveDirection) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160252)

Комментарий исходника

```
sets move direction for crowd agent (only for fully simulated)
```

<a id="sym-1157575"></a>

## UCrowdManager::SetAgentMovePath

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 211 · prototype

```
bool UCrowdManager::SetAgentMovePath(const UCrowdFollowingComponent * AgentComponent,const FNavMeshPath * Path,int32 PathSectionStart,int32 PathSectionEnd,const FVector & PathSectionEndLocation) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160253)

Комментарий исходника

```
sets move target using path (only for fully simulated)
```

<a id="sym-1157576"></a>

## UCrowdManager::ClearAgentMoveTarget

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 214 · prototype

```
void UCrowdManager::ClearAgentMoveTarget(const UCrowdFollowingComponent * AgentComponent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160254)

Комментарий исходника

```
clears move target for crowd agent (only for fully simulated)
```

<a id="sym-1157577"></a>

## UCrowdManager::PauseAgent

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 217 · prototype

```
void UCrowdManager::PauseAgent(const UCrowdFollowingComponent * AgentComponent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160255)

Комментарий исходника

```
switch agent to waiting state
```

<a id="sym-1157578"></a>

## UCrowdManager::ResumeAgent

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 220 · prototype

```
void UCrowdManager::ResumeAgent(const UCrowdFollowingComponent * AgentComponent,bool bForceReplanPath=true) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160256)

Комментарий исходника

```
resumes agent movement
```

<a id="sym-1157579"></a>

## UCrowdManager::IsAgentValid

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 223 · prototype

```
bool UCrowdManager::IsAgentValid(const UCrowdFollowingComponent * AgentComponent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160246)

Комментарий исходника

```
check if object is a valid crowd agent
```

<a id="sym-1157580"></a>

## UCrowdManager::IsAgentValid

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 224 · prototype

```
bool UCrowdManager::IsAgentValid(const ICrowdAgentInterface * Agent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160247)

<a id="sym-1157581"></a>

## UCrowdManager::GetNumNearbyAgents

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 227 · prototype

```
int32 UCrowdManager::GetNumNearbyAgents(const ICrowdAgentInterface * Agent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160257)

Комментарий исходника

```
returns number of nearby agents
```

<a id="sym-1157582"></a>

## UCrowdManager::GetNearbyAgentLocations

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 230 · prototype

```
int32 UCrowdManager::GetNearbyAgentLocations(const ICrowdAgentInterface * Agent,TArray<FVector> & OutLocations) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160258)

Комментарий исходника

```
returns a list of locations of nearby agents
```

<a id="sym-1157583"></a>

## UCrowdManager::GetAvoidanceConfig

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 233 · prototype

```
bool UCrowdManager::GetAvoidanceConfig(int32 Idx,FCrowdAvoidanceConfig & Data) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160259)

Комментарий исходника

```
reads existing avoidance config or returns false
```

<a id="sym-1157584"></a>

## UCrowdManager::SetAvoidanceConfig

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 236 · prototype

```
bool UCrowdManager::SetAvoidanceConfig(int32 Idx,const FCrowdAvoidanceConfig & Data)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160260)

Комментарий исходника

```
updates existing avoidance config or returns false
```

<a id="sym-1157585"></a>

## UCrowdManager::SetOffmeshConnectionPruning

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 239 · prototype

```
void UCrowdManager::SetOffmeshConnectionPruning(bool bRemoveFromCorridor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160262)

Комментарий исходника

```
remove started offmesh connections from corridor
```

<a id="sym-1157586"></a>

## UCrowdManager::SetSingleAreaVisibilityOptimization

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 242 · prototype

```
void UCrowdManager::SetSingleAreaVisibilityOptimization(bool bEnable)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160263)

Комментарий исходника

```
block path visibility raycasts when crossing different nav areas
```

<a id="sym-1157587"></a>

## UCrowdManager::AdjustAgentPathStart

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 245 · prototype

```
void UCrowdManager::AdjustAgentPathStart(const UCrowdFollowingComponent * AgentComponent,const FNavMeshPath * Path,int32 & PathStartIdx) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160261)

Комментарий исходника

```
adjust current position in path's corridor, starting test from PathStartIdx
```

<a id="sym-1157588"></a>

## UCrowdManager::PostEditChangeProperty

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 248 · prototype

```
void UCrowdManager::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160243)

<a id="sym-1157589"></a>

## UCrowdManager::DebugTick

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 250 · prototype

```
void UCrowdManager::DebugTick() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160281)

<a id="sym-1157590"></a>

## UCrowdManager::OnNavMeshUpdate

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 254 · prototype

```
void UCrowdManager::OnNavMeshUpdate()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160284)

Комментарий исходника

```
notify called when detour navmesh is changed
```

<a id="sym-1157591"></a>

## UCrowdManager::IsSuitableNavData

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 258 · prototype

```
bool UCrowdManager::IsSuitableNavData(const ANavigationData & NavData) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160285)

Комментарий исходника

```
Tests if NavData is a suitable nav data type to be used by this CrowdManager
instance.
```

<a id="sym-1157592"></a>

## UCrowdManager::OnNavDataRegistered

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 263 · prototype

```
void UCrowdManager::OnNavDataRegistered(ANavigationData & NavData)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160286)

Комментарий исходника

```
Called by the nav system when a new navigation data instance is registered. 
If the CrowdManager instance had no nav data cached it will consider this
NavDataInstance and update if necesary.
```

<a id="sym-1157593"></a>

## UCrowdManager::OnNavDataUnregistered

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 268 · prototype

```
void UCrowdManager::OnNavDataUnregistered(ANavigationData & NavData)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160287)

Комментарий исходника

```
Called by the nav system when a navigation data instance is removed. The 
crowd manager will see if it's the nav data being used by it an if so try
to find another one. If there's none the crowd manager will stop working.
```

<a id="sym-1157594"></a>

## UCrowdManager::CleanUp

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 270 · function

```
void UCrowdManager::CleanUp(float DeltaTime)
```

Границы Ctags · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1157595"></a>

## UCrowdManager::GetNavData

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 272 · function

```
const ANavigationData * UCrowdManager::GetNavData() const
```

AST · строки 272–272

```
272 Возвращает MyNavData
```

<a id="sym-1157596"></a>

## UCrowdManager::GetWorld

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 274 · prototype

```
UWorld * UCrowdManager::GetWorld() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160291)

<a id="sym-1157597"></a>

## UCrowdManager::GetCurrent

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 276 · prototype

```
UCrowdManager * UCrowdManager::GetCurrent(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160292)

<a id="sym-1157598"></a>

## UCrowdManager::GetCurrent

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 277 · prototype

```
UCrowdManager * UCrowdManager::GetCurrent(UWorld * World)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160293)

<a id="sym-1157599"></a>

## UCrowdManager::UpdateNavData

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 353 · prototype

```
void UCrowdManager::UpdateNavData()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160282)

Комментарий исходника

```
try to initialize nav data from already existing ones
```

<a id="sym-1157600"></a>

## UCrowdManager::UpdateAvoidanceConfig

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 356 · prototype

```
void UCrowdManager::UpdateAvoidanceConfig()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160288)

Комментарий исходника

```
setup params of crowd avoidance
```

<a id="sym-1157601"></a>

## UCrowdManager::PostProximityUpdate

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 359 · prototype

```
void UCrowdManager::PostProximityUpdate()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160289)

Комментарий исходника

```
called from tick, just after updating agents proximity data
```

<a id="sym-1157602"></a>

## UCrowdManager::PostMovePointUpdate

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 362 · prototype

```
void UCrowdManager::PostMovePointUpdate()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160290)

Комментарий исходника

```
called from tick, after move points were updated, before any steering/avoidance
```

<a id="sym-1157603"></a>

## UCrowdManager::SetNavData

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 367 · prototype

```
void UCrowdManager::SetNavData(ANavigationData * NavData,const bool bFindNewNavDataIfNull=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160283)

Комментарий исходника

```
Sets NavData as MyNavData. If Null and bFindNewNavDataIfNull is true then
the manager will search for a new NavData instance that meets the 
IsSuitableNavData() condition.
```

<a id="sym-1157604"></a>

## UCrowdManager::AddAgent

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 370 · prototype

```
void UCrowdManager::AddAgent(const ICrowdAgentInterface * Agent,FCrowdAgentData & AgentData) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160264)

<a id="sym-1157605"></a>

## UCrowdManager::RemoveAgent

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 371 · prototype

```
void UCrowdManager::RemoveAgent(const ICrowdAgentInterface * Agent,FCrowdAgentData * AgentData) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160265)

<a id="sym-1157606"></a>

## UCrowdManager::GetAgentParams

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 372 · prototype

```
void UCrowdManager::GetAgentParams(const ICrowdAgentInterface * Agent,dtCrowdAgentParams & AgentParams) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160266)

<a id="sym-1157607"></a>

## UCrowdManager::PrepareAgentStep

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 375 · prototype

```
void UCrowdManager::PrepareAgentStep(const ICrowdAgentInterface * Agent,FCrowdAgentData & AgentData,float DeltaTime) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160267)

Комментарий исходника

```
prepare agent for next step of simulation
```

<a id="sym-1157608"></a>

## UCrowdManager::ApplyVelocity

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 378 · prototype

```
void UCrowdManager::ApplyVelocity(UCrowdFollowingComponent * AgentComponent,int32 AgentIndex) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160268)

Комментарий исходника

```
pass new velocity to movement components
```

<a id="sym-1157609"></a>

## UCrowdManager::UpdateAgentPaths

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 381 · prototype

```
void UCrowdManager::UpdateAgentPaths()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160269)

Комментарий исходника

```
check changes in crowd simulation and adjust UE specific properties (smart links, poly updates)
```

<a id="sym-1157610"></a>

## UCrowdManager::UpdateSelectedDebug

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 384 · prototype

```
void UCrowdManager::UpdateSelectedDebug(const ICrowdAgentInterface * Agent,int32 AgentIndex) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160270)

Комментарий исходника

```
switch debugger to object selected in PIE
```

<a id="sym-1157611"></a>

## UCrowdManager::CreateCrowdManager

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 386 · prototype

```
void UCrowdManager::CreateCrowdManager()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160271)

<a id="sym-1157612"></a>

## UCrowdManager::DestroyCrowdManager

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 387 · prototype

```
void UCrowdManager::DestroyCrowdManager()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160272)

<a id="sym-1157613"></a>

## UCrowdManager::GetDebugDrawingWorld

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 390 · prototype

```
UWorld * UCrowdManager::GetDebugDrawingWorld() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160273)

<a id="sym-1157614"></a>

## UCrowdManager::DrawDebugCorners

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 391 · prototype

```
void UCrowdManager::DrawDebugCorners(const dtCrowdAgent * CrowdAgent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160274)

<a id="sym-1157615"></a>

## UCrowdManager::DrawDebugCollisionSegments

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 392 · prototype

```
void UCrowdManager::DrawDebugCollisionSegments(const dtCrowdAgent * CrowdAgent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160275)

<a id="sym-1157616"></a>

## UCrowdManager::DrawDebugPath

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 393 · prototype

```
void UCrowdManager::DrawDebugPath(const dtCrowdAgent * CrowdAgent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160276)

<a id="sym-1157617"></a>

## UCrowdManager::DrawDebugVelocityObstacles

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 394 · prototype

```
void UCrowdManager::DrawDebugVelocityObstacles(const dtCrowdAgent * CrowdAgent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160277)

<a id="sym-1157618"></a>

## UCrowdManager::DrawDebugPathOptimization

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 395 · prototype

```
void UCrowdManager::DrawDebugPathOptimization(const dtCrowdAgent * CrowdAgent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160278)

<a id="sym-1157619"></a>

## UCrowdManager::DrawDebugNeighbors

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 396 · prototype

```
void UCrowdManager::DrawDebugNeighbors(const dtCrowdAgent * CrowdAgent) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160279)

<a id="sym-1157620"></a>

## UCrowdManager::DrawDebugSharedBoundary

Source/Runtime/AIModule/Classes/Navigation/CrowdManager.h, строка 397 · prototype

```
void UCrowdManager::DrawDebugSharedBoundary() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160280)

<a id="sym-1157621"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/Navigation/GeneratedNavLinksProxy.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FLinkReachedSignature,AActor *,MovingActor,const FVector,DestinationPoint)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FLinkReachedSignature,AActor *,MovingActor,const FVector,DestinationPoint). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1157622"></a>

## UGeneratedNavLinksProxy::GetWorld

Source/Runtime/AIModule/Classes/Navigation/GeneratedNavLinksProxy.h, строка 22 · prototype

```
UWorld * UGeneratedNavLinksProxy::GetWorld() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160297)

<a id="sym-1157623"></a>

## UGeneratedNavLinksProxy::OnLinkMoveStarted

Source/Runtime/AIModule/Classes/Navigation/GeneratedNavLinksProxy.h, строка 25 · prototype

```
bool UGeneratedNavLinksProxy::OnLinkMoveStarted(class UObject * PathComp,const FVector & DestPoint)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160295)

Комментарий исходника

```
BEGIN INavLinkCustomInterface
```

<a id="sym-1157624"></a>

## UGeneratedNavLinksProxy::ReceiveSmartLinkReached

Source/Runtime/AIModule/Classes/Navigation/GeneratedNavLinksProxy.h, строка 33 · prototype

```
void UGeneratedNavLinksProxy::ReceiveSmartLinkReached(AActor * Agent,const FVector Destination)
```

Явное объявление · строки 33–33

```
33 Объявляет событие UGeneratedNavLinksProxy::ReceiveSmartLinkReached для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1157625"></a>

## UGeneratedNavLinksProxy::NotifySmartLinkReached

Source/Runtime/AIModule/Classes/Navigation/GeneratedNavLinksProxy.h, строка 36 · prototype

```
void UGeneratedNavLinksProxy::NotifySmartLinkReached(UObject * PathingAgent,const FVector DestPoint)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160296)

<a id="sym-1157626"></a>

## UGridPathFollowingComponent::Initialize

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 26 · prototype

```
void UGridPathFollowingComponent::Initialize()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160299)

<a id="sym-1157627"></a>

## UGridPathFollowingComponent::UpdatePathSegment

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 27 · prototype

```
void UGridPathFollowingComponent::UpdatePathSegment()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160302)

<a id="sym-1157628"></a>

## UGridPathFollowingComponent::Reset

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 28 · prototype

```
void UGridPathFollowingComponent::Reset()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160300)

<a id="sym-1157629"></a>

## UGridPathFollowingComponent::ResumeMove

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 29 · prototype

```
void UGridPathFollowingComponent::ResumeMove(FAIRequestID RequestID=FAIRequestID::CurrentRequest)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160304)

<a id="sym-1157630"></a>

## UGridPathFollowingComponent::OnPathUpdated

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 30 · prototype

```
void UGridPathFollowingComponent::OnPathUpdated()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160301)

<a id="sym-1157631"></a>

## UGridPathFollowingComponent::HasActiveGrid

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 32 · function

```
bool UGridPathFollowingComponent::HasActiveGrid() const
```

Результат определяет оператор != для левого операнда ActiveGridIdx и правого операнда INDEX_NONE.

AST · строки 32–32

```
32 Возвращает ActiveGridIdx != INDEX_NONE
```

<a id="sym-1157632"></a>

## UGridPathFollowingComponent::GetActiveGridIdx

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 33 · function

```
int32 UGridPathFollowingComponent::GetActiveGridIdx() const
```

AST · строки 33–33

```
33 Возвращает ActiveGridIdx
```

<a id="sym-1157633"></a>

## UGridPathFollowingComponent::GetGridPathPoints

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 35 · function

```
const TArray<FVector> & UGridPathFollowingComponent::GetGridPathPoints() const
```

Границы Ctags · строки 35–35

```
35 Возвращает GridPathPoints
```

<a id="sym-1157634"></a>

## UGridPathFollowingComponent::GetNextGridPathIndex

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 36 · function

```
int32 UGridPathFollowingComponent::GetNextGridPathIndex() const
```

AST · строки 36–36

```
36 Возвращает GridMoveSegmentEndIndex
```

<a id="sym-1157635"></a>

## UGridPathFollowingComponent::UpdateActiveGrid

Source/Runtime/AIModule/Classes/Navigation/GridPathFollowingComponent.h, строка 40 · prototype

```
void UGridPathFollowingComponent::UpdateActiveGrid(const FVector & CurrentLocation)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160303)

<a id="sym-1157636"></a>

## FMetaPathWayPoint::FMetaPathWayPoint

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 24 · function

```
FMetaPathWayPoint::FMetaPathWayPoint()
```

AST · строки 24–27

```
25 Инициализирует — : FVector() , UserFlags(0)
27 Пустое тело функции.
```

<a id="sym-1157637"></a>

## FMetaPathWayPoint::FMetaPathWayPoint

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 29 · function

```
FMetaPathWayPoint::FMetaPathWayPoint(const FVector & Location,const uint32 InUserFlags=0)
```

AST · строки 29–32

```
30 Инициализирует — : FVector(Location) , UserFlags(InUserFlags)
32 Пустое тело функции.
```

<a id="sym-1157638"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 51 · prototype

```
FMetaNavMeshPath::FMetaNavMeshPath()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160305)

<a id="sym-1157639"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 52 · prototype

```
FMetaNavMeshPath::FMetaNavMeshPath(const TArray<FMetaPathWayPoint> & InWaypoints,const ANavigationData & NavData)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160306)

<a id="sym-1157640"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 53 · prototype

```
FMetaNavMeshPath::FMetaNavMeshPath(const TArray<FMetaPathWayPoint> & InWaypoints,const AController & Owner)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160307)

<a id="sym-1157641"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 54 · prototype

```
FMetaNavMeshPath::FMetaNavMeshPath(const TArray<FVector> & InWaypoints,const ANavigationData & NavData)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160308)

<a id="sym-1157642"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 55 · prototype

```
FMetaNavMeshPath::FMetaNavMeshPath(const TArray<FVector> & InWaypoints,const AController & Owner)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160309)

<a id="sym-1157643"></a>

## FMetaNavMeshPath::Initialize

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 58 · prototype

```
void FMetaNavMeshPath::Initialize(const FVector & AgentLocation)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160310)

Комментарий исходника

```
initialize path for path following
```

<a id="sym-1157644"></a>

## FMetaNavMeshPath::ConditionalMoveToNextSection

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 61 · prototype

```
bool FMetaNavMeshPath::ConditionalMoveToNextSection(const FVector & AgentLocation,EMetaPathUpdateReason Reason)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160313)

Комментарий исходника

```
try switching to next waypoint, depends on WaypointSwitchRadius
```

<a id="sym-1157645"></a>

## FMetaNavMeshPath::ForceMoveToNextSection

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 64 · prototype

```
bool FMetaNavMeshPath::ForceMoveToNextSection(const FVector & AgentLocation)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160314)

Комментарий исходника

```
force switching to next waypoint
```

<a id="sym-1157646"></a>

## FMetaNavMeshPath::UpdatePath

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 67 · prototype

```
bool FMetaNavMeshPath::UpdatePath(const FVector & AgentLocation)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160316)

Комментарий исходника

```
updates underlying navmesh path for current target waypoint
```

<a id="sym-1157647"></a>

## FMetaNavMeshPath::CopyFrom

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 70 · prototype

```
void FMetaNavMeshPath::CopyFrom(const FMetaNavMeshPath & Other)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160317)

Комментарий исходника

```
copy properties of other meta path
```

<a id="sym-1157648"></a>

## FMetaNavMeshPath::IsLastSection

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 73 · function

```
bool FMetaNavMeshPath::IsLastSection() const
```

AST · строки 73–73

```
73 Возвращает (TargetWaypointIdx == (Waypoints.Num() - 1)) && (Waypoints.Num() > 0)
```

<a id="sym-1157649"></a>

## FMetaNavMeshPath::GetTargetWaypointIndex

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 76 · function

```
int32 FMetaNavMeshPath::GetTargetWaypointIndex() const
```

AST · строки 76–76

```
76 Возвращает TargetWaypointIdx
```

<a id="sym-1157650"></a>

## FMetaNavMeshPath::GetNumWaypoints

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 79 · function

```
int32 FMetaNavMeshPath::GetNumWaypoints() const
```

Возвращает результат Waypoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает Waypoints.Num()
```

<a id="sym-1157651"></a>

## FMetaNavMeshPath::GetWaypointArray

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 82 · function

```
const TArray<FMetaPathWayPoint> & FMetaNavMeshPath::GetWaypointArray() const
```

Границы Ctags · строки 82–82

```
82 Возвращает Waypoints
```

<a id="sym-1157652"></a>

## FMetaNavMeshPath::GetMetaPathGoal

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 85 · function

```
AActor * FMetaNavMeshPath::GetMetaPathGoal() const
```

Возвращает результат PathGoal.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает PathGoal.Get()
```

<a id="sym-1157653"></a>

## FMetaNavMeshPath::SetWaypoints

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 88 · prototype

```
bool FMetaNavMeshPath::SetWaypoints(const TArray<FMetaPathWayPoint> & InWaypoints)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160311)

Комментарий исходника

```
tries to set waypoints, fails when path is ready being followed
```

<a id="sym-1157654"></a>

## FMetaNavMeshPath::SetWaypoints

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 91 · prototype

```
bool FMetaNavMeshPath::SetWaypoints(const TArray<FVector> & InWaypoints)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160312)

Комментарий исходника

```
tries to set waypoints, fails when path is ready being followed
```

<a id="sym-1157655"></a>

## FMetaNavMeshPath::GetWaypointSwitchRadius

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 94 · function

```
float FMetaNavMeshPath::GetWaypointSwitchRadius() const
```

AST · строки 94–94

```
94 Возвращает WaypointSwitchRadius
```

<a id="sym-1157656"></a>

## FMetaNavMeshPath::SetWaypointSwitchRadius

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 97 · function

```
void FMetaNavMeshPath::SetWaypointSwitchRadius(float InSwitchRadius)
```

Выполняет присваивание WaypointSwitchRadius из InSwitchRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в WaypointSwitchRadius значение InSwitchRadius
```

<a id="sym-1157657"></a>

## FMetaNavMeshPath::GetLengthFromPosition

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 100 · prototype

```
FVector::FReal FMetaNavMeshPath::GetLengthFromPosition(FVector SegmentStart,uint32 NextPathPointIndex) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160318)

Комментарий исходника

```
returns approximate length of path, ignores parameters
```

<a id="sym-1157658"></a>

## FMetaNavMeshPath::GetCostFromIndex

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 103 · prototype

```
FVector::FReal FMetaNavMeshPath::GetCostFromIndex(int32 PathPointIndex) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160319)

Комментарий исходника

```
returns approximate cost of path, ignores parameter
```

<a id="sym-1157659"></a>

## FMetaNavMeshPath::DescribeSelfToVisLog

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 106 · prototype

```
void FMetaNavMeshPath::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160320)

<a id="sym-1157660"></a>

## FMetaNavMeshPath::DebugDraw

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 108 · prototype

```
void FMetaNavMeshPath::DebugDraw(const ANavigationData * NavData,const FColor PathColor,UCanvas * Canvas,const bool bPersistent,const float LifeTime,const uint32 NextPathPointIndex=0) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160321)

<a id="sym-1157661"></a>

## FMetaNavMeshPath::MoveToNextSection

Source/Runtime/AIModule/Classes/Navigation/MetaNavMeshPath.h, строка 131 · prototype

```
bool FMetaNavMeshPath::MoveToNextSection(const FVector & AgentLocation)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160315)

Комментарий исходника

```
switch to next waypoint
```

<a id="sym-1157662"></a>

## UNavFilter_AIControllerDefault::UNavFilter_AIControllerDefault

Source/Runtime/AIModule/Classes/Navigation/NavFilter_AIControllerDefault.h, строка 17 · prototype

```
UNavFilter_AIControllerDefault::UNavFilter_AIControllerDefault(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160322)

<a id="sym-1157663"></a>

## UNavFilter_AIControllerDefault::GetSimpleFilterForAgent

Source/Runtime/AIModule/Classes/Navigation/NavFilter_AIControllerDefault.h, строка 19 · prototype

```
TSubclassOf<UNavigationQueryFilter> UNavFilter_AIControllerDefault::GetSimpleFilterForAgent(const UObject & Querier) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160323)

<a id="sym-1157664"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FSmartLinkReachedSignature,AActor *,MovingActor,const FVector &,DestinationPoint)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FSmartLinkReachedSignature,AActor *,MovingActor,const FVector &,DestinationPoint). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1157665"></a>

## ANavLinkProxy::GetNavigationData

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 69 · prototype

```
void ANavLinkProxy::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160337)

Комментарий исходника

```
BEGIN INavRelevantInterface
```

<a id="sym-1157666"></a>

## ANavLinkProxy::GetNavigationBounds

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 70 · prototype

```
FBox ANavLinkProxy::GetNavigationBounds() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160338)

<a id="sym-1157667"></a>

## ANavLinkProxy::IsNavigationRelevant

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 71 · prototype

```
bool ANavLinkProxy::IsNavigationRelevant() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160339)

<a id="sym-1157668"></a>

## ANavLinkProxy::GetNavigationLinksClasses

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 75 · prototype

```
bool ANavLinkProxy::GetNavigationLinksClasses(TArray<TSubclassOf<UNavLinkDefinition>> & OutClasses) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160340)

Комментарий исходника

```
BEGIN INavLinkHostInterface
```

<a id="sym-1157669"></a>

## ANavLinkProxy::GetNavigationLinksArray

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 76 · prototype

```
bool ANavLinkProxy::GetNavigationLinksArray(TArray<FNavigationLink> & OutLink,TArray<FNavigationSegmentLink> & OutSegments) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160341)

<a id="sym-1157670"></a>

## ANavLinkProxy::PostEditChangeProperty

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 80 · prototype

```
void ANavLinkProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160331)

<a id="sym-1157671"></a>

## ANavLinkProxy::PostEditUndo

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 81 · prototype

```
void ANavLinkProxy::PostEditUndo()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160332)

<a id="sym-1157672"></a>

## ANavLinkProxy::PostEditImport

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 82 · prototype

```
void ANavLinkProxy::PostEditImport()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160333)

<a id="sym-1157673"></a>

## ANavLinkProxy::PostInitProperties

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 84 · prototype

```
void ANavLinkProxy::PostInitProperties()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160327)

<a id="sym-1157674"></a>

## ANavLinkProxy::BeginDestroy

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 85 · prototype

```
void ANavLinkProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160328)

<a id="sym-1157675"></a>

## ANavLinkProxy::PostRegisterAllComponents

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 87 · prototype

```
void ANavLinkProxy::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160334)

<a id="sym-1157676"></a>

## ANavLinkProxy::PostLoad

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 88 · prototype

```
void ANavLinkProxy::PostLoad()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160335)

<a id="sym-1157677"></a>

## ANavLinkProxy::BeginPlay

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 92 · prototype

```
void ANavLinkProxy::BeginPlay()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160336)

<a id="sym-1157678"></a>

## ANavLinkProxy::GetComponentsBoundingBox

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 96 · prototype

```
FBox ANavLinkProxy::GetComponentsBoundingBox(bool bNonColliding=false,bool bIncludeFromChildActors=false) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160342)

<a id="sym-1157679"></a>

## ANavLinkProxy::ReceiveSmartLinkReached

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 103 · prototype

```
void ANavLinkProxy::ReceiveSmartLinkReached(AActor * Agent,const FVector & Destination)
```

Явное объявление · строки 103–103

```
103 Объявляет событие ANavLinkProxy::ReceiveSmartLinkReached для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1157680"></a>

## ANavLinkProxy::ResumePathFollowing

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 107 · prototype

```
void ANavLinkProxy::ResumePathFollowing(AActor * Agent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160344)

Комментарий исходника

```
resume normal path following
```

<a id="sym-1157681"></a>

## ANavLinkProxy::IsSmartLinkEnabled

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 111 · prototype

```
bool ANavLinkProxy::IsSmartLinkEnabled() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160345)

Комментарий исходника

```
check if smart link is enabled
```

<a id="sym-1157682"></a>

## ANavLinkProxy::SetSmartLinkEnabled

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 115 · prototype

```
void ANavLinkProxy::SetSmartLinkEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160346)

Комментарий исходника

```
change state of smart link
```

<a id="sym-1157683"></a>

## ANavLinkProxy::HasMovingAgents

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 119 · prototype

```
bool ANavLinkProxy::HasMovingAgents() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160347)

Комментарий исходника

```
check if any agent is moving through smart link right now
```

<a id="sym-1157684"></a>

## ANavLinkProxy::CopyEndPointsFromSimpleLinkToSmartLink

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 126 · prototype

```
void ANavLinkProxy::CopyEndPointsFromSimpleLinkToSmartLink()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160348)

Комментарий исходника

```
Copies navlink end points from the first entry in PointLinks array. This 
function is a helper function making up for smart links not drawing
the FVector widgets in the editor.
```

<a id="sym-1157685"></a>

## ANavLinkProxy::NotifySmartLinkReached

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 134 · prototype

```
void ANavLinkProxy::NotifySmartLinkReached(UNavLinkCustomComponent * LinkComp,UObject * PathingAgent,const FVector & DestPoint)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160343)

<a id="sym-1157686"></a>

## ANavLinkProxy::OnNavAreaRegistered

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 137 · prototype

```
void ANavLinkProxy::OnNavAreaRegistered(const UWorld & World,const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160329)

<a id="sym-1157687"></a>

## ANavLinkProxy::OnNavAreaUnregistered

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 138 · prototype

```
void ANavLinkProxy::OnNavAreaUnregistered(const UWorld & World,const UClass * NavAreaClass)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160330)

<a id="sym-1157688"></a>

## ANavLinkProxy::GetSmartLinkComp

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 143 · function

```
UNavLinkCustomComponent * ANavLinkProxy::GetSmartLinkComp() const
```

AST · строки 143–143

```
143 Возвращает SmartLinkComp
```

<a id="sym-1157689"></a>

## ANavLinkProxy::GetEdRenderComp

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 146 · function

```
UNavLinkRenderingComponent * ANavLinkProxy::GetEdRenderComp() const
```

AST · строки 146–146

```
146 Возвращает EdRenderComp
```

<a id="sym-1157690"></a>

## ANavLinkProxy::GetSpriteComponent

Source/Runtime/AIModule/Classes/Navigation/NavLinkProxy.h, строка 148 · function

```
UBillboardComponent * ANavLinkProxy::GetSpriteComponent() const
```

AST · строки 148–148

```
148 Возвращает SpriteComponent
```

<a id="sym-1157691"></a>

## FNavLocalGridData::FNavLocalGridData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 25 · function

```
FNavLocalGridData::FNavLocalGridData()
```

AST · строки 25–25

```
25 Инициализирует — : GridId(0)
25 Пустое тело функции.
```

<a id="sym-1157692"></a>

## FNavLocalGridData::FNavLocalGridData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 26 · prototype

```
FNavLocalGridData::FNavLocalGridData(const FVector & Center,float Extent2D)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160349)

<a id="sym-1157693"></a>

## FNavLocalGridData::FNavLocalGridData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 27 · prototype

```
FNavLocalGridData::FNavLocalGridData(const FVector & Center,const FVector2D & Extent2D)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160350)

<a id="sym-1157694"></a>

## FNavLocalGridData::FNavLocalGridData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 28 · prototype

```
FNavLocalGridData::FNavLocalGridData(const TArray<FNavLocalGridData> & SourceGrids)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160351)

<a id="sym-1157695"></a>

## FNavLocalGridData::MarkPointObstacle

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 31 · prototype

```
void FNavLocalGridData::MarkPointObstacle(const FVector & Center)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160353)

Комментарий исходника

```
mark single cell as obstacle
```

<a id="sym-1157696"></a>

## FNavLocalGridData::MarkBoxObstacle

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 34 · prototype

```
void FNavLocalGridData::MarkBoxObstacle(const FVector & Center,const FVector & Extent,const FQuat & Quat=FQuat::Identity)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160354)

Комментарий исходника

```
mark box (AABB or rotated) shape as obstacle
```

<a id="sym-1157697"></a>

## FNavLocalGridData::MarkCapsuleObstacle

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 37 · prototype

```
void FNavLocalGridData::MarkCapsuleObstacle(const FVector & Center,float Radius,float HalfHeight)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160355)

Комментарий исходника

```
mark capsule shape as obstacle
```

<a id="sym-1157698"></a>

## FNavLocalGridData::SetHeight

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 40 · prototype

```
void FNavLocalGridData::SetHeight(float ExtentZ)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160356)

Комментарий исходника

```
set height of bounds, if not set: ProjectCells will use height of default query box
```

<a id="sym-1157699"></a>

## FNavLocalGridData::GetGridId

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 43 · function

```
const int32 FNavLocalGridData::GetGridId() const
```

AST · строки 43–46

```
45 Возвращает GridId
```

<a id="sym-1157700"></a>

## FNavLocalGridData::HasObstacleUnsafe

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 49 · function

```
bool FNavLocalGridData::HasObstacleUnsafe(int32 LocationX,int32 LocationY) const
```

AST · строки 49–52

```
51 Возвращает GetCellAtIndexUnsafe(GetCellIndexUnsafe(LocationX, LocationY)) > 0
```

<a id="sym-1157701"></a>

## FNavLocalGridData::GetGlobalCoords

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 55 · function

```
FIntVector FNavLocalGridData::GetGlobalCoords(int32 CellIdx) const
```

AST · строки 55–58

```
57 Возвращает FIntVector(GetCellCoordX(CellIdx) + OriginWorldCoord.X, GetCellCoordY(CellIdx) + OriginWorldCoord.Y, OriginWorldCoord.Z)
```

<a id="sym-1157702"></a>

## FNavLocalGridData::GetCellIndexFromGlobalCoords2D

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 61 · prototype

```
int32 FNavLocalGridData::GetCellIndexFromGlobalCoords2D(const FIntVector & WorldCoords) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160352)

Комментарий исходника

```
convert global world coords to cell index, return -1 if outside
```

<a id="sym-1157703"></a>

## FNavLocalGridData::GetProjectedCellCenter

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 64 · function

```
FVector FNavLocalGridData::GetProjectedCellCenter(int32 CellIdx) const
```

AST · строки 64–67

```
66 Возвращает GetProjectedCellCenter(GetCellCoordX(CellIdx), GetCellCoordY(CellIdx))
```

<a id="sym-1157704"></a>

## FNavLocalGridData::GetProjectedCellCenter

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 70 · function

```
FVector FNavLocalGridData::GetProjectedCellCenter(int32 LocationX,int32 LocationY) const
```

AST · строки 70–74

```
72 Объявляет — const FVector WorldCoords = GetWorldCellCenter(LocationX, LocationY);
73 Возвращает FVector(WorldCoords.X, WorldCoords.Y, CellZ[GetCellIndexUnsafe(LocationX, LocationY)])
```

<a id="sym-1157705"></a>

## FNavLocalGridData::FindPathForMovingAgent

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 83 · prototype

```
void FNavLocalGridData::FindPathForMovingAgent(const FNavigationPath & SourcePath,const FVector & EntryLocation,int32 EntrySegmentStart,TArray<FVector> & PathPointsInside,int32 & NextSegmentStart) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160358)

Комментарий исходника

```
creates path points from navigation path going through grid
 @param SourcePath - [in] full navigation path
 @param EntryLocation - [in] location of agent
 @param EntrySegmentStart - [in] current move segment on path
 @param PathPointsInside - [out] points inside grid
 @param NextSegmentStart - [out] next move segment on path after leaving grid or -1 if path ends inside
```

<a id="sym-1157706"></a>

## FNavLocalGridData::FindPath

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 86 · prototype

```
bool FNavLocalGridData::FindPath(const FIntVector & StartCoords,const FIntVector & EndCoords,TArray<FIntVector> & PathCoords) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160365)

Комментарий исходника

```
create path points from StartCoords to EndCoord, returns false when failed
```

<a id="sym-1157707"></a>

## FNavLocalGridData::ProjectCells

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 89 · prototype

```
void FNavLocalGridData::ProjectCells(const ANavigationData & NavData)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160369)

Комментарий исходника

```
project cells on navigation data and marks failed ones as obstacles
```

<a id="sym-1157708"></a>

## FNavLocalGridData::GetNeighbourCount

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 95 · function

```
int32 FNavLocalGridData::GetNeighbourCount(FNodeRef NodeRef) const
```

AST · строки 95–95

```
95 Возвращает 8
```

<a id="sym-1157709"></a>

## FNavLocalGridData::IsValidRef

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 96 · function

```
bool FNavLocalGridData::IsValidRef(FNodeRef NodeRef) const
```

Возвращает результат IsValidIndex с аргументами NodeRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает IsValidIndex(NodeRef)
```

<a id="sym-1157710"></a>

## FNavLocalGridData::GetNeighbour

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 97 · prototype

```
FNodeRef FNavLocalGridData::GetNeighbour(const FNodeRef NodeRef,const int32 NeiIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1157711"></a>

## FNavLocalGridData::PostProcessPath

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 106 · prototype

```
void FNavLocalGridData::PostProcessPath(const FIntVector & StartCoords,const FIntVector & EndCoords,const TArray<int32> & PathIndices,TArray<FIntVector> & PathCoords) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160366)

Комментарий исходника

```
convert PathIndices into pruned PathCoords
```

<a id="sym-1157712"></a>

## FNavLocalGridData::IsLineObstructed

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 109 · prototype

```
bool FNavLocalGridData::IsLineObstructed(const FIntVector & StartCoords,const FIntVector & EndCoords) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160367)

Комментарий исходника

```
check if line trace between local coords on grid hits any obstacles, doesn't validate coords!
```

<a id="sym-1157713"></a>

## FNavLocalGridData::SetGridId

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridData.h, строка 112 · prototype

```
void FNavLocalGridData::SetGridId(int32 NewId)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160357)

Комментарий исходника

```
set unique Id of grid
```

<a id="sym-1157714"></a>

## FCombinedNavGridData::FCombinedNavGridData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 15 · function

```
FCombinedNavGridData::FCombinedNavGridData()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1157715"></a>

## FCombinedNavGridData::FCombinedNavGridData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 16 · function

```
FCombinedNavGridData::FCombinedNavGridData(const TArray<FNavLocalGridData> & SourceGrids)
```

AST · строки 16–16

```
16 Инициализирует — : FNavLocalGridData(SourceGrids)
16 Пустое тело функции.
```

<a id="sym-1157716"></a>

## UNavLocalGridManager::AddGridData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 33 · prototype

```
int32 UNavLocalGridManager::AddGridData(const FNavLocalGridData & GridData,bool bUpdate=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160371)

Комментарий исходника

```
adds new grid
```

<a id="sym-1157717"></a>

## UNavLocalGridManager::RemoveGridData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 36 · prototype

```
void UNavLocalGridManager::RemoveGridData(int32 GridId,bool bUpdate=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160372)

Комментарий исходника

```
removes grid
```

<a id="sym-1157718"></a>

## UNavLocalGridManager::RebuildGrids

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 39 · prototype

```
void UNavLocalGridManager::RebuildGrids()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160374)

Комментарий исходника

```
rebuild overlapping grids if needed
```

<a id="sym-1157719"></a>

## UNavLocalGridManager::FindPath

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 42 · prototype

```
bool UNavLocalGridManager::FindPath(const FVector & Start,const FVector & End,TArray<FVector> & PathPoints) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160381)

Комментарий исходника

```
tries to find a path using grids, returns false when start and end locations are not on the same grid
```

<a id="sym-1157720"></a>

## UNavLocalGridManager::SetCellSize

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 45 · prototype

```
bool UNavLocalGridManager::SetCellSize(float CellSize)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160373)

Комментарий исходника

```
set shared size of grid cell, allowed only when there's no grid added
```

<a id="sym-1157721"></a>

## UNavLocalGridManager::GetCellSize

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 48 · function

```
float UNavLocalGridManager::GetCellSize()
```

AST · строки 48–48

```
48 Возвращает GridCellSize
```

<a id="sym-1157722"></a>

## UNavLocalGridManager::SetMaxActiveSources

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 51 · prototype

```
void UNavLocalGridManager::SetMaxActiveSources(int32 NumActiveSources)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160377)

Комментарий исходника

```
set limit of source grids, 0 or negative means unlimited
```

<a id="sym-1157723"></a>

## UNavLocalGridManager::GetMaxActiveSources

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 54 · function

```
int32 UNavLocalGridManager::GetMaxActiveSources() const
```

AST · строки 54–54

```
54 Возвращает MaxActiveSourceGrids
```

<a id="sym-1157724"></a>

## UNavLocalGridManager::HasSourceGridLimit

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 57 · function

```
bool UNavLocalGridManager::HasSourceGridLimit() const
```

Результат определяет оператор > для левого операнда MaxActiveSourceGrids и правого операнда 0.

AST · строки 57–57

```
57 Возвращает MaxActiveSourceGrids > 0
```

<a id="sym-1157725"></a>

## UNavLocalGridManager::UpdateAccessTime

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 60 · prototype

```
void UNavLocalGridManager::UpdateAccessTime(int32 CombinedGridIdx)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160376)

Комментарий исходника

```
updates LastAccessTime in all source grids
```

<a id="sym-1157726"></a>

## UNavLocalGridManager::GetNumSources

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 63 · function

```
int32 UNavLocalGridManager::GetNumSources() const
```

Возвращает результат SourceGrids.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает SourceGrids.Num()
```

<a id="sym-1157727"></a>

## UNavLocalGridManager::GetNumGrids

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 66 · function

```
int32 UNavLocalGridManager::GetNumGrids() const
```

Возвращает результат CombinedGrids.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает CombinedGrids.Num()
```

<a id="sym-1157728"></a>

## UNavLocalGridManager::GetSourceData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 69 · function

```
const FNavLocalGridData & UNavLocalGridManager::GetSourceData(int32 SourceIdx) const
```

Возвращает результат индексирования SourceGrids значением SourceIdx. Проверка допустимости индекса внутри оператора [] зависит от типа SourceGrids.

Границы Ctags · строки 69–69

```
69 Возвращает SourceGrids[SourceIdx]
```

<a id="sym-1157729"></a>

## UNavLocalGridManager::GetGridData

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 72 · function

```
const FNavLocalGridData & UNavLocalGridManager::GetGridData(int32 GridIdx) const
```

Возвращает результат индексирования CombinedGrids значением GridIdx. Проверка допустимости индекса внутри оператора [] зависит от типа CombinedGrids.

Границы Ctags · строки 72–72

```
72 Возвращает CombinedGrids[GridIdx]
```

<a id="sym-1157730"></a>

## UNavLocalGridManager::GetGridValueAt

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 75 · prototype

```
uint8 UNavLocalGridManager::GetGridValueAt(const FVector & WorldLocation) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160380)

Комментарий исходника

```
find combined grid value at world location
```

<a id="sym-1157731"></a>

## UNavLocalGridManager::GetGridIndex

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 78 · prototype

```
int32 UNavLocalGridManager::GetGridIndex(const FVector & WorldLocation) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160379)

Комментарий исходника

```
find combined grid at location
```

<a id="sym-1157732"></a>

## UNavLocalGridManager::GetVersion

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 81 · function

```
int32 UNavLocalGridManager::GetVersion() const
```

AST · строки 81–81

```
81 Возвращает VersionNum
```

<a id="sym-1157733"></a>

## UNavLocalGridManager::SetLocalNavigationGridDensity

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 84 · prototype

```
bool UNavLocalGridManager::SetLocalNavigationGridDensity(UObject * WorldContextObject,float CellSize)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160388)

<a id="sym-1157734"></a>

## UNavLocalGridManager::AddLocalNavigationGridForPoint

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 88 · prototype

```
int32 UNavLocalGridManager::AddLocalNavigationGridForPoint(UObject * WorldContextObject,const FVector & Location,const int32 Radius2D=5,const float Height=100.0f,bool bRebuildGrids=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160382)

Комментарий исходника

```
creates new grid data for single point
```

<a id="sym-1157735"></a>

## UNavLocalGridManager::AddLocalNavigationGridForPoints

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 92 · prototype

```
int32 UNavLocalGridManager::AddLocalNavigationGridForPoints(UObject * WorldContextObject,const TArray<FVector> & Locations,const int32 Radius2D=5,const float Height=100.0f,bool bRebuildGrids=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160383)

Комментарий исходника

```
creates single grid data for set of points
```

<a id="sym-1157736"></a>

## UNavLocalGridManager::AddLocalNavigationGridForBox

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 95 · prototype

```
int32 UNavLocalGridManager::AddLocalNavigationGridForBox(UObject * WorldContextObject,const FVector & Location,FVector Extent=FVector (1,1,1),FRotator Rotation=FRotator::ZeroRotator,const int32 Radius2D=5,const float Height=100.0f,bool bRebuildGrids=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160384)

<a id="sym-1157737"></a>

## UNavLocalGridManager::AddLocalNavigationGridForCapsule

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 98 · prototype

```
int32 UNavLocalGridManager::AddLocalNavigationGridForCapsule(UObject * WorldContextObject,const FVector & Location,float CapsuleRadius,float CapsuleHalfHeight,const int32 Radius2D=5,const float Height=100.0f,bool bRebuildGrids=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160385)

<a id="sym-1157738"></a>

## UNavLocalGridManager::RemoveLocalNavigationGrid

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 101 · prototype

```
void UNavLocalGridManager::RemoveLocalNavigationGrid(UObject * WorldContextObject,int32 GridId,bool bRebuildGrids=true)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160386)

<a id="sym-1157739"></a>

## UNavLocalGridManager::FindLocalNavigationGridPath

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 104 · prototype

```
bool UNavLocalGridManager::FindLocalNavigationGridPath(UObject * WorldContextObject,const FVector & Start,const FVector & End,TArray<FVector> & PathPoints)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160387)

<a id="sym-1157740"></a>

## UNavLocalGridManager::GetCurrent

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 106 · prototype

```
UNavLocalGridManager * UNavLocalGridManager::GetCurrent(UWorld * World)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160389)

<a id="sym-1157741"></a>

## UNavLocalGridManager::GetCurrent

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 107 · prototype

```
UNavLocalGridManager * UNavLocalGridManager::GetCurrent(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160390)

<a id="sym-1157742"></a>

## UNavLocalGridManager::GetWorld

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 110 · prototype

```
UWorld * UNavLocalGridManager::GetWorld() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160391)

<a id="sym-1157743"></a>

## UNavLocalGridManager::ProjectGrids

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 126 · prototype

```
void UNavLocalGridManager::ProjectGrids(const TArray<int32> & GridIndices)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160375)

Комментарий исходника

```
projects combined grids to navigation data
```

<a id="sym-1157744"></a>

## UNavLocalGridManager::UpdateSourceGrids

Source/Runtime/AIModule/Classes/Navigation/NavLocalGridManager.h, строка 129 · prototype

```
bool UNavLocalGridManager::UpdateSourceGrids()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160378)

Комментарий исходника

```
ensures limit of source grids, removing oldest entries (LastAccessTime)
```

<a id="sym-1157745"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPathFollowing,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1157746"></a>

## FPathFollowingResultFlags::ToString

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 118 · prototype

```
FString FPathFollowingResultFlags::ToString(uint16 Value)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160398)

<a id="sym-1157747"></a>

## FPathFollowingResult::FPathFollowingResult

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 126 · function

```
FPathFollowingResult::FPathFollowingResult()
```

AST · строки 126–126

```
126 Инициализирует — : Flags(0), Code(EPathFollowingResult::Invalid)
126 Пустое тело функции.
```

<a id="sym-1157748"></a>

## FPathFollowingResult::FPathFollowingResult

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 127 · prototype

```
FPathFollowingResult::FPathFollowingResult(FPathFollowingResultFlags::Type InFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1157749"></a>

## FPathFollowingResult::FPathFollowingResult

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 128 · prototype

```
FPathFollowingResult::FPathFollowingResult(EPathFollowingResult::Type ResultCode,FPathFollowingResultFlags::Type ExtraFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1157750"></a>

## FPathFollowingResult::HasFlag

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 130 · function

```
bool FPathFollowingResult::HasFlag(FPathFollowingResultFlags::Type Flag) const
```

AST · строки 130–130

```
130 Возвращает (Flags & Flag) != 0
```

<a id="sym-1157751"></a>

## FPathFollowingResult::IsSuccess

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 132 · function

```
bool FPathFollowingResult::IsSuccess() const
```

Возвращает результат HasFlag с аргументами FPathFollowingResultFlags::Success. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает HasFlag(FPathFollowingResultFlags::Success)
```

<a id="sym-1157752"></a>

## FPathFollowingResult::IsFailure

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 133 · function

```
bool FPathFollowingResult::IsFailure() const
```

AST · строки 133–133

```
133 Возвращает !HasFlag(FPathFollowingResultFlags::Success)
```

<a id="sym-1157753"></a>

## FPathFollowingResult::IsInterrupted

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 134 · function

```
bool FPathFollowingResult::IsInterrupted() const
```

Возвращает результат HasFlag с аргументами FPathFollowingResultFlags::UserAbort | FPathFollowingResultFlags::NewRequest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает HasFlag(FPathFollowingResultFlags::UserAbort | FPathFollowingResultFlags::NewRequest)
```

<a id="sym-1157754"></a>

## FPathFollowingResult::ToString

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 136 · prototype

```
FString FPathFollowingResult::ToString() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160397)

<a id="sym-1157755"></a>

## FPathFollowingRequestResult::FPathFollowingRequestResult

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 169 · function

```
FPathFollowingRequestResult::FPathFollowingRequestResult()
```

AST · строки 169–169

```
169 Инициализирует — : MoveId(FAIRequestID::InvalidRequest), Code(EPathFollowingRequestResult::Failed)
169 Пустое тело функции.
```

<a id="sym-1157756"></a>

## FPathFollowingRequestResult::operator EPathFollowingRequestResult::Type

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 170 · function

```
FPathFollowingRequestResult::operator EPathFollowingRequestResult::Type() const
```

Границы Ctags · строки 170–170

```
170 Возвращает Code
```

<a id="sym-1157757"></a>

## UPathFollowingComponent::DECLARE_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 220 · prototype

```
UPathFollowingComponent::DECLARE_DELEGATE_TwoParams(FPostProcessMoveSignature,UPathFollowingComponent *,FVector &)
```

Явное объявление · строки 220–220

```
Объявляет одноадресный делегат. Аргументы объявления — (FPostProcessMoveSignature,UPathFollowingComponent *,FVector &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1157758"></a>

## UPathFollowingComponent::DECLARE_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 221 · prototype

```
UPathFollowingComponent::DECLARE_DELEGATE_OneParam(FRequestCompletedSignature,EPathFollowingResult::Type)
```

Явное объявление · строки 221–221

```
Объявляет одноадресный делегат. Аргументы объявления — (FRequestCompletedSignature,EPathFollowingResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1157759"></a>

## UPathFollowingComponent::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 222 · prototype

```
UPathFollowingComponent::DECLARE_MULTICAST_DELEGATE_TwoParams(FMoveCompletedSignature,FAIRequestID,EPathFollowingResult::Type)
```

Явное объявление · строки 222–222

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoveCompletedSignature,FAIRequestID,EPathFollowingResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1157760"></a>

## UPathFollowingComponent::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 223 · prototype

```
UPathFollowingComponent::DECLARE_MULTICAST_DELEGATE_TwoParams(FMoveComplete,FAIRequestID,const FPathFollowingResult &)
```

Явное объявление · строки 223–223

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoveComplete,FAIRequestID,const FPathFollowingResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1157761"></a>

## UPathFollowingComponent::OnRegister

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 232 · prototype

```
void UPathFollowingComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160423)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-1157762"></a>

## UPathFollowingComponent::TickComponent

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 233 · prototype

```
void UPathFollowingComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160424)

<a id="sym-1157763"></a>

## UPathFollowingComponent::Initialize

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 237 · prototype

```
void UPathFollowingComponent::Initialize()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160419)

Комментарий исходника

```
initialize component to use
```

<a id="sym-1157764"></a>

## UPathFollowingComponent::Cleanup

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 240 · prototype

```
void UPathFollowingComponent::Cleanup()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160420)

Комментарий исходника

```
cleanup component before destroying
```

<a id="sym-1157765"></a>

## UPathFollowingComponent::UpdateCachedComponents

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 243 · prototype

```
void UPathFollowingComponent::UpdateCachedComponents()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160421)

Комментарий исходника

```
updates cached pointers to relevant owner's components
```

<a id="sym-1157766"></a>

## UPathFollowingComponent::RequestMove

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 248 · prototype

```
FAIRequestID UPathFollowingComponent::RequestMove(const FAIMoveRequest & RequestData,FNavPathSharedPtr InPath)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160408)

Комментарий исходника

```
start movement along path
@return MoveId of requested move
```

<a id="sym-1157767"></a>

## UPathFollowingComponent::AbortMove

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 251 · prototype

```
void UPathFollowingComponent::AbortMove(const UObject & Instigator,FPathFollowingResultFlags::Type AbortFlags,FAIRequestID RequestID=FAIRequestID::CurrentRequest,EPathFollowingVelocityMode VelocityMode=EPathFollowingVelocityMode::Reset)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160409)

Комментарий исходника

```
aborts following path
```

<a id="sym-1157768"></a>

## UPathFollowingComponent::RequestMoveWithImmediateFinish

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 256 · prototype

```
FAIRequestID UPathFollowingComponent::RequestMoveWithImmediateFinish(EPathFollowingResult::Type Result,EPathFollowingVelocityMode VelocityMode=EPathFollowingVelocityMode::Reset)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160410)

Комментарий исходника

```
create new request and finish it immediately (e.g. already at goal)
 @return MoveId of requested (and already finished) move
```

<a id="sym-1157769"></a>

## UPathFollowingComponent::PauseMove

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 260 · prototype

```
void UPathFollowingComponent::PauseMove(FAIRequestID RequestID=FAIRequestID::CurrentRequest,EPathFollowingVelocityMode VelocityMode=EPathFollowingVelocityMode::Reset)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160411)

Комментарий исходника

```
pause path following
 @param RequestID - request to pause, FAIRequestID::CurrentRequest means pause current request, regardless of its ID
```

<a id="sym-1157770"></a>

## UPathFollowingComponent::ResumeMove

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 264 · prototype

```
void UPathFollowingComponent::ResumeMove(FAIRequestID RequestID=FAIRequestID::CurrentRequest)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160412)

Комментарий исходника

```
resume path following
 @param RequestID - request to resume, FAIRequestID::CurrentRequest means restor current request, regardless of its ID
```

<a id="sym-1157771"></a>

## UPathFollowingComponent::OnPathFinished

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 267 · prototype

```
void UPathFollowingComponent::OnPathFinished(const FPathFollowingResult & Result)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160414)

Комментарий исходника

```
notify about finished movement
```

<a id="sym-1157772"></a>

## UPathFollowingComponent::OnPathFinished

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 269 · function

```
void UPathFollowingComponent::OnPathFinished(EPathFollowingResult::Type ResultCode,uint16 ExtraResultFlags)
```

AST · строки 269–269

```
269 Вызывает OnPathFinished(FPathFollowingResult(ResultCode, ExtraResultFlags))
```

<a id="sym-1157773"></a>

## UPathFollowingComponent::OnSegmentFinished

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 272 · prototype

```
void UPathFollowingComponent::OnSegmentFinished()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160416)

Комментарий исходника

```
notify about finishing move along current path segment
```

<a id="sym-1157774"></a>

## UPathFollowingComponent::OnPathUpdated

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 275 · prototype

```
void UPathFollowingComponent::OnPathUpdated()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160417)

Комментарий исходника

```
notify about changing current path: new pointer or update from path event
```

<a id="sym-1157775"></a>

## UPathFollowingComponent::SetMovementComponent

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 283 · prototype

```
void UPathFollowingComponent::SetMovementComponent(UNavMovementComponent * MoveComp)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160418)

Комментарий исходника

```
set associated movement component.
Note: This function is deprecated and was marked final to purposely alert users that this function should no longer be overriden
Users should instead override SetNavMovementInterface(INavMovementInterface* NavMovementInterface)!
```

<a id="sym-1157776"></a>

## UPathFollowingComponent::SetNavMovementInterface

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 286 · prototype

```
void UPathFollowingComponent::SetNavMovementInterface(INavMovementInterface * NavMoveInterface)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160425)

Комментарий исходника

```
set associated nav movement interface
```

<a id="sym-1157777"></a>

## UPathFollowingComponent::GetMoveFocus

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 289 · prototype

```
FVector UPathFollowingComponent::GetMoveFocus(bool bAllowStrafe) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160428)

Комментарий исходника

```
get current focal point of movement
```

<a id="sym-1157778"></a>

## UPathFollowingComponent::HasReached

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 296 · prototype

```
bool UPathFollowingComponent::HasReached(const FVector & TestPoint,EPathFollowingReachMode ReachMode,float AcceptanceRadius=UPathFollowingComponent::DefaultAcceptanceRadius) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160437)

Комментарий исходника

```
simple test for stationary agent (used as early finish condition), check if reached given point
 @param TestPoint - point to test
 @param AcceptanceRadius - allowed 2D distance
 @param ReachMode - modifiers for AcceptanceRadius
```

<a id="sym-1157779"></a>

## UPathFollowingComponent::HasReached

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 304 · prototype

```
bool UPathFollowingComponent::HasReached(const AActor & TestGoal,EPathFollowingReachMode ReachMode,float AcceptanceRadius=UPathFollowingComponent::DefaultAcceptanceRadius,bool bUseNavAgentGoalLocation=true) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160438)

Комментарий исходника

```
simple test for stationary agent (used as early finish condition), check if reached given goal
 @param TestGoal - actor to test
 @param AcceptanceRadius - allowed 2D distance
 @param ReachMode - modifiers for AcceptanceRadius
 @param bUseNavAgentGoalLocation - true: if the goal is a nav agent, we will use their nav agent location rather than their actual location
```

<a id="sym-1157780"></a>

## UPathFollowingComponent::HasReached

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 307 · prototype

```
bool UPathFollowingComponent::HasReached(const FAIMoveRequest & MoveRequest) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160439)

Комментарий исходника

```
simple test for stationary agent (used as early finish condition), check if reached target specified in move request
```

<a id="sym-1157781"></a>

## UPathFollowingComponent::SetBlockDetectionState

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 310 · prototype

```
void UPathFollowingComponent::SetBlockDetectionState(bool bEnable)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160455)

Комментарий исходника

```
update state of block detection
```

<a id="sym-1157782"></a>

## UPathFollowingComponent::IsBlockDetectionActive

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 313 · function

```
bool UPathFollowingComponent::IsBlockDetectionActive() const
```

AST · строки 313–313

```
313 Возвращает bUseBlockDetection
```

<a id="sym-1157783"></a>

## UPathFollowingComponent::SetBlockDetection

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 316 · prototype

```
void UPathFollowingComponent::SetBlockDetection(float DistanceThreshold,float Interval,int32 NumSamples)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160454)

Комментарий исходника

```
set block detection params
```

<a id="sym-1157784"></a>

## UPathFollowingComponent::IsDecelerating

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 319 · function

```
bool UPathFollowingComponent::IsDecelerating() const
```

AST · строки 319–319

```
319 Возвращает bIsDecelerating
```

<a id="sym-1157785"></a>

## UPathFollowingComponent::IsStopMovementOnFinishActive

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 322 · function

```
bool UPathFollowingComponent::IsStopMovementOnFinishActive() const
```

AST · строки 322–322

```
322 Возвращает bStopMovementOnFinish
```

<a id="sym-1157786"></a>

## UPathFollowingComponent::SetStopMovementOnFinish

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 325 · function

```
void UPathFollowingComponent::SetStopMovementOnFinish(bool bEnable)
```

Выполняет присваивание bStopMovementOnFinish из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 325–325

```
325 Записывает в bStopMovementOnFinish значение bEnable
```

<a id="sym-1157787"></a>

## UPathFollowingComponent::SetPreciseReachThreshold

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 328 · prototype

```
void UPathFollowingComponent::SetPreciseReachThreshold(float AgentRadiusMultiplier,float AgentHalfHeightMultiplier)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160460)

Комментарий исходника

```
set threshold for precise reach tests in intermediate goals (minimal test radius)
```

<a id="sym-1157788"></a>

## UPathFollowingComponent::SetLastMoveAtGoal

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 331 · prototype

```
void UPathFollowingComponent::SetLastMoveAtGoal(bool bFinishedAtGoal)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160480)

Комментарий исходника

```
set status of last requested move, works only in Idle state
```

<a id="sym-1157789"></a>

## UPathFollowingComponent::GetRemainingPathCost

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 335 · prototype

```
FVector::FReal UPathFollowingComponent::GetRemainingPathCost() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160461)

Комментарий исходника

```
@returns estimated cost of unprocessed path segments
@NOTE 0 means, that component is following final path segment or doesn't move
```

<a id="sym-1157790"></a>

## UPathFollowingComponent::GetCurrentNavLocation

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 338 · prototype

```
FNavLocation UPathFollowingComponent::GetCurrentNavLocation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160462)

Комментарий исходника

```
Returns current location on navigation data
```

<a id="sym-1157791"></a>

## UPathFollowingComponent::GetStatus

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 340 · function

```
EPathFollowingStatus::Type UPathFollowingComponent::GetStatus() const
```

AST с фрагментами · строки 340–345

```
342 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Status;
344 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1157792"></a>

## UPathFollowingComponent::GetAcceptanceRadius

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 346 · function

```
float UPathFollowingComponent::GetAcceptanceRadius() const
```

AST · строки 346–346

```
346 Возвращает AcceptanceRadius
```

<a id="sym-1157793"></a>

## UPathFollowingComponent::GetDefaultAcceptanceRadius

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 347 · function

```
float UPathFollowingComponent::GetDefaultAcceptanceRadius() const
```

AST · строки 347–347

```
347 Возвращает MyDefaultAcceptanceRadius
```

<a id="sym-1157794"></a>

## UPathFollowingComponent::SetAcceptanceRadius

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 348 · prototype

```
void UPathFollowingComponent::SetAcceptanceRadius(const float InAcceptanceRadius)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160407)

<a id="sym-1157795"></a>

## UPathFollowingComponent::GetMoveGoal

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 349 · function

```
AActor * UPathFollowingComponent::GetMoveGoal() const
```

Возвращает результат DestinationActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–349

```
349 Возвращает DestinationActor.Get()
```

<a id="sym-1157796"></a>

## UPathFollowingComponent::HasPartialPath

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 350 · function

```
bool UPathFollowingComponent::HasPartialPath() const
```

AST · строки 350–350

```
350 Возвращает Path.IsValid() && Path->IsPartial()
```

<a id="sym-1157797"></a>

## UPathFollowingComponent::DidMoveReachGoal

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 351 · function

```
bool UPathFollowingComponent::DidMoveReachGoal() const
```

AST с фрагментами · строки 351–356

```
353 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return bLastMoveReachedGoal && (Status == EPathFollowingStatus::Idle);
355 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1157798"></a>

## UPathFollowingComponent::GetCurrentRequestId

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 358 · function

```
FAIRequestID UPathFollowingComponent::GetCurrentRequestId() const
```

AST · строки 358–358

```
358 Возвращает CurrentRequestId
```

<a id="sym-1157799"></a>

## UPathFollowingComponent::GetCurrentPathIndex

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 359 · function

```
uint32 UPathFollowingComponent::GetCurrentPathIndex() const
```

AST · строки 359–359

```
359 Возвращает MoveSegmentStartIndex
```

<a id="sym-1157800"></a>

## UPathFollowingComponent::GetNextPathIndex

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 360 · function

```
uint32 UPathFollowingComponent::GetNextPathIndex() const
```

AST · строки 360–360

```
360 Возвращает MoveSegmentEndIndex
```

<a id="sym-1157801"></a>

## UPathFollowingComponent::GetCurrentCustomLinkOb

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 361 · function

```
UObject * UPathFollowingComponent::GetCurrentCustomLinkOb() const
```

Возвращает результат CurrentCustomLinkOb.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–361

```
361 Возвращает CurrentCustomLinkOb.Get()
```

<a id="sym-1157802"></a>

## UPathFollowingComponent::GetCurrentTargetLocation

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 362 · function

```
FVector UPathFollowingComponent::GetCurrentTargetLocation() const
```

AST · строки 362–362

```
362 Возвращает *CurrentDestination
```

<a id="sym-1157803"></a>

## UPathFollowingComponent::GetCurrentTargetLocationBased

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 363 · function

```
FBasedPosition UPathFollowingComponent::GetCurrentTargetLocationBased() const
```

AST · строки 363–363

```
363 Возвращает CurrentDestination
```

<a id="sym-1157804"></a>

## UPathFollowingComponent::GetMoveGoalLocationOffset

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 364 · function

```
FVector UPathFollowingComponent::GetMoveGoalLocationOffset() const
```

AST · строки 364–364

```
364 Возвращает MoveOffset
```

<a id="sym-1157805"></a>

## UPathFollowingComponent::HasStartedNavLinkMove

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 365 · function

```
bool UPathFollowingComponent::HasStartedNavLinkMove() const
```

AST · строки 365–365

```
365 Возвращает bWalkingNavLinkStart
```

<a id="sym-1157806"></a>

## UPathFollowingComponent::IsCurrentSegmentNavigationLink

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 366 · prototype

```
bool UPathFollowingComponent::IsCurrentSegmentNavigationLink() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160463)

<a id="sym-1157807"></a>

## UPathFollowingComponent::GetCurrentDirection

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 367 · prototype

```
FVector UPathFollowingComponent::GetCurrentDirection() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160464)

<a id="sym-1157808"></a>

## UPathFollowingComponent::GetCurrentMoveInput

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 369 · function

```
FVector UPathFollowingComponent::GetCurrentMoveInput() const
```

AST · строки 369–369

```
369 Возвращает CurrentMoveInput
```

<a id="sym-1157809"></a>

## UPathFollowingComponent::HasMovementAuthority

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 372 · function

```
bool UPathFollowingComponent::HasMovementAuthority() const
```

AST · строки 372–372

```
372 Возвращает (NavMovementInterface == nullptr) || NavMovementInterface->CanStopPathFollowing()
```

<a id="sym-1157810"></a>

## UPathFollowingComponent::GetPath

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 374 · function

```
const FNavPathSharedPtr UPathFollowingComponent::GetPath() const
```

AST · строки 374–374

```
374 Возвращает Path
```

<a id="sym-1157811"></a>

## UPathFollowingComponent::HasValidPath

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 375 · function

```
bool UPathFollowingComponent::HasValidPath() const
```

AST · строки 375–375

```
375 Возвращает Path.IsValid() && Path->IsValid()
```

<a id="sym-1157812"></a>

## UPathFollowingComponent::HasDirectPath

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 376 · prototype

```
bool UPathFollowingComponent::HasDirectPath() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160465)

<a id="sym-1157813"></a>

## UPathFollowingComponent::GetStatusDesc

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 379 · prototype

```
FString UPathFollowingComponent::GetStatusDesc() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160466)

Комментарий исходника

```
readable name of current status
```

<a id="sym-1157814"></a>

## UPathFollowingComponent::GetResultDesc

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 381 · prototype

```
FString UPathFollowingComponent::GetResultDesc(EPathFollowingResult::Type Result) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160467)

Комментарий исходника

```
readable name of result enum
```

<a id="sym-1157815"></a>

## UPathFollowingComponent::SetDestinationActor

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 383 · prototype

```
void UPathFollowingComponent::SetDestinationActor(const AActor * InDestinationActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160432)

<a id="sym-1157816"></a>

## UPathFollowingComponent::GetCurrentPathElement

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 387 · function

```
int32 UPathFollowingComponent::GetCurrentPathElement() const
```

AST · строки 387–387

```
387 Возвращает MoveSegmentEndIndex
```

<a id="sym-1157817"></a>

## UPathFollowingComponent::GetDebugStringTokens

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 389 · prototype

```
void UPathFollowingComponent::GetDebugStringTokens(TArray<FString> & Tokens,TArray<EPathFollowingDebugTokens::Type> & Flags) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160470)

<a id="sym-1157818"></a>

## UPathFollowingComponent::GetDebugString

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 390 · prototype

```
FString UPathFollowingComponent::GetDebugString() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160471)

<a id="sym-1157819"></a>

## UPathFollowingComponent::DisplayDebug

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 392 · prototype

```
void UPathFollowingComponent::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160468)

<a id="sym-1157820"></a>

## UPathFollowingComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 394 · prototype

```
void UPathFollowingComponent::DescribeSelfToVisLog(struct FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160469)

<a id="sym-1157821"></a>

## UPathFollowingComponent::OnActorBump

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 399 · prototype

```
void UPathFollowingComponent::OnActorBump(AActor * SelfActor,AActor * OtherActor,FVector NormalImpulse,const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160449)

Комментарий исходника

```
called when moving agent collides with another actor
```

<a id="sym-1157822"></a>

## UPathFollowingComponent::OnUnableToMove

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 402 · prototype

```
void UPathFollowingComponent::OnUnableToMove(const UObject & Instigator)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160474)

Комментарий исходника

```
~ IPathFollowingAgentInterface begin
```

<a id="sym-1157823"></a>

## UPathFollowingComponent::OnStartedFalling

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 403 · prototype

```
void UPathFollowingComponent::OnStartedFalling()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160475)

<a id="sym-1157824"></a>

## UPathFollowingComponent::OnLanded

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 404 · function

```
void UPathFollowingComponent::OnLanded()
```

AST · строки 404–404

```
404 Пустое тело функции.
```

<a id="sym-1157825"></a>

## UPathFollowingComponent::IsFollowingNavLink

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 405 · prototype

```
bool UPathFollowingComponent::IsFollowingNavLink() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160472)

<a id="sym-1157826"></a>

## UPathFollowingComponent::IsPathFollowingAllowed

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 409 · prototype

```
bool UPathFollowingComponent::IsPathFollowingAllowed() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160473)

Комментарий исходника

```
Check if path following can be activated
```

<a id="sym-1157827"></a>

## UPathFollowingComponent::FinishUsingCustomLink

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 412 · prototype

```
void UPathFollowingComponent::FinishUsingCustomLink(INavLinkCustomInterface * CustomNavLink)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160447)

Комментарий исходника

```
call when moving agent finishes using custom nav link, returns control back to path following
```

<a id="sym-1157828"></a>

## UPathFollowingComponent::OnPathfindingQuery

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 415 · function

```
void UPathFollowingComponent::OnPathfindingQuery(FPathFindingQuery & Query)
```

AST · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-1157829"></a>

## UPathFollowingComponent::LockResource

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 418 · prototype

```
void UPathFollowingComponent::LockResource(EAIRequestPriority::Type LockSource)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160476)

Комментарий исходника

```
~ IAIResourceInterface begin
```

<a id="sym-1157830"></a>

## UPathFollowingComponent::ClearResourceLock

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 419 · prototype

```
void UPathFollowingComponent::ClearResourceLock(EAIRequestPriority::Type LockSource)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160477)

<a id="sym-1157831"></a>

## UPathFollowingComponent::ForceUnlockResource

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 420 · prototype

```
void UPathFollowingComponent::ForceUnlockResource()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160478)

<a id="sym-1157832"></a>

## UPathFollowingComponent::IsResourceLocked

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 421 · prototype

```
bool UPathFollowingComponent::IsResourceLocked() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160479)

<a id="sym-1157833"></a>

## UPathFollowingComponent::OnPathEvent

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 425 · prototype

```
void UPathFollowingComponent::OnPathEvent(FNavigationPath * InPath,ENavPathEvent::Type Event)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160405)

Комментарий исходника

```
path observer
```

<a id="sym-1157834"></a>

## UPathFollowingComponent::LogPathHelper

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 428 · prototype

```
void UPathFollowingComponent::LogPathHelper(const AActor * LogOwner,FNavPathSharedPtr InLogPath,const AActor * LogGoalActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160402)

Комментарий исходника

```
helper function for sending a path for visual log
```

<a id="sym-1157835"></a>

## UPathFollowingComponent::LogPathHelper

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 429 · prototype

```
void UPathFollowingComponent::LogPathHelper(const AActor * LogOwner,FNavigationPath * InLogPath,const AActor * LogGoalActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160401)

<a id="sym-1157836"></a>

## UPathFollowingComponent::GetPathActionType

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 432 · prototype

```
EPathFollowingAction::Type UPathFollowingComponent::GetPathActionType() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160482)

<a id="sym-1157837"></a>

## UPathFollowingComponent::GetPathDestination

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 435 · prototype

```
FVector UPathFollowingComponent::GetPathDestination() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160483)

<a id="sym-1157838"></a>

## UPathFollowingComponent::SetStatus

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 444 · prototype

```
void UPathFollowingComponent::SetStatus(EPathFollowingStatus::Type InStatus)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160400)

Комментарий исходника

```
Sets the current status and activates/deactivates the component if necessary
```

<a id="sym-1157839"></a>

## UPathFollowingComponent::ExtractNavigationFilter

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 618 · prototype

```
FSharedConstNavQueryFilter UPathFollowingComponent::ExtractNavigationFilter(const FAIMoveRequest & RequestData,FNavPathSharedPtr InPath) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160429)

Комментарий исходника

```
extract the navigation filter that should be used based on the provided MoveRequest and NavPath
```

<a id="sym-1157840"></a>

## UPathFollowingComponent::Reset

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 621 · prototype

```
void UPathFollowingComponent::Reset()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160430)

Комментарий исходника

```
reset path following data
```

<a id="sym-1157841"></a>

## UPathFollowingComponent::OnNewPawn

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 625 · prototype

```
void UPathFollowingComponent::OnNewPawn(APawn * NewPawn)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160422)

Комментарий исходника

```
Called if owning Controller possesses new pawn or ends up pawn-less. 
Doesn't get called if owner is not an AContoller
```

<a id="sym-1157842"></a>

## UPathFollowingComponent::ShouldCheckPathOnResume

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 628 · prototype

```
bool UPathFollowingComponent::ShouldCheckPathOnResume() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160413)

Комментарий исходника

```
should verify if agent if still on path ater movement has been resumed?
```

<a id="sym-1157843"></a>

## UPathFollowingComponent::SetMoveSegment

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 631 · prototype

```
void UPathFollowingComponent::SetMoveSegment(int32 SegmentStartIndex)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160433)

Комментарий исходника

```
sets variables related to current move segment
```

<a id="sym-1157844"></a>

## UPathFollowingComponent::FollowPathSegment

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 634 · prototype

```
void UPathFollowingComponent::FollowPathSegment(float DeltaTime)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160436)

Комментарий исходника

```
follow current path segment
```

<a id="sym-1157845"></a>

## UPathFollowingComponent::UpdatePathSegment

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 637 · prototype

```
void UPathFollowingComponent::UpdatePathSegment()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160435)

Комментарий исходника

```
check state of path following, update move segment if needed
```

<a id="sym-1157846"></a>

## UPathFollowingComponent::StartUsingCustomLink

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 640 · prototype

```
void UPathFollowingComponent::StartUsingCustomLink(INavLinkCustomInterface * CustomNavLink,const FVector & DestPoint)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160446)

Комментарий исходника

```
next path segment if custom nav link, try passing control to it
```

<a id="sym-1157847"></a>

## UPathFollowingComponent::UpdateBlockDetection

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 643 · prototype

```
bool UPathFollowingComponent::UpdateBlockDetection()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160453)

Комментарий исходника

```
update blocked movement detection, @returns true if new sample was added
```

<a id="sym-1157848"></a>

## UPathFollowingComponent::UpdateDecelerationData

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 646 · prototype

```
void UPathFollowingComponent::UpdateDecelerationData()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160458)

Комментарий исходника

```
updates braking distance and deceleration segment
```

<a id="sym-1157849"></a>

## UPathFollowingComponent::HasReachedDestination

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 649 · prototype

```
bool UPathFollowingComponent::HasReachedDestination(const FVector & CurrentLocation) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160440)

Комментарий исходника

```
check if move is completed
```

<a id="sym-1157850"></a>

## UPathFollowingComponent::HasReachedCurrentTarget

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 652 · prototype

```
bool UPathFollowingComponent::HasReachedCurrentTarget(const FVector & CurrentLocation) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160441)

Комментарий исходника

```
check if segment is completed
```

<a id="sym-1157851"></a>

## UPathFollowingComponent::HasReachedInternal

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 655 · prototype

```
bool UPathFollowingComponent::HasReachedInternal(const FVector & GoalLocation,float GoalRadius,float GoalHalfHeight,const FVector & AgentLocation,float RadiusThreshold,float AgentRadiusMultiplier) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160442)

Комментарий исходника

```
check if moving agent has reached goal defined by cylinder
```

<a id="sym-1157852"></a>

## UPathFollowingComponent::ResetMoveSegmentCustomLinkCache

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 658 · prototype

```
void UPathFollowingComponent::ResetMoveSegmentCustomLinkCache()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160450)

Комментарий исходника

```
reset the cached information about CustomLinks on the next MoveSegment
```

<a id="sym-1157853"></a>

## UPathFollowingComponent::IsOnPath

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 661 · prototype

```
bool UPathFollowingComponent::IsOnPath() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160451)

Комментарий исходника

```
check if agent is on path
```

<a id="sym-1157854"></a>

## UPathFollowingComponent::IsBlocked

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 664 · prototype

```
bool UPathFollowingComponent::IsBlocked() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160452)

Комментарий исходника

```
check if movement is blocked
```

<a id="sym-1157855"></a>

## UPathFollowingComponent::SetNextMoveSegment

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 667 · function

```
void UPathFollowingComponent::SetNextMoveSegment()
```

AST · строки 667–667

```
667 Вызывает SetMoveSegment(GetNextPathIndex())
```

<a id="sym-1157856"></a>

## UPathFollowingComponent::StoreRequestId

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 670 · function

```
void UPathFollowingComponent::StoreRequestId()
```

AST · строки 670–670

```
670 Записывает в CurrentRequestId значение UPathFollowingComponent::GetNextRequestId()
```

<a id="sym-1157857"></a>

## UPathFollowingComponent::GetNextRequestId

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 672 · function

```
uint32 UPathFollowingComponent::GetNextRequestId()
```

AST · строки 672–672

```
672 Возвращает NextRequestId++
```

<a id="sym-1157858"></a>

## UPathFollowingComponent::DetermineStartingPathPoint

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 678 · prototype

```
int32 UPathFollowingComponent::DetermineStartingPathPoint(const FNavigationPath * ConsideredPath) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160431)

Комментарий исходника

```
Checks if this PathFollowingComponent is already on path, and
if so determines index of next path point
@return what PathFollowingComponent thinks should be next path point. INDEX_NONE if given path is invalid
@note this function does not set MoveSegmentEndIndex
```

<a id="sym-1157859"></a>

## UPathFollowingComponent::DetermineCurrentTargetPathPoint

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 681 · prototype

```
int32 UPathFollowingComponent::DetermineCurrentTargetPathPoint(int32 StartIndex)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160434)

Комментарий исходника

```
@return index of path point, that should be target of current move segment
```

<a id="sym-1157860"></a>

## UPathFollowingComponent::UpdateMovementComponent

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 685 · prototype

```
bool UPathFollowingComponent::UpdateMovementComponent(bool bForce=false)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160448)

Комментарий исходника

```
check if movement component is valid or tries to grab one from owner 
@param bForce results in looking for owner's movement component even if pointer to one is already cached
```

<a id="sym-1157861"></a>

## UPathFollowingComponent::HandlePathUpdateEvent

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 689 · prototype

```
bool UPathFollowingComponent::HandlePathUpdateEvent()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160406)

Комментарий исходника

```
called after receiving update event from current path
 @return false if path was not accepted and move request needs to be aborted
```

<a id="sym-1157862"></a>

## UPathFollowingComponent::OnWaitingPathTimeout

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 692 · prototype

```
void UPathFollowingComponent::OnWaitingPathTimeout()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160481)

Комментарий исходника

```
called from timer if component spends too much time in Waiting state
```

<a id="sym-1157863"></a>

## UPathFollowingComponent::ResetBlockDetectionData

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 695 · prototype

```
void UPathFollowingComponent::ResetBlockDetectionData()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160456)

Комментарий исходника

```
clears Block Detection stored data effectively resetting the mechanism
```

<a id="sym-1157864"></a>

## UPathFollowingComponent::ForceBlockDetectionUpdate

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 698 · prototype

```
void UPathFollowingComponent::ForceBlockDetectionUpdate()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160457)

Комментарий исходника

```
force creating new location sample for block detection
```

<a id="sym-1157865"></a>

## UPathFollowingComponent::UpdateMoveFocus

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 701 · prototype

```
void UPathFollowingComponent::UpdateMoveFocus()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160459)

Комментарий исходника

```
set move focus in AI owner
```

<a id="sym-1157866"></a>

## UPathFollowingComponent::ShouldStopMovementOnPathFinished

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 704 · prototype

```
bool UPathFollowingComponent::ShouldStopMovementOnPathFinished() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160415)

Комментарий исходника

```
defines if the agent should reset his velocity when the path is finished
```

<a id="sym-1157867"></a>

## UPathFollowingComponent::FindPreciseAcceptanceRadiusTestsStartNodeIndex

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 709 · prototype

```
int32 UPathFollowingComponent::FindPreciseAcceptanceRadiusTestsStartNodeIndex(const FNavigationPath & PathInstance,const FVector & GoalLocation) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160443)

Комментарий исходника

```
For given path finds a path node at which
PathfollowingComponent should start doing 
precise is-goal-in-acceptance-radius  tests
```

<a id="sym-1157868"></a>

## UPathFollowingComponent::GetFinalAcceptanceRadius

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 714 · prototype

```
float UPathFollowingComponent::GetFinalAcceptanceRadius(const FNavigationPath & PathInstance,const FVector OriginalGoalLocation,const FVector * PathEndOverride=nullptr) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160444)

Комментарий исходника

```
Based on Path's properties, original move goal location and requested AcceptanceRadius
this function calculates actual acceptance radius to apply when testing if the agent
has successfully reached requested goal's vicinity
```

<a id="sym-1157869"></a>

## UPathFollowingComponent::DebugReachTest

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 717 · prototype

```
void UPathFollowingComponent::DebugReachTest(float & CurrentDot,float & CurrentDistance,float & CurrentHeight,uint8 & bDotFailed,uint8 & bDistanceFailed,uint8 & bHeightFailed) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160445)

Комментарий исходника

```
debug point reach test values
```

<a id="sym-1157870"></a>

## UPathFollowingComponent::OnNavigationInitDone

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 721 · prototype

```
void UPathFollowingComponent::OnNavigationInitDone()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160426)

Комментарий исходника

```
called when NavigationSystem finishes initial navigation data registration.
This is usually required by AI agents hand-placed on levels to find MyNavData
```

<a id="sym-1157871"></a>

## UPathFollowingComponent::OnNavDataRegistered

Source/Runtime/AIModule/Classes/Navigation/PathFollowingComponent.h, строка 727 · prototype

```
void UPathFollowingComponent::OnNavDataRegistered(ANavigationData * NavData)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160427)

Комментарий исходника

```
called when NavigationSystem registers new navigation data type while this component
instance has empty MyNavData. This is usually the case for AI agents hand-placed
on levels.
```

<a id="sym-1157872"></a>

## UPathFollowingManager::UPathFollowingManager

Source/Runtime/AIModule/Classes/Navigation/PathFollowingManager.h, строка 17 · prototype

```
UPathFollowingManager::UPathFollowingManager(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160484)

<a id="sym-1157873"></a>

## UPathFollowingManager::StopMovement

Source/Runtime/AIModule/Classes/Navigation/PathFollowingManager.h, строка 19 · prototype

```
void UPathFollowingManager::StopMovement(const AController & Controller)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160486)

<a id="sym-1157874"></a>

## UPathFollowingManager::IsFollowingAPath

Source/Runtime/AIModule/Classes/Navigation/PathFollowingManager.h, строка 20 · prototype

```
bool UPathFollowingManager::IsFollowingAPath(const AController & Controller)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160487)

<a id="sym-1157875"></a>

## FRecastNeighbour::operator dtPolyRef

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 41 · function

```
FRecastNeighbour::operator dtPolyRef() const
```

Границы Ctags · строки 41–44

```
43 Возвращает NodeRef
```

<a id="sym-1157876"></a>

## FRecastNeighbour::FRecastNeighbour

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 47 · function

```
FRecastNeighbour::FRecastNeighbour(dtPolyRef InNodeRef,unsigned char InSide=0)
```

AST · строки 47–50

```
48 Инициализирует — : NodeRef{ InNodeRef } , Side{ InSide }
50 Пустое тело функции.
```

<a id="sym-1157877"></a>

## FRecastAStarResult::Reset

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 58 · function

```
void FRecastAStarResult::Reset(const int32 PathLength)
```

Передаёт управление data.resize с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает data.resize(0)
```

<a id="sym-1157878"></a>

## FRecastAStarResult::AddZeroed

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 62 · function

```
void FRecastAStarResult::AddZeroed(const int32 PathLength)
```

Передаёт управление data.resize с аргументами PathLength. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает data.resize(PathLength)
```

<a id="sym-1157879"></a>

## FRecastAStarResult::SetPathInfo

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 67 · prototype

```
dtPolyRef FRecastAStarResult::SetPathInfo(const int32 Index,const FRecastAStarSearchNode & SearchNode)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160492)

<a id="sym-1157880"></a>

## FRecastGraphWrapper::FRecastGraphWrapper

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 77 · function

```
FRecastGraphWrapper::FRecastGraphWrapper()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1157881"></a>

## FRecastGraphWrapper::Initialize

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 81 · prototype

```
void FRecastGraphWrapper::Initialize(const ARecastNavMesh * InRecastNavMeshActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160488)

Комментарий исходника

```
Initialization of the wrapper from the RecastNavMesh pointer
```

<a id="sym-1157882"></a>

## FRecastGraphWrapper::ConvertToRecastStatus

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 84 · prototype

```
dtStatus FRecastGraphWrapper::ConvertToRecastStatus(const FRecastAStar & Algo,const FRecastGraphAStarFilter & Filter,const EGraphAStarResult AStarResult) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160491)

Комментарий исходника

```
Implementation that converts EGraphAStarResult into a dtStatus
```

<a id="sym-1157883"></a>

## FRecastGraphWrapper::IsValidRef

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 90 · function

```
bool FRecastGraphWrapper::IsValidRef(const dtPolyRef & NodeRef) const
```

Результат определяет оператор != для левого операнда NodeRef и правого операнда INVALID_NAVNODEREF.

AST · строки 90–93

```
92 Возвращает NodeRef != INVALID_NAVNODEREF
```

<a id="sym-1157884"></a>

## FRecastGraphWrapper::GetNeighbour

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 94 · prototype

```
FRecastNeighbour FRecastGraphWrapper::GetNeighbour(const FRecastAStarSearchNode & Node,const int32 NeighbourIndex) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160490)

<a id="sym-1157885"></a>

## FRecastGraphWrapper::GetRecastQuery

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 97 · function

```
const dtNavMeshQuery & FRecastGraphWrapper::GetRecastQuery() const
```

Границы Ctags · строки 97–97

```
97 Возвращает RecastQuery
```

<a id="sym-1157886"></a>

## FRecastGraphWrapper::GetRecastNavMeshActor

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 104 · function

```
const ARecastNavMesh * FRecastGraphWrapper::GetRecastNavMeshActor() const
```

AST · строки 104–104

```
104 Вызывает checkSlow(RecastNavMeshActor)
104 Возвращает RecastNavMeshActor
```

<a id="sym-1157887"></a>

## FRecastGraphWrapper::GetDetourNavMesh

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 105 · function

```
const dtNavMesh * FRecastGraphWrapper::GetDetourNavMesh() const
```

AST · строки 105–105

```
105 Вызывает checkSlow(DetourNavMesh)
105 Возвращает DetourNavMesh
```

<a id="sym-1157888"></a>

## FRecastGraphWrapper::BindFilter

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 106 · prototype

```
void FRecastGraphWrapper::BindFilter(FRecastGraphAStarFilter & AStarFilter)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160489)

<a id="sym-1157889"></a>

## FRecastAStarSearchNode::FRecastAStarSearchNode

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 127 · function

```
FRecastAStarSearchNode::FRecastAStarSearchNode(const dtPolyRef InNodeRef=INVALID_NAVNODEREF,FVector InPosition=FVector (TNumericLimits<FVector::FReal>::Max (),TNumericLimits<FVector::FReal>::Max (),TNumericLimits<FVector::FReal>::Max ()))
```

AST · строки 127–132

```
128 Инициализирует — : Super(InNodeRef) , Tile{ nullptr } , Poly{ nullptr } , Position { InPosition[0], InPosition[1], InPosition[2] }
132 Пустое тело функции.
```

<a id="sym-1157890"></a>

## FRecastAStarSearchNode::FRecastAStarSearchNode

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 134 · prototype

```
FRecastAStarSearchNode::FRecastAStarSearchNode(const FRecastAStarSearchNode & Other)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1157891"></a>

## FRecastAStarSearchNode::operator =

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 135 · prototype

```
FGraphAStarDefaultNode & FRecastAStarSearchNode::operator =(const FGraphAStarDefaultNode & Other)
```

Явное объявление · строки 135–135

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1157892"></a>

## FRecastAStarSearchNode::operator dtPolyRef

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 141 · function

```
FRecastAStarSearchNode::operator dtPolyRef() const
```

Границы Ctags · строки 141–144

```
143 Возвращает NodeRef
```

<a id="sym-1157893"></a>

## FRecastAStarSearchNode::Initialize

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 146 · function

```
void FRecastAStarSearchNode::Initialize(const FRecastGraphWrapper & RecastGraphWrapper) const
```

AST · строки 146–149

```
148 Вызывает RecastGraphWrapper.GetDetourNavMesh()->getTileAndPolyByRefUnsafe(NodeRef, &Tile, &Poly)
```

<a id="sym-1157894"></a>

## FRecastAStarSearchNode::HasValidCacheInfo

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 151 · function

```
bool FRecastAStarSearchNode::HasValidCacheInfo() const
```

AST · строки 151–154

```
153 Возвращает Tile != nullptr && Poly != nullptr && Position[0] != TNumericLimits<FVector::FReal>::Max() && Position[1] != TNumericLimits<FVector::FReal>::Max() && Position[2] != TNumericLimits<FVector::FReal>::Max()
```

<a id="sym-1157895"></a>

## FRecastAStarSearchNode::CacheInfo

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 156 · function

```
void FRecastAStarSearchNode::CacheInfo(const FRecastGraphWrapper & RecastGraphWrapper,const FRecastAStarSearchNode & FromNode) const
```

AST · строки 156–164

```
158 Вызывает checkSlow(FromNode.HasValidCacheInfo())
159 Если (!HasValidCacheInfo())
161   Вызывает Initialize(RecastGraphWrapper)
162   Вызывает RecastGraphWrapper.GetRecastQuery().getEdgeMidPoint(FromNode.NodeRef, FromNode.Poly, FromNode.Tile, NodeRef, Poly, Tile, Position)
```

<a id="sym-1157896"></a>

## FRecastAStar::FRecastAStar

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 170 · function

```
FRecastAStar::FRecastAStar(const FRecastGraphWrapper & Graph)
```

AST · строки 170–172

```
171 Инициализирует — : Super(Graph)
172 Пустое тело функции.
```

<a id="sym-1157897"></a>

## FRecastGraphAStarFilter::FRecastGraphAStarFilter

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 177 · prototype

```
FRecastGraphAStarFilter::FRecastGraphAStarFilter(FRecastGraphWrapper & InRecastGraphWrapper,const FRecastQueryFilter & InFilter,uint32 InMaxSearchNodes,const FVector::FReal InCostLimit,const UObject * Owner)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160493)

<a id="sym-1157898"></a>

## FRecastGraphAStarFilter::WantsPartialSolution

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 179 · function

```
bool FRecastGraphAStarFilter::WantsPartialSolution() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–182

```
181 Возвращает true
```

<a id="sym-1157899"></a>

## FRecastGraphAStarFilter::GetHeuristicScale

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 183 · function

```
FVector::FReal FRecastGraphAStarFilter::GetHeuristicScale() const
```

Возвращает результат Filter.getHeuristicScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает Filter.getHeuristicScale()
```

<a id="sym-1157900"></a>

## FRecastGraphAStarFilter::GetHeuristicCost

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 188 · function

```
FVector::FReal FRecastGraphAStarFilter::GetHeuristicCost(const FRecastAStarSearchNode & StartNode,const FRecastAStarSearchNode & EndNode) const
```

AST · строки 188–195

```
190 Вызывает check(EndNode.HasValidCacheInfo())
192 Объявляет — const FVector::FReal Cost = dtVdist(StartNode.Position, EndNode.Position);
194 Возвращает Cost
```

<a id="sym-1157901"></a>

## FRecastGraphAStarFilter::GetTraversalCost

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 197 · function

```
FVector::FReal FRecastGraphAStarFilter::GetTraversalCost(const FRecastAStarSearchNode & StartNode,const FRecastAStarSearchNode & EndNode) const
```

AST · строки 197–207

```
199 Вызывает EndNode.CacheInfo(RecastGraphWrapper, StartNode)
200 Объявляет — const FVector::FReal Cost = Filter.getCost( StartNode.Position, EndNode.Position, INVALID_NAVNODEREF, nullptr, nullptr, StartNode.NodeRef, StartNode.Tile, StartNode.Poly, EndNode.NodeRef, EndNode.Tile, EndNode.Poly);
206 Возвращает Cost
```

<a id="sym-1157902"></a>

## FRecastGraphAStarFilter::IsTraversalAllowed

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 209 · function

```
bool FRecastGraphAStarFilter::IsTraversalAllowed(const dtPolyRef & NodeA,const FRecastNeighbour & NodeB) const
```

AST · строки 209–219

```
211 Если (!Filter.isValidLinkSide(NodeB.Side))
213   Возвращает false
215 Объявляет — const dtMeshTile* TileB;
216 Объявляет — const dtPoly* PolyB;
217 Вызывает RecastGraphWrapper.GetDetourNavMesh()->getTileAndPolyByRefUnsafe(NodeB.NodeRef, &TileB, &PolyB)
218 Возвращает Filter.passFilter(NodeB.NodeRef, TileB, PolyB) && RecastGraphWrapper.GetRecastQuery().passLinkFilterByRef(TileB, NodeB.NodeRef)
```

<a id="sym-1157903"></a>

## FRecastGraphAStarFilter::ShouldIgnoreClosedNodes

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 221 · function

```
bool FRecastGraphAStarFilter::ShouldIgnoreClosedNodes() const
```

Возвращает результат Filter.getShouldIgnoreClosedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает Filter.getShouldIgnoreClosedNodes()
```

<a id="sym-1157904"></a>

## FRecastGraphAStarFilter::ShouldIncludeStartNodeInPath

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 226 · function

```
bool FRecastGraphAStarFilter::ShouldIncludeStartNodeInPath() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 226–229

```
228 Возвращает true
```

<a id="sym-1157905"></a>

## FRecastGraphAStarFilter::GetMaxSearchNodes

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 231 · function

```
uint32 FRecastGraphAStarFilter::GetMaxSearchNodes() const
```

AST · строки 231–234

```
233 Возвращает MaxSearchNodes
```

<a id="sym-1157906"></a>

## FRecastGraphAStarFilter::GetCostLimit

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 236 · function

```
FVector::FReal FRecastGraphAStarFilter::GetCostLimit() const
```

AST · строки 236–239

```
238 Возвращает CostLimit
```

<a id="sym-1157907"></a>

## FRecastGraphAStarFilter::GetFilter

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 245 · function

```
const FRecastQueryFilter & FRecastGraphAStarFilter::GetFilter() const
```

Границы Ctags · строки 245–245

```
245 Возвращает Filter
```

<a id="sym-1157908"></a>

## FRecastGraphAStarFilter::GetLinkFilter

Source/Runtime/AIModule/Classes/Navigation/RecastGraphAStar.h, строка 246 · function

```
FRecastSpeciaLinkFilter & FRecastGraphAStarFilter::GetLinkFilter()
```

Границы Ctags · строки 246–246

```
246 Возвращает LinkFilter
```

<a id="sym-1157909"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 22 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPerceptionUpdatedDelegate,const TArray<AActor * > &,UpdatedActors)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FPerceptionUpdatedDelegate,const TArray<AActor * > &,UpdatedActors). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1157910"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 23 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FActorPerceptionUpdatedDelegate,AActor *,Actor,FAIStimulus,Stimulus)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorPerceptionUpdatedDelegate,AActor *,Actor,FAIStimulus,Stimulus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1157911"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 24 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FActorPerceptionForgetUpdatedDelegate,AActor *,Actor)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorPerceptionForgetUpdatedDelegate,AActor *,Actor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1157912"></a>

## FActorPerceptionUpdateInfo::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 29 · prototype

```
FActorPerceptionUpdateInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1157913"></a>

## FActorPerceptionUpdateInfo::FActorPerceptionUpdateInfo

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 43 · prototype

```
FActorPerceptionUpdateInfo::FActorPerceptionUpdateInfo()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1157914"></a>

## FActorPerceptionUpdateInfo::FActorPerceptionUpdateInfo

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 44 · prototype

```
FActorPerceptionUpdateInfo::FActorPerceptionUpdateInfo(const int32 TargetId,const TWeakObjectPtr<AActor> & Target,const FAIStimulus & Stimulus)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160496)

<a id="sym-1157915"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 47 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FActorPerceptionInfoUpdatedDelegate,const FActorPerceptionUpdateInfo &,UpdateInfo)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorPerceptionInfoUpdatedDelegate,const FActorPerceptionUpdateInfo &,UpdateInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1157916"></a>

## FActorPerceptionInfo::FActorPerceptionInfo

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 65 · function

```
FActorPerceptionInfo::FActorPerceptionInfo(AActor * InTarget=nullptr)
```

AST · строки 65–69

```
66 Инициализирует — : Target(InTarget), DominantSense(FAISenseID::InvalidID()), bIsHostile(false), bIsFriendly(false)
68 Вызывает LastSensedStimuli.AddDefaulted(FAISenseID::GetSize())
```

<a id="sym-1157917"></a>

## FActorPerceptionInfo::GetLastStimulusLocation

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 73 · function

```
FVector FActorPerceptionInfo::GetLastStimulusLocation(float * OptionalAge=nullptr) const
```

AST · строки 73–105

```
75 Объявляет — FVector Location(FAISystem::InvalidLocation);
76 Объявляет — float BestAge = FLT_MAX;
77 Объявляет — bool bBestWasSuccessfullySensed = false;
78 Цикл — for (int32 Sense = 0; Sense < LastSensedStimuli.Num(); ++Sense)
80   Объявляет — const float Age = LastSensedStimuli[Sense].GetAge();
81   Объявляет — const bool bWasSuccessfullySensed = LastSensedStimuli[Sense].WasSuccessfullySensed();
83   Если (Age >= 0 && (Age < BestAge || (bBestWasSuccessfullySensed == false && bWasSuccessfullySensed) || (Sense == DominantSense && bWasSuccessfullySensed)))
87     Записывает в BestAge значение Age
88     Записывает в Location значение LastSensedStimuli[Sense].StimulusLocation
89     Записывает в bBestWasSuccessfullySensed значение bWasSuccessfullySensed
91     Если (Sense == DominantSense && bWasSuccessfullySensed)
94       Выходит из ближайшего цикла или switch — break;
99 Если (OptionalAge)
101   Записывает в *OptionalAge значение BestAge
104 Возвращает Location
```

<a id="sym-1157918"></a>

## FActorPerceptionInfo::HasAnyKnownStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 108 · function

```
bool FActorPerceptionInfo::HasAnyKnownStimulus() const
```

AST · строки 108–120

```
110 Перебор — for (const FAIStimulus& Stimulus : LastSensedStimuli)
113   Если (Stimulus.IsValid() && (Stimulus.WasSuccessfullySensed() == true || Stimulus.IsExpired() == false))
115     Возвращает true
119 Возвращает false
```

<a id="sym-1157919"></a>

## FActorPerceptionInfo::HasAnyCurrentStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 123 · function

```
bool FActorPerceptionInfo::HasAnyCurrentStimulus() const
```

AST · строки 123–135

```
125 Перебор — for (const FAIStimulus& Stimulus : LastSensedStimuli)
128   Если (Stimulus.IsValid() && Stimulus.WasSuccessfullySensed() == true && Stimulus.IsExpired() == false)
130     Возвращает true
134 Возвращает false
```

<a id="sym-1157920"></a>

## FActorPerceptionInfo::GetStimulusLocation

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 142 · function

```
FVector FActorPerceptionInfo::GetStimulusLocation(const FAISenseID Sense) const
```

AST · строки 142–145

```
144 Возвращает LastSensedStimuli.IsValidIndex(Sense) && (LastSensedStimuli[Sense].IsValid() && (LastSensedStimuli[Sense].IsExpired() == false)) ? LastSensedStimuli[Sense].StimulusLocation : FAISystem::InvalidLocation
```

<a id="sym-1157921"></a>

## FActorPerceptionInfo::GetReceiverLocation

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 152 · function

```
FVector FActorPerceptionInfo::GetReceiverLocation(const FAISenseID Sense) const
```

AST · строки 152–155

```
154 Возвращает LastSensedStimuli.IsValidIndex(Sense) && (LastSensedStimuli[Sense].IsValid() && (LastSensedStimuli[Sense].IsExpired() == false)) ? LastSensedStimuli[Sense].ReceiverLocation : FAISystem::InvalidLocation
```

<a id="sym-1157922"></a>

## FActorPerceptionInfo::HasKnownStimulusOfSense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 162 · function

```
bool FActorPerceptionInfo::HasKnownStimulusOfSense(const FAISenseID Sense) const
```

AST · строки 162–165

```
164 Возвращает LastSensedStimuli.IsValidIndex(Sense) && (LastSensedStimuli[Sense].IsValid() && (LastSensedStimuli[Sense].IsExpired() == false))
```

<a id="sym-1157923"></a>

## FActorPerceptionInfo::IsSenseActive

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 172 · function

```
bool FActorPerceptionInfo::IsSenseActive(const FAISenseID Sense) const
```

AST · строки 172–175

```
174 Возвращает LastSensedStimuli.IsValidIndex(Sense) && LastSensedStimuli[Sense].IsActive()
```

<a id="sym-1157924"></a>

## FActorPerceptionInfo::Merge

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 178 · prototype

```
void FActorPerceptionInfo::Merge(const FActorPerceptionInfo & Other)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160494)

Комментарий исходника

```
takes all "newer" info from Other and absorbs it
```

<a id="sym-1157925"></a>

## FActorPerceptionBlueprintInfo::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 184 · prototype

```
FActorPerceptionBlueprintInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1157926"></a>

## FActorPerceptionBlueprintInfo::FActorPerceptionBlueprintInfo

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 198 · function

```
FActorPerceptionBlueprintInfo::FActorPerceptionBlueprintInfo()
```

AST · строки 198–199

```
198 Инициализирует — : Target(nullptr), bIsHostile(false), bIsFriendly(false)
199 Пустое тело функции.
```

<a id="sym-1157927"></a>

## FActorPerceptionBlueprintInfo::FActorPerceptionBlueprintInfo

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 200 · prototype

```
FActorPerceptionBlueprintInfo::FActorPerceptionBlueprintInfo(const FActorPerceptionInfo & Info)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160495)

<a id="sym-1157928"></a>

## UAIPerceptionComponent::FStimulusToProcess::FStimulusToProcess

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 244 · function

```
UAIPerceptionComponent::FStimulusToProcess::FStimulusToProcess(AActor * InSource,const FAIStimulus & InStimulus)
```

AST · строки 244–248

```
245 Инициализирует — : Source(InSource), Stimulus(InStimulus)
246 Пустое тело функции.
```

<a id="sym-1157929"></a>

## UAIPerceptionComponent::PostInitProperties

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 266 · prototype

```
void UAIPerceptionComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160503)

<a id="sym-1157930"></a>

## UAIPerceptionComponent::BeginDestroy

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 267 · prototype

```
void UAIPerceptionComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160512)

<a id="sym-1157931"></a>

## UAIPerceptionComponent::OnRegister

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 268 · prototype

```
void UAIPerceptionComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160507)

<a id="sym-1157932"></a>

## UAIPerceptionComponent::OnUnregister

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 269 · prototype

```
void UAIPerceptionComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160509)

<a id="sym-1157933"></a>

## UAIPerceptionComponent::OnOwnerEndPlay

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 272 · prototype

```
void UAIPerceptionComponent::OnOwnerEndPlay(AActor * Actor,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160510)

<a id="sym-1157934"></a>

## UAIPerceptionComponent::GetLocationAndDirection

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 274 · prototype

```
void UAIPerceptionComponent::GetLocationAndDirection(FVector & Location,FVector & Direction) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160523)

<a id="sym-1157935"></a>

## UAIPerceptionComponent::GetBodyActor

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 275 · prototype

```
const AActor * UAIPerceptionComponent::GetBodyActor() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160524)

<a id="sym-1157936"></a>

## UAIPerceptionComponent::GetMutableBodyActor

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 276 · prototype

```
AActor * UAIPerceptionComponent::GetMutableBodyActor()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160525)

<a id="sym-1157937"></a>

## UAIPerceptionComponent::GetPerceptionFilter

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 278 · function

```
FPerceptionChannelAllowList UAIPerceptionComponent::GetPerceptionFilter() const
```

AST · строки 278–278

```
278 Возвращает PerceptionFilter
```

<a id="sym-1157938"></a>

## UAIPerceptionComponent::GetTeamIdentifier

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 280 · prototype

```
FGenericTeamId UAIPerceptionComponent::GetTeamIdentifier() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160521)

<a id="sym-1157939"></a>

## UAIPerceptionComponent::GetListenerId

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 281 · function

```
FPerceptionListenerID UAIPerceptionComponent::GetListenerId() const
```

AST · строки 281–281

```
281 Возвращает PerceptionListenerId
```

<a id="sym-1157940"></a>

## UAIPerceptionComponent::GetActorLocation

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 283 · prototype

```
FVector UAIPerceptionComponent::GetActorLocation(const AActor & Actor) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160522)

<a id="sym-1157941"></a>

## UAIPerceptionComponent::GetActorInfo

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 284 · function

```
const FActorPerceptionInfo * UAIPerceptionComponent::GetActorInfo(const AActor & Actor) const
```

Возвращает результат PerceptualData.Find с аргументами &Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает PerceptualData.Find(&Actor)
```

<a id="sym-1157942"></a>

## UAIPerceptionComponent::GetPerceptualDataIterator

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 285 · function

```
FActorPerceptionContainer::TIterator UAIPerceptionComponent::GetPerceptualDataIterator()
```

Возвращает результат FActorPerceptionContainer::TIterator с аргументами PerceptualData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает FActorPerceptionContainer::TIterator(PerceptualData)
```

<a id="sym-1157943"></a>

## UAIPerceptionComponent::GetPerceptualDataConstIterator

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 286 · function

```
FActorPerceptionContainer::TConstIterator UAIPerceptionComponent::GetPerceptualDataConstIterator() const
```

Возвращает результат FActorPerceptionContainer::TConstIterator с аргументами PerceptualData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает FActorPerceptionContainer::TConstIterator(PerceptualData)
```

<a id="sym-1157944"></a>

## UAIPerceptionComponent::GetHostileActors

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 288 · prototype

```
void UAIPerceptionComponent::GetHostileActors(TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160515)

<a id="sym-1157945"></a>

## UAIPerceptionComponent::GetHostileActorsBySense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 290 · prototype

```
void UAIPerceptionComponent::GetHostileActorsBySense(TSubclassOf<UAISense> SenseToFilterBy,TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160517)

<a id="sym-1157946"></a>

## UAIPerceptionComponent::GetFilteredActors

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 295 · prototype

```
bool UAIPerceptionComponent::GetFilteredActors(const TFunctionRef<bool (const FActorPerceptionInfo &)> & Predicate,TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160514)

Комментарий исходника

```
Retrieves all actors in PerceptualData matching the predicate.
@return whether dead data (invalid actors) have been found while iterating over PerceptualData
```

<a id="sym-1157947"></a>

## UAIPerceptionComponent::GetFreshestTrace

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 298 · prototype

```
const FActorPerceptionInfo * UAIPerceptionComponent::GetFreshestTrace(const FAISenseID Sense) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160519)

Комментарий исходника

```
@note Will stop on first age 0 stimulus
```

<a id="sym-1157948"></a>

## UAIPerceptionComponent::SetDominantSense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 300 · prototype

```
void UAIPerceptionComponent::SetDominantSense(TSubclassOf<UAISense> InDominantSense)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160520)

<a id="sym-1157949"></a>

## UAIPerceptionComponent::GetDominantSenseID

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 301 · function

```
FAISenseID UAIPerceptionComponent::GetDominantSenseID() const
```

AST · строки 301–301

```
301 Возвращает DominantSenseID
```

<a id="sym-1157950"></a>

## UAIPerceptionComponent::GetDominantSense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 302 · function

```
TSubclassOf<UAISense> UAIPerceptionComponent::GetDominantSense() const
```

AST · строки 302–302

```
302 Возвращает DominantSense
```

<a id="sym-1157951"></a>

## UAIPerceptionComponent::GetSenseConfig

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 303 · prototype

```
UAISenseConfig * UAIPerceptionComponent::GetSenseConfig(const FAISenseID & SenseID)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160502)

<a id="sym-1157952"></a>

## UAIPerceptionComponent::GetSenseConfig

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 304 · prototype

```
const UAISenseConfig * UAIPerceptionComponent::GetSenseConfig(const FAISenseID & SenseID) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160501)

<a id="sym-1157953"></a>

## UAIPerceptionComponent::GetSenseConfig

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 307 · function

```
T * UAIPerceptionComponent::GetSenseConfig() const
```

AST · строки 307–317

```
309 Перебор — for (UAISenseConfig* SenseConfig : SensesConfig)
311   Если (T* SenseConfigType = Cast<T>(SenseConfig))
313     Возвращает SenseConfigType
316 Возвращает nullptr
```

<a id="sym-1157954"></a>

## UAIPerceptionComponent::ConfigureSense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 319 · prototype

```
void UAIPerceptionComponent::ConfigureSense(UAISenseConfig & SenseConfig)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160504)

<a id="sym-1157955"></a>

## UAIPerceptionComponent::GetSensesConfigIterator

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 322 · prototype

```
TAISenseConfigConstIterator UAIPerceptionComponent::GetSensesConfigIterator() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160505)

<a id="sym-1157956"></a>

## UAIPerceptionComponent::RequestStimuliListenerUpdate

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 326 · prototype

```
void UAIPerceptionComponent::RequestStimuliListenerUpdate()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160498)

Комментарий исходника

```
Notifies AIPerceptionSystem to update properties for this "stimuli listener"
```

<a id="sym-1157957"></a>

## UAIPerceptionComponent::UpdatePerceptionAllowList

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 329 · prototype

```
void UAIPerceptionComponent::UpdatePerceptionAllowList(const FAISenseID Channel,const bool bNewValue)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160513)

Комментарий исходника

```
Allows toggling senses on and off
```

<a id="sym-1157958"></a>

## UAIPerceptionComponent::UpdatePerceptionWhitelist

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 332 · function

```
void UAIPerceptionComponent::UpdatePerceptionWhitelist(const FAISenseID Channel,const bool bNewValue)
```

Передаёт управление UpdatePerceptionAllowList с аргументами Channel, bNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает UpdatePerceptionAllowList(Channel, bNewValue)
```

<a id="sym-1157959"></a>

## UAIPerceptionComponent::RegisterStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 338 · prototype

```
void UAIPerceptionComponent::RegisterStimulus(AActor * Source,const FAIStimulus & Stimulus)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160526)

<a id="sym-1157960"></a>

## UAIPerceptionComponent::ProcessStimuli

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 339 · prototype

```
void UAIPerceptionComponent::ProcessStimuli()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160527)

<a id="sym-1157961"></a>

## UAIPerceptionComponent::AgeStimuli

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 341 · prototype

```
bool UAIPerceptionComponent::AgeStimuli(const float ConstPerceptionAgingRate)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160531)

Комментарий исходника

```
Returns true if, as result of stimuli aging, this listener needs an update (like if some stimuli expired)
```

<a id="sym-1157962"></a>

## UAIPerceptionComponent::ForgetActor

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 342 · prototype

```
void UAIPerceptionComponent::ForgetActor(AActor * ActorToForget)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160532)

<a id="sym-1157963"></a>

## UAIPerceptionComponent::ForgetAll

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 346 · prototype

```
void UAIPerceptionComponent::ForgetAll()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160533)

Комментарий исходника

```
basically cleans up PerceptualData, resulting in loss of all previous perception
```

<a id="sym-1157964"></a>

## UAIPerceptionComponent::GetYoungestStimulusAge

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 348 · prototype

```
float UAIPerceptionComponent::GetYoungestStimulusAge(const AActor & Source) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160534)

<a id="sym-1157965"></a>

## UAIPerceptionComponent::HasAnyActiveStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 349 · prototype

```
bool UAIPerceptionComponent::HasAnyActiveStimulus(const AActor & Source) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160535)

<a id="sym-1157966"></a>

## UAIPerceptionComponent::HasAnyCurrentStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 350 · prototype

```
bool UAIPerceptionComponent::HasAnyCurrentStimulus(const AActor & Source) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160536)

<a id="sym-1157967"></a>

## UAIPerceptionComponent::HasActiveStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 351 · prototype

```
bool UAIPerceptionComponent::HasActiveStimulus(const AActor & Source,const FAISenseID Sense) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160537)

<a id="sym-1157968"></a>

## UAIPerceptionComponent::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 354 · prototype

```
void UAIPerceptionComponent::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory * DebuggerCategory) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160546)

<a id="sym-1157969"></a>

## UAIPerceptionComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 358 · prototype

```
void UAIPerceptionComponent::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160547)

<a id="sym-1157970"></a>

## UAIPerceptionComponent::GetPerceivedHostileActors

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 365 · prototype

```
void UAIPerceptionComponent::GetPerceivedHostileActors(TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160539)

Комментарий исходника

```
----------------------------------------------------------------------//
blueprint interface
----------------------------------------------------------------------//
```

<a id="sym-1157971"></a>

## UAIPerceptionComponent::GetPerceivedHostileActorsBySense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 368 · prototype

```
void UAIPerceptionComponent::GetPerceivedHostileActorsBySense(const TSubclassOf<UAISense> SenseToUse,TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160540)

<a id="sym-1157972"></a>

## UAIPerceptionComponent::GetCurrentlyPerceivedActors

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 372 · prototype

```
void UAIPerceptionComponent::GetCurrentlyPerceivedActors(TSubclassOf<UAISense> SenseToUse,TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160541)

Комментарий исходника

```
If SenseToUse is none all actors currently perceived in any way will get fetched
```

<a id="sym-1157973"></a>

## UAIPerceptionComponent::GetKnownPerceivedActors

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 376 · prototype

```
void UAIPerceptionComponent::GetKnownPerceivedActors(TSubclassOf<UAISense> SenseToUse,TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160542)

Комментарий исходника

```
If SenseToUse is none all actors ever perceived in any way (and not forgotten yet) will get fetched
```

<a id="sym-1157974"></a>

## UAIPerceptionComponent::GetActorsPerception

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 380 · prototype

```
bool UAIPerceptionComponent::GetActorsPerception(AActor * Actor,FActorPerceptionBlueprintInfo & Info)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160543)

Комментарий исходника

```
Retrieves whatever has been sensed about given actor
```

<a id="sym-1157975"></a>

## UAIPerceptionComponent::SetSenseEnabled

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 385 · prototype

```
void UAIPerceptionComponent::SetSenseEnabled(TSubclassOf<UAISense> SenseClass,const bool bEnable)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160544)

Комментарий исходника

```
Note that this works only if given sense has been already configured for
this component instance
```

<a id="sym-1157976"></a>

## UAIPerceptionComponent::IsSenseEnabled

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 390 · prototype

```
bool UAIPerceptionComponent::IsSenseEnabled(TSubclassOf<UAISense> SenseClass) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160545)

Комментарий исходника

```
Returns if a sense is active. Note that this works only if given sense has been
already configured for this component instance
```

<a id="sym-1157977"></a>

## UAIPerceptionComponent::GetPerceptualData

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 439 · function

```
FActorPerceptionContainer & UAIPerceptionComponent::GetPerceptualData()
```

Границы Ctags · строки 439–439

```
439 Возвращает PerceptualData
```

<a id="sym-1157978"></a>

## UAIPerceptionComponent::GetPerceptualData

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 440 · function

```
const FActorPerceptionContainer & UAIPerceptionComponent::GetPerceptualData() const
```

Границы Ctags · строки 440–440

```
440 Возвращает PerceptualData
```

<a id="sym-1157979"></a>

## UAIPerceptionComponent::CleanUp

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 443 · prototype

```
void UAIPerceptionComponent::CleanUp()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160511)

Комментарий исходника

```
called to clean up on owner's end play or destruction
```

<a id="sym-1157980"></a>

## UAIPerceptionComponent::RemoveDeadData

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 445 · prototype

```
void UAIPerceptionComponent::RemoveDeadData()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160538)

<a id="sym-1157981"></a>

## UAIPerceptionComponent::RefreshStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 449 · prototype

```
void UAIPerceptionComponent::RefreshStimulus(FAIStimulus & StimulusStore,const FAIStimulus & NewStimulus)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160528)

Комментарий исходника

```
Updates the stimulus entry in StimulusStore, if NewStimulus is more recent or stronger
```

<a id="sym-1157982"></a>

## UAIPerceptionComponent::ConditionallyStoreSuccessfulStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 456 · prototype

```
bool UAIPerceptionComponent::ConditionallyStoreSuccessfulStimulus(FAIStimulus & StimulusStore,const FAIStimulus & NewStimulus)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160529)

Комментарий исходника

```
Updates the stimulus entry in StimulusStore, if NewStimulus is more recent or stronger
@return whether the detected change in stimulus values should be considered a "perception change"
	(and, in consequence, emit appropriate notifications) - defaults to `false`
```

<a id="sym-1157983"></a>

## UAIPerceptionComponent::HandleExpiredStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 459 · prototype

```
void UAIPerceptionComponent::HandleExpiredStimulus(FAIStimulus & StimulusStore)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160530)

Комментарий исходника

```
@note no need to call super implementation, it's there just for some validity checking
```

<a id="sym-1157984"></a>

## UAIPerceptionComponent::RegisterSenseConfig

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 464 · prototype

```
void UAIPerceptionComponent::RegisterSenseConfig(const UAISenseConfig & SenseConfig,UAIPerceptionSystem & AIPerceptionSys)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160508)

<a id="sym-1157985"></a>

## UAIPerceptionComponent::StoreListenerId

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 465 · function

```
void UAIPerceptionComponent::StoreListenerId(const FPerceptionListenerID InListenerId)
```

Выполняет присваивание PerceptionListenerId из InListenerId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–465

```
465 Записывает в PerceptionListenerId значение InListenerId
```

<a id="sym-1157986"></a>

## UAIPerceptionComponent::SetMaxStimulusAge

Source/Runtime/AIModule/Classes/Perception/AIPerceptionComponent.h, строка 466 · prototype

```
void UAIPerceptionComponent::SetMaxStimulusAge(const FAISenseID SenseId,float MaxAge)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160506)

<a id="sym-1157987"></a>

## IAIPerceptionListenerInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/AIModule/Classes/Perception/AIPerceptionListenerInterface.h, строка 20 · function

```
IAIPerceptionListenerInterface::GENERATED_IINTERFACE_BODY()
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 20–22

```
22 Возвращает nullptr
```

<a id="sym-1157988"></a>

## UAIPerceptionStimuliSourceComponent::OnRegister

Source/Runtime/AIModule/Classes/Perception/AIPerceptionStimuliSourceComponent.h, строка 28 · prototype

```
void UAIPerceptionStimuliSourceComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160550)

<a id="sym-1157989"></a>

## UAIPerceptionStimuliSourceComponent::UAIPerceptionStimuliSourceComponent

Source/Runtime/AIModule/Classes/Perception/AIPerceptionStimuliSourceComponent.h, строка 31 · prototype

```
UAIPerceptionStimuliSourceComponent::UAIPerceptionStimuliSourceComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160549)

<a id="sym-1157990"></a>

## UAIPerceptionStimuliSourceComponent::PostEditChangeProperty

Source/Runtime/AIModule/Classes/Perception/AIPerceptionStimuliSourceComponent.h, строка 34 · prototype

```
void UAIPerceptionStimuliSourceComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160556)

<a id="sym-1157991"></a>

## UAIPerceptionStimuliSourceComponent::RegisterWithPerceptionSystem

Source/Runtime/AIModule/Classes/Perception/AIPerceptionStimuliSourceComponent.h, строка 40 · prototype

```
void UAIPerceptionStimuliSourceComponent::RegisterWithPerceptionSystem()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160552)

Комментарий исходника

```
Registers owning actor as source of stimuli for senses specified in RegisterAsSourceForSenses. 
Note that you don't have to do it if bAutoRegisterAsSource == true
```

<a id="sym-1157992"></a>

## UAIPerceptionStimuliSourceComponent::RegisterForSense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionStimuliSourceComponent.h, строка 44 · prototype

```
void UAIPerceptionStimuliSourceComponent::RegisterForSense(TSubclassOf<UAISense> SenseClass)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160553)

Комментарий исходника

```
Registers owning actor as source for specified sense class
```

<a id="sym-1157993"></a>

## UAIPerceptionStimuliSourceComponent::UnregisterFromPerceptionSystem

Source/Runtime/AIModule/Classes/Perception/AIPerceptionStimuliSourceComponent.h, строка 48 · prototype

```
void UAIPerceptionStimuliSourceComponent::UnregisterFromPerceptionSystem()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160554)

Комментарий исходника

```
Unregister owning actor from being a source of sense stimuli
```

<a id="sym-1157994"></a>

## UAIPerceptionStimuliSourceComponent::UnregisterFromSense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionStimuliSourceComponent.h, строка 52 · prototype

```
void UAIPerceptionStimuliSourceComponent::UnregisterFromSense(TSubclassOf<UAISense> SenseClass)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160555)

Комментарий исходника

```
Unregisters owning actor from sources list of a specified sense class
```

<a id="sym-1157995"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAIPerception,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1157996"></a>

## UAIPerceptionSystem::UAIPerceptionSystem

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 36 · prototype

```
UAIPerceptionSystem::UAIPerceptionSystem(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160559)

<a id="sym-1157997"></a>

## UAIPerceptionSystem::Tick

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 39 · prototype

```
void UAIPerceptionSystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160566)

Комментарий исходника

```
FTickableGameObject begin
```

<a id="sym-1157998"></a>

## UAIPerceptionSystem::GetStatId

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 40 · prototype

```
TStatId UAIPerceptionSystem::GetStatId() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160561)

<a id="sym-1157999"></a>

## UAIPerceptionSystem::FPerceptionSourceRegistration::FPerceptionSourceRegistration

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 74 · function

```
UAIPerceptionSystem::FPerceptionSourceRegistration::FPerceptionSourceRegistration(FAISenseID InSenseID,AActor * SourceActor)
```

AST · строки 74–76

```
75 Инициализирует — : SenseID(InSenseID), Source(SourceActor)
76 Пустое тело функции.
```

<a id="sym-1158000"></a>

## UAIPerceptionSystem::FPerceptionSourceRegistration::operator ==

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 78 · function

```
bool UAIPerceptionSystem::FPerceptionSourceRegistration::operator ==(const FPerceptionSourceRegistration & Other) const
```

AST · строки 78–81

```
80 Возвращает SenseID == Other.SenseID && Source == Other.Source
```

